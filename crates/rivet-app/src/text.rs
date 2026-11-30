//! Every piece of interface text, looked up in the language Rivet shows
//! through [`crate::localize`].

use crate::localize::fl;
use rivet_core::SettingsError;
use rivet_core::browse::{SortDirection, SortKey};
use rivet_core::install::{Action, FailedPackage, Planned, Progress, Stage};
use rivet_core::install_link::InstallLink;
use rivet_core::launch::LaunchFailure;
use rivet_core::manage::{Removal, Sort};
use rivet_core::notice::Notice;
use rivet_core::picker::{FolderRefusal, NotFound, Refusal, STEAM_LIBRARY, Store};
use rivet_core::portability::{Destination, Exported, ReadFailure};
use rivet_core::self_update::{CheckFailure, DownloadFailure, Stage as UpdateStage};
use rivet_core::settings::Language;
use rivet_core::switcher::{NameRefusal, Naming, ProfileChange};
use std::path::{Path, PathBuf};
use thunderstore_engine::ecosystem::LoaderKind;
use thunderstore_engine::profile::launch::LaunchMode;
use thunderstore_engine::profile::layout::BadName;

pub fn loading() -> String {
  fl!("loading")
}
/// Shown on Windows until the manual pass in `docs/windows-manual-check.md`
/// is done.
pub fn experimental() -> String {
  fl!("experimental")
}
pub fn picker_title() -> String {
  fl!("picker-title")
}
pub fn picker_list() -> String {
  fl!("picker-list")
}
pub fn picker_grid() -> String {
  fl!("picker-grid")
}
pub fn favorites() -> String {
  fl!("favorites")
}
/// The star on a game that is not a favorite.
pub fn add_favorite() -> String {
  fl!("add-favorite")
}
/// The star on a favorite.
pub fn remove_favorite() -> String {
  fl!("remove-favorite")
}
pub fn all_games() -> String {
  fl!("all-games")
}
/// The tag on a game Rivet has a folder for, so it is ready to mod.
pub fn ready() -> String {
  fl!("ready")
}
/// The mark on a game whose mods Rivet cannot install yet.
pub fn no_mod_support() -> String {
  fl!("no-mod-support")
}

/// The stores a game is sold on, joined with middle dots.
///
/// ```
/// use rivet_app::text::stores;
/// use rivet_core::picker::Store;
///
/// assert_eq!(
///   stores(&[Store::Steam, Store::EpicGamesStore]),
///   "Steam · Epic Games Store"
/// );
/// ```
pub fn stores(stores: &[Store]) -> String {
  let names: Vec<&str> = stores
    .iter()
    .map(|store| match store {
      Store::Steam => "Steam",
      Store::EpicGamesStore => "Epic Games Store",
      Store::XboxGamePass => "Xbox Game Pass",
      Store::OculusStore => "Oculus Store",
      Store::EaApp => "EA app",
    })
    .collect();

  names.join(" · ")
}
pub fn search_placeholder() -> String {
  fl!("search-placeholder")
}
pub fn no_game_matches() -> String {
  fl!("no-game-matches")
}
/// Beside the game's name in the sidebar, so it leaves "game" out.
pub fn switch_game() -> String {
  fl!("switch-game")
}
pub fn refresh() -> String {
  fl!("refresh")
}
pub fn refreshing() -> String {
  fl!("refreshing")
}
pub fn loading_packages() -> String {
  fl!("loading-packages")
}
pub fn no_packages() -> String {
  fl!("no-packages")
}
pub fn package_search_placeholder() -> String {
  fl!("package-search-placeholder")
}
pub fn no_package_matches() -> String {
  fl!("no-package-matches")
}
pub fn show_nsfw() -> String {
  fl!("show-nsfw")
}
pub fn show_deprecated() -> String {
  fl!("show-deprecated")
}
pub fn clear_filters() -> String {
  fl!("clear-filters")
}

/// The button opening the menu of the list's filters, with how many are on.
///
/// ```
/// use rivet_app::text::filter_menu;
///
/// assert_eq!(filter_menu(0), "Filter");
/// assert_eq!(filter_menu(2), "Filter (2)");
/// ```
pub fn filter_menu(active: usize) -> String {
  fl!("filter-menu", count = active)
}

/// The label of the menu choosing Thunderstore's sort, naming the current
/// one, such as `Sort: Downloads ↓`.
///
/// ```
/// use rivet_app::text::sort_menu;
/// use rivet_core::browse::{SortDirection, SortKey};
///
/// assert_eq!(
///   sort_menu(SortKey::Name, SortDirection::Ascending),
///   "Sort: Name ↑"
/// );
/// ```
pub fn sort_menu(key: SortKey, direction: SortDirection) -> String {
  fl!("sort-menu", sort = sort(key, Some(direction)))
}

/// A sort's label, with an arrow for its direction when it is the current
/// sort, such as `Downloads ↓`. Best match has no arrow, as it only sorts one
/// way.
pub fn sort(key: SortKey, current: Option<SortDirection>) -> String {
  let name = match key {
    SortKey::BestMatch => return fl!("browse-sort-best-match"),
    SortKey::LastUpdated => fl!("browse-sort-last-updated"),
    SortKey::Name => fl!("browse-sort-name"),
    SortKey::Downloads => fl!("browse-sort-downloads"),
    SortKey::Rating => fl!("browse-sort-rating"),
  };

  match current {
    Some(SortDirection::Ascending) => format!("{name} ↑"),
    Some(SortDirection::Descending) => format!("{name} ↓"),
    None => name,
  }
}

/// A failure as shown to the user: what went wrong, the detail, and what to
/// do next.
pub struct Failure {
  pub headline: String,
  pub detail: String,
  pub next: String,
}

pub fn checking(folder: &Path) -> String {
  fl!("checking-folder", folder = folder.display().to_string())
}

pub fn locating(game: &str) -> String {
  fl!("locating", game = game)
}

/// Why the user is asked to choose `game`'s folder by hand.
pub fn fallback(game: &str, reason: &NotFound) -> String {
  match reason {
    NotFound::NotOnSteam => fl!("fallback-not-on-steam", game = game),
    NotFound::NoSteam => fl!("fallback-no-steam", game = game),
    NotFound::NotInstalled => fl!("fallback-not-installed", game = game),
    NotFound::Unreadable(reason) => fl!("fallback-unreadable", game = game, reason = reason),
  }
}

pub fn refusal(game: &str, refusal: &Refusal) -> Failure {
  let folder = refusal.folder.display().to_string();

  match &refusal.reason {
    FolderRefusal::MissingExecutable { expected } => Failure {
      headline: fl!("refusal-missing-headline", game = game),
      detail: fl!(
        "refusal-missing-detail",
        folder = folder,
        expected = expected.join(&fl!("list-or"))
      ),
      next: fl!("refusal-missing-next", game = game),
    },
    FolderRefusal::Unreadable(reason) => Failure {
      headline: fl!("refusal-unreadable-headline"),
      detail: format!("{folder}: {reason}"),
      next: fl!("refusal-unreadable-next"),
    },
    FolderRefusal::NotSteam => Failure {
      headline: fl!("refusal-not-steam-headline"),
      detail: fl!(
        "refusal-not-steam-detail",
        folder = folder,
        library = STEAM_LIBRARY
      ),
      next: fl!("refusal-not-steam-next"),
    },
  }
}

pub fn settings() -> String {
  fl!("settings")
}
pub fn back() -> String {
  fl!("back")
}
pub fn change() -> String {
  fl!("change")
}
pub fn game_folder() -> String {
  fl!("game-folder")
}
pub fn steam_folder() -> String {
  fl!("steam-folder")
}
pub fn steam_folder_found() -> String {
  fl!("steam-folder-found")
}
pub fn launch_arguments() -> String {
  fl!("launch-arguments")
}
pub fn launch_arguments_hint() -> String {
  fl!("launch-arguments-hint")
}
pub fn every_game() -> String {
  fl!("every-game")
}
pub fn runs_with() -> String {
  fl!("runs-with")
}
pub fn runtime_detect() -> String {
  fl!("runtime-detect")
}
pub fn runtime_native() -> String {
  fl!("runtime-native")
}
pub fn runtime_proton() -> String {
  fl!("runtime-proton")
}
pub fn runtime_hint() -> String {
  fl!("runtime-hint")
}

