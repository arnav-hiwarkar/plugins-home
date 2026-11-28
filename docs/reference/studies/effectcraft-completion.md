# EffectCraft completion review

Date: 2026-11-28. Read-only review. Nothing was built, run or checked out.

Revisions read:

| Repo | Ref | Rev |
|---|---|---|
| home (`plugins`) | `main` | 09a74d7 |
| EffectCraft | `plugins` | b4db6c323 |
| EffectCraft | `upstream/main` | 3137db1ed (merge base with `plugins` bfe6878d6; 15 upstream commits not merged) |
| EffectCraft | `origin/wip/integrate` | 2357775b8 (based on b4db6c323) |
| EffectCraft | `origin/wip/correct` | e199851c2 (based on 5b4ce23ce, 29 commits behind `plugins`) |
| kit | `plugins` | 8420bd8 (code head 6201ea9) |
| kit | EffectCraft pin | df49f49 (present in the kit clone, an ancestor of `plugins`, 48 commits behind) |
| kit | `origin/wip/*` | ae-choices 8719611, ae-invoke c2b4dcd, ae-cx 990a9ae, store-import 0a69879, ui-widgets 82a27d9, map 784d03c, caps2 b72d5f0, native 402795d, catalogue-tool 68091d8 |
| craft-libs | reference plugin pin | 9b93c99 (present in the craft-libs clone) |

Paths: `ec/` = `effectcraft@plugins`, `cx/` = `craft-extensions@plugins`, `ec@correct:` = `effectcraft@origin/wip/correct`,
`cx@<wip>:` = `craft-extensions@origin/wip/<wip>`. Conflict checks used `git merge-tree --write-tree`.

## Short answer

1. Start over on the pin move. `wip/integrate` is only a pin bump to 6201ea9 on the OLD URL with no lock change (`ec@integrate` 2357775b8, 3 files). Drop it and move the pin in five slices: compile, lifecycle, forward, GPU, store.
2. Merge kit `wip/store-import` (clean) and fix T-1 before EffectCraft adopts `Lifecycle`. Otherwise EffectCraft loses its store-migration fixes (ST-1).
3. Land `wip/correct`'s four finished commits now. They merge cleanly and close EA-1..EA-4. Redo its WIP GPU-decline commit on the kit GPU executor, because it edits `gpu/src/fx_plugin.rs`, a deletion target.
4. Do Phase 0 (F1-F7) on API 2. Do not write D1e. The pin move needs nothing from `doc.rs`. API 3 (P1 + S-WIRE + S-HOST + Reads + AppCap) and DOC-CORE come after F7, in one EffectCraft-carried break.
5. The move deletes about 3,000 lines of EffectCraft code that duplicates the kit: the GPU executor, lifecycle state and the forward queue. Six manager tests and four GPU behaviours must be ported first as replacement proof.

---

## 1. Where EffectCraft is

### 1.1 What the adapter is today

The adapter crate is `ec/crates/plugin`. It has 4,644 non-test lines in `src` and about 6,200 lines of tests in
`tests/it` (line counts by `wc -l` at b4db6c323). `git diff --shortstat upstream/main...plugins -- crates/plugin`
gives +10,322/-985, which is STATUS's "+10,300".

| File | Lines | What it does |
|---|---|---|
| `ec/crates/plugin/src/manage.rs` | 1,692 (tests from :1178) | `Loaded` (:24), eight-map `Inner` (:142), `Plugins` (:162-:804), `static PLUGINS` (:805), legacy store migration (:864-:956), `install`/`install_shared` (:1018-:1028), tasks, `wait_for_tasks` busy poll (:1095-:1104), `plugin.*` command table (:1118) |
| `ec/crates/plugin/src/panels.rs` | 1,117 | process queue `static FORWARDED` (:36), `run_now` spin (:73-:85), `Bound` (:103), `Gesture` one-undo-per-press (:186-:233), `Remote` host (:235-:372), lanes and workers (:435-:469), merge rules (:784-:808), `Seen` topic diff (:907-:970) |
| `ec/crates/plugin/src/effects.rs` | 742 | `EffectRegistry for Engine` (:31), param mapping (:152-:300), `render_cx` (:336-:351, 11 fields), `RenderHost` (:374-:470), `render` (:561), `gpu_program`/`planned` (:605-:718) |
| `ec/crates/plugin/src/gate.rs` | 529 + `gate/census.tsv` 463 rows | command families (:16-:45), `REFUSED` (:47-:64), `SessionHost` (:122, `impl Host` :297), frame and audio jobs (:420-:500) |
| `ec/crates/plugin/src/viewer.rs` | 204 | overlays, handles, tools (overlay `RenderCx` at :72 with scale 1) |
| `hooks.rs` 26, `data_only.rs` 126, `presets.rs` 74, `forms.rs` 59, `locale.rs` 53, `lib.rs` 22 | 360 | hooks with an empty host (`hooks.rs:8`), LUT data plugins, presets, forms, locale |

Plugin-only code outside the crate (non-test, lines at b4db6c323):

| Area | Files | Lines |
|---|---|---|
| UI | `ec/crates/ui-egui/src/panels/plugin_view.rs` 1,041, `plugin_store.rs` 271, `plugin_tools.rs` 198, `effect_controls/plugin_overlay.rs` 186, `menus/plugin_commands.rs` 70 | 1,766 |
| GPU | `ec/crates/gpu/src/fx_plugin.rs` 226, `plugin_draw.rs` 513, `guard.rs` 272, `shaders/plugin.wgsl` 70, `shaders/plugin_kernels.wgsl` 473 | 1,554 |
| Engine | `ec/crates/engine/src/plugin_hooks.rs` 128, `plugin_refs.rs` 162, `plugin_presets.rs` 25, `cmd/plugin.rs` 94 | 409 |
| Effects | `ec/crates/effects/src/dynamic.rs` 265, `contributed.rs` 104 | 369 |
| Apps | `ec/apps/effectcraft/src/plugin_clipboard.rs` 28, `crates/plugin-helper-bin` 20 | 48 |

Plugin edits inside upstream files add more. The biggest are `gpu/src/context.rs` +343, `effects/src/lib.rs` +244,
`render/src/pipeline.rs` +225, `ui-egui/src/frames.rs` +180 and `effect_controls/rows.rs` +171
(`git diff --numstat upstream/main...plugins`). So the real adapter is about 8,700 non-test lines plus about 1,300
lines of edits in shared files. D-SUITE F1 counts only the 4.6k in `crates/plugin/src`.

Upstream's own plugin system is gone on `plugins`. `git diff --diff-filter=D upstream/main...plugins` lists
`crates/effects/src/plugin.rs`, `crates/engine/src/system/library.rs`, all of `crates/helper-host`,
`crates/plugin/src/{wasm,tests}.rs` and `examples/plugin-catalog`, `examples/plugins/posterize-bands`. `git grep`
finds no `wasmi`, `helper_host`, `installBundle` or `load_wasm` left in `ec/crates`, `ec/apps` or `ec/xtask`.
Scripting (`ec/crates/script`) stays as app automation (ROADMAP F8). It already refuses plugin management from
scripts (`ec/crates/engine/src/cmd/plugin.rs:18-28`).

### 1.2 How it maps onto the kit

| EffectCraft piece | Kit piece at `cx/` | State |
|---|---|---|
| `manage.rs` `Loaded` (:24-:31) | `cx/crates/plugin-host/src/lifecycle.rs:22-31` `Loaded` | Same fields minus `stopped`. The kit copy is a drop-in. |
| `manage.rs` `Inner`/`Plugins`, migration | `lifecycle.rs` `Lifecycle<A: AppAdapter>` (:224, API :568-:799), `lifecycle/migrate.rs` 186 lines | In the kit since df49f49 (merge 2a3dc13 is an ancestor of df49f49). EffectCraft never adopted it (`git grep Lifecycle` finds only a test name). |
| `panels.rs` queue, lanes, merge rules | `cx/crates/plugin-host/src/forward.rs` 373 lines (`AppQueue` :47, `run_blocking` :123, `Bound` :156, `Lane::of` :214, `merges` :224, `Lanes` :285) | After df49f49 (k/forward ee36e16). Unused. |
| `effects.rs:605-718` `planned` + `effects/src/dynamic.rs:32-106` mirror types | `cx/crates/plugin-host/src/kernels/program.rs` `GpuProgram` (:9), `from_layout` (:78) | After df49f49 (k/gpuprog 637a6a5). Unused. |
| `gpu/src/fx_plugin.rs`, `plugin_draw.rs`, `guard.rs`, plugin WGSL, `context.rs:1589-1730` caches | `cx/crates/plugin-wgpu` (`PluginGpu::run` `lib.rs:180`, `Recorder` :40, `Ran` :79), 1,591 Rust lines + WGSL | After df49f49 (k/wgpu 9c78aa1). Same wgpu 30.0.1 (`cx/Cargo.toml:28`, `ec/Cargo.toml:129`). `plugin_kernels.wgsl` and `common.wgsl` are byte-identical in both repos. Unused. |
| `ui-egui/src/panels/plugin_store.rs` job thread | D-UI U12 `ext-manager::Runner` | Not written. `cx/crates/ext-manager/src/` has no `runner.rs`. |
| `plugin_view.rs` `AppHost` (:743) | `craft_plugin_ui::Host::unanswered` (reply rule, at df49f49) | Kit side is at the pin. EffectCraft does not override `unanswered` (no `unanswered` in `ec/crates/ui-egui/src/panels`), so UI-1 is fixed in the kit but not in the app (D-UI U1-EC open). |
| `xtask/src/plugin/{mod,new,check,look,dev}.rs` 1,587 lines, `xtask/src/kit_rev.rs` 294 | `craft-ext` (`cx/crates/cli`) | Two toolchains (CLI-3). |

