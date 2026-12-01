//! Installing a package from a zip on disk, with the engine's local package
//! functions.

use crate::Config;
use futures::channel::mpsc::UnboundedSender;
use rivet_core::Msg;
use rivet_core::install::{FailedPackage, Installed, Outcome, Progress, Stage};
use rivet_core::local::{InstallLocal, LocalPackage};
use std::path::PathBuf;
use thunderstore_engine::Error;
use thunderstore_engine::profile::{layout, local, modlist};

/// The package `zip` holds, or why it is not one.
pub(crate) async fn read(zip: PathBuf) -> Result<LocalPackage, String> {
  let archive = zip.clone();
  let package = tokio::task::spawn_blocking(move || local::read(&archive))
    .await
    .map_err(|error| error.to_string())?
    .map_err(|error| error.to_string())?;

  Ok(LocalPackage {
    zip,
    full_name: package.full_name,
    author: package.owner,
    version: package.version,
    dependencies: package.dependencies,
  })
}

/// Installs `install.dependencies` from the index, then the package in
/// `install.zip`, unless the operation was cancelled first. An error means
/// nothing was installed.
pub(crate) async fn install(
  config: &Config,
  install: InstallLocal,
  progress: UnboundedSender<Msg>,
) -> thunderstore_engine::Result<Outcome> {
  let folder = layout::profile_dir(&config.data, &install.game, &install.profile);
  let (before, _) = crate::read_profile(&folder).map_err(Error::Profile)?;
  let (mut batched, mut failed, mut cancelled) = (Vec::new(), Vec::new(), Vec::new());

  if !install.dependencies.is_empty() {
    let batch = crate::Batch {
      operation: install.operation,
      game: &install.game,
      community: &install.community,
      profile: &install.profile,
      index: &install.index,
      desired: &install.dependencies,
      explicit: &[],
      changing: &[],
      chosen: None,
    };
    let outcome = crate::install_batch(config, batch, progress.clone()).await?;

    batched = outcome.changed;
    failed = outcome.failed;
    cancelled = outcome.cancelled;
  }

  let installed = if config.cancels.token(install.operation).is_cancelled() {
    cancelled.push(install.package.clone());

    false
  } else {
    progress
      .unbounded_send(Msg::OperationProgress {
        operation: install.operation,
        progress: Progress {
          package: install.package.clone(),
          stage: Stage::Installing,
          done: 0,
          total: None,
        },
      })
      .ok();

    match install_zip(config, &install).await {
      Ok(()) => true,
      Err(error) => {
        failed.push(FailedPackage {
          package: install.package.clone(),
          reason: error.to_string(),
        });

        false
      }
    }
  };
  let profile = crate::read_profile(&folder).map(|(after, _)| after);
  let zip = installed.then_some(install.package.as_str());
  let changed = changed(&before, profile.as_ref().ok(), batched, zip);

  Ok(Outcome {
    changed,
    failed,
    cancelled,
    profile,
  })
}

/// The `Owner-Name` of every package an install from a zip changed, sorted
/// and once each: those whose version differs between `before` and `after`,
/// the `batched` dependencies, and the `zip` package when it went in. With no
/// `after`, as when the profile could not be read again, only the last two.
fn changed(
  before: &Installed,
  after: Option<&Installed>,
  batched: Vec<String>,
  zip: Option<&str>,
) -> Vec<String> {
  let mut changed: Vec<String> = after
    .into_iter()
    .flatten()
    .filter(|(name, package)| {
      before
        .get(*name)
        .is_none_or(|earlier| earlier.version != package.version)
    })
    .map(|(name, _)| name.clone())
    .chain(batched)
    .chain(zip.map(str::to_string))
    .collect();

  changed.sort();
  changed.dedup();

  changed
}

/// Installs the package in `install.zip` into its profile.
async fn install_zip(config: &Config, install: &InstallLocal) -> thunderstore_engine::Result<()> {
  let folder = layout::profile_dir(&config.data, &install.game, &install.profile);
  let (data, ecosystem) = (config.data.clone(), config.ecosystem.clone());
  let (game, zip) = (install.game.clone(), install.zip.clone());

  tokio::task::spawn_blocking(move || {
    local::install_in(
      &folder,
      &data,
      &ecosystem,
      &game,
      &zip,
      modlist::now_millis(),
    )
  })
  .await
  .map_err(|error| Error::from(std::io::Error::other(error)))?
  .map(|_| ())
}

#[cfg(test)]
mod tests {
  use crate::tests::{config_for, default_profile, mock_index, mock_thunderstore, names, run_now};
  use rivet_core::browse::Index;
  use rivet_core::install::{DEFAULT_PROFILE, Installed, Outcome};
  use rivet_core::local::{InstallLocal, LocalPackage};
  use rivet_core::{Command, Msg};
  use std::io::Write as _;
  use std::path::{Path, PathBuf};
  use tempfile::TempDir;