pub fn display() -> String {
  fl!("display")
}
pub fn theme() -> String {
  fl!("theme")
}
pub fn theme_default() -> String {
  fl!("theme-default")
}
pub fn theme_one() -> String {
  fl!("theme-one")
}
pub fn appearance() -> String {
  fl!("appearance")
}
pub fn appearance_system() -> String {
  fl!("appearance-system")
}
pub fn appearance_light() -> String {
  fl!("appearance-light")
}
pub fn appearance_dark() -> String {
  fl!("appearance-dark")
}
pub fn interface_size() -> String {
  fl!("interface-size")
}
pub fn interface_size_auto() -> String {
  fl!("interface-size-auto")
}

/// An interface size as settings offer it.
///
/// ```
/// assert_eq!(rivet_app::text::percent(115), "115%");
/// ```
pub fn percent(size: u16) -> String {
  format!("{size}%")
}

pub fn loader_files_label() -> String {
  fl!("loader-files-label")
}
pub fn remove() -> String {
  fl!("remove")
}

/// How many files launches copied into the game folder and have not been
/// removed, such as `2 files copied into the game folder`.
///
/// ```
/// use rivet_app::text::loader_files;
///
/// assert_eq!(loader_files(0), "None in the game folder");
/// assert_eq!(loader_files(1), "1 file copied into the game folder");
/// assert_eq!(loader_files(3), "3 files copied into the game folder");
/// ```
pub fn loader_files(count: usize) -> String {
  fl!("loader-files-count", count = count)
}

pub fn loader_files_hint() -> String {
  fl!("loader-files-hint")
}

pub fn settings_title(game: &str) -> String {
  fl!("settings-title", game = game)
}

pub fn settings_error(error: &SettingsError) -> Failure {
  match error {
    SettingsError::Load(detail) => Failure {
      headline: fl!("settings-unread-headline"),
      detail: detail.clone(),
      next: fl!("settings-unread-next"),
    },
    SettingsError::Save(detail) => Failure {
      headline: fl!("settings-unsaved-headline"),
      detail: detail.clone(),
      next: fl!("settings-unsaved-next"),
    },
  }
}

pub fn language() -> String {
  fl!("language")
}

/// Each language the Language setting offers, named in itself.
pub fn language_choice(language: Language) -> String {
  match language {
    Language::System => fl!("language-system"),
    Language::English => fl!("language-english"),
    Language::Spanish => fl!("language-spanish"),
    Language::LatinAmericanSpanish => fl!("language-latin-american-spanish"),
    Language::German => fl!("language-german"),
    Language::French => fl!("language-french"),
    Language::Polish => fl!("language-polish"),
    Language::BrazilianPortuguese => fl!("language-brazilian-portuguese"),
    Language::Russian => fl!("language-russian"),
    Language::Japanese => fl!("language-japanese"),
    Language::SimplifiedChinese => fl!("language-simplified-chinese"),
    Language::Korean => fl!("language-korean"),
  }
}

/// The list could not be refreshed, and an older one is shown.
pub fn stale(reason: &str) -> Failure {
  Failure {
    headline: fl!("stale-headline"),
    detail: reason.to_string(),
    next: fl!("check-connection-refresh"),
  }
}

/// The list could not be fetched, and none is cached.
pub fn unavailable(reason: &str) -> Failure {
  Failure {
    headline: fl!("unavailable-headline"),
    detail: reason.to_string(),
    next: fl!("check-connection-refresh"),
  }
}

/// A package's author and latest version, such as `by Owner, 1.2.0`.
pub fn byline(owner: &str, version: &str) -> String {
  fl!("byline", owner = owner, version = version)
}

/// A Thunderstore package's author, such as `by Owner`.
pub fn author(owner: &str) -> String {
  fl!("author", owner = owner)
}

/// A download count in at most four characters: ten million and up in whole
/// millions, other millions to one decimal, thousands rounded, and smaller
/// counts in full.
///
/// ```
/// use rivet_app::text::downloads;
///
/// assert_eq!(downloads(950), "950");
/// assert_eq!(downloads(48_600), "49k");
/// assert_eq!(downloads(999_499), "999k");
/// assert_eq!(downloads(999_500), "1M");
/// assert_eq!(downloads(2_000_000), "2M");
/// assert_eq!(downloads(1_250_000), "1.3M");
/// assert_eq!(downloads(9_949_999), "9.9M");
/// assert_eq!(downloads(9_950_000), "10M");
/// assert_eq!(downloads(12_345_678), "12M");
/// ```
pub fn downloads(count: u64) -> String {
  match count {
    0..1_000 => count.to_string(),
    1_000..999_500 => format!("{}k", (count + 500) / 1_000),
    999_500..9_950_000 => {
      let tenths = (count + 50_000) / 100_000;

      match tenths % 10 {
        0 => format!("{}M", tenths / 10),
        tenth => format!("{}.{tenth}M", tenths / 10),
      }
    }
    _ => format!("{}M", (count + 500_000) / 1_000_000),
  }
}

