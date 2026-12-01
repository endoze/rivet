//! Installing a package from a zip on disk, such as a mod author's own build
//! or a package that is not on Thunderstore. Its dependencies come from the
//! index, and once installed it is a local package: updates leave it alone,
//! and it meets any dependency on its name.

use crate::browse::Index;
use crate::install::{self, Action, Confirmation, Installed, Planned};
use crate::notice::Notice;
use crate::pins;
use crate::queue::{self, Work};
use crate::{Command, Effect, State};
use std::path::PathBuf;
use thunderstore_engine::models::DependencyGraph;

/// A package read from a zip on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalPackage {
  /// The zip it was read from.
  pub zip: PathBuf,
  /// The `Owner-Name` it installs under.
  pub full_name: String,
  /// The owner: the one a Thunderstore download name gives, or else `Local`.
  pub author: String,
  /// The version its manifest gives.
  pub version: String,
  /// What its manifest says it needs, as `Owner-Name-Version`.
  pub dependencies: Vec<String>,
}

/// Install a package from a zip into a game's profile, after the dependencies
/// it needs from the index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallLocal {
  /// The operation id its progress and result carry.
  pub operation: u64,
  /// The game, by its key in the game definitions.
  pub game: String,
  /// The Thunderstore community the dependencies come from.
  pub community: String,
  /// The profile it installs into, by name.
  pub profile: String,
  /// The package, as `Owner-Name`.
  pub package: String,
  /// The zip the package is installed from.
  pub zip: PathBuf,
  /// The dependencies to install first, as `Owner-Name-Version`: those the
  /// index has, leaving out any a local package in the profile meets.
  pub dependencies: Vec<String>,
  /// The index current when the install was confirmed, which the
  /// dependencies resolve against.
  pub index: Index,
}

/// The `Owner-Name` of every local package in `installed`.
pub(crate) fn names(installed: &Installed) -> impl Iterator<Item = String> + '_ {
  installed
    .iter()
    .filter(|(_, package)| package.local)
    .map(|(full_name, _)| full_name.clone())
}

impl State {
  /// Whether a package can be installed from a zip into the open profile:
  /// [`State::can_add_mods`], once the index its dependencies come from is
  /// loaded.
  pub fn can_install_zip(&self) -> bool {
    self.can_add_mods() && self.planning().is_some()
  }
}

/// Asks for a zip to install, when [`State::can_install_zip`] says one can
/// be.
pub(crate) fn zip_pressed(state: &mut State) -> Vec<Effect> {
  if !state.can_install_zip() {
    return Vec::new();
  }

  vec![Effect::ChooseZip]
}

/// Reads the package in `zip`, or nothing when the dialog was cancelled.
pub(crate) fn zip_chosen(zip: Option<PathBuf>) -> Vec<Effect> {
  zip
    .map(|zip| Effect::Run(Command::ReadZip(zip)))
    .into_iter()
    .collect()
}

/// Asks to confirm installing the package read from a zip, or says why the
/// zip is not one.
pub(crate) fn zip_read(
  state: &mut State,
  zip: PathBuf,
  read: Result<LocalPackage, String>,
) -> Vec<Effect> {
  let local = match read {
    Ok(local) => local,
    Err(reason) => return vec![Effect::Notify(Notice::ZipRefused { zip, reason })],
  };

  if !state.can_add_mods() {
    return Vec::new();
  }

  let Some((installed, index)) = state.planning() else {
    return Vec::new();
  };
  let confirmation = plan(index, installed, local);

  state.confirmation = Some(confirmation);

  Vec::new()
}

/// The confirmation of installing `local`: the dependencies it brings from
/// `index`, which are the [`installable`] ones with what they need, and those
/// the index lacks.
fn plan(index: &Index, installed: &Installed, local: LocalPackage) -> Confirmation {
  let local = under_recorded_author(installed, local);
  let held = pins::held(installed, index, &[]);
  let resolve = |requested: Vec<String>| {
    DependencyGraph::new(requested)
      .pins(held.clone())
      .provided(provided(installed, &local))
      .resolve_report(&index.0)
  };
  let brought = resolve(installable(index, installed, &local, &held));
  let missing = resolve(wanted(installed, &local)).unresolved;

  Confirmation {
    package: Planned {
      full_name: local.full_name.clone(),
      version: local.version.clone(),
      installed: false,
    },
    dependencies: install::planned(installed, brought.urls.keys()),
    missing,
    versions: vec![local.version.clone()],
    chosen: None,
    local: Some(local),
  }
}