  /// Writes a zip holding `entries`, by name and content, to `dir/file_name`.
  fn zip_at(dir: &Path, file_name: &str, entries: &[(&str, &str)]) -> PathBuf {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();

    for (name, body) in entries {
      zip.start_file(*name, options).unwrap();
      zip.write_all(body.as_bytes()).unwrap();
    }

    let path = dir.join(file_name);

    std::fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();

    path
  }

  /// `Mine` 1.0.0, needing `Owner-ModA`, with one plugin.
  fn mine(dir: &Path) -> PathBuf {
    zip_at(
      dir,
      "Mine.zip",
      &[
        (
          "manifest.json",
          r#"{"name":"Mine","version_number":"1.0.0","website_url":"","description":"Mine","dependencies":["Owner-ModA-1.0.0"]}"#,
        ),
        ("plugins/Mine.dll", "dll"),
      ],
    )
  }

  fn install_local(zip: PathBuf, dependencies: &[&str], index: &Index) -> Command {
    Command::InstallLocal(InstallLocal {
      operation: 3,
      game: "valheim".to_string(),
      community: "valheim".to_string(),
      profile: DEFAULT_PROFILE.to_string(),
      package: "Local-Mine".to_string(),
      zip,
      dependencies: names(dependencies),
      index: index.clone(),
    })
  }

  fn outcome(answer: Msg) -> Outcome {
    match answer {
      Msg::OperationFinished {
        operation: 3,
        outcome: Ok(outcome),
      } => outcome,
      other => panic!("unexpected answer {other:?}"),
    }
  }

  fn profile(config: &crate::Config) -> Installed {
    match run_now(crate::tests::open_profile("valheim"), config) {
      Msg::ProfileOpened {
        installed: Ok(installed),
        ..
      } => installed,
      other => panic!("unexpected answer {other:?}"),
    }
  }

  #[test]
  fn a_zip_with_a_manifest_installs_its_dependencies_then_itself_as_a_local_mod() {
    let dir = TempDir::new().unwrap();
    let mut mock = mock_thunderstore();
    let config = config_for(&dir, &mock);
    let index = mock_index(&mut mock);
    let zip = mine(dir.path());

    profile(&config);

    assert_eq!(
      run_now(Command::ReadZip(zip.clone()), &config),
      Msg::ZipRead {
        zip: zip.clone(),
        read: Ok(LocalPackage {
          zip: zip.clone(),
          full_name: "Local-Mine".to_string(),
          author: "Local".to_string(),
          version: "1.0.0".to_string(),
          dependencies: names(&["Owner-ModA-1.0.0"]),
        }),
      }
    );

    let outcome = outcome(run_now(
      install_local(zip, &["Owner-ModA-1.0.0"], &index),
      &config,
    ));
    let installed = profile(&config);

    assert_eq!(outcome.changed, names(&["Local-Mine", "Owner-ModA"]));
    assert_eq!(outcome.failed, vec![]);
    assert_eq!(outcome.profile.as_ref(), Ok(&installed));
    assert!(installed["Local-Mine"].local);
    assert_eq!(installed["Local-Mine"].version, "1.0.0");
    assert!(!installed["Owner-ModA"].local);
    assert!(
      default_profile(&config)
        .join("BepInEx/plugins/Local-Mine/Mine.dll")
        .is_file()
    );
  }

  #[test]
  fn the_dependencies_installed_count_as_changed_when_the_profile_cannot_be_read_after() {
    let changed = super::changed(
      &Installed::new(),
      None,
      names(&["Owner-ModA"]),
      Some("Local-Mine"),
    );

    assert_eq!(changed, names(&["Local-Mine", "Owner-ModA"]));
  }

  #[test]
  fn a_zip_without_a_manifest_is_refused_and_leaves_the_profile_as_it_was() {
    let dir = TempDir::new().unwrap();
    let mut mock = mock_thunderstore();
    let config = config_for(&dir, &mock);
    let index = mock_index(&mut mock);
    let zip = zip_at(dir.path(), "Mine.zip", &[("plugins/Mine.dll", "dll")]);

    profile(&config);

    let Msg::ZipRead {
      read: Err(reason), ..
    } = run_now(Command::ReadZip(zip.clone()), &config)
    else {
      panic!("a zip without a manifest was read as a mod");
    };

    assert!(reason.contains("manifest.json"), "{reason}");

    let outcome = outcome(run_now(install_local(zip, &[], &index), &config));

    assert_eq!(outcome.changed, Vec::<String>::new());
    assert_eq!(outcome.failed.len(), 1);
    assert_eq!(outcome.failed[0].package, "Local-Mine");
    assert_eq!(profile(&config), Installed::new());
  }
}