/// `text` as one paragraph: every run of whitespace, line breaks included,
/// becomes a single space, so only wrapping decides where lines break.
///
/// ```
/// use rivet_app::text::one_paragraph;
///
/// assert_eq!(one_paragraph(" Adds\n\n- more\titems "), "Adds - more items");
/// ```
pub fn one_paragraph(text: &str) -> String {
  text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn install() -> String {
  fl!("install")
}
pub fn installed_label() -> String {
  fl!("installed-label")
}
/// The detail pane's line in a game whose mods Rivet cannot install.
pub fn mods_unsupported() -> String {
  fl!("mods-unsupported")
}
pub fn cancel() -> String {
  fl!("cancel")
}
pub fn dismiss() -> String {
  fl!("dismiss")
}
pub fn no_dependencies() -> String {
  fl!("no-dependencies")
}
pub fn with_dependencies() -> String {
  fl!("with-dependencies")
}
pub fn starting_install() -> String {
  fl!("starting-install")
}

/// The question asked before an install, such as `Install Owner-Mod 1.0.0?`.
pub fn confirm_install(package: &Planned) -> String {
  fl!(
    "confirm-install",
    package = package.full_name.as_str(),
    version = package.version.as_str()
  )
}

/// The question an install link asks, such as `Install Owner-Mod 1.0.0?`.
pub fn confirm_link_install(link: &InstallLink) -> String {
  fl!(
    "confirm-install",
    package = link.full_name(),
    version = link.version.to_string()
  )
}

pub fn game() -> String {
  fl!("game")
}
pub fn profile() -> String {
  fl!("profile")
}
pub fn choose_game() -> String {
  fl!("choose-game")
}
pub fn link_games_lead() -> String {
  fl!("link-games-lead")
}
pub fn link_lead() -> String {
  fl!("link-lead")
}

/// One package in the confirmation list, such as `Owner-Lib 1.0.0`.
pub fn planned(package: &Planned) -> String {
  if package.installed {
    fl!(
      "planned-already-installed",
      package = package.full_name.as_str(),
      version = package.version.as_str()
    )
  } else {
    format!("{} {}", package.full_name, package.version)
  }
}

/// Where the local package the install modal confirms comes from.
pub fn local_mod_from(zip: &Path) -> String {
  fl!("local-mod-from", file = file_name(zip))
}
/// The dependencies of a local package the index lacks, which it installs
/// without.
pub fn local_missing(missing: &[String]) -> Failure {
  Failure {
    headline: fl!("local-missing-headline"),
    detail: fl!("thunderstore-lacks", missing = missing.join(", ")),
    next: fl!("local-missing-next"),
  }
}
/// Dependencies the package index does not have, so the install cannot go
/// ahead.
pub fn missing_dependencies(missing: &[String]) -> Failure {
  Failure {
    headline: fl!("missing-dependencies-headline"),
    detail: fl!("thunderstore-lacks", missing = missing.join(", ")),
    next: fl!("missing-dependencies-next"),
  }
}

/// A running install, such as `Installing Owner-Mod: downloading Owner-Lib,
/// 40%`.
pub fn installing(package: &str, progress: Option<&Progress>) -> String {
  let Some(progress) = progress else {
    return fl!("installing", package = package, step = starting_install());
  };
  let amount = match progress.total {
    Some(total) if total > 0 => format!(", {}%", progress.done.saturating_mul(100) / total),
    _ => String::new(),
  };

  fl!(
    "installing-progress",
    package = package,
    stage = stage(progress.stage),
    target = progress.package.as_str(),
    amount = amount
  )
}

/// What an operation is doing to one package, such as `unpacking`.
fn stage(stage: Stage) -> String {
  match stage {
    Stage::Downloading => fl!("stage-downloading"),
    Stage::Extracting => fl!("stage-extracting"),
    Stage::Installing => fl!("stage-installing"),
    Stage::Uninstalling => fl!("stage-uninstalling"),
    Stage::Enabling => fl!("stage-enabling"),
    Stage::Disabling => fl!("stage-disabling"),
  }
}

/// A finished install, such as `Installed Owner-Mod and 2 dependencies.`.
pub fn installed(package: &str, installed: &[String]) -> String {
  let others = installed.iter().filter(|name| *name != package).count();

  if installed.is_empty() {
    return fl!("installed-already", package = package);
  }

  fl!("installed-with", package = package, count = others)
}

/// An install that failed, naming what failed and what it changed.
pub fn install_failed(package: &str, failed: &[FailedPackage], installed: &[String]) -> Failure {
  let next = match installed {
    [] => fl!("nothing-changed"),
    installed => fl!("install-failed-partial", installed = installed.join(", ")),
  };

  Failure {
    headline: fl!("install-failed", package = package),
    detail: failure_lines(failed),
    next,
  }
}

/// Each failed package with why, one to a line.
fn failure_lines(failed: &[FailedPackage]) -> String {
  failed
    .iter()
    .map(|failure| format!("{}: {}", failure.package, failure.reason))
    .collect::<Vec<_>>()
    .join("\n")
}

pub fn tab_browse() -> String {
  fl!("tab-browse")
}
pub fn tab_installed() -> String {
  fl!("tab-installed")
}
pub fn installed_search_placeholder() -> String {
  fl!("installed-search-placeholder")
}
pub fn sort_name() -> String {
  fl!("sort-name")
}
pub fn sort_author() -> String {
  fl!("sort-author")
}
pub fn sort_newest() -> String {
  fl!("sort-newest")
}

/// The label of the menu choosing the profile's sort, naming the current one.
///
/// ```
/// use rivet_app::text::installed_sort_menu;
/// use rivet_core::manage::Sort;
///
/// assert_eq!(installed_sort_menu(Sort::Newest), "Sort: Newest");
/// ```
pub fn installed_sort_menu(sort: Sort) -> String {
  let name = match sort {
    Sort::Name => sort_name(),
    Sort::Author => sort_author(),
    Sort::Newest => sort_newest(),
  };

  fl!("sort-menu", sort = name)
}
pub fn uninstall() -> String {
  fl!("uninstall")
}
pub fn enable_all() -> String {
  fl!("enable-all")
}
pub fn disable_all() -> String {
  fl!("disable-all")
}
pub fn update() -> String {
  fl!("update")
}
pub fn update_all() -> String {
  fl!("update-all")
}

/// How many of the profile's mods an update would change, over the list.
///
/// ```
/// use rivet_app::text::updates_available;
///
/// assert_eq!(updates_available(1), "1 update available");
/// assert_eq!(updates_available(2), "2 updates available");
/// ```
pub fn updates_available(count: usize) -> String {
  fl!("updates-available", count = count)
}

pub fn deprecated() -> String {
  fl!("deprecated")
}
/// The tag on a local package.
pub fn local() -> String {
  fl!("local")
}
pub fn pinned() -> String {
  fl!("pinned")
}
pub fn unpin() -> String {
  fl!("unpin")
}
pub fn choose_version() -> String {
  fl!("choose-version")
}
pub fn version() -> String {
  fl!("version")
}
pub fn pin_hint() -> String {
  fl!("pin-hint")
}

/// The version menu's entry for the latest version, such as `Latest
/// (2.0.0)`.
pub fn latest_version(version: &str) -> String {
  fl!("latest-version", version = version)
}

/// What Update all left alone for being pinned.
///
/// ```
/// use rivet_app::text::pinned_skipped;
///
/// assert_eq!(pinned_skipped(1), "Left 1 pinned mod as it is");
/// assert_eq!(pinned_skipped(2), "Left 2 pinned mods as they are");
/// ```
pub fn pinned_skipped(count: usize) -> String {
  fl!("pinned-skipped", count = count)
}

pub fn unpin_to_update() -> String {
  fl!("unpin-to-update")
}

/// A mod that could not be unpinned, such as `Owner-Mod could not be
/// unpinned`.
pub fn unpin_failed(package: &str) -> String {
  fl!("unpin-failed", package = package)
}

pub fn pins_unread() -> String {
  fl!("pins-unread")
}

pub fn pins_unread_next() -> String {
  fl!("pins-unread-next")
}

/// The badge of an installed mod with a newer version, such as `1.2.0
/// available`.
pub fn update_available(version: &str) -> String {
  fl!("update-available", version = version)
}

/// The badge of an installed mod missing mods it needs.
///
/// ```
/// use rivet_app::text::missing_badge;
///
/// assert_eq!(missing_badge(&["Owner-Lib".to_string()]), "Missing 1 dependency");
/// assert_eq!(missing_badge(&["A-B".to_string(), "C-D".to_string()]), "Missing 2 dependencies");
/// ```
pub fn missing_badge(missing: &[String]) -> String {
  fl!("missing-badge", count = missing.len())
}
/// The name of a mod's on/off switch.
pub fn enabled() -> String {
  fl!("enabled")
}
pub fn mod_loader() -> String {
  fl!("mod-loader")
}
pub fn no_installed() -> String {
  fl!("no-installed")
}
pub fn no_installed_matches() -> String {
  fl!("no-installed-matches")
}
pub fn package_only() -> String {
  fl!("package-only")
}
pub fn with_dependants() -> String {
  fl!("with-dependants")
}
pub fn checking_uninstall() -> String {
  fl!("checking-uninstall")
}
pub fn delete_folders() -> String {
  fl!("delete-folders")
}
pub fn keep_folders() -> String {
  fl!("keep-folders")
}
pub fn untracked_lead() -> String {
  fl!("untracked-lead")
}

/// The question asked when other mods need the one being disabled or
/// uninstalled, such as `Uninstall Owner-Lib? These mods need it:`.
pub fn dependants_question(removal: Removal, package: &str) -> String {
  let removal = match removal {
    Removal::Disable => "disable",
    Removal::Uninstall => "uninstall",
  };

  fl!("dependants-question", removal = removal, package = package)
}

/// The question asked before an uninstall that could delete folders no mod
/// owns, such as `Uninstall Owner-Mod?`.
pub fn untracked_question(packages: &[String]) -> String {
  fl!("untracked-question", subject = subject(packages))
}

/// An uninstall the profile refused before anything changed.
pub fn uninstall_refused(packages: &[String], reason: &str) -> Failure {
  Failure {
    headline: fl!("uninstall-refused", subject = subject(packages)),
    detail: reason.to_string(),
    next: fl!("nothing-changed"),
  }
}

/// The packages an operation names: one by name, more by count.
fn subject(packages: &[String]) -> String {
  match packages {
    [package] => package.clone(),
    packages => mod_count(packages.len()),
  }
}

/// The selector each operation's messages pick their verb by.
fn action_key(action: &Action) -> &'static str {
  match action {
    Action::Install(_) => "install",
    Action::Update(_) => "update",
    Action::Uninstall(_) => "uninstall",
    Action::SetEnabled { enabled: true, .. } => "enable",
    Action::SetEnabled { enabled: false, .. } => "disable",
    Action::Import(_) => "import",
  }
}

/// The game and profile an operation changes, such as `Valheim, Default
/// profile`.
pub fn place(game: &str, profile: &str) -> String {
  fl!("place", game = game, profile = profile)
}

/// How many operations wait behind the running one.
///
/// ```
/// use rivet_app::text::waiting;
///
/// assert_eq!(waiting(1), "1 more waiting");
/// assert_eq!(waiting(3), "3 more waiting");
/// ```
pub fn waiting(count: usize) -> String {
  fl!("waiting", count = count)
}