/// Queues installing the confirmed `local` package into the open profile,
/// after each dependency the index has all of.
pub(crate) fn confirmed(state: &mut State, local: LocalPackage) -> Vec<Effect> {
  let Some((installed, index)) = state.planning() else {
    return Vec::new();
  };
  let held = pins::held(installed, index, &[]);
  let dependencies = installable(index, installed, &local, &held);
  let index = index.clone();
  let (Some(profile), Some(browse)) = (state.profile.as_ref(), state.browse.as_ref()) else {
    return Vec::new();
  };
  let (game, name) = (profile.game.clone(), profile.name.clone());
  let community = browse.community.clone();
  let action = Action::Install(local.full_name.clone());

  queue::enqueue(state, game.clone(), name.clone(), action, |operation| {
    Work::InstallLocal(InstallLocal {
      operation,
      game,
      community,
      profile: name,
      package: local.full_name,
      zip: local.zip,
      dependencies,
      index,
    })
  })
}

/// `local` under the author of the local package of the same name the profile
/// holds, which the install replaces, as the engine does.
fn under_recorded_author(installed: &Installed, mut local: LocalPackage) -> LocalPackage {
  let name = local
    .full_name
    .strip_prefix(&format!("{}-", local.author))
    .unwrap_or(&local.full_name)
    .to_string();
  let recorded = installed
    .iter()
    .find(|(full_name, package)| package.local && package.name(full_name) == name);

  if let Some((full_name, package)) = recorded {
    local.full_name = full_name.clone();
    local.author = package.author.clone();
  }

  local
}

/// The names a dependency of `local` is met by without installing it: the
/// profile's local packages, and `local` itself.
fn provided(installed: &Installed, local: &LocalPackage) -> Vec<String> {
  names(installed)
    .chain(std::iter::once(local.full_name.clone()))
    .collect()
}

/// The dependencies of `local`, as `Owner-Name-Version`, that a local package
/// does not meet.
fn wanted(installed: &Installed, local: &LocalPackage) -> Vec<String> {
  let provided = provided(installed, local);

  local
    .dependencies
    .iter()
    .filter(|dependency| {
      let full_name = dependency
        .rsplit_once('-')
        .map_or(dependency.as_str(), |(full_name, _)| full_name);

      !provided.iter().any(|name| name == full_name)
    })
    .cloned()
    .collect()
}