### 1.3 Kit features after df49f49 that EffectCraft does not use

`git log --first-parent df49f49..plugins` in the kit lists 11 merges. `git diff --shortstat` gives 78 files,
+9,224/-533.

| Kit merge | What | EffectCraft use today |
|---|---|---|
| 637a6a5 k/gpuprog | typed `GpuProgram`, `from_layout` | none, uses its mirror types |
| 542b69a k/simd | simd128 builds, `craft-ext check` refuses modules without it | reference plugins build with `xtask plugin` |
| efe8f5b k/pin | `craft-ext pin` | EffectCraft uses `xtask kit-rev` (`ec/xtask/src/kit_rev.rs`) |
| f0428d9 k/store | compatibility, serial floor, `StoreBackend::open(Vec<App>)`, `Listing` | none |
| de7331e k/runtime | atomic CPU render, per-row cancel, load validation, API report | none |
| 13676a2 k/ui-testkit | `PanelTest` | none |
| ee36e16 k/forward | `forward.rs` | none |
| 9c78aa1 k/wgpu | `craft-plugin-wgpu` | none |
| 1ea7884 k/flake | tests that tolerate load | n/a |
| 1be08a3 k/ae-doc | `craft_plugin::doc` (640 lines), `Host::doc_read/doc_edit` (`cx/crates/plugin-host/src/host.rs:167,173`) | none |
| 6201ea9 k/ae-masks | `MaskPath` with Bézier, mode, feather (`cx/crates/plugin-sdk/src/mask.rs`), `Host::mask_coverage` (`host.rs:87`) | none |

STATUS ("Landed in the kit ... but not yet used by EffectCraft") also lists lifecycle, translation of plugin text,
the reply rule and row keys. Those are already inside df49f49 (merges 2a3dc13, 4e5d380 and 893675c are its
first-parent ancestors). They are not missing from the pin. EffectCraft does not wire them: it has no `Lifecycle`
and no `unanswered`. It does wire translation (`ec/crates/plugin/src/locale.rs:12-22`).

### 1.4 What breaks or must change when the pin moves to kit `plugins` head

Compile breaks (from the kit diff and EffectCraft call sites):

| Break | EffectCraft site | Cause in the kit |
|---|---|---|
| `MaskPath` literal lacks new fields | `ec/crates/plugin/src/effects.rs:405-410` | `cx/crates/plugin-sdk/src/mask.rs:31-50` adds `vertices`, `ins`, `outs`, `mode`, `feather`, `expansion`, `opacity` |
| `RenderCx` literal without `..` | `ec/crates/plugin/src/effects.rs:338-350`, `ec/crates/plugin/src/viewer.rs:72` | only if `wip/ae-cx` lands first (adds 7 fields, `cx@ae-cx:crates/plugin-sdk/src/wire.rs`) |
| `StoreBackend::open(suite, Vec<String>)` | `ec/crates/ui-egui/src/panels/plugin_store.rs:35` | now `Vec<App>` (`cx/crates/ext-manager/src/store.rs`, k/store) |
| `Registry::open` / `Registry::for_app` arguments | `ec/crates/plugin/src/manage.rs:342,345,513,520,934,940,943,986` | only with `wip/store-import` (4727b33: "for_app_at is gone", app version required). Moot if `Lifecycle` replaces `manage.rs`. |
| Test fixtures pinned by rev | `ec/crates/plugin/tests/fixtures/native-lanes-probe/Cargo.toml`, `ec/crates/ui-egui/tests/fixtures/modal-key-probe/Cargo.toml` | pin rev |
| Lock file | `ec/Cargo.lock` | `wip/integrate` did not touch it (2357775b8 changes 3 files) |
| `Plugin::call` reply types need `'static` | call sites in `effects.rs:108`, `panels.rs:416-430` | from BUGS EA-19, not re-checked here |

Behaviour that changes without a compile error:
- Atomic render. On error or cancel `pixels` is now left exactly as it was (`cx/crates/plugin-host/src/plugin.rs`
  doc comment on `render` and `run_passes`). EffectCraft's error path in `effects.rs:561-603` assumed a cropped or
  half-written buffer. Inferred: it still works, but its golden tests must be rerun.
- Load validation now refuses a plugin whose `plugin.json` asks for a lower API than its SDK
  (`cx/crates/plugin-host/src/plugin.rs` `validate`, "set \"api\": {built}"). `effective_api()` is `api.max(1)`
  (`cx/crates/plugin-sdk/src/manifest.rs:248-250`). None of the 13 reference plugins' `plugin.json` has an `"api"`
  field (checked each). Once they are rebuilt on the kit SDK (F4), every one fails to load until it says
  `"api": 2`. This is the same fault as T-1.
- Popup default and preset checks are stricter at load (`cx/crates/plugin-sdk/src/typed.rs:224-258`).
- Runtime host calls with defaults. `mask_coverage`, `doc_read` and `doc_edit` default to "none" or "no document API".
  So EffectCraft compiles without them, and plugins that use them fail at runtime (the AppCap problem, ROADMAP §1.5).

### 1.5 Size and risk of the move

Estimate (inferred from the files above, not measured):
- Compile fixes: about 50 lines.
- Lifecycle: `manage.rs` falls from 1,177 non-test lines to about 300. The rest is the session-facing half:
  `run`, `press`, tasks, `install_shared` wiring and the `AppAdapter` impl.
- Forward: about 250 lines leave `panels.rs`.
- GPU: about 1,550 lines of Rust and WGSL leave `gpu/src`, about 170 lines leave `context.rs`, and about 180 lines
  of mirror and mapping code leave `effects/src/dynamic.rs` and `effects.rs`. In their place come a `Recorder` for
  `Enc` (about 60 lines, D-ARCH §2.4) and about 100 lines of wiring.
- Net: about 3,000 non-test lines deleted. The EffectCraft branch is L, matching ROADMAP F3.

Riskiest parts, in order:
1. **GPU executor swap.** This is the largest surface. It touches Metal and lavapipe behaviour, loop guards and
   draw passes. EG-1 (the WGSL literal) is fixed in both copies (`plugin_kernels.wgsl:464`). The proof is the
   429-line `ec/crates/gpu/src/tests/plugin.rs` and `ec/crates/plugin/tests/it/gpu.rs` (514 lines), which must pass
   against the kit executor before the old files go.
2. **Store migration order.** EffectCraft's `manage.rs` carries the ST-1 fixes (`ec` d76b6109a, 493ab1e2c). The
   kit's `lifecycle/migrate.rs` gets them only with `wip/store-import` (2ea6554, fad16ec). Adopting `Lifecycle`
   before that merge brings back the "corrupt store read as empty and retired" bug (S1).
3. **Tests without a kit twin.** Six `manage.rs` unit tests have no kit counterpart in
   `cx@store-import:crates/plugin-host/tests/it/lifecycle.rs`. Four of them are behaviours:
   - `migration_cannot_replace_a_shared_consent_committed_after_opening_the_registry`
   - `migration_does_not_transfer_consent_to_a_changed_shared_bundle`
   - `a_problem_report_goes_to_the_issues_of_the_plugins_source_repository`
   - `a_private_suite_is_used_unless_the_extensions_folder_is_set`

   The other two are renamed equivalents. RULES 2 and 17 require the four to be ported, not dropped.
4. **Forward threading.** The waker must also call `AppQueue::notify` (RT-19). The gesture admit check moves into
   the closure (EA-12). `plugin.run` gets a deadline (EA-8). A regression shows as a frozen panel, not a failed
   test, so it needs the windowed check.