/// A running operation, with the package and stage it is on when known.
///
/// ```
/// use rivet_app::text::running;
/// use rivet_core::install::{Action, Progress, Stage};
///
/// let names = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
/// let on = |package: &str, stage| Progress {
///   package: package.to_string(),
///   stage,
///   done: 0,
///   total: None,
/// };
/// let disable_one = Action::SetEnabled {
///   packages: names(&["Owner-Mod"]),
///   enabled: false,
/// };
/// let uninstall_two = Action::Uninstall(names(&["Owner-Mod", "Owner-Lib"]));
///
/// assert_eq!(running(&disable_one, None), "Disabling Owner-Mod");
/// assert_eq!(
///   running(&disable_one, Some(&on("Owner-Mod", Stage::Disabling))),
///   "Disabling Owner-Mod"
/// );
/// assert_eq!(
///   running(&uninstall_two, Some(&on("Owner-Lib", Stage::Uninstalling))),
///   "Uninstalling 2 mods: uninstalling Owner-Lib"
/// );
/// ```
pub fn running(action: &Action, progress: Option<&Progress>) -> String {
  if let Action::Install(package) = action {
    return installing(package, progress);
  }

  match progress {
    Some(progress) if action.packages() != std::slice::from_ref(&progress.package) => fl!(
      "running-step",
      changing = changing_packages(action),
      stage = stage(progress.stage),
      package = progress.package.as_str()
    ),
    _ => changing_packages(action),
  }
}

/// A running operation asked to stop after the package it is on.
pub fn stopping(action: &Action, progress: Option<&Progress>) -> String {
  fl!("stopping", running = running(action, progress))
}

/// An operation that went through, such as `Enabled Owner-Mod.`.
pub fn finished(action: &Action, changed: &[String]) -> String {
  match action {
    Action::Install(package) => installed(package, changed),
    action => self::changed(action, changed),
  }
}

/// An operation that failed, naming what failed, why, and what to do next.
pub fn operation_failed(action: &Action, failed: &[FailedPackage], changed: &[String]) -> Failure {
  match action {
    Action::Install(package) => install_failed(package, failed, changed),
    Action::Import(_) => import_failed(failed, changed),
    action => change_failed(action, failed, changed),
  }
}

/// An import that did not finish, naming what failed and what it installed.
///
/// ```
/// use rivet_app::text::import_failed;
/// use rivet_core::install::FailedPackage;
///
/// let failed = [FailedPackage {
///   package: "Owner-Gone-1.0.0".to_string(),
///   reason: "not on Thunderstore".to_string(),
/// }];
/// let failure = import_failed(&failed, &["Owner-Lib".to_string()]);
///
/// assert_eq!(failure.headline, "The import did not finish");
/// assert_eq!(failure.detail, "Owner-Gone-1.0.0: not on Thunderstore");
/// assert_eq!(
///   failure.next,
///   "These were installed: Owner-Lib. Config files are restored only once every mod installs."
/// );
/// ```
pub fn import_failed(failed: &[FailedPackage], installed: &[String]) -> Failure {
  let next = match installed {
    [] => fl!("import-failed-none"),
    installed => fl!("import-failed-some", installed = installed.join(", ")),
  };

  Failure {
    headline: fl!("import-failed-headline"),
    detail: failure_lines(failed),
    next: fl!("import-failed-next", next = next),
  }
}

/// An operation the user cancelled, naming what it changed first.
pub fn cancelled(action: &Action, changed: &[String]) -> String {
  let (action, subject) = (action_key(action), subject(action.packages()));

  match changed {
    [] => fl!("cancelled-nothing", action = action, subject = subject),
    changed => fl!(
      "cancelled-partial",
      action = action,
      subject = subject,
      changed = changed.join(", ")
    ),
  }
}

pub fn close_headline() -> String {
  fl!("close-headline")
}
pub fn close_detail() -> String {
  fl!("close-detail")
}
pub fn close_wait() -> String {
  fl!("close-wait")
}
pub fn close_cancel() -> String {
  fl!("close-cancel")
}
pub fn keep_open() -> String {
  fl!("keep-open")
}
pub fn closing_when_done() -> String {
  fl!("closing-when-done")
}

/// A running uninstall, enable, or disable, such as `Disabling 3 mods`.
pub fn changing_packages(action: &Action) -> String {
  fl!(
    "changing-packages",
    action = action_key(action),
    subject = subject(action.packages())
  )
}

/// A finished uninstall, enable, or disable, such as `Enabled Owner-Mod.`.
pub fn changed(action: &Action, changed: &[String]) -> String {
  if changed.is_empty() {
    return fl!("nothing-needed-changing");
  }

  fl!(
    "changed-packages",
    action = action_key(action),
    subject = subject(changed)
  )
}

/// An uninstall, enable, or disable that failed, naming what failed and what
/// it changed.
pub fn change_failed(action: &Action, failed: &[FailedPackage], changed: &[String]) -> Failure {
  let next = match changed {
    [] => fl!("nothing-changed"),
    changed => fl!(
      "change-failed-partial",
      action = action_key(action),
      changed = changed.join(", ")
    ),
  };

  Failure {
    headline: fl!(
      "change-failed",
      action = action_key(action),
      subject = subject(action.packages())
    ),
    detail: failure_lines(failed),
    next,
  }
}

/// The profile could not be created or read.
pub fn profile_failed(profile: &str, reason: &str) -> Failure {
  Failure {
    headline: fl!("profile-failed-headline", profile = profile),
    detail: reason.to_string(),
    next: fl!("profile-failed-next"),
  }
}

pub fn launch_modded() -> String {
  fl!("launch-modded")
}
pub fn launch_vanilla() -> String {
  fl!("launch-vanilla")
}
pub fn copy() -> String {
  fl!("copy")
}
pub fn check_again() -> String {
  fl!("check-again")
}
pub fn steam_option_lead() -> String {
  fl!("steam-option-lead")
}
pub fn steam_option_checking() -> String {
  fl!("steam-option-checking")
}
pub fn steam_option_not_set() -> String {
  fl!("steam-option-not-set")
}

/// Steam's launch options could not be read, so whether the line is set is
/// unknown.
pub fn steam_option_unknown(reason: &str) -> String {
  fl!("steam-option-unknown", reason = reason)
}

/// The selector launch messages pick vanilla or modded by.
fn mode(mode: LaunchMode) -> &'static str {
  match mode {
    LaunchMode::Vanilla => "vanilla",
    _ => "modded",
  }
}

/// A launch being prepared, such as `Starting Valheim modded`.
pub fn launching(game: &str, launch: LaunchMode) -> String {
  fl!("launching", game = game, mode = mode(launch))
}

/// A launch that started the game, such as `Started Valheim vanilla.`.
pub fn launched(game: &str, launch: LaunchMode) -> String {
  fl!("launched", game = game, mode = mode(launch))
}

/// A mod loader's name as its authors write it.
fn loader_name(loader: LoaderKind) -> String {
  let name = match loader {
    LoaderKind::BepInEx => "BepInEx",
    LoaderKind::BepisLoader => "BepisLoader",
    LoaderKind::GdWeave => "GDWeave",
    LoaderKind::GodotMl => "Godot Mod Loader",
    LoaderKind::Lovely => "Lovely",
    LoaderKind::MelonLoader | LoaderKind::RecursiveMelonLoader => "MelonLoader",
    LoaderKind::Northstar => "Northstar",
    LoaderKind::ReturnOfModding => "ReturnOfModding",
    LoaderKind::Rivet => "Rivet",
    LoaderKind::Shimloader => "Shimloader",
    LoaderKind::Umm => "Unity Mod Manager",
    _ => return fl!("loader-unknown"),
  };

  name.to_string()
}

/// A launch that did not start the game.
pub fn launch_failed(game: &str, launch: LaunchMode, failure: &LaunchFailure) -> Failure {
  let headline = fl!("launch-failed", game = game, mode = mode(launch));

  match failure {
    LaunchFailure::NoModLoader(loader) => {
      let loader = loader_name(*loader);

      Failure {
        headline,
        detail: fl!("launch-no-loader-detail", loader = loader.as_str()),
        next: fl!("launch-no-loader-next", loader = loader),
      }
    }
    LaunchFailure::MissingGameFolder(folder) => Failure {
      headline,
      detail: fl!(
        "launch-missing-folder-detail",
        folder = folder.display().to_string()
      ),
      next: fl!("launch-missing-folder-next"),
    },
    LaunchFailure::Other(reason) => Failure {
      headline,
      detail: reason.clone(),
      next: fl!("launch-other-next"),
    },
  }
}

