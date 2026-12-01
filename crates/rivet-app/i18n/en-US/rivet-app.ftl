loading = Loading
experimental = Experimental Windows build
picker-title = Choose your game
picker-list = List
picker-grid = Grid
favorites = Favorites
add-favorite = Add to favorites
remove-favorite = Remove from favorites
all-games = All games
ready = Ready
no-mod-support = Mods not supported yet
search-placeholder = Search games
no-game-matches = No game matches your search.
switch-game = Switch
refresh = Refresh
refreshing = Checking Thunderstore for new mods
loading-packages = Loading mods
no-packages = No mods to show.
package-search-placeholder = Search Thunderstore
no-package-matches = No mods match your search and filters.
show-nsfw = Show NSFW
show-deprecated = Show deprecated
clear-filters = Clear filters
settings = Settings
back = Back
change = Change
game-folder = Game folder
steam-folder = Steam folder
steam-folder-found = Found on this computer
launch-arguments = Launch arguments
launch-arguments-hint = Added after the mod loader's own on modded and vanilla launches. Put double quotes around an argument with spaces. Saved when you leave settings or close Rivet.
every-game = Every game
runs-with = Runs with
runtime-detect = Detect
runtime-native = Native
runtime-proton = Proton
runtime-hint = Detect picks Proton when the game folder holds only the Windows build. Takes effect at once.
display = Display
theme = Theme
theme-default = Default
theme-one = One
appearance = Appearance
appearance-system = Match system
appearance-light = Light
appearance-dark = Dark
interface-size = Interface size
interface-size-auto = Auto
loader-files-label = Loader files
remove = Remove
loader-files-hint = Some modded launches copy the mod loader into the game folder. Remove takes out what Rivet copied and leaves anything you changed.
install = Install
installed-label = Installed
mods-unsupported = Rivet can't install this game's mods yet. You can still launch it vanilla.
cancel = Cancel
dismiss = Dismiss
no-dependencies = Nothing else comes with it.
with-dependencies = These come with it:
starting-install = Starting
game = Game
profile = Profile
choose-game = Choose a game
link-games-lead = Thunderstore lists this mod for more than one of your games. Choose the one to install it into.
link-lead = It comes with everything it needs. Rivet switches to the game and profile you choose.
tab-browse = Find mods
tab-installed = In this profile
installed-search-placeholder = Search this profile
sort-name = Name
sort-author = Author
sort-newest = Newest
uninstall = Uninstall
enable-all = Enable all
disable-all = Disable all
update = Update
update-all = Update all
deprecated = Deprecated
pinned = Pinned
local = Local
unpin = Unpin
choose-version = Choose version
version = Version
pin-hint = A version you choose is pinned, so updates leave it alone until you unpin it.
unpin-to-update = Unpin a mod to update it.
pins-unread = This profile's pins could not be read
pins-unread-next = Mods show as unpinned and can be updated until the pin file is fixed or deleted.
enabled = Enabled
mod-loader = Mod loader
no-installed = No mods are installed in this profile.
no-installed-matches = No mod in this profile matches your search and categories.
package-only = This mod only
with-dependants = Including the mods that need it
checking-uninstall = Checking what uninstalling removes
delete-folders = Delete them
keep-folders = Keep them
untracked-lead = These folders in the profile belong to no installed mod. Uninstalling can delete them too:
close-headline = Changes to your profiles are still running
close-detail = Closing now could leave a profile half changed.
close-wait = Wait for them, then close
close-cancel = Cancel after the current mod, then close
keep-open = Keep Rivet open
closing-when-done = Rivet closes once the running changes end.
launch-modded = Launch modded
launch-vanilla = Launch vanilla
copy = Copy
check-again = Check again
steam-option-lead = Mods load only when Steam's launch options for this game hold this line. Paste it into the game's launch options in Steam, under Properties:
steam-option-checking = Checking Steam's launch options
steam-option-not-set = Steam's saved launch options do not have this line. Steam saves them when it closes, so after pasting it, restart Steam. Rivet checks again when you come back to it, or press Check again.
new-profile = New profile…
new-profile-button = New
rename-profile = Rename…
duplicate-profile = Duplicate…
delete-profile = Delete…
profiles = Profiles
import-profile = Import a profile
import-profile-button = Import
runs-natively = Runs natively
runs-under-proton = Runs under Proton
delete = Delete
save = Save
delete-warning = Its mods and their config files are deleted with it. This cannot be undone.
launch-line-copied = Launch option copied
paste-in-steam = Paste it into the game's launch options in Steam.
try-again-after-closing = Close the game if it is running, then try again.
import-r2modman = Import from r2modman…
r2modman-prompt = Import your r2modman profiles?
r2modman-later = You can import them later from Import a profile.
r2modman-waiting = Import can start once the mod list has loaded.
not-now = Not now
share-code = Share as code
share-file = Share as file…
import-code = Import from code…
import-file = Import from file…
install-zip = Install from zip…
import = Import
read-code = Continue
import-code-prompt = Import a profile from its code
import-code-lead = Paste the code someone shared from Rivet or r2modman. The profile is imported as a new one.
reading-shared = Reading the shared profile
steam-set-up-label = Steam is set up
no-mod-shown = No mod to show.
readme-missing = This mod has no readme.
details = Details
hide-details = Hide details
show-sidebar = Show sidebar
hide-sidebar = Hide sidebar
downloads-label = Downloads
updated = Updated
categories-label = Categories
no-categories = None
rivet = Rivet
update-automatically = Update Rivet automatically
update-automatically-hint = Checks GitHub for a newer Rivet each time it starts, and offers to download it.
install-links = Open Thunderstore install links in Rivet
install-links-hint = Thunderstore's Install with Mod Manager button opens the mod in Rivet. Turned on, Rivet takes the links back from r2modman each time it starts.
updates = Updates
check-for-updates = Check for updates
restart-to-update = Restart to update
open-release = Open release
restart-refused = Rivet can't restart while operations are running or waiting. Restart to update once they finish.
unwritable = Rivet can't replace itself where it is installed, so it was not downloaded. Get it from its release page.
rivet-ready-detail = Restart Rivet to finish updating. Later keeps the update ready under Restart to update in settings.
restart-waiting = Rivet can restart once your installs and launches finish.
cancelling-download = Cancelling the download.
restarting-detail = Saving your settings, then Rivet restarts.
restart-now = Restart now
later = Later
close = Close
open-release-page = Open release page
download-failed-title = The update could not be downloaded