5. **Upstream drift.** Merging `upstream/main` into `plugins` today conflicts in four files:
   `crates/effects/src/lib.rs`, `crates/engine/src/lib.rs`, `crates/render/src/pipeline.rs` and
   `crates/ui-egui/src/frames/tests.rs`. `pipeline.rs` is also where `wip/correct`'s WIP and D-PERF P6 edit
   (:990-:1023).

---

## 2. The wip branches

Textual conflicts are against kit `plugins` 8420bd8 (or EffectCraft `plugins` b4db6c323). Hunk counts come from
the `merge-tree` result tree.

| Branch | Commits ahead / behind | Last commit WIP? | Files | Textual conflicts with `plugins` | Semantic breaks and duplicates | Verdict |
|---|---|---|---|---|---|---|
| kit `store-import` | 4 / 14 | no (0a69879 merge) | 13 files, +398/-211, ext-store, lifecycle, tests | none | Changes `Registry::open`/`for_app` signatures (4727b33). Duplicates EffectCraft's `readable()`/migration fixes (`ec/crates/plugin/src/manage.rs:907-956`), which then go. Does not fix T-1 (`probe_bundle` still writes no `"api"`, `cx@store-import:crates/plugin-host/tests/it/lifecycle.rs`). | **Finish then merge** first: add `"api": 2` to `probe_bundle` (`cx/crates/plugin-host/tests/it/lifecycle.rs:99`) in the same landing (F1). |
| kit `ae-cx` | 2 / 43 | no | 9 files, +266/-7 | `plugin-host/src/testing.rs` 1 hunk (9 lines), `tests/it/main.rs` 1 hunk (5 lines) | Adds 7 `RenderCx` fields, `HostCall::Cancelled`, `ParamsAt.comp_time`. Breaks EffectCraft's `RenderCx` literal (`effects.rs:338`). The fields move again under S-WIRE (D-SUITE §2.2 `RasterCx`/`MotionCx`). | **Merge as is** with C1e carried in EffectCraft (RULES 23), first unit after F7. |
| kit `ae-choices` | 2 / 63 | no | 8 files, +415/-74 | `plugin-sdk/src/lib.rs` (5 lines), `typed.rs` (14 lines) | Removes `ParamKind::Popup`. Kit `plugins` added Popup uses since its base a094990: `words.rs:122` (localised options), `typed.rs:229,249` (k/runtime checks), `plugin-host/tests/it/caps.rs:198,256`. EffectCraft maps Popup at `effects.rs:168,203,220`, `data_only.rs:64`. 22 `popup(` calls in `ec/plugins`. | **Finish then merge** inside the API 3 landing (P1 + S-WIRE), with P1e's saved-index migration. Not before F7. |
| kit `ae-invoke` | 2 / 14 | no | 15 files, +516/-70 | `tests/it/main.rs` 1 hunk (10 lines) | `CompId`, `LayerId`, `Ref`, `PropRef`, `PropPath`, `PropSeg`, `KeyRef` copied from `doc.rs` (`cx@ae-invoke:crates/plugin-sdk/src/invoke.rs:31-74` vs `cx/crates/plugin-sdk/src/doc.rs:12-86,318`). `Ref` differs (`Made { made }` vs `doc.rs` `Made<T>`). `CommandFn` gains `&Invoke` and breaks every `.command(.., \|\| ..)` (SDK-6). `Invoke` is comp-shaped (`comp`, `layers`, `keys`). | **Cherry-pick parts.** Keep `idle.rs` (events and timers without a panel) and `Trigger`. Rewrite `Invoke`'s target fields on DOC-CORE node refs. Land with I1e after S-DOC. |
| kit `caps2` | 6 / 27 | no | 9 files, +547/-32 | `plugin-host/src/plugin.rs` 1 hunk (90 lines) | Five fixes present (11047f7, beb6850). The doc was corrected (b72d5f0). EffectCraft side (D-UI U10) not started (SDK-11). | **Finish then merge** in Phase 3 (S1), with U10. |
| kit `ui-widgets` | 5 / 49 | no | 11 files, +874/-72 | `plugin-host/src/testing.rs` (22 lines), `plugin-ui/src/tests.rs` (117 lines) | `next_id` fix for UI-9 unverified. New widgets need EffectCraft painter wiring. | **Finish then merge** with the D-UI lane (U3), after F7. |
| kit `map` | 6 / 11 | **yes** (784d03c) | 15 files, +883/-22 | `plugin-sdk/src/lib.rs` 2 hunks, `wire.rs` 1 hunk | 784d03c adds `mod map;` to `cx@map:crates/plugin-wgpu/tests/it/main.rs` but the branch has no `tests/it/map.rs` (`git ls-tree` lists only `main.rs`). Inferred: the plugin-wgpu tests do not compile. GPU lowering is in b22699a (`kernels/gpu.rs:237,367-398`). | **Cherry-pick parts.** Keep caf6e43..b22699a, drop 784d03c, write the CPU-vs-GPU Map test, and land in Phase 2 with EG-3's proof. |
| kit `native` | 14 / 14 | no | 19 files, +1,470/-218 | `tests/it/main.rs` 1 hunk (63 lines) | 14 commits, not reviewed (RT-9..RT-12). | **Finish then merge** (review, then the D-PERF 1.2x bench) or **drop** per D-PERF decision 2. Phase 2. |
| kit `catalogue-tool` | 152 / 221 | no | 569 files, on the old `ext-cli` crate | conflicts across `ext-core`, `ext-store`, `ext-manager`, `Cargo.toml` | Branch of the OLD layout. Only 68091d8 matters. | **Cherry-pick** the keyless `verify` half of 68091d8 into `cx/crates/cli` (F0). **Drop** the rest. Resign is deferred. |
| ec `integrate` | 5 / 0 | **yes** (2357775b8) | pin bump only (3 files), plus 3 commits merged from `correct` | none (fast-forward of `plugins`) | Pins 6201ea9 on the OLD URL `craft-extensions-plugin-beta`, no `Cargo.lock` change, no code changes. | **Drop** 2357775b8. Restart the pin move as F3a (§7). Take the three `correct` commits from `correct`. |
| ec `correct` | 6 / 29 | **yes** (e199851c2) | 25 files, +451/-84 | none with `plugins`, none with `integrate`. Against `upstream/main` only the same 4 files as `plugins`. | a45e7197c (export hooks everywhere), 36d63e68b (read-only hook host), 932c451cd (`project_json` for autosave and copies), 078a74d56 (no undo on store upgrade) look finished. e199851c2 (decline memory) edits `gpu/src/fx_plugin.rs`, which F3 deletes, and `render/src/pipeline.rs:1011-1023` (D-PERF P6 area). | **Merge** the four finished commits as F5a before the pin move. **Redo** e199851c2 on the kit executor in F3d. |

What `wip/correct` already provides that the roadmap lists as future work:
- The single export choke point that ROADMAP X1 asks for. `ec@correct:crates/engine/src/output_guard.rs:537`
  `write_output` asks plugins before every guarded write, and AEP, Blender, Lottie, templates and Collect Files go
  through it (a45e7197c).
- Half of H1e. `ec@correct:crates/plugin/src/hooks.rs:14-72` `ReadHost` gives hooks a read-only document and
  refuses writes, tested by `a_hook_reads_the_project_and_cannot_change_it`.

Merge order:
1. kit: `store-import` + T-1 fix (F1).
2. ec: `correct` four commits (F5a). This lane does not depend on step 1.
3. ec: pin move F3a-F3e (§7). This takes in the kit's landed work, not a wip branch.
4. kit + ec: `ae-cx` with C1e.
5. kit + ec: API 3 bundle: `ae-choices` (finished) + S-WIRE + S-HOST + `Reads` + `AppCap`, with P1e.
6. kit + ec: S-DOC then S-DOCe, then `ae-invoke` parts reshaped (I1/I1e).
7. Phase 2: `map` (parts), then `native`.
8. Phase 3: `caps2`, `ui-widgets` (the UI lane can take `ui-widgets` earlier if it has an EffectCraft painter unit beside it).

---

## 3. Deletion targets

Each row says what replaces it and what must pass first.