/// The tooltip and accessible name of [`new_profile_button()`].
pub fn new_profile() -> String {
  fl!("new-profile")
}
/// The label of the button beside the "Profiles" heading that names a new
/// profile.
pub fn new_profile_button() -> String {
  fl!("new-profile-button")
}
pub fn rename_profile() -> String {
  fl!("rename-profile")
}
pub fn duplicate_profile() -> String {
  fl!("duplicate-profile")
}
pub fn delete_profile() -> String {
  fl!("delete-profile")
}
pub fn profiles() -> String {
  fl!("profiles")
}
/// The tooltip and accessible name of [`import_profile_button()`].
pub fn import_profile() -> String {
  fl!("import-profile")
}
/// The label of the button beside the "Profiles" heading that opens a menu
/// of the places a profile can be imported from.
pub fn import_profile_button() -> String {
  fl!("import-profile-button")
}
pub fn runs_natively() -> String {
  fl!("runs-natively")
}
pub fn runs_under_proton() -> String {
  fl!("runs-under-proton")
}
pub fn delete() -> String {
  fl!("delete")
}
pub fn save() -> String {
  fl!("save")
}
pub fn delete_warning() -> String {
  fl!("delete-warning")
}

/// What the profile name field asks for.
pub fn name_prompt(naming: &Naming) -> String {
  match naming {
    Naming::Create => fl!("name-prompt-create"),
    Naming::Rename(from) => fl!("name-prompt-rename", profile = from.as_str()),
    Naming::Duplicate(from) => fl!("name-prompt-duplicate", profile = from.as_str()),
  }
}

/// A profile name that was refused, with the rule it breaks.
pub fn name_refused(refusal: &NameRefusal) -> Failure {
  let detail = match refusal {
    NameRefusal::Taken(existing) => fl!("name-taken", profile = existing.as_str()),
    NameRefusal::Invalid(BadName::Empty) => fl!("name-empty"),
    NameRefusal::Invalid(BadName::Escapes) => fl!("name-escapes"),
    NameRefusal::Invalid(BadName::DrivePrefix) => fl!("name-drive-prefix"),
    NameRefusal::Invalid(BadName::Reserved) => fl!("name-reserved"),
    NameRefusal::Invalid(BadName::ForbiddenChar(found)) if found.is_control() => {
      fl!("name-control-character")
    }
    NameRefusal::Invalid(BadName::ForbiddenChar(found)) => {
      fl!("name-forbidden-character", found = found.to_string())
    }
    NameRefusal::Invalid(BadName::TrailingDotOrSpace) => fl!("name-trailing"),
  };

  Failure {
    headline: fl!("name-refused-headline"),
    detail,
    next: fl!("name-refused-next"),
  }
}

/// How many packages a profile holds, such as `1 mod` or `12 mods`.
pub fn mod_count(count: usize) -> String {
  fl!("mod-count", count = count)
}

/// The question asked before deleting a profile.
pub fn confirm_delete(name: &str) -> String {
  fl!("confirm-delete", profile = name)
}

/// A change to the profiles being made, such as `Renaming Modded to Heavy`.
pub fn changing(change: &ProfileChange) -> String {
  match change {
    ProfileChange::Create(name) => fl!("changing-create", profile = name.as_str()),
    ProfileChange::Rename { from, to } => {
      fl!("changing-rename", from = from.as_str(), to = to.as_str())
    }
    ProfileChange::Duplicate { from, to } => {
      fl!("changing-duplicate", from = from.as_str(), to = to.as_str())
    }
    ProfileChange::Delete(name) => fl!("changing-delete", profile = name.as_str()),
  }
}

/// The profiles could not be listed.
pub fn profiles_unlisted(reason: &str) -> Failure {
  Failure {
    headline: fl!("profiles-unlisted-headline"),
    detail: reason.to_string(),
    next: fl!("check-data-folder"),
  }
}

/// A change to the profiles that was made, such as `Renamed Modded to
/// Heavy`.
pub fn profile_changed(change: &ProfileChange) -> String {
  match change {
    ProfileChange::Create(name) => fl!("profile-changed-create", profile = name.as_str()),
    ProfileChange::Rename { from, to } => {
      fl!(
        "profile-changed-rename",
        from = from.as_str(),
        to = to.as_str()
      )
    }
    ProfileChange::Duplicate { from, to } => {
      fl!(
        "profile-changed-duplicate",
        from = from.as_str(),
        to = to.as_str()
      )
    }
    ProfileChange::Delete(name) => fl!("profile-changed-delete", profile = name.as_str()),
  }
}

/// A change to the profiles that could not be made, such as `The Modded
/// profile could not be renamed`.
pub fn profile_change_failed(change: &ProfileChange) -> String {
  match change {
    ProfileChange::Create(name) => fl!("profile-change-failed-create", profile = name.as_str()),
    ProfileChange::Rename { from, .. } => {
      fl!("profile-change-failed-rename", profile = from.as_str())
    }
    ProfileChange::Duplicate { from, .. } => {
      fl!("profile-change-failed-duplicate", profile = from.as_str())
    }
    ProfileChange::Delete(name) => fl!("profile-change-failed-delete", profile = name.as_str()),
  }
}

pub fn launch_line_copied() -> String {
  fl!("launch-line-copied")
}
pub fn paste_in_steam() -> String {
  fl!("paste-in-steam")
}

/// A notice as shown to the user: a headline, then any lines of detail.
pub struct Told {
  pub title: String,
  pub detail: Vec<String>,
}

