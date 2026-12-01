# Rivet

[![Build Status](https://github.com/endoze/rivet/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/endoze/rivet/actions?query=branch%3Amaster)
[![Coverage Status](https://coveralls.io/repos/github/endoze/rivet/badge.svg?branch=master)](https://coveralls.io/github/endoze/rivet?branch=master)

Rivet is a free mod manager for games with mods on [Thunderstore](https://thunderstore.io), such as Valheim, Lethal Company and Risk of Rain 2. It finds mods, installs them with everything they need, keeps them up to date, and starts your game with them loaded.

![Rivet open on Valheim's With friends profile: seven installed mods with their on and off switches, one of them off, an Update all button above the list, and the details panel for PlantEasily on the right](docs/screenshots/in-this-profile.png)

If you've used r2modman, Rivet works the same way and can bring your r2modman profiles across.

Download the latest Rivet:

- **Linux:** [rivet-linux-x86_64.AppImage](https://github.com/endoze/rivet/releases/latest/download/rivet-linux-x86_64.AppImage)
- **Windows:** [rivet-windows-x86_64.exe](https://github.com/endoze/rivet/releases/latest/download/rivet-windows-x86_64.exe)

Each has a `.sha256` file beside it on the [Releases page](https://github.com/endoze/rivet/releases) to check the download against.

On Linux, make the file executable before you run it the first time: tick **Allow executing file as program** in its **Properties**, or run `chmod +x rivet-linux-x86_64.AppImage`. The AppImage doesn't need the `libfuse2` package older AppImages ask for. [`rivet-linux-x86_64`](https://github.com/endoze/rivet/releases/latest/download/rivet-linux-x86_64) is the same program as a bare binary, if you'd rather not use an AppImage. Both run on Debian 12, Ubuntu 24.04, SteamOS, Arch, Fedora, and other systems with glibc 2.36 or newer.

On Windows, if "Windows protected your PC" appears, choose **More info**, then **Run anyway**. Rivet adds itself to the Start Menu the first time it runs. If you move the `.exe`, start it once from its new place and the shortcut follows.

## Your first mods

1. **Choose your game.** Search the list and pick it. If it's a Steam game, Rivet finds where it's installed. If not, Rivet asks you to choose the game's folder.

   ![The game picker: Valheim under Favorites, starred and marked Ready, and every other Thunderstore game listed below it](docs/screenshots/game-picker.png)

2. **Find mods.** Open the **Find mods** tab to browse everything on Thunderstore for that game. Search by name, sort the list, or filter by category. Click a mod to read about it in the details panel.

   ![The Find mods tab sorted by downloads, with Installed beside the mods already in the profile, an Install button on the mod under the pointer, and the details panel open for AdventureBackpacks](docs/screenshots/find-mods.png)

3. **Install.** Press **Install** on a mod. Rivet shows you any other mods that come with it, then installs them all.
4. **Play.** Press **Launch modded** in the left sidebar. **Launch vanilla** starts the game with no mods and leaves your mods untouched.

You can also press **Install with Mod Manager** on a mod's Thunderstore page. Rivet asks which of your games and profiles to install it into, switches to them, and installs that version with the mods it needs. An older version than the newest stays where it is when you update everything. Rivet opens these links when no other app does. If r2modman opens them, turn on **Open Thunderstore install links in Rivet** in **Settings**.

## Profiles

A profile is one set of mods for a game. Every game starts with a profile called Default. Make more to keep separate setups, such as one for playing with friends and one for trying new mods.

Your profiles are listed in the sidebar; click one to see its mods. Use **New** to make an empty profile, and right-click a profile to rename, duplicate, delete or share it. The open profile's right-click menu also has **Enable all** and **Disable all**, which turn every mod in it on or off.

## Managing your mods

The **In this profile** tab lists the mods in the open profile.

- **Turn a mod off** with its switch. It stays installed, so you can turn it back on later. Handy for finding which mod is causing a problem.
- **Update** a mod from its row when a newer version is out, or update every mod at once with **Update all** above the list.
- **Uninstall** a mod by clicking it and pressing **Uninstall** in the details panel.
- **Stay on an older version** by pressing **Choose version** in the details panel. Rivet pins that version and leaves it alone when you update everything. Press **Unpin** to follow new versions again.
- **Install a mod from a zip**, such as your own build or a mod that isn't on Thunderstore, with **Install from zip…** above the list. The zip needs a Thunderstore `manifest.json`. Rivet installs the mods it needs from Thunderstore first, tells you about any Thunderstore doesn't have, and tags the mod **Local**. Updates leave a local mod alone, and other mods that need one of the same name use yours.

When other mods need the one you're turning off or uninstalling, Rivet asks whether to change only that mod or those other mods too.

Your mods' settings files are kept when a mod updates.

## Sharing a profile

Right-click a profile and choose **Share as code** to get a short code a friend can paste into Rivet or r2modman, or **Share as file** to save a `.r2z` file. To bring in someone else's profile, press **Import** in the sidebar and paste their code or choose their file. It's added as a new profile with the same mods at the same versions.

You can also double-click a `.r2z` file to import it into the game open in Rivet. A shared profile doesn't say which game it's for, so open that game first. Rivet offers itself as the app for `.r2z` files each time it starts.

If you have r2modman profiles for a game, Rivet offers to copy them in when you open that game. It copies them and never changes r2modman's own files. You can also do it later from **Import**.

## Linux and Steam

Rivet works out whether a game runs natively on Linux or through Proton, and shows which in the sidebar. You can change this in **Settings** if it guesses wrong.

For some native Linux games, Steam needs one extra line in the game's launch options before mods load. Rivet shows the line with a **Copy** button: in Steam, right-click the game, choose **Properties**, and paste it into **Launch Options**. Restart Steam afterwards, because Steam only saves launch options when it closes. Rivet tells you once the line is in place.

## Settings

Press **Settings** in the sidebar to:

- change the game's folder or your Steam folder
- add launch arguments for the game
- choose whether the game runs natively or through Proton (Linux)
- pick a light or dark look, a theme, and the interface size
- remove the mod loader files Rivet copied into the game's folder, to put the game back the way it was
- turn on **Update Rivet automatically**, or press **Check for updates**, to look for a newer Rivet. Rivet asks before downloading it. Press **Restart to update** when it's ready.
- turn on **Open Thunderstore install links in Rivet** so the **Install with Mod Manager** button on Thunderstore opens in Rivet rather than r2modman. r2modman takes the links back each time it starts, and Rivet takes them back each time it starts while this is on.

![The lower half of Valheim's settings: how the game runs, loader files, the Steam folder, the look of Rivet, and the Rivet section with Check for updates, Update Rivet automatically, and Open Thunderstore install links in Rivet](docs/screenshots/settings.png)

## Where Rivet keeps its files

| | Linux | Windows |
|---|---|---|
| Settings | `~/.config/rivet` | `%APPDATA%\rivet` |
| Profiles and installed mods | `~/.local/share/rivet` | `%LOCALAPPDATA%\rivet\data` |
| Downloads and the mod list | `~/.cache/rivet` | `%LOCALAPPDATA%\rivet\cache` |

Deleting the downloads folder is safe; Rivet downloads what it needs again. Deleting the profiles folder deletes your profiles.

## Problems and ideas

Report a bug or suggest a feature on the [Issues page](https://github.com/endoze/rivet/issues). Say which game, which profile, and what you pressed before it went wrong.

## License

Rivet is free to use, share and change under the [MIT License](LICENSE).