| Target | Lines | Replaced by | Unit | Proof before delete |
|---|---|---|---|---|
| `ec/crates/plugin/src/manage.rs` `Loaded`, `Inner`, store reconcile, catalogue poll, migration (:24-:131, :142-:956) | about 900 of 1,177 non-test | `Lifecycle<Ec>` (`cx/crates/plugin-host/src/lifecycle.rs`) | F3b | the kit lifecycle suite after store-import; the 4 tests listed in §1.5 ported to the kit; `ec/crates/plugin/tests/it/trust.rs` green |
| `ec/crates/plugin/src/panels.rs` `FORWARDED`, `serve_one`, `wait_for_work`, `run_now` (:20-:86), lanes and workers (:435-:469), generic merge rules (:784-:808) | about 250 | `cx/crates/plugin-host/src/forward.rs` | F3c | `ec/crates/plugin/tests/it/panels.rs` (712 lines) green; new `a_headless_plugin_run_returns_at_its_deadline` |
| `ec/crates/gpu/src/fx_plugin.rs` | 226 | `craft_plugin_wgpu::PluginGpu::run` | F3d | `ec/crates/gpu/src/tests/plugin.rs` cases rehosted on the kit executor |
| `ec/crates/gpu/src/plugin_draw.rs` | 513 | `cx/crates/plugin-wgpu/src/draw.rs` (548) | F3d | draw-pass tests, `warming_up_leaves_the_buffers_of_a_live_render_alone` |
| `ec/crates/gpu/src/guard.rs` | 272 | `cx/crates/plugin-wgpu/src/guard.rs` (276) | F3d | `a_loop_that_never_ends_stops_at_the_cap_then_its_shader_is_turned_off_and_reported` |
| `ec/crates/gpu/src/shaders/plugin.wgsl`, `plugin_kernels.wgsl` | 70 + 473 | `cx/crates/plugin-wgpu/src/shaders/` (identical `plugin_kernels.wgsl`) | F3d | GPU goldens; Metal run of a host-kernel plugin (EG-1 regression) |
| `ec/crates/gpu/src/context.rs` plugin caches (:44-:46, :130, :154-:160, :747-:748, :1589-:1730) | about 170 | `PluginGpu` caches | F3d | `plugin_reports` behaviour moves to `PluginGpu::reports` (`cx/crates/plugin-wgpu/src/lib.rs:202`) |
| `ec/crates/effects/src/dynamic.rs` `GpuProgram`, `GpuPass`, `GpuDraw`, `GpuBlend`, `GpuCull`, `GpuSlot`, `GpuBytes`, `GpuPicture` (:32-:106) | about 75 | `craft_plugin_host::kernels::GpuProgram` and the SDK's `Blend`/`Cull` | F3d | compile plus `ec/crates/effects/src/dynamic/tests.rs` |
| `ec/crates/plugin/src/effects.rs` `planned` (:614-:718) | about 105 | `GpuProgram::from_layout` (`cx/crates/plugin-host/src/kernels/program.rs:78`) | F3d | `plugins_are_told_the_padding_the_app_applies_on_the_cpu_and_the_gpu` (`ec/crates/plugin/tests/it/gpu.rs`) |
| `ec/crates/ui-egui/src/panels/plugin_store.rs` job thread (:26-:70) and the launcher copy | about 80 of 271 | `ext-manager::Runner` (D-UI U12, not written) | U12 | U12's `a_job_finished_on_the_thread_is_applied_by_the_next_advance_and_wakes_once`; plugin_store kittests |
| `ec/xtask/src/plugin/{mod,new,check,look,dev}.rs` | 1,587 | `craft-ext new/check/render/bench/dev` | F6 | `craft-ext check` on all 13; `xtask plugin` becomes a 3-line call or goes |
| `ec/xtask/src/kit_rev.rs` | 294 | `craft-ext pin --check` | F2 | `craft-ext pin --check ec` fails on a branch pin and on the old URL |
| `ec/xtask/templates/*` (incl. the TOML that trips CLI-7) | about 440 | `craft-ext new` templates | F6 | `craft-ext new` output builds |
| `ec/plugins/*.sh`, `*.py`, `plugins/{curves,glide,pulse}/verify.sh`, `plugins/retro/bench.sh` | 1,111 (15 files) | Rust in `craft-ext` or `ec/xtask` (RULES 11) | F6, F7 | each script's check reproduced by a named Rust test; CI steps that call `e2e.sh`, `goldens.sh`, `relock-checks.py` replaced (TP-3) |
| `ec/packaging/helper.sh`, `packaging/linux/nightly-arch-cli-launch.sh` | 15 | Rust packaging step | F7 | packaged CLI finds its helper (HLP-2) |
| Reference plugins' 25 pins to craft-libs-plugin-beta 9b93c99 (14 `craft-plugin`, 11 `craft-plugin-host`, in `ec/plugins/*/Cargo.toml` and `*/check/Cargo.toml`) | 25 lines + 13 lock files | the kit rev EffectCraft pins | F4 | `craft-ext pin --check effectcraft` covers `plugins/*`; each plugin's own tests |
| `ec/docs/plugin-*.md`, `docs/plugin-build/*` | about 5,300 | `cx/docs/authors/` plus a one-paragraph pointer | F6 | links resolve; EU-6 dead links gone |
| `ec/.github/workflows/pluginkit.yml` kit job (:174-:179) | about 20 | `craft-ext pin --check` job | F0b | a push to `plugins` runs targeted jobs (TP-1, TP-9) |

The craft-libs 9b93c99 SDK is not the kit SDK. `wire.rs` differs by 468 changed lines against `cx/` head, and the kit has four
files it lacks (`doc.rs`, `mask.rs`, `saved.rs`, `words.rs`). F4 therefore has compile breaks in the plugins:
- the `MaskPath` literal in `ec/plugins/ember/tests/host.rs:16`;
- the `AudioRequest` literal in `ec/plugins/pulse/src/analyse.rs:48`, which lacks `comp`
  (`cx/crates/plugin-sdk/src/wire.rs:1527`);
- the missing `"api": 2` in every plugin's `plugin.json` (§1.4).

Not a deletion target: `ec/crates/plugin/src/gate.rs` and `gate/census.tsv`. They are EffectCraft's command access
table and stay as adapter data until S-ADAPT gives the shape a home (§6 good parts).

---

## 4. Gaps to "great"

### 4.1 Correctness

| Gap | Evidence | Belongs to | In-app or test proof |
|---|---|---|---|
| Export hooks skipped by Lottie, AEP, Blender, templates, Collect Files, XML copy, frame saves | 5 call sites on `ec/` (`cmd/comp_more.rs:279`, `cmd/frame_export.rs:214`, `cmd/render_queue.rs:860`, `cmd/timeline.rs:214`, `render_queue.rs:671`) | EA-1, F5a (`ec@correct` a45e7197c) | `an_export_veto_refuses_every_writer` (`ec@correct:crates/engine/src/tests/export_overwrite.rs`). In app: a vetoing test plugin refuses File ▸ Export ▸ Lottie and Collect Files with its name, and no file appears. |
| Hooks get an empty host | `ec/crates/plugin/src/hooks.rs:8` `impl Host for Asked {}` | EA-2, F5a (36d63e68b), finishes in H1e | `a_hook_reads_the_project_and_cannot_change_it` |
| Autosave and copies skip plugin refs | `ec/crates/engine/src/settings/session_settings.rs` writes the project directly | EA-3, F5a (932c451cd) | `a_recovered_autosave_and_every_project_copy_name_their_missing_plugin`. In app: apply Lumen Glow, wait for autosave, uninstall, force quit, recover. The placeholder names Lumen Glow. |
| Store poll leaves an undo step and dirty flag | `ec/crates/plugin/src/manage.rs:563` | EA-4, F5a (078a74d56) | `a_plugin_that_restarts_with_new_params_upgrades_its_effects_without_an_undo_step`. In app: replace an installed plugin on disk. Edit ▸ Undo shows no "Update Plug-in Effects" and the title stays clean. |
| GPU decline re-renders every frame on CPU, shown as a permanent error | `ec/crates/gpu/src/effects.rs:13-18`, `effects.rs:594` | EA-5, F3d (port of e199851c2) | `an_instance_the_gpu_declined_renders_on_the_cpu_until_its_params_change` rehosted; gpu_bench case "declining plugin, frame 2" has 0 uploads |
| GPU eligibility probed once at default params 256x256; sticky `mark_gpu_planned` | `ec/crates/plugin/src/effects.rs:21,94,104-110` | EA-6, PERF-P6 (D-PERF §2.7) | P6's `a_decline_at_step_two_of_four_records_steps_zero_and_one_once` |
| A failing `Layout` is swallowed | `ec/crates/plugin/src/effects.rs:528` `unwrap_or_default` (EA-7) | EA-7. **New**: fold into F3d, where `from_layout` replaces `planned`. | new `a_failing_layout_is_the_effects_error_and_in_its_log` |
| Headless `plugin.run` blocks up to 60 s; `wait_for_tasks` polls every 2 ms | `ec/crates/plugin/src/panels.rs:73-85`, `manage.rs:1095-1104` | EA-8, F3c (`forward::run_blocking`) | `a_headless_plugin_run_returns_at_its_deadline` |
| `Plugin::open` under the global mutex; second `install()` a no-op | `ec/crates/plugin/src/manage.rs:805` | EA-9, EA-10, F3b | kit `a_second_lifecycle_in_one_process_is_independent`; T-5 (EffectCraft suite on nextest) |
| One command can leave two undo steps | `ec/crates/plugin/src/panels.rs:198` `Gesture::admits` | EA-12, F3c | `a_command_that_edits_twice_is_one_undo_step` (new). In app: Pin tool drag then Edit ▸ Undo once restores the layer. |
| `stamp_folders` stops at 256 files | `ec/crates/plugin/src/effects.rs:22,133` | EA-13. **New** unit F5b. | `a_data_file_past_the_256th_changes_the_stamp` |
| Overlay context at scale 1 | `ec/crates/plugin/src/viewer.rs:72-80` | EA-14, D-UI U6 | `an_overlay_handle_at_half_preview_resolution_lands_where_the_render_draws_it`. In app: Halo handle at 50 % preview sits on the flare. |
| Saved refs never record a digest | `ec/crates/engine/src/plugin_refs.rs:30` (EA-15) | EA-15. **New**: fold into F5b. | `a_project_from_another_build_of_the_same_version_says_so` |
| Dependent-layer cache keys omit the sampled plugin revision | EA-20 (unverified) | `Reads` set, ROADMAP §1.4 (API 3) | `a_declared_read_changes_the_cache_key` (D-SUITE §2.5 conformance) |
| Reply rule not answered by the app | §1.2 | UI-1 in the app, D-UI U1-EC | `typed_text_in_a_plugin_panel_survives_a_slow_reply_that_echoes_older_text` |
| Panel opens without its state | UI-5 | D-UI U4 | `a_panel_opened_with_a_layer_selected_draws_that_selection_in_its_second_call_and_makes_no_third` |
| Reference plugin bugs | RP-1 Time Warp integral (`ec/plugins/timewarp/src/lib.rs:25`), RP-2 Pulse 3 undo steps, RP-3 Glide, RP-5 Forge, RP-6 Curves, RP-7 Tracker by name, RP-8 Cookbook | F4 for RP-7, RP-8. C1e for RP-1. S-DOCe for RP-2, RP-3, RP-6. RP-5 in F4. | each plugin's own test plus the RP id's relation |
| Unverified EA-11, EA-16, EA-21..EA-24, EA-27 | BUGS | F7 windowed pass | listed in Open questions |

