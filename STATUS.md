# Status (2026-11-28)

Implementation is paused. [The work queue](docs/NEXT-WORK.md) records the unfinished reviews and the next
adoption. FilmCraft follows the EffectCraft foundation work.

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
workflow fixes, with the urgent ones first: [docs/WORKFLOWS.md](docs/WORKFLOWS.md) §0. The catalogue expiry is
tracked below. Signing is deferred.

1. Remove duplicate EffectCraft tooling as the kit takes over. Upstream's Wasm loader, Plug-in Library, and
   helper-host are already gone on `plugins` (`267b56c92`). Review the remaining scripting paths under F8.
2. EffectCraft onto the current kit on one branch, feature by feature, each usable when it lands.
3. Merge the finished `wip/` kit branches as part of step 2.
4. Reference plugins onto the kit SDK (they still build against craft-libs-plugin-beta `9b93c99`).
5. Install and render the 13 packaged plugins in the app and run the plugin versus built-in benchmark. Track
   live catalogue installation as an open release check while signing is deferred.
6. The gaps in [docs/AE-PLUGINS.md](docs/AE-PLUGINS.md) and fixes in [docs/BUGS.md](docs/BUGS.md), ranked.
7. Plugin UI on the new UI framework (design not done).
8. Adopt the kit in FilmCraft next. Bring the other apps onto the kit one at a time, with a replacement proof
   before each purge.

## Catalogue

`craft-plugins` serial 3 expires on 2026-12-28 at 05:34:59 UTC. The owner deferred re-signing and signing-key
work. Keyless validation and package checks remain open. See [W1 and W2](docs/WORKFLOWS.md#0-what-is-broken-right-now-ordered-by-risk).