## Lists and counts

list-or = { " or " }
mod-count = { $count ->
    [one] { $count } mod
   *[other] { $count } mods
}

## Picker and browsing

filter-menu = { $count ->
    [0] Filter
   *[other] Filter ({ $count })
}
sort-menu = Sort: { $sort }
browse-sort-best-match = Best match
browse-sort-last-updated = Last updated
browse-sort-name = Name
browse-sort-downloads = Downloads
browse-sort-rating = Rating
checking-folder = Checking { $folder }
locating = Looking for { $game } in Steam
fallback-not-on-steam = { $game } is not a Steam game, so choose the folder it is installed in.
fallback-no-steam = Steam was not found on this computer, so choose the folder { $game } is installed in.
fallback-not-installed = Steam does not have { $game } installed, so choose the folder it is installed in.
fallback-unreadable = Steam's game list could not be read ({ $reason }), so choose the folder { $game } is installed in.
refusal-missing-headline = This folder does not contain { $game }
refusal-missing-detail = Looked in { $folder } for { $expected }.
refusal-missing-next = Choose the folder { $game } is installed in.
refusal-unreadable-headline = This folder could not be read
refusal-unreadable-next = Choose another folder, or check that you can open this one.
refusal-not-steam-headline = This folder is not a Steam install
refusal-not-steam-detail = Looked in { $folder } for { $library }.
refusal-not-steam-next = Choose the folder Steam is installed in.

## Settings

loader-files-count = { $count ->
    [0] None in the game folder
    [one] { $count } file copied into the game folder
   *[other] { $count } files copied into the game folder
}
settings-title = { $game } settings
settings-unread-headline = Your settings could not be read
settings-unread-next = Choose your game again. Saving replaces the unreadable file.
settings-unsaved-headline = Your settings could not be saved
settings-unsaved-next = This choice is forgotten when the app closes. Check that the settings folder can be written to.
language = Language
language-system = Match system
language-english = English
language-spanish = Español (España)
language-latin-american-spanish = Español (Latinoamérica)
language-german = Deutsch
language-french = Français
language-polish = Polski
language-brazilian-portuguese = Português (Brasil)
language-russian = Русский
language-japanese = 日本語
language-simplified-chinese = 简体中文
language-korean = 한국어

## The mod list