### 4.2 Capability (D-AE units, then AE-PLUGINS §3 ranks)

| Gap | Rank | Unit | In-app proof |
|---|---|---|---|
| Document edits: one `DocEdit` = one undo step | 1 (18 entries) | S-DOC + S-DOCe (replaces D1e) | rig assistant creates bones and nulls, and one Edit ▸ Undo removes them all |
| Masks with tangents, mode, feather; host coverage | 2 (11) | M1e (kit M1 at head) | Plasma Beam follows a Bézier mask in the viewer; `plugin_mask_coverage_equals_the_layer_mask_cut` |
| Invocation context, events and timers without a panel | 4 (9) | I1 + I1e (after S-DOC, §2) | right-click a layer ▸ plugin command acts on that layer; `a_context_menu_command_gets_the_right_clicked_layer` |
| Time and layer reads: seed, shutter, span, stretched-time `Cx::at` | 5 (8) | C1 + C1e | Time Warp on a 200 % layer matches the built-in timewarp; `cx_at_on_a_200_percent_layer_reads_twice_the_comp_time` |
| Render dependencies declared and keyed | none (structural) | ROADMAP §1.4 `Reads` at API 3 | edit a layer a plugin samples; the dependent frame re-renders, and an unrelated edit leaves it cached |
| Named outputs, track mattes | 7 | O1 + O1e (`ec/crates/render/src/layers.rs:366`) | keyer matte drives a track matte |
| Project data beyond 4 MiB | 8 | B1 + B1e (`ec/crates/project/src/plugin_data.rs:6` `Vec<u8>`) | Tracker stores a 10,000-frame track |
| Choice by id, int, hidden | 9 | P1 + P1e (API 3) | reorder a choice in a plugin update; the saved project keeps its pick |
| Transitions, audio effects, import/export, supervision, ML, glyphs, geometry, render-time audio | 6, 10-18 | T1, A1, X1, S1, N-ML, N-GLY, N-GEO, N-ARND | per ROADMAP §5-§7 |

### 4.3 Performance

| Gap | Evidence | Unit | Proof |
|---|---|---|---|
| No recorded plugin-versus-built-in benchmark | `ec/plugins/bench-app.sh` compares Lumen Glow with a 5-effect built-in stack (rows c, d, e), but no result is recorded. `docs/plugin-build/speed.md` has plugin-only numbers. The script is shell (RULES 11). | F7 plus **new** F7b: port `bench-app.sh` into `ec/xtask/src/bench.rs` (upstream's render bench, which already writes `results.jsonl`) as `xtask bench --plugins` | table in STATUS: Lumen Glow vs `ec.stylize.glow`, CPU and GPU, 1080p, median of 7 |
| CPU-only plugin in a GPU comp adds 4.5-5.9 ms; decline prefix is O(j²) | EG-2, EG-3 | PERF-P1/P2 (`wip/map` parts), PERF-P6 | gpu_bench "GPU → CPU plugin → GPU" has one readback and one upload |
| Fresh 60 s budget per band and pass; uneven bands | RT-4, RT-14 | PERF-P5, P7, P8 | `one_render_has_one_deadline` |
| Native helper about 10x slower than wasm | RT-9 | K3 (`wip/native`) | Retro CRT native ≤ 1.2x wasm |
| New uniform buffer per dispatch | EG-4 | PERF-P10 | gpu_bench allocation counter |

### 4.4 UI (D-UI)

| Gap | Unit |
|---|---|
| Reply rule in the app | U1-EC |
| Open with state | U4 |
| Overlay scale | U6 |
| Theme sizes; delete `plugin_view.rs` helpers (net -100 lines) | U7 |
| Keyboard into plugin panels and forms, floating panels (EU-1) | U9 |
| Supervision and value text | U10 with `caps2` |
| Shared manager runner (LA-5) | U12 |
| New widgets, hover off by default (UI-6..UI-8) | U3 with `ui-widgets` |
| Plugin menu labels untranslated, missing "Save preset…" prompt (EU-2) | **new** U14 (EffectCraft, S). In app: German UI shows translated plugin menu labels, and Save preset asks for a name. |

### 4.5 Author experience

| Gap | Evidence | Unit |
|---|---|---|
| Two toolchains | `ec/xtask/src/plugin/*` vs `cx/crates/cli` (CLI-3) | F6 |
| `craft-ext pin` and `new` name the OLD repo | `cx/crates/cli/src/pin.rs:6` `KIT_URL`, `cx/crates/cli/src/new.rs:20` `branch = "kit"` (TP-10, CLI-1) | F2 |
| Reference plugins on another SDK | 25 pins (RP-9) | F4 |
| Hand-rolled helpers in reference plugins | RP-11 | after F4, an SDK helpers unit (**new** F4b: parity harness and defaults helper in `craft_plugin::testing`), proof: three parity harnesses deleted |
| `check` fixtures too thin | CLI-4 | F6 |
| Load traps for builder mistakes, silent misspelt ids | SDK-12, SDK-13 | **new** F6b, proof `a_misspelt_param_id_is_a_check_error` |
| CI does not run on `plugins` | TP-1, TP-9 | F0b |

---

## 5. Interplay with D-SUITE decisions 1 and 2

What EffectCraft depends on today:
- **`doc.rs`: nothing.** `doc.rs` was added after df49f49 (`cx/crates/plugin-sdk/src/doc.rs`, +640 in the
  df49f49..plugins diff). EffectCraft has no `doc_read` or `doc_edit`. At kit head, the only `doc` types that reach
  EffectCraft are `AudioRequest.comp: Option<doc::CompId>` (`cx/crates/plugin-sdk/src/wire.rs:1527`) and the
  `HostCall::DocRead/DocEdit` arms (:1666), which the kit answers through `Host` defaults.
- **The wire: a fair amount, all mechanical.** EffectCraft builds or matches `Call::*` in 33 places
  (`ec/crates/plugin/src/effects.rs` 3, `panels.rs` 27, `viewer.rs` 3). It builds `RenderCx` in 3 places
  (`effects.rs:107,338`, `viewer.rs:72`). It implements `craft_plugin_host::Host` five times: `Quiet`
  (`effects.rs:102`), `RenderHost` (:374), `SessionHost` (`gate.rs:297`), `Asked` (`hooks.rs:8`) and `Remote`
  (`panels.rs:281`). It also implements `craft_plugin_ui::Host` once (`ui-egui/src/panels/plugin_view.rs:743`).
  It matches `ParamKind` in `effects.rs:152-243` and `data_only.rs:64`.

What the decisions save or cost EffectCraft:
- **Decision 1 saves one L unit of EffectCraft work and five plugin ports.** Without it, EffectCraft writes D1e. That
  is a `doc.rs` adapter answering `DocRead` from `comp.info` (`ec/crates/engine/src/cmd/query.rs:215`), `layer.tree`
  (:158), `keys.info` (`cmd/anim.rs:625`) and `markers.list` (`cmd/markers.rs:82`), and lowering `DocEdit` to
  `engine.batch` (`cmd/batch.rs:66`). Pulse, Glide, Curves presets, Cookbook Pin and Tracker would then be ported
  onto it, and all of that would be redone as S-DOCe.
- **What D1e would have reused is still reused.** S-DOCe's schema table calls the same commands, and
  `engine.batch` already gives one undo step with rollback and `$n.field` step references (`cmd/batch.rs:14-66`).
  That is the lowering DOC-CORE's `Ref::Made` needs.
- **Cost of decision 1.** DOC-EC (rank 1, 18 entries) waits for S-WIRE (L), S-HOST (M) and S-DOC (L) in the kit.
  The kit's own D1 harness (`cx/crates/plugin-host/src/testing/doc.rs`, 369 lines, and `tests/it/doc.rs`, 207
  lines) is rewritten as the `motion` wrapper's tests. D-SUITE §2.4 does not count that.