/// What `notice` tells the user, naming games through `game_name`.
///
/// ```
/// use rivet_app::text::notice;
/// use rivet_core::install::{Action, FailedPackage};
/// use rivet_core::notice::Notice;
///
/// let failed = Notice::OperationFailed {
///   game: "valheim".to_string(),
///   profile: "Default".to_string(),
///   action: Action::Install("Owner-Mod".to_string()),
///   failed: vec![FailedPackage {
///     package: "Owner-Mod".to_string(),
///     reason: "corrupt archive".to_string(),
///   }],
///   changed: vec!["Owner-Lib".to_string()],
/// };
/// let told = notice(&failed, |_| "Valheim".to_string());
///
/// assert_eq!(told.title, "Owner-Mod could not be installed");
/// assert_eq!(
///   told.detail,
///   [
///     "Valheim, Default profile",
///     "Owner-Mod: corrupt archive",
///     "These were installed before it failed: Owner-Lib.",
///   ]
/// );
///
/// let cancelled = Notice::OperationCancelled {
///   game: "valheim".to_string(),
///   profile: "Default".to_string(),
///   action: Action::Install("Owner-Mod".to_string()),
///   changed: vec!["Owner-Lib".to_string()],
/// };
/// let told = notice(&cancelled, |_| "Valheim".to_string());
///
/// assert_eq!(
///   told.title,
///   "Cancelled installing Owner-Mod after changing Owner-Lib."
/// );
/// assert_eq!(told.detail, ["Valheim, Default profile"]);
/// ```
pub fn notice(notice: &Notice, game_name: impl Fn(&str) -> String) -> Told {
  match notice {
    Notice::OperationFinished {
      game,
      profile,
      action,
      changed,
    } => Told {
      title: finished(action, changed),
      detail: vec![place(&game_name(game), profile)],
    },
    Notice::OperationFailed {
      game,
      profile,
      action,
      failed,
      changed,
    } => {
      let failure = operation_failed(action, failed, changed);
      let detail = std::iter::once(place(&game_name(game), profile))
        .chain(failure.detail.lines().map(str::to_string))
        .chain([failure.next])
        .collect();

      Told {
        title: failure.headline,
        detail,
      }
    }
    Notice::OperationCancelled {
      game,
      profile,
      action,
      changed,
    } => Told {
      title: cancelled(action, changed),
      detail: vec![place(&game_name(game), profile)],
    },
    Notice::ProfileChanged(change) => Told {
      title: profile_changed(change),
      detail: Vec::new(),
    },
    Notice::ProfileChangeFailed { change, reason } => Told {
      title: profile_change_failed(change),
      detail: vec![reason.clone(), fl!("check-data-folder")],
    },
    Notice::IndexStale(reason) => {
      let stale = stale(reason);

      Told {
        title: stale.headline,
        detail: vec![stale.detail, stale.next],
      }
    }
    Notice::Launched { game, mode } => Told {
      title: launched(&game_name(game), *mode),
      detail: Vec::new(),
    },
    Notice::LaunchFailed {
      game,
      mode,
      failure,
    } => {
      let failure = launch_failed(&game_name(game), *mode, failure);

      Told {
        title: failure.headline,
        detail: vec![failure.detail, failure.next],
      }
    }
    Notice::LaunchLineCopied => Told {
      title: launch_line_copied().to_string(),
      detail: vec![paste_in_steam().to_string()],
    },
    Notice::SteamOptionSet(game) => Told {
      title: steam_set_up_label().to_string(),
      detail: vec![steam_set_up(&game_name(game))],
    },
    Notice::ProfileExported { profile, exported } => profile_exported(profile, exported),
    Notice::ExportFailed {
      profile,
      to,
      reason,
    } => {
      let failure = export_failed(profile, to, reason);

      Told {
        title: failure.headline,
        detail: vec![failure.detail, failure.next],
      }
    }
    Notice::ImportUnread(failure) => {
      let failure = read_failure(failure);

      Told {
        title: failure.headline,
        detail: vec![failure.detail, failure.next],
      }
    }
    Notice::ImportNeedsGame(file) => Told {
      title: fl!("import-needs-game", file = file_name(file)),
      detail: vec![fl!("import-needs-game-detail")],
    },
    Notice::ZipRefused { zip, reason } => Told {
      title: fl!("mod-zip-refused", file = file_name(zip)),
      detail: vec![reason.clone(), fl!("mod-zip-refused-next")],
    },
    Notice::ImportBusy(file) => Told {
      title: fl!("import-busy", file = file_name(file)),
      detail: vec![fl!("import-busy-detail")],
    },
    Notice::LoaderFilesRemoved {
      game,
      changed,
      failed,
    } => loader_files_removed(&game_name(game), changed, failed),
    Notice::PinnedSkipped(count) => Told {
      title: pinned_skipped(*count),
      detail: vec![unpin_to_update().to_string()],
    },
    Notice::UnpinFailed { package, reason } => Told {
      title: unpin_failed(package),
      detail: vec![reason.clone(), fl!("check-data-folder")],
    },
    Notice::PinsUnread(reason) => Told {
      title: pins_unread().to_string(),
      detail: vec![reason.clone(), pins_unread_next().to_string()],
    },
    Notice::ImportIncomplete { profile, missing } => import_incomplete(profile, missing),
    Notice::R2modmanUnread { profile, failure } => r2modman_unread(profile, failure),
    Notice::RestartRefused => Told {
      title: restart_refused().to_string(),
      detail: Vec::new(),
    },
    Notice::RivetReplaceFailed(reason) => Told {
      title: fl!("rivet-replace-failed"),
      detail: vec![reason.clone(), fl!("rivet-replace-failed-detail")],
    },
    Notice::RivetUpdated(version) => Told {
      title: fl!("rivet-updated", version = version.as_str()),
      detail: Vec::new(),
    },
    Notice::RivetUpdateFailed { to } => Told {
      title: fl!("rivet-update-failed", version = to.as_str()),
      detail: vec![fl!("rivet-update-failed-detail")],
    },
    Notice::InstallLinkUnread(link) => Told {
      title: fl!("link-unread"),
      detail: vec![link.clone(), fl!("link-unread-detail")],
    },
    Notice::InstallLinkUnknown(package) => Told {
      title: fl!("link-unknown", package = package.as_str()),
      detail: vec![fl!("link-unknown-detail")],
    },
    Notice::InstallLinkUnreachable(reason) => Told {
      title: fl!("thunderstore-unreachable"),
      detail: vec![reason.clone(), fl!("link-unreachable-detail")],
    },
    Notice::InstallLinkNeedsGame {
      package,
      communities,
    } => install_link_needs_game(package, communities, game_name),
    Notice::InstallLinkVersionMissing { package, version } => Told {
      title: fl!(
        "link-version-missing",
        package = package.as_str(),
        version = version.as_str()
      ),
      detail: vec![fl!("link-version-missing-detail")],
    },
    Notice::InstallLinkIncomplete { package, missing } => Told {
      title: fl!("link-not-installed", package = package.as_str()),
      detail: vec![missing_dependencies(missing).detail],
    },
    Notice::InstallLinkDropped { package, profile } => Told {
      title: fl!("link-not-installed", package = package.as_str()),
      detail: vec![fl!("link-dropped-detail", profile = profile.as_str())],
    },
  }
}

/// An install link for a package no game set up in Rivet lists, naming
/// the games it is for when there are only a few.
///
/// ```
/// use rivet_app::text::install_link_needs_game;
///
/// let told = install_link_needs_game(
///   "Owner-Mod",
///   &["lethal-company".to_string()],
///   |_| "Lethal Company".to_string(),
/// );
///
/// assert_eq!(told.title, "Owner-Mod is for Lethal Company");
/// assert_eq!(
///   told.detail,
///   ["Set the game up in Rivet, then open the link again."]
/// );
///
/// let many: Vec<String> = (0..5).map(|game| game.to_string()).collect();
///
/// assert_eq!(
///   install_link_needs_game("Owner-Mod", &many, str::to_string).title,
///   "Owner-Mod is for a game Rivet hasn't set up"
/// );
/// ```
pub fn install_link_needs_game(
  package: &str,
  communities: &[String],
  game_name: impl Fn(&str) -> String,
) -> Told {
  let title = match communities {
    games if !games.is_empty() && games.len() <= 3 => {
      let names: Vec<String> = games.iter().map(|game| game_name(game)).collect();

      fl!(
        "link-needs-games",
        package = package,
        games = names.join(&fl!("list-or"))
      )
    }
    _ => fl!("link-needs-unknown-game", package = package),
  };

  Told {
    title,
    detail: vec![fl!("link-needs-game-detail")],
  }
}

/// The last part of `path`, or all of it when it has none.
fn file_name(path: &Path) -> String {
  path
    .file_name()
    .unwrap_or(path.as_os_str())
    .to_string_lossy()
    .into_owned()
}

/// A removal of the loader files launches copied into `game`'s folder,
/// naming the files it left and why.
///
/// ```
/// use rivet_app::text::loader_files_removed;
/// use std::path::PathBuf;
///
/// let changed = [PathBuf::from("/games/Valheim/doorstop_config.ini")];
/// let failed = [(
///   PathBuf::from("/games/Valheim/winhttp.dll"),
///   "permission denied".to_string(),
/// )];
/// let told = loader_files_removed("Valheim", &changed, &failed);
///
/// assert_eq!(told.title, "Some loader files could not be removed from Valheim");
/// assert_eq!(
///   told.detail,
///   [
///     "winhttp.dll: permission denied",
///     "Left doorstop_config.ini, since it changed after Rivet copied it.",
///     "Close the game if it is running, then try again.",
///   ]
/// );
/// assert_eq!(
///   loader_files_removed("Valheim", &[], &[]).title,
///   "Removed the loader files from Valheim's folder"
/// );
/// ```
pub fn loader_files_removed(game: &str, changed: &[PathBuf], failed: &[(PathBuf, String)]) -> Told {
  let name = |path: &PathBuf| {
    path
      .file_name()
      .unwrap_or(path.as_os_str())
      .to_string_lossy()
      .into_owned()
  };
  let title = match failed {
    [] => fl!("loader-files-removed", game = game),
    _ => fl!("loader-files-not-removed", game = game),
  };
  let mut detail: Vec<String> = failed
    .iter()
    .map(|(path, reason)| format!("{}: {reason}", name(path)))
    .collect();

  if !changed.is_empty() {
    let names: Vec<String> = changed.iter().map(name).collect();

    detail.push(fl!(
      "loader-files-left",
      names = names.join(", "),
      count = changed.len()
    ));
  }

  if !failed.is_empty() {
    detail.push(try_again_after_closing());
  }

  Told { title, detail }
}

pub fn try_again_after_closing() -> String {
  fl!("try-again-after-closing")
}

/// A profile imported without the mods Thunderstore does not have.
///
/// ```
/// use rivet_app::text::import_incomplete;
///
/// let told = import_incomplete("Modded", &["Owner-Gone-1.0.0".to_string()]);
///
/// assert_eq!(told.title, "Modded is imported without some mods");
/// assert_eq!(told.detail, ["Thunderstore does not have Owner-Gone-1.0.0."]);
/// ```
pub fn import_incomplete(profile: &str, missing: &[String]) -> Told {
  Told {
    title: fl!("import-incomplete", profile = profile),
    detail: vec![import_missing(missing).detail],
  }
}

/// An r2modman profile that could not be read, so it was not imported.
///
/// ```
/// use rivet_app::text::r2modman_unread;
/// use rivet_core::portability::ReadFailure;
///
/// let told = r2modman_unread(
///   "Modded",
///   &ReadFailure::Unreadable("permission denied".to_string()),
/// );
///
/// assert_eq!(told.title, "The r2modman profile Modded could not be read");
/// assert_eq!(told.detail[0], "permission denied");
/// ```
pub fn r2modman_unread(profile: &str, failure: &ReadFailure) -> Told {
  Told {
    title: fl!("r2modman-unread", profile = profile),
    detail: vec![read_failure(failure).detail, fl!("r2modman-unread-detail")],
  }
}