stale-headline = The mod list may be out of date
unavailable-headline = The mod list could not be fetched
check-connection-refresh = Check your connection, then press Refresh.
byline = by { $owner }, { $version }
author = by { $owner }

## Installing

confirm-install = Install { $package } { $version }?
planned-already-installed = { $package } { $version } (already installed)
missing-dependencies-headline = This mod cannot be installed
thunderstore-lacks = Thunderstore does not have { $missing }.
missing-dependencies-next = Press Refresh in case they were added since, or choose another mod.
local-mod-from = From { $file }. Updates leave a mod installed from a zip alone.
local-missing-headline = Thunderstore lacks some of what this mod needs
local-missing-next = The mod installs without them.
installing = Installing { $package }: { $step }
installing-progress = Installing { $package }: { $stage } { $target }{ $amount }
stage-downloading = downloading
stage-extracting = unpacking
stage-installing = copying
stage-uninstalling = uninstalling
stage-enabling = enabling
stage-disabling = disabling
installed-already = { $package } was already installed.
installed-with = { $count ->
    [0] Installed { $package }.
    [one] Installed { $package } and { $count } dependency.
   *[other] Installed { $package } and { $count } dependencies.
}
install-failed = { $package } could not be installed
install-failed-partial = These were installed before it failed: { $installed }.
nothing-changed = Nothing in your profile was changed.

## The profile's mods

updates-available = { $count ->
    [one] { $count } update available
   *[other] { $count } updates available
}
latest-version = Latest ({ $version })
pinned-skipped = { $count ->
    [one] Left { $count } pinned mod as it is
   *[other] Left { $count } pinned mods as they are
}
unpin-failed = { $package } could not be unpinned
update-available = { $version } available
missing-badge = { $count ->
    [one] Missing { $count } dependency
   *[other] Missing { $count } dependencies
}
dependants-question = { $removal ->
    [disable] Disable { $package }? These mods need it:
   *[uninstall] Uninstall { $package }? These mods need it:
}
untracked-question = Uninstall { $subject }?
uninstall-refused = { $subject } cannot be uninstalled

## Operations

place = { $game }, { $profile } profile
waiting = { $count } more waiting
running-step = { $changing }: { $stage } { $package }
stopping = { $running }. Stopping after the current mod.
changing-packages = { $action ->
    [install] Installing { $subject }
    [update] Updating { $subject }
    [uninstall] Uninstalling { $subject }
    [enable] Enabling { $subject }
    [disable] Disabling { $subject }
   *[import] Importing { $subject }
}
changed-packages = { $action ->
    [install] Installed { $subject }.
    [update] Updated { $subject }.
    [uninstall] Uninstalled { $subject }.
    [enable] Enabled { $subject }.
    [disable] Disabled { $subject }.
   *[import] Imported { $subject }.
}
nothing-needed-changing = Nothing needed changing.
change-failed = { $action ->
    [install] { $subject } could not be installed
    [update] { $subject } could not be updated
    [uninstall] { $subject } could not be uninstalled
    [enable] { $subject } could not be enabled
    [disable] { $subject } could not be disabled
   *[import] { $subject } could not be imported
}
change-failed-partial = { $action ->
    [install] These were installed before it failed: { $changed }.
    [update] These were updated before it failed: { $changed }.
    [uninstall] These were uninstalled before it failed: { $changed }.
    [enable] These were enabled before it failed: { $changed }.
    [disable] These were disabled before it failed: { $changed }.
   *[import] These were imported before it failed: { $changed }.
}
cancelled-nothing = { $action ->
    [install] Cancelled installing { $subject }. Nothing was changed.
    [update] Cancelled updating { $subject }. Nothing was changed.
    [uninstall] Cancelled uninstalling { $subject }. Nothing was changed.
    [enable] Cancelled enabling { $subject }. Nothing was changed.
    [disable] Cancelled disabling { $subject }. Nothing was changed.
   *[import] Cancelled importing { $subject }. Nothing was changed.
}
cancelled-partial = { $action ->
    [install] Cancelled installing { $subject } after changing { $changed }.
    [update] Cancelled updating { $subject } after changing { $changed }.
    [uninstall] Cancelled uninstalling { $subject } after changing { $changed }.
    [enable] Cancelled enabling { $subject } after changing { $changed }.
    [disable] Cancelled disabling { $subject } after changing { $changed }.
   *[import] Cancelled importing { $subject } after changing { $changed }.
}
import-failed-headline = The import did not finish
import-failed-none = Nothing was installed.
import-failed-some = These were installed: { $installed }.
import-failed-next = { $next } Config files are restored only once every mod installs.
profile-failed-headline = The { $profile } profile could not be opened
profile-failed-next = Mods cannot be installed until it opens. Check that the app's data folder can be written to, then switch game and back.