- **Decision 2 costs EffectCraft one mechanical pass.** That pass covers the 33 `Call` sites, the 3 `RenderCx`
  sites, the 6 host impls and the `ParamKind` mapping (about 150-250 changed lines, inferred). It also costs one
  rebuild of the 13 plugins. Doing it once, with `Choice` and `Reads`, is cheaper than two breaks.
- **Interplay with `ae-invoke`.** D-SUITE §2.2 puts `Command(Invoke)` in `CoreCall`. But `Invoke` on the branch
  carries `comp: Option<CompId>`, `layers: Vec<LayerId>` and `keys: Vec<KeyRef>`
  (`cx@ae-invoke:crates/plugin-sdk/src/invoke.rs:8-15`). That is motion-family data. It must carry DOC-CORE
  selection (`NodeRef`s) before it can be core. Otherwise the second app inherits comp ids in its command context.

Order relative to the pin move: **after.** Reasons:
1. The pin move needs nothing from either decision. `Host` defaults let EffectCraft compile on kit head without
   answering the document API (§1.4).
2. LESSONS "prove in the app first, then add capabilities" and ROADMAP §14's scope rule both put F7 (13 plugins
   proven in the app) before any new capability.
3. Doing S-WIRE first would make F3 wait on an L kit unit, which repeats the 11-28 failure of kit work landing
   while EffectCraft stayed behind (LESSONS).
4. Moving the pin first costs little rework. API 3 touches the same 33 + 3 + 6 sites whether they sit on df49f49 or
   head, and F3 deletes the GPU and lifecycle code API 3 would otherwise also have to touch.

So: F1-F7 on API 2, then C1/C1e, then M1e (it uses landed M1 and survives S-WIRE as a type move), then the API 3
bundle, then S-DOC/S-DOCe, then I1. That matches ROADMAP Phase 1, except that M1e moves earlier and D1e is never
written.

---

## 6. App-side capabilities EffectCraft must expose

Columns follow the common brief. Proof is what must pass before the old path is removed or the unit is called done.

| Capability | EffectCraft seam (`ec/`) | State | Author gets | Kit contract | Adapter work | Replacement proof |
|---|---|---|---|---|---|---|
| Commands and menus | `crates/engine/src/cmd.rs:107` `CommandSpec`. Plugin row `cmd/plugin.rs:51-93` via `Session.plugin_commands` (`engine/src/lib.rs:217`). `menus.rs:174,241` `plugin_items`. `ui-egui/src/menus/plugin_commands.rs` | wired | menu, context menu, shortcut, palette entries | `Contributions.commands`; `Invoke` missing | I1e fills `Invoke` | `a_context_menu_command_gets_the_right_clicked_layer` |
| Command access | `crates/plugin/src/gate.rs:16-68`, `gate/census.tsv` (463 decisions), `every_command_in_an_allowed_family_has_a_recorded_decision` (`gate.rs:509`) | wired | `host::command` under `document.write`/`files.*` | `Host::access`; D-SUITE `AccessTable` | move to S-ADAPT shape | census test passes on the adapter kit |
| Undo grouping | `engine/src/session/edit.rs:10` `Session::edit`; `cmd/batch.rs:66` atomic batch | wired for commands | one step per command or batch | `DocEdit` (missing in EffectCraft) | S-DOCe lowers to `engine.batch` | `a_doc_edit_is_one_undo_step`, `a_failing_step_rolls_back_and_leaves_no_layer` |
| Document reads | `cmd/query.rs:158,215`, `cmd/anim.rs:625`, `cmd/markers.rs:82` | via `HostCall::Command` only | JSON replies, untyped | DOC-CORE `DocRead` | schema table | `schema_round_trips_get_after_set_for_every_writable_prop` |
| Plugin data | `project/src/lib.rs:83`, `layer.rs:665`, `plugin_data.rs:6` | wired, `Vec<u8>`, deep-cloned | project and layer data, 4 MiB cap | `Place`; D-SUITE `DataBag` | B1e `Arc<[u8]>` | Tracker 10,000-frame track saves and reopens |
| Saved plugin references | `project/src/lib.rs:81` `plugin_refs`, `engine/src/plugin_refs.rs:68-118` | wired, no digest (EA-15) | missing-plugin placeholders | none in the kit (**gap**: every app needs it) | move the pattern into S-ADAPT | `a_recovered_autosave_and_every_project_copy_name_their_missing_plugin` |
| Effect registry | `effects/src/dynamic.rs:215` `register`, `:167` `static REGISTRY`; `plugin/src/effects.rs:31` | wired | effects in the browser and stack | `EffectRegistry` (`cx/crates/plugin-host/src/app.rs`) | none | existing `tests/it/render.rs` |
| Render-time reads | `plugin/src/effects.rs:374-470` (`layer`, `source`, `masks`, `aux`, `params_at`, `scene`, `scene_at`, `placement`, `data`) | wired; `mask_coverage` and new `RenderCx` fields missing | other layers, frames, 3D, camera, lights | `Host`, `RenderCx` (`cx/crates/plugin-sdk/src/wire.rs:726`) | C1e, M1e | C1 and M1e tests in §4.2 |
| Masks | `render/src/masks.rs:274` `shapes`, `:300` `apply`; flattened at `plugin/src/effects.rs:403-412` | partial | polyline only | `MaskPath`, `Host::mask_coverage` | M1e | `plugin_mask_coverage_equals_the_layer_mask_cut` |
| GPU execution | `gpu/src/fx_plugin.rs:12`, `context.rs:1589-1730` | wired on the EffectCraft copy | WGSL passes, draws, host kernels | `craft-plugin-wgpu` | F3d `Recorder` for `Enc` | §3 GPU rows |
| Named outputs, track mattes | `render/src/layers.rs:366,475,512` | missing | none | O1 | O1e | keyer matte as track matte |
| Transitions | built-ins in `effects/src/transition.rs:500` | missing for plugins | none | T1 | T1e | wipe pack in the browser, skipped at 0 % |
| Audio effects | `project/src/layer.rs:191-193` `is_audio_effect` = `ec.audio.` prefix | missing | none | A1 / D-SUITE audio-rt offline | registry dispatch | `plugins/echo` |
| Audio reads | command time `gate.rs:347` `audio`; render time none | partial | samples from commands and tasks | `AudioRequest`; N-ARND | N-ARND keys on `heard_layers` (`project/src/item.rs:154`) | spectrum plugin re-renders on audio change only |
| Export | `ec@correct:crates/engine/src/output_guard.rs:537` `write_output`; job type `export/src/lib.rs:81` | hooks: partial on `plugins`, full on `correct`; exporters missing | `BeforeExport` veto | `HookKind`; X1 `Exporter` | F5a, then X1e | `an_export_veto_refuses_every_writer`; GIF exporter in the render queue |
| Import | `engine/src/cmd/file.rs:457` `file.import` | missing | none | X1 `Importer` | X1e | flipbook importer |
| Panels and dock | `ui-egui/src/dock.rs:59` `Plugin(PanelId)`; `panels/plugin_view.rs:743` `AppHost` | wired; reply rule and open-with-state missing | docked, floating, status bar, tool bar panels | `craft_plugin_ui` | U1-EC, U4 | D-UI tests in §4.4 |
| Viewer tools and overlays | `ui-egui/src/panels/plugin_tools.rs:14`; `plugin/src/viewer.rs:66-185` | wired; scale 1 | tools with pen input, handles | `ToolSpec`, `Call::Overlay/Drag/Tool` | U6 | handle at 50 % preview |
| Tasks | `plugin/src/manage.rs:1106` `start_task`, `:1095` busy poll | wired | background tasks with progress | kit tasks | F3c | `a_headless_plugin_run_returns_at_its_deadline` |
| Hooks | `engine/src/plugin_hooks.rs` (`ec/`), `plugin/src/hooks.rs:8` | partial | before save, before export | `HookKind`; H1 | F5a, H1e | `a_before_export_hook_can_read_the_comp` |
| Presets, LUT data | `engine/src/plugin_presets.rs`, `effects/src/contributed.rs:33` | wired | presets, data-only LUT plugins | `AppAdapter::register_data` (`lifecycle.rs:154-170`) | F3b | `tests/it/data_only.rs` |
| Locale, clipboard, file picker | `plugin/src/locale.rs:12`, `apps/effectcraft/src/plugin_clipboard.rs`, `plugin/src/gate.rs:82` | wired (process statics) | translated text, clipboard, pickers | D-SUITE bridges | S-BRIDGE | conformance |
| Expressions | `crates/expr/src` | missing | none | N-EXPF | `expr.rs` | expression function plugin |
| Text animators, glyphs | `crates/text/src/lib.rs:15` `selectors` | missing | none | N-GLY | `text.rs` | cascade animator |
| Shape operators | `crates/render/src/shapes.rs` | missing | none | N-SHOP | `shapes.rs` | taper operator |
| Persistent simulation cache | `crates/render/src/disk_cache.rs:529` | missing | none | N-SIMP | `persist.rs` | Ember scrub without resimulating |
| Inference | `crates/sam2`, `crates/segment` | missing | none | N-ML | `infer.rs` | AI roto |
| Scripting | `crates/script` | kept as app automation (F8) | scripts can list and run plugin commands, not manage them (`cmd/plugin.rs:18-28`) | none | none | owner decision F8 |

