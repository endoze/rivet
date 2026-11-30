# Rivet

A desktop app for installing and launching Thunderstore mods, across every game Thunderstore supports.

## Language

**Package**:
A versioned unit published on Thunderstore. It may be a mod, a mod loader, or a modpack that only lists dependencies. Interface text shown to users says "mod".
_Avoid_: Mod (outside interface text), plugin, addon

**Profile**:
A named, self-contained set of installed packages for one game. A game has many profiles and exactly one is selected at a time.
_Avoid_: Modpack, loadout, instance

**Dependency**:
A package that another package requires in order to work.

**Dependant**:
An installed package that requires a given package. The reverse of a dependency.
_Avoid_: Dependent, child, consumer

**Pin**:
A user's choice to hold a package at a specific version in one profile. A pinned package is skipped by "update all" until it is unpinned.
_Avoid_: Lock, freeze

**Favorite**:
A game the user starred in the game picker, which lists it first. Setting up a game does not make it one.
_Avoid_: Pinned game, starred game

**Operation**:
One user-requested change to a profile: an install, update, uninstall, enable, disable, or import. A profile runs one operation at a time and queues the rest.
_Avoid_: Task, job, action

**Install link**:
A `ror2mm://` link from Thunderstore's "Install with Mod Manager" button, naming one version of a package to install. r2modman opens the same links.
_Avoid_: Protocol link, deep link

**Local package**:
A package installed from a zip on disk rather than downloaded from Thunderstore, such as a mod author's own build. Updates leave it alone, and it meets any dependency on its name. Interface text calls it a local mod.
_Avoid_: Sideloaded mod, manual mod, offline mod
