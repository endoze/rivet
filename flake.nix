{
  description = "Dev shell for the Rivet workspace";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, flake-utils, fenix, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };

        # Native libraries gpui links against at build time (via pkg-config)
        # and/or loads at runtime (via dlopen, so they need LD_LIBRARY_PATH).
        runtimeLibs = with pkgs; [
          fontconfig
          freetype
          vulkan-loader
          libxkbcommon
          wayland
          libx11
          libxcb
          openssl
          zstd
        ];

        runtimeLibPath = pkgs.lib.makeLibraryPath runtimeLibs;

        # Refers to every library on runtimeLibPath, so one garbage collector
        # root on it keeps them all.
        runtimeLibsRoot = pkgs.writeText "rivet-runtime-libs" runtimeLibPath;

        windowsTarget = "x86_64-pc-windows-msvc";

        # rust-toolchain.toml picks the Rust that every build uses: these
        # shells, CI and the releases. The hash is of that release's channel
        # manifest, so it changes with the version there.
        toolchainFile = ./rust-toolchain.toml;
        channelHash = "sha256-MFHoWVcPZKjFrLnQnodCXbUsfZcofGfo9tV9fTTvklg=";
        rustToolchain = fenix.packages.${system}.fromToolchainFile {
          file = toolchainFile;
          sha256 = channelHash;
        };

        windowsToolchain = with fenix.packages.${system}; combine [
          rustToolchain
          (targets.${windowsTarget}.toolchainOf {
            channel = (builtins.fromTOML (builtins.readFile toolchainFile)).toolchain.channel;
            sha256 = channelHash;
          }).rust-std
        ];

        windowsBuildInputs = with pkgs; [
          windowsToolchain
          cargo-xwin
          llvmPackages.clang-unwrapped
          llvmPackages.lld
          llvmPackages.llvm
          cmake
          nasm
          windowsShaders
        ];

        # Compiles the Windows shaders of the gpui this checkout locks into the
        # directory given as $1, writing only files whose bytes changed.
        windowsShaders = pkgs.writeShellApplication {
          name = "windows-shaders";
          runtimeInputs = [ windowsToolchain pkgs.jq pkgs.vkd3d pkgs.coreutils pkgs.diffutils ];
          text = ''
            # gpui's renderer embeds precompiled shaders and fxc.exe only runs
            # on Windows, so vkd3d compiles them from the renderer's HLSL. The
            # modules are the ones its build script copies from GPUI_SHADERS_DIR.
            # The build script reruns when any file there changes, rebuilding
            # gpui and Rivet, so unchanged shaders are left untouched.
            out="''${1:?usage: windows-shaders <output directory>}"
            renderer="$(cargo metadata --format-version 1 \
              | jq -r '.packages[] | select(.name == "gpui_renderer_d3d11") | .manifest_path')"
            source="''${renderer%/*}/src/shaders.hlsl"
            scratch="$(mktemp -d)"
            trap 'rm -rf "$scratch"' EXIT

            mkdir -p "$out"

            for module in quad opaque_quad shadow path_tile underline monochrome_sprite subpixel_sprite polychrome_sprite; do
              for stage in vertex:vs fragment:ps; do
                name="''${module}_''${stage#*:}.cso"
                vkd3d-compiler -x hlsl -b dxbc-tpf -p "''${stage#*:}_4_1" -e "''${module}_''${stage%:*}" \
                  --strip-debug -o "$scratch/$name" "$source"

                if ! cmp -s "$scratch/$name" "$out/$name"; then
                  mv "$scratch/$name" "$out/$name"
                fi
              done
            done
          '';
        };

        # Points gpui's renderer at shaders compiled for the locked gpui. With
        # GPUI_SHADERS_DIR set, every Windows build copies from it, debug ones
        # too, so it is filled before any build. A shell left open across a
        # gpui update needs re-entering to recompile them.
        windowsShadersSetup = ''
          export GPUI_SHADERS_DIR="$PWD/target/gpui-shaders"
          windows-shaders "$GPUI_SHADERS_DIR"
        '';

        # Builds Rivet for Windows and runs it in a local Windows VM, reached
        # over SSH at localhost (quickemu forwards port 22220 to the VM's SSH
        # server). The VM needs the OpenSSH server and your public key in
        # C:\ProgramData\ssh\administrators_authorized_keys.
        windowsVm = pkgs.writeShellApplication {
          name = "windows-vm";
          runtimeInputs = windowsBuildInputs ++ [ pkgs.openssh ];
          text = ''
            if [ ! -d crates/rivet-app ]; then
              echo "windows-vm: run this from the Rivet repo root" >&2
              exit 1
            fi

            port="''${RIVET_VM_PORT:-22220}"
            host="''${RIVET_VM_USER:-Quickemu}@localhost"
            # The VM's host key changes whenever it is rebuilt.
            opts=(-o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR)

            ${windowsShadersSetup}
            cargo xwin build -p rivet-app --release --target ${windowsTarget}

            ssh -p "$port" "''${opts[@]}" "$host" 'taskkill /im rivet.exe /f' >/dev/null 2>&1 || true
            scp -P "$port" "''${opts[@]}" target/${windowsTarget}/release/rivet.exe "$host:Desktop/rivet.exe"

            # A program started over SSH gets no window, so a scheduled task
            # starts it in the desktop session instead. cmd captures Rivet's
            # output, and a headless conhost keeps cmd's console off screen.
            ssh -p "$port" "''${opts[@]}" "$host" \
              'schtasks /create /tn rivet /tr "conhost --headless cmd /c set RUST_BACKTRACE=1&& cd /d %USERPROFILE%\Desktop&& rivet.exe > %USERPROFILE%\rivet.log 2>&1" /sc once /st 23:59 /it /f && schtasks /run /tn rivet' >/dev/null

            sleep 5

            if ssh -p "$port" "''${opts[@]}" "$host" 'tasklist /fi "imagename eq rivet.exe"' | grep -q rivet.exe; then
              echo "Rivet is running in the VM."
            else
              echo "Rivet exited. Its output:" >&2
              ssh -p "$port" "''${opts[@]}" "$host" 'type %USERPROFILE%\rivet.log' >&2
              exit 1
            fi
          '';
        };
      in
      {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            pkg-config
            cmake
            clang
            rustToolchain
            rust-analyzer
            cargo-about
          ] ++ pkgs.lib.optional pkgs.stdenv.hostPlatform.isLinux llvmPackages.bintools;

          buildInputs = runtimeLibs;

          LD_LIBRARY_PATH = runtimeLibPath;

          # Links with lld, as the release builds do, through nixpkgs' wrapper
          # so the binary gets NixOS's loader. Bakes the library path into the
          # build so Rivet also starts outside this shell, as from a launcher
          # or an install link. CI's cache key follows this file, so a change
          # here rebuilds from scratch once.
          #
          # Nothing else keeps those libraries from garbage collection once
          # the shell exits, so a root in the checkout holds them. It sits at
          # the workspace root, wherever the shell is entered, and outside
          # target/ so a build after `cargo clean` in the same shell is still
          # covered.
          shellHook = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
            export CARGO_TARGET_${pkgs.stdenv.hostPlatform.rust.cargoEnvVarTarget}_RUSTFLAGS="-C link-arg=-fuse-ld=lld -C link-arg=-Wl,-rpath,${runtimeLibPath}"
            if manifest="$(cargo locate-project --workspace --message-format plain 2>/dev/null)"; then
              mkdir -p "''${manifest%/*}/.gcroots"
              nix-store --add-root "''${manifest%/*}/.gcroots/runtime-libs" --realise ${runtimeLibsRoot} > /dev/null
            fi
          '';
        };

        # Cross-compiles Rivet for Windows and runs its tests under Wine:
        #   cargo xwin build --target x86_64-pc-windows-msvc
        #   cargo xwin test --workspace --no-fail-fast --target x86_64-pc-windows-msvc
        #   cargo xwin build -p rivet-app --release --target x86_64-pc-windows-msvc
        # The app itself cannot start under Wine yet: Wine's DirectWrite does
        # not implement the font matching gpui needs. `nix run .#windows-vm`
        # runs it in a Windows VM instead.
        devShells.windows = pkgs.mkShell {
          nativeBuildInputs = windowsBuildInputs ++ [ pkgs.wineWow64Packages.stable ];

          WINEDEBUG = "-all";
          # Rivet needs neither .NET nor a browser engine, and their install
          # prompts would block a fresh prefix waiting on a click.
          WINEDLLOVERRIDES = "mscoree,mshtml=";
          # A project-local Wine prefix keeps ~/.wine untouched. stdenv sets
          # RC=windres, which makes gpui and Rivet each embed a COFF resource
          # object, and lld-link accepts only one; unset, embed-resource uses
          # llvm-rc, whose .res files lld-link merges.
          shellHook = ''
            unset RC
            export WINEPREFIX="$PWD/target/wine"
            ${windowsShadersSetup}
          '';
        };

        apps.windows-vm = {
          type = "app";
          program = "${windowsVm}/bin/windows-vm";
        };
      });
}