### Good parts of the current EffectCraft adapter

| Part | Where | Verdict | Why |
|---|---|---|---|
| Per-command access census with a test that every allowed family has a recorded decision | `ec/crates/plugin/src/gate/census.tsv`, `gate.rs:509` | **adopt** into S-ADAPT `AccessTable` | It makes "a new command is silently writable by plugins" a test failure. Every app needs that. |
| One guarded writer for every export | `ec@correct:crates/engine/src/output_guard.rs:537-548` | **adopt** as a conformance case ("hooks fire at every registered point") | A choke point is checkable, and five scattered call sites are not (EA-1). |
| Missing-plugin placeholders from saved refs | `ec/crates/engine/src/plugin_refs.rs:68-118` | **adapt** into the adapter kit, with a digest | Every app with saved plugin effects must reopen a project whose plugin is absent (NEXT-WORK, FilmCraft). |
| Atomic batch with step references and rollback | `ec/crates/engine/src/cmd/batch.rs:14-66` | **adopt** as the DOC-CORE lowering pattern | It already has the `Ref::Made` semantics DOC-CORE needs. |
| One undo step per gesture, refused if another edit intervened | `ec/crates/plugin/src/panels.rs:186-233` | **adapt** into the kit `UndoGroup` / forward closure | Correct rule, wrong place (EA-12). |
| Read-only hook host | `ec@correct:crates/plugin/src/hooks.rs:14-72` | **adapt** | Right contract. It clones the session's project per hook (`reader()` :24-:37). A borrow-only reader is cheaper. |
| Topic diff for panel events | `ec/crates/plugin/src/panels.rs:907-970` | **adapt** into U4 | Open-with-state needs exactly this diff. |
| Scripts cannot install or approve plugins | `ec/crates/engine/src/cmd/plugin.rs:6-28` | **adopt** as a core rule | Consent must come from a user. |

What it does badly (do not copy):
- Twelve process statics, among them `PLUGINS` (`manage.rs:805`), `SAFE_MODE` (:814), `FORWARDED`
  (`panels.rs:36`), `CLIPBOARD` (:92), `FILE_PICKER` (`gate.rs:82`), `PENDING` (`forms.rs:25`), `APPLIED`
  (`locale.rs:6`), `REGISTRY`/`SPECS` (`effects/src/dynamic.rs:167,182`) and `STORE` (`contributed.rs:33`). They
  couple tests (EA-10, T-5).
- `&'static EffectSpec` leaked per load (`dynamic.rs:182`, RT-17).
- Mirror types copied field by field from the kit (`dynamic.rs:32-106`, `effects.rs:614-718`).
- Eight parallel per-plugin maps (`manage.rs:142`). The kit's single `PluginStatus` fixes this.
- Sleep polling: `wait_for_tasks` every 2 ms (`manage.rs:1101`), `POLL` 500 µs (`panels.rs:21`).

---

## 7. Proposed sequence

Two lanes, at most three agents (RULES 22). Each unit lands only when the merged tree compiles and its named
checks pass (RULES 7). Each kit change moves the EffectCraft pin in the same landing (RULES 23-24).