/// The [`wanted`] dependencies of `local` the index has, with everything
/// they need while the `held` pins, as `Owner-Name-Version`, stay where they
/// are.
fn installable(
  index: &Index,
  installed: &Installed,
  local: &LocalPackage,
  held: &[String],
) -> Vec<String> {
  let provided = provided(installed, local);

  wanted(installed, local)
    .into_iter()
    .filter(|dependency| {
      DependencyGraph::new(vec![dependency.clone()])
        .pins(held.to_vec())
        .provided(provided.clone())
        .resolve_report(&index.0)
        .unresolved
        .is_empty()
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::install::OperationStatus;
  use crate::notice::Notice;
  use crate::settings::{GameSettings, Settings};
  use crate::{Msg, test_ecosystem, update};

  /// A one-version package at `version` depending on `dependencies`, each an
  /// `Owner-Name-Version`.
  fn package(full_name: &str, version: &str, dependencies: &[&str]) -> serde_json::Value {
    let (owner, name) = full_name.split_once('-').unwrap();

    serde_json::json!({
      "name": name,
      "full_name": full_name,
      "owner": owner,
      "date_created": "2024-01-01T00:00:00Z",
      "date_updated": "2024-01-01T00:00:00Z",
      "categories": [],
      "versions": [{
        "version_number": version,
        "dependencies": dependencies,
        "download_url": format!("https://example.com/{full_name}-{version}.zip"),
        "date_created": "2024-01-01T00:00:00Z"
      }]
    })
  }

  /// `Owner-Lib` needs `Owner-Core`. `Owner-Broken` needs `Owner-Gone`, which
  /// is not in the index.
  fn index() -> Index {
    let packages: Vec<thunderstore_engine::models::Package> =
      serde_json::from_value(serde_json::json!([
        package("Owner-Lib", "1.1.0", &["Owner-Core-1.0.0"]),
        package("Owner-Core", "1.0.0", &[]),
        package("Owner-Broken", "1.0.0", &["Owner-Gone-1.0.0"]),
      ]))
      .unwrap();

    thunderstore_engine::models::PackageIndex::from(packages).into()
  }

  /// A state with `game` open, its list loaded and its profile holding
  /// `installed`.
  fn ready_in(game: &str, installed: Installed) -> State {
    ready_on(game, index(), installed)
  }

  /// A state with `game` open on `index`, its profile holding `installed`.
  fn ready_on(game: &str, index: Index, installed: Installed) -> State {
    let mut state = State::new(test_ecosystem());
    let settings = Settings {
      last_game: Some(game.to_string()),
      games: [(
        game.to_string(),
        GameSettings::new(PathBuf::from("/games").join(game)),
      )]
      .into(),
      ..Settings::default()
    };

    update(&mut state, Msg::Started);
    update(&mut state, Msg::SettingsLoaded(Ok(settings)));
    update(
      &mut state,
      Msg::CachedIndexRead {
        community: game.to_string(),
        index: Ok(Some(index)),
      },
    );
    update(
      &mut state,
      Msg::ProfileOpened {
        game: game.to_string(),
        profile: crate::install::DEFAULT_PROFILE.to_string(),
        installed: Ok(installed),
      },
    );

    state
  }

  fn ready(installed: Installed) -> State {
    ready_in("valheim", installed)
  }

  /// `packages` installed from Thunderstore, then `local` installed from
  /// zips.
  fn holding(packages: &[(&str, &str)], local: &[(&str, &str)]) -> Installed {
    let mut installed = crate::test_installed(packages);

    for (full_name, mut package) in crate::test_installed(local) {
      package.local = true;
      installed.insert(full_name, package);
    }

    installed
  }

  fn zip() -> PathBuf {
    PathBuf::from("/downloads/Mine-1.0.0.zip")
  }

  /// `Local-Mine` 1.0.0 needing `dependencies`, each an
  /// `Owner-Name-Version`.
  fn mine(dependencies: &[&str]) -> LocalPackage {
    LocalPackage {
      zip: zip(),
      full_name: "Local-Mine".to_string(),
      author: "Local".to_string(),
      version: "1.0.0".to_string(),
      dependencies: dependencies.iter().map(|name| name.to_string()).collect(),
    }
  }

  fn read(state: &mut State, local: LocalPackage) -> Vec<Effect> {
    update(
      state,
      Msg::ZipRead {
        zip: zip(),
        read: Ok(local),
      },
    )
  }

  fn planned(full_name: &str, version: &str, installed: bool) -> Planned {
    Planned {
      full_name: full_name.to_string(),
      version: version.to_string(),
      installed,
    }
  }

  #[test]
  fn install_from_zip_asks_for_a_zip() {
    let mut state = ready(Installed::new());

    assert_eq!(
      update(&mut state, Msg::InstallZipPressed),
      vec![Effect::ChooseZip]
    );
  }

  #[test]
  fn a_game_whose_mods_cannot_be_installed_asks_for_no_zip() {
    let mut state = ready_in("balatro", Installed::new());

    assert_eq!(update(&mut state, Msg::InstallZipPressed), vec![]);
  }

  #[test]
  fn a_chosen_zip_is_read_and_a_cancelled_dialog_reads_nothing() {
    let mut state = ready(Installed::new());

    assert_eq!(
      update(&mut state, Msg::ZipChosen(Some(zip()))),
      vec![Effect::Run(Command::ReadZip(zip()))]
    );
    assert_eq!(update(&mut state, Msg::ZipChosen(None)), vec![]);
  }

  #[test]
  fn a_read_zip_lists_only_the_dependencies_it_installs_and_names_those_the_index_lacks() {
    let mut state = ready(holding(&[("Owner-Core", "1.0.0")], &[]));

    assert_eq!(
      read(
        &mut state,
        mine(&["Owner-Lib-1.1.0", "Owner-Gone-1.0.0", "Owner-Broken-1.0.0"])
      ),
      vec![]
    );

    let confirmation = state.confirmation.clone().unwrap();

    assert_eq!(
      confirmation,
      Confirmation {
        package: planned("Local-Mine", "1.0.0", false),
        dependencies: vec![
          planned("Owner-Core", "1.0.0", true),
          planned("Owner-Lib", "1.1.0", false),
        ],
        missing: vec!["Owner-Gone".to_string()],
        versions: vec!["1.0.0".to_string()],
        chosen: None,
        local: Some(mine(&[
          "Owner-Lib-1.1.0",
          "Owner-Gone-1.0.0",
          "Owner-Broken-1.0.0"
        ])),
      }
    );
    assert!(confirmation.can_confirm());
  }

  #[test]
  fn a_zip_that_is_not_a_mod_is_refused_with_the_reason() {
    let mut state = ready(Installed::new());

    let effects = update(
      &mut state,
      Msg::ZipRead {
        zip: zip(),
        read: Err("the zip has no manifest.json".to_string()),
      },
    );

    assert_eq!(
      effects,
      vec![Effect::Notify(Notice::ZipRefused {
        zip: zip(),
        reason: "the zip has no manifest.json".to_string(),
      })]
    );
    assert_eq!(state.confirmation, None);
  }

  #[test]
  fn confirming_queues_the_zip_after_the_dependencies_the_index_has() {
    let mut state = ready(Installed::new());

    read(
      &mut state,
      mine(&["Owner-Lib-1.1.0", "Owner-Gone-1.0.0", "Owner-Broken-1.0.0"]),
    );

    let effects = update(&mut state, Msg::InstallConfirmed);
    let index = state.browse.as_ref().unwrap().index.clone().unwrap();

    assert_eq!(
      effects,
      vec![Effect::Run(Command::InstallLocal(InstallLocal {
        operation: 1,
        game: "valheim".to_string(),
        community: "valheim".to_string(),
        profile: "Default".to_string(),
        package: "Local-Mine".to_string(),
        zip: zip(),
        dependencies: vec!["Owner-Lib-1.1.0".to_string()],
        index,
      }))]
    );
    assert_eq!(state.confirmation, None);

    let operation = state.queue.operations.last().unwrap();

    assert_eq!(operation.action, Action::Install("Local-Mine".to_string()));
    assert_eq!(operation.status, OperationStatus::Running(None));
  }

  #[test]
  fn a_dependency_needing_a_pinned_package_is_planned_and_installed_at_the_pin() {
    let core = |version: &str, created: &str, dependencies: &[&str]| {
      serde_json::json!({
        "version_number": version,
        "dependencies": dependencies,
        "download_url": format!("https://example.com/Owner-Core-{version}.zip"),
        "date_created": created
      })
    };
    let packages: Vec<thunderstore_engine::models::Package> =
      serde_json::from_value(serde_json::json!([
        package("Owner-Lib", "1.1.0", &["Owner-Core-1.0.0"]),
        {
          "name": "Core",
          "full_name": "Owner-Core",
          "owner": "Owner",
          "date_created": "2024-01-01T00:00:00Z",
          "date_updated": "2024-01-01T00:00:00Z",
          "categories": [],
          "versions": [
            core("2.0.0", "2024-02-01T00:00:00Z", &["Owner-Gone-1.0.0"]),
            core("1.0.0", "2024-01-01T00:00:00Z", &[]),
          ]
        },
      ]))
      .unwrap();
    let mut installed = holding(&[("Owner-Core", "1.0.0")], &[]);

    installed.get_mut("Owner-Core").unwrap().pinned = true;

    let mut state = ready_on(
      "valheim",
      thunderstore_engine::models::PackageIndex::from(packages).into(),
      installed,
    );

    read(&mut state, mine(&["Owner-Lib-1.1.0"]));

    let confirmation = state.confirmation.clone().unwrap();

    assert_eq!(
      confirmation.dependencies,
      vec![
        planned("Owner-Core", "1.0.0", true),
        planned("Owner-Lib", "1.1.0", false),
      ]
    );
    assert_eq!(confirmation.missing, Vec::<String>::new());

    let effects = update(&mut state, Msg::InstallConfirmed);

    assert!(
      matches!(
        effects.as_slice(),
        [Effect::Run(Command::InstallLocal(install))]
          if install.dependencies == ["Owner-Lib-1.1.0"]
      ),
      "{effects:?}"
    );
  }

  #[test]
  fn a_dependency_a_local_package_meets_is_neither_planned_nor_installed() {
    let mut state = ready(holding(&[], &[("Owner-Lib", "0.1.0")]));

    read(&mut state, mine(&["Owner-Lib-1.1.0"]));

    assert_eq!(
      state
        .confirmation
        .as_ref()
        .map(|confirmation| confirmation.dependencies.clone()),
      Some(vec![])
    );

    let effects = update(&mut state, Msg::InstallConfirmed);

    assert!(matches!(
      &effects[..],
      [Effect::Run(Command::InstallLocal(install))] if install.dependencies.is_empty()
    ));
  }

  #[test]
  fn a_zip_of_a_local_package_the_profile_holds_installs_under_its_author() {
    let mut state = ready(holding(&[], &[("Author-Mine", "0.9.0")]));

    read(&mut state, mine(&[]));

    let confirmation = state.confirmation.clone().unwrap();

    assert_eq!(confirmation.package, planned("Author-Mine", "1.0.0", false));
    assert_eq!(
      confirmation.local.map(|local| local.full_name),
      Some("Author-Mine".to_string())
    );
  }
}