pub fn import_r2modman() -> String {
  fl!("import-r2modman")
}
pub fn r2modman_prompt() -> String {
  fl!("r2modman-prompt")
}
pub fn r2modman_later() -> String {
  fl!("r2modman-later")
}
pub fn r2modman_waiting() -> String {
  fl!("r2modman-waiting")
}
pub fn not_now() -> String {
  fl!("not-now")
}

/// What the offer to import r2modman's profiles does, such as `r2modman has
/// profiles for Valheim. The ones you choose are copied in as new profiles,
/// and r2modman's own files are left as they are.`.
pub fn r2modman_lead(game: &str) -> String {
  fl!("r2modman-lead", game = game)
}

pub fn share_code() -> String {
  fl!("share-code")
}
pub fn share_file() -> String {
  fl!("share-file")
}
pub fn import_code() -> String {
  fl!("import-code")
}
/// The Installed tab's button that installs a package from a zip on disk.
pub fn install_zip() -> String {
  fl!("install-zip")
}
pub fn import_file() -> String {
  fl!("import-file")
}
pub fn import() -> String {
  fl!("import")
}
pub fn read_code() -> String {
  fl!("read-code")
}
pub fn import_code_prompt() -> String {
  fl!("import-code-prompt")
}
pub fn import_code_lead() -> String {
  fl!("import-code-lead")
}
pub fn reading_shared() -> String {
  fl!("reading-shared")
}

/// A profile being shared, such as `Sharing the Default profile`.
pub fn exporting(profile: &str) -> String {
  fl!("exporting", profile = profile)
}

/// A profile shared: the code that was copied, or the file written.
///
/// ```
/// use rivet_app::text::profile_exported;
/// use rivet_core::portability::Exported;
/// use std::path::PathBuf;
///
/// let told = profile_exported("Default", &Exported::Code("0193e2b5".to_string()));
///
/// assert_eq!(told.title, "Profile code copied: 0193e2b5");
/// assert_eq!(
///   told.detail,
///   ["Anyone can import the Default profile with it in Rivet or r2modman."]
/// );
///
/// let told = profile_exported("Default", &Exported::File(PathBuf::from("/home/me/Default.r2z")));
///
/// assert_eq!(told.title, "Shared the Default profile as a file");
/// ```
pub fn profile_exported(profile: &str, exported: &Exported) -> Told {
  match exported {
    Exported::Code(code) => Told {
      title: fl!("exported-code", code = code.as_str()),
      detail: vec![fl!("exported-code-detail", profile = profile)],
    },
    Exported::File(path) => Told {
      title: fl!("exported-file", profile = profile),
      detail: vec![path.display().to_string()],
    },
  }
}

/// A profile that could not be shared.
pub fn export_failed(profile: &str, to: &Destination, reason: &str) -> Failure {
  let next = match to {
    Destination::Code => fl!("export-failed-code-next"),
    Destination::File(_) => fl!("export-failed-file-next"),
  };

  Failure {
    headline: fl!("export-failed", profile = profile),
    detail: reason.to_string(),
    next,
  }
}

/// A shared profile that could not be read, with what to do next.
pub fn read_failure(failure: &ReadFailure) -> Failure {
  match failure {
    ReadFailure::UnknownCode => Failure {
      headline: fl!("unknown-code-headline"),
      detail: fl!("unknown-code-detail"),
      next: fl!("unknown-code-next"),
    },
    ReadFailure::Damaged(reason) => Failure {
      headline: fl!("damaged-headline"),
      detail: reason.clone(),
      next: fl!("damaged-next"),
    },
    ReadFailure::Unreachable(reason) => Failure {
      headline: fl!("thunderstore-unreachable"),
      detail: reason.clone(),
      next: fl!("check-connection-retry"),
    },
    ReadFailure::Unreadable(reason) => Failure {
      headline: fl!("file-unreadable-headline"),
      detail: reason.clone(),
      next: fl!("file-unreadable-next"),
    },
  }
}

/// The question asked before importing a shared profile, such as `Import
/// Modded as a new profile`.
pub fn import_prompt(shared: &str) -> String {
  fl!("import-prompt", shared = shared)
}

/// What an import brings, such as `It installs 12 mods at the versions it
/// lists, with their config files.`.
pub fn import_lead(count: usize) -> String {
  fl!("import-lead", mods = mod_count(count))
}

/// Packages a shared profile lists that Thunderstore does not have.
pub fn import_missing(missing: &[String]) -> Failure {
  Failure {
    headline: fl!("import-missing-headline"),
    detail: fl!("thunderstore-lacks", missing = missing.join(", ")),
    next: fl!("import-missing-next"),
  }
}

pub fn steam_set_up_label() -> String {
  fl!("steam-set-up-label")
}

/// What a Steam launch option found set means, such as `Steam now starts
/// Valheim through Rivet, so modded launches load your mods.`.
pub fn steam_set_up(game: &str) -> String {
  fl!("steam-set-up", game = game)
}

pub fn no_mod_shown() -> String {
  fl!("no-mod-shown")
}
pub fn readme_missing() -> String {
  fl!("readme-missing")
}
/// Reopens the detail pane.
pub fn details() -> String {
  fl!("details")
}
pub fn hide_details() -> String {
  fl!("hide-details")
}
/// Opens the collapsed sidebar over the list.
pub fn show_sidebar() -> String {
  fl!("show-sidebar")
}
pub fn hide_sidebar() -> String {
  fl!("hide-sidebar")
}
pub fn downloads_label() -> String {
  fl!("downloads-label")
}
pub fn updated() -> String {
  fl!("updated")
}
pub fn categories_label() -> String {
  fl!("categories-label")
}
pub fn no_categories() -> String {
  fl!("no-categories")
}

/// The detail pane's button updating a mod, such as `Update to 2.0.0`.
pub fn update_to(version: &str) -> String {
  fl!("update-to", version = version)
}

/// A mod's categories on one line, or [`no_categories()`].
///
/// ```
/// use rivet_app::text::categories;
///
/// assert_eq!(categories(&["Tools".to_string(), "Maps".to_string()]), "Tools, Maps");
/// assert_eq!(categories(&[]), "None");
/// ```
pub fn categories(categories: &[String]) -> String {
  match categories {
    [] => no_categories(),
    categories => categories.join(", "),
  }
}

/// How long before `now` the moment `then` was, both in seconds since the
/// Unix epoch, in its largest whole unit. A month is 30 days and a year 365.
///
/// ```
/// use rivet_app::text::ago;
///
/// const DAY: i64 = 86_400;
///
/// assert_eq!(ago(1_000, 1_030), "just now");
/// assert_eq!(ago(0, 60), "1 minute ago");
/// assert_eq!(ago(0, 5 * 3_600), "5 hours ago");
/// assert_eq!(ago(0, DAY), "1 day ago");
/// assert_eq!(ago(0, 21 * DAY), "3 weeks ago");
/// assert_eq!(ago(0, 29 * DAY), "4 weeks ago");
/// assert_eq!(ago(0, 75 * DAY), "2 months ago");
/// assert_eq!(ago(0, 800 * DAY), "2 years ago");
/// assert_eq!(ago(100, 0), "just now");
/// ```
pub fn ago(then: i64, now: i64) -> String {
  const MINUTE: i64 = 60;
  const HOUR: i64 = 60 * MINUTE;
  const DAY: i64 = 24 * HOUR;
  const WEEK: i64 = 7 * DAY;
  const MONTH: i64 = 30 * DAY;
  const YEAR: i64 = 365 * DAY;

  let elapsed = now - then;
  let (count, unit) = match elapsed {
    ..MINUTE => return fl!("just-now"),
    MINUTE..HOUR => (elapsed / MINUTE, "minute"),
    HOUR..DAY => (elapsed / HOUR, "hour"),
    DAY..WEEK => (elapsed / DAY, "day"),
    WEEK..MONTH => (elapsed / WEEK, "week"),
    MONTH..YEAR => (elapsed / MONTH, "month"),
    YEAR.. => (elapsed / YEAR, "year"),
  };

  fl!("ago", unit = unit, count = count)
}

/// The readme of `full_name` is on its way, such as `Loading the readme
/// of Owner-ModA`.
pub fn readme_loading(full_name: &str) -> String {
  fl!("readme-loading", package = full_name)
}