## Launching

steam-option-unknown = Could not tell whether the launch option is set: { $reason }
launching = { $mode ->
    [vanilla] Starting { $game } vanilla
   *[modded] Starting { $game } modded
}
launched = { $mode ->
    [vanilla] Started { $game } vanilla.
   *[modded] Started { $game } modded.
}
launch-failed = { $mode ->
    [vanilla] { $game } could not be started vanilla
   *[modded] { $game } could not be started modded
}
loader-unknown = its mod loader
launch-no-loader-detail = Mods load through { $loader }, which this profile does not have.
launch-no-loader-next = Install { $loader } from the list, or launch vanilla.
launch-missing-folder-detail = { $folder } does not exist.
launch-missing-folder-next = Switch game and choose the folder the game is installed in.
launch-other-next = Check that the game is installed and Steam is running, then try again.

## Profiles

name-prompt-create = Name the new profile
name-prompt-rename = Rename the { $profile } profile
name-prompt-duplicate = Name the copy of the { $profile } profile
name-taken = There is already a profile named { $profile }.
name-empty = The name is empty.
name-escapes = A name cannot be . or .. or contain / or \.
name-drive-prefix = A name cannot start with a drive letter and a colon, such as C:.
name-reserved = Windows keeps this name for a device, such as CON, NUL, or COM1.
name-control-character = A name cannot contain a control character.
name-forbidden-character = A name cannot contain { $found }. Windows does not allow < > : " | ? * in names.
name-trailing = A name cannot end with a dot or a space.
name-refused-headline = That name cannot be used
name-refused-next = Choose another name.
confirm-delete = Delete the { $profile } profile?
changing-create = Creating { $profile }
changing-rename = Renaming { $from } to { $to }
changing-duplicate = Copying { $from } to { $to }
changing-delete = Deleting { $profile }
check-data-folder = Check that the app's data folder can be written to, then try again.
profiles-unlisted-headline = Your profiles could not be listed
profile-changed-create = Created the { $profile } profile
profile-changed-rename = Renamed { $from } to { $to }
profile-changed-duplicate = Copied { $from } to { $to }
profile-changed-delete = Deleted the { $profile } profile
profile-change-failed-create = The { $profile } profile could not be created
profile-change-failed-rename = The { $profile } profile could not be renamed
profile-change-failed-duplicate = The { $profile } profile could not be copied
profile-change-failed-delete = The { $profile } profile could not be deleted

## Notices

import-needs-game = Open a game to import { $file }
import-needs-game-detail = A shared profile goes into the game that's open. Open the game it's for, then open the file again.
mod-zip-refused = { $file } could not be installed
mod-zip-refused-next = Check that it's a mod's zip, with a Thunderstore manifest.json at its top level.
import-busy = { $file } wasn't imported
import-busy-detail = Another import is under way. Finish or close it, then open the file again.
rivet-replace-failed = Rivet could not update itself
rivet-replace-failed-detail = This version keeps running.
rivet-updated = Rivet updated to { $version }
rivet-update-failed = The update to Rivet { $version } did not start
rivet-update-failed-detail = The version before it is running instead.
link-unread = This install link can't be read
link-unread-detail = Nothing was installed. Press Install with Mod Manager on the mod's Thunderstore page again.
link-unknown = Thunderstore has no mod called { $package }
link-unknown-detail = It may have been removed. Nothing was installed.
thunderstore-unreachable = Thunderstore could not be reached
link-unreachable-detail = Rivet asks Thunderstore which game the mod is for. Check your connection, then open the link again.
link-version-missing = { $package } { $version } wasn't installed
link-version-missing-detail = The mod list doesn't have this version yet. Press Refresh, then open the link again.
link-not-installed = { $package } wasn't installed
link-dropped-detail = The { $profile } profile closed before it finished loading. Open the link again.
link-needs-unknown-game = { $package } is for a game Rivet hasn't set up
link-needs-games = { $package } is for { $games }
link-needs-game-detail = Set the game up in Rivet, then open the link again.
loader-files-removed = Removed the loader files from { $game }'s folder
loader-files-not-removed = Some loader files could not be removed from { $game }
loader-files-left = { $count ->
    [one] Left { $names }, since it changed after Rivet copied it.
   *[other] Left { $names }, since they changed after Rivet copied them.
}

