# Status (2026-11-28, everything stopped by the owner)

Nothing is running. Next work starts in a new thread from this file.

## What the system does today (on `plugins`, used by EffectCraft)

Effects on CPU and GPU from one plan with 21 built-in fast kernels and fusion; banded, region-limited rendering;
reading other layers, other frames, 3D/depth channels, the comp camera and lights; GPU draw passes with
instancing. Plugin panels (docked, floating, status bar, tool bar), commands (menus, context menus, toolbar,
shortcuts, palette), viewer tools with pen input and handles, background tasks, hooks before save and export,
presets, settings and help pages, missing-plugin placeholders. Wasm plugins in Wasmtime; native plugins only in a
sandboxed helper process. Signed catalogue, one store for all apps, per-app consent, updates, rollback, a manager
in EffectCraft and the launcher. Author tool `craft-ext` (`new`, `build`, `pack`, `check`, `pin`).

## Size

Kit: about 37,000 lines of Rust, 7,300 lines of tests, 1,200 lines of WGSL, 10 crates. EffectCraft fork vs
upstream: 575 files changed, +76,900 / -12,000 (adapter crate +10,300; reference plugins about 11,600 lines of
Rust). Upstream's own plugin system: about 2,600 lines.

## Landed in the kit on 2026-11-28 but not yet used by EffectCraft

Atomic CPU render and per-row cancel; SDK API version report; load-time validation; store compatibility and
serial floor; lifecycle (`plugin-host/src/lifecycle`); panel forwarding (`forward.rs`); typed `GpuProgram`;
`craft-plugin-wgpu` crate; translation of all plugin text; reply rule and row keys; author panel test kit; SIMD
builds; `craft-ext pin`; load-robust tests; typed document API (`craft_plugin::doc`); full masks and coverage.
EffectCraft is pinned to kit `df49f49`, from before most of these.

## Work in progress (`wip/` branches)

| Branch | Repo | State |
|---|---|---|
| wip/ae-choices | kit | Done: choices saved by id, ints, hidden params. Needs merge with plugins. |
| wip/ae-invoke | kit | Done: command context, events, timers. Needs merge; duplicates id types now in `doc.rs`. |
| wip/ae-cx | kit | Done: seed, pixel aspect, working space, shutter, cancel, stretched-time fix. Needs merge. |
| wip/store-import | kit | Done-ish: safe migration, app version required by type. Needs merge and check. |
| wip/ui-widgets | kit | Partway: new widgets, opt-in canvas hover. |
| wip/map | kit | Map kernel: CPU done; GPU lowering unfinished (last commit is WIP). |
| wip/caps2 | kit | Parameter supervision and value-to-text: fixes partway. |
| wip/native | kit | Native helper with shared memory and lanes: partway. |
| wip/catalogue-tool | kit (old CLI) | Rust `craft-ext catalogue verify/resign`; to fold into the kit CLI. |
| wip/correct | effectcraft | Export hooks on every path, autosave identity, no phantom undo, GPU decline memory: partway (last commit WIP). |
| wip/integrate | effectcraft | EffectCraft onto the current kit: just started (WIP commit). |

Known break on kit `plugins`: five lifecycle tests fail (a test manifest lacks `"api": 2`).

## Next, in order

The full ordered plan, with units, designs and the phase each of the 100 plugins becomes buildable in, is
[docs/ROADMAP.md](docs/ROADMAP.md). Steps 1-5 below are its Phase 0. Cross-app design: [D-SUITE](docs/reference/designs/D-SUITE.md);
workflow fixes, with the urgent ones first: [docs/WORKFLOWS.md](docs/WORKFLOWS.md) §0 (catalogue expiry W1 is the
only item with a date).

1. Purge what is left in EffectCraft: old scripts (owner decision F8 in the roadmap: keep until Phase 1 closes)
   and duplicate xtask tooling. Upstream's wasm loader, Plug-in Library and helper-host are already gone on
   `plugins` (`267b56c92`).
2. EffectCraft onto the current kit on one branch, feature by feature, each usable when it lands.
3. Merge the finished `wip/` kit branches as part of step 2.
4. Reference plugins onto the kit SDK (they still build against craft-libs-plugin-beta `9b93c99`).
5. Prove it in the app: install and render the 13 plugins, plugin vs built-in bench, windowed check.
6. The gaps in [docs/AE-PLUGINS.md](docs/AE-PLUGINS.md) and fixes in [docs/BUGS.md](docs/BUGS.md), ranked.
7. Plugin UI on the new UI framework (design not done).
8. Other apps: purge and adopt the kit, one app at a time.

## Catalogue

`craft-plugins` serial 3, expires 2026-12-28 05:34 UTC. Re-sign on archbox with
`craft-ext catalogue resign --repo . --key ~/.config/craft/catalogue.key --offline` (tool on
`plugins-craft-extensions` branch `wip/catalogue-tool`), then commit and push to both remotes.