/// The readme could not be fetched, with the reason.
pub fn readme_failed(reason: &str) -> String {
  fl!("readme-failed", reason = reason)
}

pub fn rivet() -> String {
  fl!("rivet")
}
pub fn update_automatically() -> String {
  fl!("update-automatically")
}
pub fn update_automatically_hint() -> String {
  fl!("update-automatically-hint")
}
pub fn install_links() -> String {
  fl!("install-links")
}
pub fn install_links_hint() -> String {
  fl!("install-links-hint")
}
pub fn updates() -> String {
  fl!("updates")
}
pub fn check_for_updates() -> String {
  fl!("check-for-updates")
}
pub fn restart_to_update() -> String {
  fl!("restart-to-update")
}
pub fn open_release() -> String {
  fl!("open-release")
}
pub fn restart_refused() -> String {
  fl!("restart-refused")
}
pub fn unwritable() -> String {
  fl!("unwritable")
}

/// The version of Rivet running, such as `Version 0.2.0`.
pub fn rivet_version(version: &str) -> String {
  fl!("rivet-version", version = version)
}

/// Where keeping Rivet current has got, shown beside Check for updates, or
/// `None` when there is nothing to say.
///
/// ```
/// use rivet_app::text::update_stage;
/// use rivet_core::self_update::{CheckFailure, Stage};
///
/// assert_eq!(update_stage(&Stage::Idle), None);
/// assert_eq!(
///   update_stage(&Stage::UpToDate).as_deref(),
///   Some("Rivet is up to date.")
/// );
/// assert_eq!(
///   update_stage(&Stage::CheckFailed(CheckFailure::Unreachable(
///     "GitHub answered 403 Forbidden".to_string()
///   )))
///   .as_deref(),
///   Some("Couldn't check for updates: GitHub answered 403 Forbidden.")
/// );
/// ```
pub fn update_stage(stage: &UpdateStage) -> Option<String> {
  let said = match stage {
    UpdateStage::Idle => return None,
    UpdateStage::Checking { .. } => fl!("update-checking"),
    UpdateStage::UpToDate => fl!("update-up-to-date"),
    UpdateStage::CheckFailed(CheckFailure::Unreachable(reason)) => {
      fl!("update-check-failed", reason = reason.as_str())
    }
    UpdateStage::CheckFailed(CheckFailure::NoBuild(version)) => {
      fl!("update-no-build", version = version.as_str())
    }
    UpdateStage::Offered(found) => fl!("update-offered", version = found.version.as_str()),
    UpdateStage::Downloading { download, .. } => fl!(
      "update-downloading",
      version = download.found.version.as_str()
    ),
    UpdateStage::Ready { version, .. } => fl!("update-ready", version = version.as_str()),
    UpdateStage::Unwritable { version, .. } => fl!(
      "update-unwritable",
      version = version.as_str(),
      why = unwritable()
    ),
    UpdateStage::DownloadFailed { version, failure } => download_failed(version, failure),
    UpdateStage::Restarting { version, .. } => {
      fl!("update-restarting", version = version.as_str())
    }
  };

  Some(said)
}

/// The title of the modal offering a newer Rivet, such as `Update to Rivet
/// 0.3.0?`.
pub fn rivet_offered(version: &str) -> String {
  fl!("rivet-offered", version = version)
}

/// What going ahead with a newer Rivet does, given the version `running`.
///
/// ```
/// use rivet_app::text::rivet_offer_detail;
///
/// assert_eq!(
///   rivet_offer_detail("0.2.0"),
///   "You have Rivet 0.2.0. Rivet downloads the update here, then asks you to restart."
/// );
/// ```
pub fn rivet_offer_detail(running: &str) -> String {
  fl!("rivet-offer-detail", version = running)
}

/// The title of the update modal while a newer Rivet downloads, such as
/// `Downloading Rivet 0.3.0`.
pub fn rivet_downloading_title(version: &str) -> String {
  fl!("rivet-downloading-title", version = version)
}

/// How far a newer Rivet's download has got, as a share when its size is
/// known and in megabytes when not.
///
/// ```
/// use rivet_app::text::rivet_downloaded_so_far;
///
/// assert_eq!(rivet_downloaded_so_far(450, Some(1000)), "45%");
/// assert_eq!(rivet_downloaded_so_far(2_500_000, None), "2.5 MB");
/// ```
pub fn rivet_downloaded_so_far(received: u64, total: Option<u64>) -> String {
  match total.filter(|total| *total > 0) {
    Some(total) => format!("{}%", received.saturating_mul(100) / total),
    None => format!("{:.1} MB", received as f64 / 1_000_000.),
  }
}

/// The title of the update modal once a newer Rivet is downloaded, such as
/// `Rivet 0.3.0 is ready`.
pub fn rivet_ready(version: &str) -> String {
  fl!("rivet-ready", version = version)
}

/// The title of the update modal while Rivet restarts into a newer one.
pub fn rivet_restarting(version: &str) -> String {
  fl!("rivet-restarting", version = version)
}

/// The title of the update modal when a newer Rivet is out but cannot be
/// had here, such as `Rivet 0.3.0 is out`.
pub fn rivet_out(version: &str) -> String {
  fl!("rivet-out", version = version)
}

pub fn rivet_ready_detail() -> String {
  fl!("rivet-ready-detail")
}
pub fn restart_waiting() -> String {
  fl!("restart-waiting")
}
pub fn cancelling_download() -> String {
  fl!("cancelling-download")
}
pub fn restarting_detail() -> String {
  fl!("restarting-detail")
}
pub fn restart_now() -> String {
  fl!("restart-now")
}
pub fn later() -> String {
  fl!("later")
}
pub fn close() -> String {
  fl!("close")
}
pub fn open_release_page() -> String {
  fl!("open-release-page")
}
pub fn download_failed_title() -> String {
  fl!("download-failed-title")
}

/// A newer Rivet's failed download in one line.
///
/// ```
/// use rivet_app::text::download_failed;
/// use rivet_core::self_update::DownloadFailure;
///
/// assert_eq!(
///   download_failed("0.3.0", &DownloadFailure::Mismatch),
///   "Rivet 0.3.0 could not be downloaded: it did not match its checksum, so it was deleted."
/// );
/// ```
pub fn download_failed(version: &str, failure: &DownloadFailure) -> String {
  let why = match failure {
    DownloadFailure::Unwritable => unwritable(),
    DownloadFailure::Cancelled => fl!("download-cancelled"),
    DownloadFailure::Mismatch => fl!("download-mismatch"),
    DownloadFailure::Failed(reason) => format!("{reason}."),
  };

  fl!("download-failed", version = version, why = why)
}

pub fn credits() -> String {
  fl!("credits")
}

pub fn credits_hint() -> String {
  fl!("credits-hint")
}

pub fn view_credits() -> String {
  fl!("view-credits")
}

/// Who made Rivet.
///
/// ```
/// use rivet_app::text::made_by;
///
/// assert_eq!(made_by("endoze"), "Made by endoze");
/// ```
pub fn made_by(author: &str) -> String {
  fl!("made-by", author = author)
}

pub fn rivet_license() -> String {
  fl!("rivet-license")
}

pub fn github_profile() -> String {
  fl!("github-profile")
}

pub fn source_code() -> String {
  fl!("source-code")
}

pub fn report_problem() -> String {
  fl!("report-problem")
}

pub fn fonts_and_icons() -> String {
  fl!("fonts-and-icons")
}

pub fn libraries() -> String {
  fl!("libraries")
}

/// How many open-source libraries Rivet is built with.
///
/// ```
/// use rivet_app::text::libraries_summary;
///
/// assert_eq!(
///   libraries_summary(817),
///   "Rivet is built with 817 open-source libraries."
/// );
/// ```
pub fn libraries_summary(count: usize) -> String {
  fl!("libraries-summary", count = count)
}

pub fn view_licenses() -> String {
  fl!("view-licenses")
}

pub fn licenses_title() -> String {
  fl!("licenses-title")
}

pub fn license_search_placeholder() -> String {
  fl!("license-search-placeholder")
}

pub fn no_license_matches() -> String {
  fl!("no-license-matches")
}

pub fn license_button() -> String {
  fl!("license-button")
}

pub fn repository() -> String {
  fl!("repository")
}

pub fn show_license() -> String {
  fl!("show-license")
}

pub fn hide_license() -> String {
  fl!("hide-license")
}