## Sharing and importing profiles

import-incomplete = { $profile } is imported without some mods
r2modman-unread = The r2modman profile { $profile } could not be read
r2modman-unread-detail = Check that you can open its folder, then import it again from Import a profile.
r2modman-lead = r2modman has profiles for { $game }. The ones you choose are copied in as new profiles, and r2modman's own files are left as they are.
exporting = Sharing the { $profile } profile
exported-code = Profile code copied: { $code }
exported-code-detail = Anyone can import the { $profile } profile with it in Rivet or r2modman.
exported-file = Shared the { $profile } profile as a file
export-failed = The { $profile } profile could not be shared
export-failed-code-next = Check your connection, then try again. Thunderstore takes only a few codes a minute.
export-failed-file-next = Choose a folder you can save to, then try again.
unknown-code-headline = No profile has this code
unknown-code-detail = Thunderstore does not know it. It may be mistyped, or it may have expired.
unknown-code-next = Check the code with whoever shared it, or ask them for a new one.
damaged-headline = This is not a shared profile
damaged-next = Choose a .r2z file shared from Rivet or r2modman, or ask for the profile again.
check-connection-retry = Check your connection, then try again.
file-unreadable-headline = The file could not be read
file-unreadable-next = Check that the file exists and that you can open it, then try again.
import-prompt = Import { $shared } as a new profile
import-lead = It installs { $mods } at the versions it lists, with their config files.
import-missing-headline = Some mods are left out
import-missing-next = The rest can still be imported. Press Refresh first in case they were added since.
steam-set-up = Steam now starts { $game } through Rivet, so modded launches load your mods.

## The detail pane

update-to = Update to { $version }
just-now = just now
ago = { $unit ->
    [minute] { $count ->
        [one] { $count } minute ago
       *[other] { $count } minutes ago
    }
    [hour] { $count ->
        [one] { $count } hour ago
       *[other] { $count } hours ago
    }
    [day] { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }
    [week] { $count ->
        [one] { $count } week ago
       *[other] { $count } weeks ago
    }
    [month] { $count ->
        [one] { $count } month ago
       *[other] { $count } months ago
    }
   *[year] { $count ->
        [one] { $count } year ago
       *[other] { $count } years ago
    }
}
readme-loading = Loading the readme of { $package }
readme-failed = The readme could not be loaded: { $reason }. Select the mod again to retry.

## Keeping Rivet current

rivet-version = Version { $version }
update-checking = Checking GitHub for a newer Rivet.
update-up-to-date = Rivet is up to date.
update-check-failed = Couldn't check for updates: { $reason }.
update-no-build = Rivet { $version } is out, but not for this computer.
update-offered = Rivet { $version } is out.
update-downloading = Rivet { $version } found. Downloading it.
update-ready = Rivet { $version } is ready.
update-unwritable = Rivet { $version } is out. { $why }
update-restarting = Restarting into Rivet { $version }.
rivet-offered = Update to Rivet { $version }?
rivet-offer-detail = You have Rivet { $version }. Rivet downloads the update here, then asks you to restart.
rivet-downloading-title = Downloading Rivet { $version }
rivet-ready = Rivet { $version } is ready
rivet-restarting = Restarting into Rivet { $version }
rivet-out = Rivet { $version } is out
download-failed = Rivet { $version } could not be downloaded: { $why }
download-cancelled = it was cancelled.
download-mismatch = it did not match its checksum, so it was deleted.

## Credits

credits = Credits
credits-hint = Who made Rivet, and the open-source software it is built with.
view-credits = View
made-by = Made by { $author }
rivet-license = Rivet is free software under the MIT license.
github-profile = GitHub profile
source-code = Source code
report-problem = Report a problem
fonts-and-icons = Fonts and icons
libraries = Open-source libraries
libraries-summary = { $count ->
    [one] Rivet is built with { $count } open-source library.
   *[other] Rivet is built with { $count } open-source libraries.
}
view-licenses = View licenses
licenses-title = Open-source licenses
license-search-placeholder = Search libraries
no-license-matches = No library matches your search.
license-button = License
repository = Repository
show-license = Show license
hide-license = Hide license