| # | Unit (ROADMAP id) | Repo | Size | What | Ends in |
|---|---|---|---|---|---|
| 1 | F1 kit-green | kit | S | Merge `wip/store-import`. Add `"api": 2` to `probe_bundle` (`cx/crates/plugin-host/tests/it/lifecycle.rs:99`). Port the four `manage.rs` tests from §1.5 into `cx/crates/plugin-host/tests/it/lifecycle.rs`. | `cargo nextest run -p craft-plugin-host lifecycle` green; `try_bundles_fails_on_a_malformed_store` |
| 2 | F2 pins (kit half) | kit | S | `KIT_URL` → `plugins-craft-extensions` (`cli/src/pin.rs:6`). `craft-ext new` writes a compile-time rev (`new.rs:20`). The OLD URL fails the check. | `a_craft_libs_url_fails`, new `the_old_beta_url_fails` |
| 3 | F5a correct (finished part) | ec | S | Merge a45e7197c, 36d63e68b, 932c451cd, 078a74d56 from `wip/correct` onto `plugins`. Leave e199851c2 out. | the tests named in §4.1 rows 1-4; in app: autosave recovery names the missing plugin |
| 4 | E0 upstream rejoin | ec | S | Merge `upstream/main` 3137db1ed into `plugins` (RULES 8). Resolve the 4 conflicts. Decide F9 before this. | `cargo check -p effectcraft-render -p effectcraft-engine --all-targets`; targeted render tests |
| 5 | F3a pin + compile | ec | S | Pin all 8 kit crates and 2 fixtures to the F1/F2 rev on the new URL. Update `Cargo.lock`. Fix the breaks in §1.4 (`effects.rs:405`, `plugin_store.rs:35`). Delete `xtask/src/kit_rev.rs` once `craft-ext pin --check` covers EffectCraft. | `craft-ext pin --check effectcraft`; `cargo nextest run -p effectcraft-plugin` (targeted); in app: Lumen Glow renders from a folder install |
| 6 | F3b lifecycle | ec | M | `struct Ec; impl EffectRegistry + AppAdapter for Ec` (`register_data` = `data_only`). `Arc<Lifecycle<Ec>>` owned by the app replaces `static PLUGINS`. `store_command` answers the store half of `plugin.*`. Delete `manage.rs` state and migration. | `ec/crates/plugin/tests/it/trust.rs` green; T-5 (suite on nextest); in app: Window ▸ Plug-ins lists 13, disable then relaunch keeps them off |
| 7 | F3c forward | ec | M | `AppQueue<Session>` plus `Lanes<Request, Reply>` replace `FORWARDED`, workers and merge rules. The waker calls `notify` (RT-19). `plugin.run` uses `run_blocking` with a deadline (EA-8). The gesture check moves into the closure (EA-12). | `tests/it/panels.rs` green; `a_headless_plugin_run_returns_at_its_deadline`; `a_command_that_edits_twice_is_one_undo_step`; in app: Glide panel stays responsive while a held probe command runs |
| 8 | F3d GPU | ec | L | `PluginGpu` in `GpuContext`, `Recorder` for `Enc`, `GpuProgram::from_layout`. Delete the GPU rows in §3. Port e199851c2's decline memory onto `Ran::Declined` (keep it in `dynamic::Registered`; P6 later). Report `Layout` errors (EA-7). | rehosted `gpu/src/tests/plugin.rs`; `an_instance_the_gpu_declined_renders_on_the_cpu_until_its_params_change`; `a_failing_layout_is_the_effects_error_and_in_its_log`; gpu_bench `plugin_passes > 0`; in app on macOS (Metal): Lumen Glow and Retro CRT on the GPU match CPU |
| 9 | F3e UI wiring at the pin | ec | S | U1-EC (`unanswered`) and U6 (overlay scale), since the kit sides are already pinned. | the U1-EC kittest; `an_overlay_handle_at_half_preview_resolution_lands_where_the_render_draws_it` |
| 10 | F4 reference plugins | ec | M | 25 pins → the kit rev. Add `"api": 2` to 13 `plugin.json`. Fix `ember/tests/host.rs:16` and `pulse/src/analyse.rs:48`. Fix RP-5, RP-7, RP-8, RP-10. Rebuild the wasm fixtures. Delete `plugins/relock-checks.py`. | each plugin's tests; `craft-ext pin --check effectcraft` covers `plugins/*` |
| 11 | F6 one toolchain | kit + ec | M | `craft-ext render/bench/dev` from `xtask/src/plugin/{look,dev}.rs`. Richer fixtures (CLI-4). Delete `xtask/src/plugin/*`. Port `e2e.sh`, `goldens.sh` and `verify.sh` to Rust tests. Author docs to `cx/docs/authors/`. | `craft-ext check` on all 13; CI step names updated (TP-3) |
| 12 | F5b small correctness | ec | S | EA-13 stamp limit, EA-15 digest in refs. | `a_data_file_past_the_256th_changes_the_stamp`; `a_project_from_another_build_of_the_same_version_says_so` |
| 13 | F7 + F7b prove | ec | M | Package the 13. Install from local packages in the windowed app. Render each. `xtask bench --plugins` (Rust port of `bench-app.sh`) records plugin vs built-in. Run `windowed-checks.md`. Check EA-11/16/21-24/27. | RULES 21; STATUS table of bench numbers; each unverified EA id marked OPEN or STALE |
| 14 | C1 + C1e | kit + ec | S + S | Merge `wip/ae-cx`. `render_cx` fills 7 fields from `EffectEnv`. `ParamsAt.comp_time`. Fix RP-1. | `cx_at_on_a_200_percent_layer_reads_twice_the_comp_time`; in app: Time Warp on a 200 % layer |
| 15 | M1e | ec | M | `MaskShape` gains tangents, mode, feather, expansion, opacity. `mask_coverage`. `masks()` stops flattening. | `plugin_mask_coverage_equals_the_layer_mask_cut`; in app: Plasma Beam on a Bézier |
| 16 | API 3 bundle | kit + ec | L | P1 (finished `ae-choices` plus the semantic ports in §2) + S-WIRE + S-HOST + `Reads` + `AppCap`. EffectCraft updates the 33 `Call`, 3 `RenderCx` and 6 host sites and migrates popup indices (P1e). All 13 rebuilt. | `a_reordered_choice_keeps_saved_projects`; `a_plugin_needing_a_missing_profile_is_refused_at_install`; `a_declared_read_changes_the_cache_key`; in app: all 13 render after the rebuild |
| 17 | S-DOC + S-DOCe | kit + ec | L + L | DOC-CORE and EffectCraft's schema table over `cmd/query.rs`, `cmd/anim.rs`, `cmd/batch.rs`. Port Pulse, Glide, Curves presets, Cookbook Pin and Tracker (RP-2, RP-3, RP-6). | `a_doc_edit_is_one_undo_step`; in app: Pulse makes null, effect and keys with one undo step |
| 18 | I1 + I1e | kit + ec | M + M | `ae-invoke` parts with `Invoke` on node refs, ids deduplicated (SDK-4). | `a_context_menu_command_gets_the_right_clicked_layer` |
| 19 | S-ADAPT, S-CONF, S-ECADAPT | kit + ec | M + M + M | Census, guarded writer, saved refs and gesture undo move into the adapter kit (§6 good parts). | conformance green for EffectCraft; `craft-ext adapter size` reports the adapter |

Lanes: kit lane 1 → 2 → 11 (kit half) → 14 (kit half) → 16 → 17. EffectCraft lane 3 → 4 → 5 → 6 → 7 → 8 → 9 → 10
→ 12 → 13, then the EffectCraft halves of 14-19. Units 3 and 4 can run while 1 and 2 land. Units 6-8 touch different
files (`manage.rs`, `panels.rs`, `gpu/`) but share `crates/plugin/src/lib.rs`, so run them one after another.
After unit 13, the third agent may take the D-UI lane (U4, U7, U9, U3 with `ui-widgets`).

---

## 8. Where D-SUITE (and STATUS) is wrong or incomplete

1. **D-SUITE F1 and §3 understate the EffectCraft adapter.** It counts the 4.6k lines in `ec/crates/plugin/src`.
   Plugin-only code in `ui-egui`, `gpu`, `engine` and `effects` adds about 4.1k non-test lines, and edits to
   upstream files add about 1.3k (§1.1). The real figure is about 8.7k today and about 5.7k after F3. S-ECADAPT's
   "adapter ≤ 4k" needs U7 and S-ADAPT as well, and a stated rule for what counts.
2. **D-SUITE §2.2 puts `Command(Invoke)` in the core, but the written `Invoke` is motion-shaped**
   (`cx@ae-invoke:crates/plugin-sdk/src/invoke.rs:8-15`). Its targets must become DOC-CORE node refs. Likewise
   `AudioRequest.comp: Option<doc::CompId>` (`cx/crates/plugin-sdk/src/wire.rs:1527`) already puts a motion id into
   a call S-WIRE would treat as shared.
3. **D-SUITE §2.4 misses the kit's D1 test harness.** `cx/crates/plugin-host/src/testing/doc.rs` (369 lines) and
   `tests/it/doc.rs` (207) are rewritten too. Decision 1 still holds.
4. **D-SUITE §2.5 has no home for saved plugin references.** EffectCraft's `plugin_refs.rs` is needed by every app
   that saves plugin effects. It belongs in the adapter kit next to `DataBag`.
5. **D-SUITE does not say when decisions 1 and 2 happen relative to the pin move.** They should come after F7
   (§5). As written, ROADMAP Phase 1 starts "as soon as Phase 0 has EffectCraft on kit head", which is consistent,
   but D-SUITE §5's unit order alone could be read as gating F3.
6. **STATUS lists lifecycle, translation, the reply rule and row keys as landed after the pin.** They are inside
   df49f49 (§1.3). The missing work is EffectCraft wiring (`Lifecycle`, U1-EC), not the pin. ROADMAP F3's "pick
   up ... translation of plugin text, the reply rule, row keys" has the same error.
7. **ROADMAP F3 and D-ARCH do not order the store migration.** Adopting `Lifecycle` before `wip/store-import`
   reintroduces ST-1 in EffectCraft (§1.5 risk 2).
8. **ROADMAP X1 says "First give the app one export choke point".** `wip/correct` already does it
   (`output_guard.rs:537`). X1e should build on F5a, not plan a new one.

---

## Open questions

- I did not build anything. Whether `wip/correct`'s four finished commits compile on `plugins` is not checked.
  Their messages carry `[skip ci]`.
- EA-19's "`Plugin::call` now needs `'static` reply types" was not re-traced. The `call` signature diff was not
  found in `plugin.rs`. It may be in `forward.rs` (`ask<L: Live, T: Send + 'static>`, :58).
- Whether the kit's `lifecycle/migrate.rs` keeps suite consent as EffectCraft's e6939c218 does. The kit merged
  912560d "kit-ec-store2-consent" before df49f49, but the two consent tests have no kit twin.
- Whether `craft-ext check` refuses a plugin with no `"api"` (SDK-7 says check fails when lower). F4 adds the
  field either way.
- Where GPU decline memory should live long term: in EffectCraft's registry (this plan) or in `PluginGpu`
  keyed by program digest. It is a D-PERF P6 design call.
- EA-11, EA-16, EA-21..EA-24, EA-27 remain unverified. They are scheduled for the F7 windowed pass.
- F9: `upstream/main` 3137db1ed contains no `craft-plugin-host` crate (`git grep` over `Cargo.toml` finds only
  `effectcraft-plugin`), so upstream PRs #4225 and #3138 are not merged yet. Their status was not checked.
- Whether cargo still resolves the OLD GitHub URL by redirect (TP-2). F3a removes the dependence.
- `wip/native` and `wip/caps2` were not reviewed commit by commit. The verdicts rest on BUGS and the diffstat.
