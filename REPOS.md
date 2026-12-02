# Repositories

All new repos exist on both servers with the same name: GitHub `arnav-hiwarkar/<name>` (public) and Forgejo
`ash/<name>` (private, `forgejo:ash/<name>.git`). Created 2026-11-28.

## Current

| Repo | Upstream (read-only) | Branches | What |
|---|---|---|---|
| plugins-home | none | main | This repo: rules, status, plans, references. |
| plugins-effectcraft | storytold/effectcraft | main, **plugins** (default), wip/correct, wip/integrate, 152 archive/ | EffectCraft with the plugin adapter and 13 reference plugins. |
| plugins-craft-extensions | storytold/craft-extensions | main, **plugins** (default), wip/ae-choices, ae-cx, ae-invoke, caps2, map, native, store-import, ui-widgets, catalogue-tool, archive/ | The kit: SDK, runtime, GPU crate, helper, store, catalogue client, manager, `craft-ext`. |
| plugins-craft-launcher | storytold/craft-launcher | main, **plugins** (default), archive/ | Launcher with the Plugins tab over every app. |
| plugins-craft-libs | storytold/craft-libs | main, archive/ (pk/*, pp/*, pluginkit*: the first kit) | craft-libs; no current plugin work, history only. |
| craft-plugins | none | main | The signed catalogue. Apps read `dist/index.json` from GitHub main. Kept under its old name because shipped apps point at it. |
| plugins-photocraft, plugins-filmcraft, plugins-vectorcraft, plugins-anicraft, plugins-soundcraft, plugins-figcraft, plugins-designcraft, plugins-lightcraft, plugins-materialcraft, plugins-texturecraft | storytold/<app> | main | Upstream mirrors, ready for the purge and the kit adapter in each app. |

Where the `plugins` branches start: effectcraft `b4db6c323`, craft-extensions `8420bd85`, craft-launcher `4ab4b28`
(the heads of the old `kit` branches).

## Upstream plugin code to purge (counts of plugin-related paths on upstream main, 2026-11-28)

effectcraft: `crates/plugin` (wasmi loader), `crates/effects/src/plugin.rs`, `engine/src/system/library.rs`
(Plug-in Library), `helper-host`, script and ScriptUI paths. vectorcraft 73, anicraft 33, soundcraft 28,
filmcraft 5, materialcraft 1, craft-libs 2, designcraft/lightcraft/texturecraft 0. Open upstream PRs adding
another host: storytold/effectcraft #4225 and #3138 (bigwolfeman, craft-libs `craft-plugin-host` PRs #431-#615);
their crate names collide with ours.

## Old (superseded 2026-11-28; labelled "OLD" on both servers; do not use)

| Old repo | Was | Now in |
|---|---|---|
| effectcraft-pluginkit | EffectCraft kit fork (`kit`, `pk/*`, `kit-*`) | plugins-effectcraft (`plugins`, `wip/`, `archive/`) |
| effectcraft-plugin-beta | earlier platform beta | plugins-effectcraft `archive/plugin-beta-repo/` |
| craft-extensions-plugin-beta | kit (`kit`, `k/*`) and older platform crates (`plugin-beta`) | plugins-craft-extensions |
| craft-launcher-plugin-beta | launcher Plugins tab | plugins-craft-launcher |
| craft-libs-plugin-beta | first kit inside craft-libs | plugins-craft-libs `archive/` |
| egui-plugin-beta | egui fork for the platform beta | not used |
| <app>-plugin-beta (10 apps) | upstream mirrors plus old platform work | plugins-<app> |

Not part of this programme and left alone: the true GitHub forks `effectcraft`, `craft-extensions`,
`craft-launcher`, `craft-libs`, `photocraft`, `pdfcraft`, `wordcraft` (used for upstream contributions),
`effectcraft-release-check`, `steward`.

## Machines

- Mac: `~/Projects/artCraft/plugins` (this workspace, since 2026-12-02). `~/Projects/plugins` (run-1129's worktrees
  and logs) and `~/Projects/plugin-beta` are history.
- archbox: `~/Projects/artCraft/plugins` (same layout, clones from Forgejo). `~/Projects/plugins` and
  `~/projects/plugin-beta` are
  history. The catalogue signing key is only here.
