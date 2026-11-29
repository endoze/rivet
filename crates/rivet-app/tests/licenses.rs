//! The credits page's license list covers every crate Rivet builds from.

use rivet_app::credits::{BUNDLED, licenses};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

/// Every crate from a registry or git source in the workspace's dependency
/// tree on the platform the tests run on, as `name version`. Only that
/// platform's crates are downloaded, so `cargo tree` can run offline. The
/// generated list covers every platform, so each platform's CI checks its
/// own share.
fn dependency_tree() -> BTreeSet<String> {
  let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
  let output = Command::new(env!("CARGO"))
    .current_dir(workspace)
    .args([
      "tree",
      "--workspace",
      "--edges",
      "normal,build,dev",
      "--prefix",
      "none",
      "--format",
      "{p}",
      "--locked",
      "--offline",
    ])
    .output()
    .expect("cargo tree runs");

  assert!(
    output.status.success(),
    "cargo tree failed: {}",
    String::from_utf8_lossy(&output.stderr)
  );

  String::from_utf8(output.stdout)
    .expect("cargo tree prints UTF-8")
    .lines()
    .filter_map(|line| {
      let mut words = line.split_whitespace();
      let name = words.next()?;
      let version = words.next()?.strip_prefix('v')?;

      if words.any(is_path) {
        return None;
      }

      Some(format!("{name} {version}"))
    })
    .collect()
}

/// Whether a word after a crate's version in `cargo tree` output starts the
/// path of a local crate, such as `(/home/...)` or `(C:\...)`, rather than
/// being one of its markers.
fn is_path(word: &str) -> bool {
  word.starts_with('(') && word != "(*)" && word != "(proc-macro)"
}

#[test]
fn every_dependency_is_listed_with_its_license() {
  let listed: BTreeSet<String> = licenses()
    .iter()
    .flat_map(|license| &license.crates)
    .map(|krate| format!("{} {}", krate.name, krate.version))
    .collect();
  let missing: Vec<String> = dependency_tree().difference(&listed).cloned().collect();

  assert!(
    missing.is_empty(),
    "credits/licenses.json lacks these crates; run crates/rivet-app/credits/generate.sh: {missing:?}"
  );
}

#[test]
fn every_listed_license_has_its_text() {
  for license in licenses() {
    assert!(
      !license.text.trim().is_empty(),
      "{} has no text",
      license.id
    );
    assert!(!license.crates.is_empty(), "{} lists no crates", license.id);
  }

  for bundled in BUNDLED {
    assert!(
      !bundled.text.trim().is_empty(),
      "{} has no text",
      bundled.name
    );
  }
}
