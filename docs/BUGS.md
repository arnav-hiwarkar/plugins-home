# Craft plugin system: known bugs and issues

As of 2026-11-28. Kit `craft-extensions` `plugins` 8420bd8 (code head 6201ea9). EffectCraft `plugins` b4db6c323
(kit pinned at df49f49). Launcher `plugins` 4ab4b28 (kit `branch = "kit"`, lock 53ae3c9). Catalogue `main`
462ce8a. Kit wip heads: ae-choices 8719611, ae-cx 990a9ae, ae-invoke c2b4dcd, caps2 b72d5f0, catalogue-tool
68091d8, map 784d03c, native 402795d, store-import 0a69879, ui-widgets 82a27d9. EC wip heads: correct e199851c2,
integrate 2357775b8.

Sources: run-1128 reports (21), studies (runtime, capabilities, distribution, adapter), designs (D-ARCH, D-PERF,
D-AE, D-UI Findings), kit docs (NEXT, FOLLOWUPS, STATUS, LESSONS, mac-proof, IMPROVE), pluginkit issues.md,
LESSONS.md, windowed-checks.md. I checked status with grep and git log only. Nothing was built or run.

Severity: **S1** data loss or security, **S2** wrong output, **S3** broken feature, **S4** slow, **S5** rough edge.
Status: **OPEN** (on `plugins`), **FIXED** (on `plugins`), **WIP:<branch>** (fixed only on an unlanded wip branch),
**STALE** (no longer applies), **unverified** (not cheap to check).

## kit-runtime (craft-plugin-host)

| ID | Sev | Problem | Status |
|---|---|---|---|
| RT-1 | S2 | A failed or cancelled in-place pointwise render left a half-applied frame (`plugin.rs` InPlace branch) | FIXED: `plugin.rs:446-466` renders into a pooled `output` and swaps only after commit (K1 34e8918) |
| RT-2 | S4 | Host kernels other than Flow ran a full pass after cancel; fused path had no cancel | FIXED: `kernels/mod.rs:204` `each_row` takes `Stop` (K1 59ed87c) |
| RT-3 | S3 | Native helper start blocks on the spawner thread's reply with no deadline (`plugin-helper/src/launch.rs:24` `answer.recv()`) | OPEN; WIP:native 66e8575 waits only until the call deadline |
| RT-4 | S3 | Each band and each guest pass gets a fresh `limits.work`, so one render can run bands x passes x 60 s (`plugin.rs:733` `budget`) | FIXED (61393ca, landed 2ad7123; merge fix 9acc21c): one deadline per `render` or `run_passes` |
| RT-5 | S3 | A host callback already running when cancel arrives is not interrupted; slow host work (stalled disk read) is not covered by time limits | OPEN (K1 follow-up, issues.md) |
| RT-6 | S1 | Native plugins: a failed native effect leaves pixels it wrote; no CPU/memory/thread/disk budget on the helper; plugin may keep working after a call returns | OPEN (runtime study 3, issues.md) |
| RT-7 | S1 | macOS parent-death is a 250 ms in-process poll in the helper (`plugin-helper/src/native.rs:83` `PARENT_POLL`); helper code runs on after an abrupt app kill | OPEN |
| RT-8 | S4 | Wasm guest may grow to 3 GiB (`runtime/wasm.rs:23`), pool keeps `threads` guests per plugin with their biggest buffer; no total cap across plugins | FIXED (f0effa3, landed 2ad7123): all wasm guests share 4 GiB, pooled ones kept only while the total is at most 2 GiB; native helper memory is not counted |
| RT-9 | S4 | Native helper ~10x slower than wasm (Retro CRT 198.6 vs 19.2 ms, 234 MB/frame over small sockets, serial bands) | OPEN; WIP:native (lanes, sealed shared memory, budgets; 14 commits, not reviewed) |
| RT-10 | S1 | native batch: Linux shared memory had no fixed extent (resize faults the app) | WIP:native 13b205d (sealed memfd, sized shm) |
| RT-11 | S3 | native batch: a cancelled lane killed sibling calls; a stale lease could clear a newer start flag | WIP:native dadf98b |
| RT-12 | S2 | native batch: all lanes entered legacy libraries concurrently | WIP:native a0264b9 (opt-in `craft_plugin_concurrent`) |
| RT-13 | S5 | Cold start: compiled module cache is warm only after the first render of each version (100 ms cold); nothing compiles ahead | OPEN (D-PERF F10) |
| RT-14 | S4 | Band sizing: `(rows/64).clamp(1, threads)` gives one band per thread, uneven work stalls the frame; halo can be 2x the band for big reach (`plugin.rs:418,455`) | OPEN (D-PERF F4) |
| RT-15 | S4 | Separate pointwise with ROI stages each pixel twice (target filled from input, both sent) | OPEN (D-PERF F2) |
| RT-16 | S2 | Aux band-edge cold-run mismatch (pooled vs fresh) never reproduced | unverified (IMPROVE #11 todo) |
| RT-17 | S5 | Reloading leaks a few KB of effect description strings per reload (`'static` registry refs) | unverified (issues.md; registry now partly in EC) |
| RT-18 | S3 | `run_blocking` ending at deadline or stale bound leaves the call's thread running | OPEN (X3 follow-up, by design headless) |
| RT-19 | S4 | Workers notify only the `Waker`; until EC passes a waker that also calls `AppQueue::notify`, a reply can wait 500 µs | FIXED; F3bc: `AppQueue::notify` from the waker (`crates/plugin/src/panels.rs:358` `queue.notify()`), log 25 (run-1129) |
| RT-20 | S3 | Loop-cap set in `craft-plugin-wgpu` is a process `static` | OPEN (X5b deviation 8, behaviour kept) |
| RT-21 | S3 | Map kernel: GPU lowering treats Map as pass-through until P2; `Sample` must lower as `floor(p + 0.5 + r.xy)` | WIP:map (Map not on `plugins`; b22699a lowering plus unchecked WIP 784d03c) |

## kit-sdk (craft-plugin, wire)

| ID | Sev | Problem | Status |
|---|---|---|---|
| SDK-1 | S2 | `Cx::at` adds `layer_time - time` to comp time, wrong on any time-stretched layer (`effect.rs:248`) | FIXED; C1 kit 307b3bb (log 3) + C1e ec e0c0beed8 (log 25) (run-1129) |
| SDK-2 | S2 | Popups saved as an index: reordering options changes saved projects; `Is::Equals(f64)` compares an index (`wire.rs:549` `Popup`) | WIP:run/api3-land; P1 + P1e (Choice by id, `a_reordered_choice_keeps_saved_projects`) (run-1129) |
| SDK-3 | S3 | Commands take no arguments or context (`plugin.rs:53` `CommandFn = Fn()`); no events or timers without a panel | WIP:run/api3-land (kit I1 10e4c90); ec I1e todo; board unit 35, 36 (run-1129) |
| SDK-4 | S5 | ae-invoke copies `CompId`, `LayerId`, `Ref`, `PropRef`, `KeyRef` byte for byte from `doc.rs` (`invoke.rs:35`) | WIP:ae-invoke; must dedupe at merge (doc.rs is landed) |
| SDK-5 | S3 | No `cx.cancelled()`; no seed, pixel aspect, working space, shutter, span, comp duration in `RenderCx` | FIXED in the kit (landed 307b3bb; `effect.rs` `Cx::cancelled`, `wire.rs` `RenderCx` fields); EffectCraft half (C1e) open |
| SDK-6 | S3 | Merging ae-invoke breaks every plugin `.command(.., \|\| ..)` and EC builds until I1e | WIP:ae-invoke (follow-up) |
| SDK-7 | S2 | Plugin API not tied to SDK: manifest `api` was author-typed | FIXED: `Contributions.api`, host refuses newer, `check` fails when lower (K1 5006bc4); `manifest.rs:11` API = 2 |
| SDK-8 | S3 | Command shortcuts unvalidated; duplicate contribution ids; settings not checked against panels; popup/slider defaults unchecked | FIXED: `wire.rs:127,150,157`, `plugin.rs:283` (K1) |
| SDK-9 | S2 | caps2: supervision and parse threw away the fitted value (13 survives on 0..10, test locked it in) | WIP:caps2 11047f7 |
| SDK-10 | S2 | caps2: `Range` not stored; format failures cached forever; NaN/inf accepted; no instance id in `ParamChanged` | WIP:caps2 11047f7, beb6850 |
| SDK-11 | S3 | caps2 docs claimed undo grouping and playback skipping that EC does not have | WIP:caps2 b72d5f0 corrected the doc; EC side not started |
| SDK-12 | S5 | Builder modifier in the wrong place panics inside `export!` OnceLock (`plugin.rs:90` `misplaced`): load trap, not a build error | OPEN |
| SDK-13 | S5 | `Cx::f/bool/text/list` return 0/false/"" for a misspelt id (raw API used in docs) | OPEN (capabilities study 3) |
| SDK-14 | S5 | Padding is one number for all sides; `MAX_PADDING` 4096 cuts huge glows (`wire.rs:911`) | OPEN |
| SDK-15 | S3 | Project/layer data capped at 4 MiB per plugin; project deep-cloned per edit (`PluginData` `Vec<u8>`) | PARTLY FIXED: kit caps now 16 MiB per value, 256 MiB per plugin (a94fceb, landed a8d9613); EffectCraft `PluginData` is still `Vec<u8>`, so the per-edit deep clone remains (B1e) |
| SDK-16 | S3 | `ParamKind::Mask` still reads an index through `Cx::index` | OPEN (AE-P1 follow-up) |
| SDK-17 | S5 | `tr` not in `craft_plugin::prelude` | FIXED on `run/BUG-SDK-17` (08b519d) |
| SDK-18 | S3 | Missing capabilities blocking real plugins: transitions role, multi-output, audio effects, importers/exporters, sandboxed network, shared compute cache, GPU device-lost fallback, typed settings schema | OPEN (STATUS "left" 8; D-AE) |
| SDK-19 | S5 | Pointer events lack modifiers; only the last pointer event per frame reaches a canvas; `read_file` cannot tell missing from failed; sliders have one range, no log | OPEN (issues.md, author reports) |
| SDK-20 | S5 | ~418 `pub fn`, ~84 doc comments; `cargo doc` nearly empty (no-comment rule vs public SDK docs) | OPEN |

## kit-ui (craft-plugin-ui, panels)

| ID | Sev | Problem | Status |
|---|---|---|---|
| UI-1 | S2 | Stale-reply guessing: refused sort arrow sticks, slow reply overwrites typing, slider jumps back | FIXED: `Retained::unanswered` (U1, merge 893675c) |
| UI-2 | S2 | Row identity positional; two equal rows drop a queued action | FIXED: `Item.key` (U1) |
| UI-3 | S3 | A newer plugin with one new widget kind failed to parse in an older app | FIXED: `Widget::Unknown` and spec defaults (U1) |
| UI-4 | S3 | Form labels, panel text, overlays, notices showed `@key` literally; plugins could not read the locale | FIXED: `words.rs`, `serve.rs:417` form localise, `host::locale()` (U2, merge 4e5d380) |
| UI-5 | S3 | Panel opens without the app state it subscribes to (Tracker says "select a layer" with one selected) | FIXED in the kit (00a5591, landed 9b344a9: `Retained::take_new_topics`); EffectCraft half (U4-EC) must call it |
| UI-6 | S4 | Canvas hover makes one plugin call per mouse move | WIP:ui-widgets 97d4265 (opt-in hover) |
| UI-7 | S4 | `Retained::push` walks the whole tree for menu ids on every push | WIP:ui-widgets 90a31b4 |
| UI-8 | S3 | No disable for most widgets, no notice/primary/danger/link, no spinner, no end rows, canvas announced as "Plug-in drawing", no announcements | WIP:ui-widgets d11ca00, 97d4265 |
| UI-9 | S2 | Widget ids hashed from label text: a label that changes in the same call as its click loses the click | OPEN (D-UI F6; `next_id` on WIP:ui-widgets, unverified) |
| UI-10 | S5 | Painter font sizes are literals (`panel.rs:128-139`), ignore the app type scale | FIXED in the kit (0057e3f, landed aeaa093: `plugin-ui` `Theme::sizes`); EffectCraft half (U7-EC) must pass its sizes |
| UI-11 | S5 | PanelTest addresses lists, canvases, drop targets by index, not key (ids not on the wire) | OPEN (U8 deviation) |
| UI-12 | S3 | Panel events dropped when the panel call fails; the click that crashed the plugin is lost | unverified (issues.md) |

## kit-helper (craft-plugin-helper)

| ID | Sev | Problem | Status |
|---|---|---|---|
| HLP-1 | S1 | `CRAFT_PLUGIN_HELPER` honoured in release builds: any environment can point native plugins at an unsandboxed binary (`runtime/helper.rs:197`) | OPEN |
| HLP-2 | S3 | Helper found only beside `current_exe`; Arch nightly's renamed `effectcraft-nightly-cli` has none, native plugins fail there | OPEN (adapter 3.8; nothing guards it) |
| HLP-3 | S3 | Windows sandbox, wasm-in-helper not built | OPEN (FOLLOWUPS, "later") |

## kit-store (ext-store, ext-market, ext-manager)

| ID | Sev | Problem | Status |
|---|---|---|---|
| ST-1 | S1 | Migration read a corrupt `store.json` as empty and retired the source; catalogue releases imported as file installs, losing archive digest (digest revocations) and origin | FIXED (kit half); F1 kit 81d94cf merged `wip/store-import` (log 2) (run-1129) |
| ST-2 | S1 | `Registry::snapshot` maps any read error to `Store::fresh()` (`registry.rs:628-629`): UI shows an empty store, consumers cannot tell corruption from none | PARTIAL: `try_bundles` landed with F1 81d94cf; `Registry::snapshot` still maps errors to `Store::fresh()` (`registry.rs:632`), QW-STORECORRUPT; F1 log 2 (run-1129) |
| ST-3 | S1 | Unversioned registries: runtime approval skipped compatibility; unversioned callers approved anything; rollback could promote a release no app runs; stale update overwrote newer or reinstalled after uninstall | FIXED on plugins (K2 410b823f, `roll_back` calls `refuse_unrunnable`, `update_from_store`); type-level "app version required" WIP:store-import 4727b33 |
| ST-4 | S1 | Catalogue cache: serial floor race, cache shared across trust roots, damaged cache meant "no revocations" | FIXED (K2 a12974af; `ext-market/src/lib.rs:56,288-317`) |
| ST-5 | S1 | Same-serial signed content changes are accepted | OPEN (K2 follow-up) |
| ST-6 | S1 | Rollback does not check the target's quarantine; approving v2 clears the app's quarantine records (`registry.rs:1483` `roll_back`) | OPEN (distribution study; no quarantine check in `roll_back`) |
| ST-7 | S2 | Rollback archive cache outside the store transaction: fixed `.part` staging name per id/version, uninstall can delete a concurrent reinstall's cache (`ext-manager/src/store.rs:233-238`) | OPEN |
| ST-8 | S2 | Rollback ordering: UI offers highest older version, execution prefers any retained folder first; expired index defeats cached-archive rollback | unverified (distribution study, `store.rs` reworked by K2) |
| ST-9 | S1 | CLI `enable` approves through the manifest path, not `approve_digest`, and approves native-only bundles without a full-access decision (`cli/src/store.rs:99`) | OPEN |
| ST-10 | S1 | Digest walker ignores symlinks and special entries instead of rejecting them; path-based consumers (native lease path, data-only LUTs) open files after verification | OPEN (distribution study; `registry.rs:1684`) |
| ST-11 | S1 | Install-time and archive-rollback paths use `install_and_rebind` with no monotonic check | OPEN (intended for rollback) |
| ST-12 | S2 | No install that takes both an origin and a check; a release approved but not current still migrates as a file install | OPEN (E3 follow-up) |
| ST-13 | S2 | Permission-widening update replaces the bundle in place; plugin off in apps until they consent | unverified (FOLLOWUPS; IMPROVE #3 on old kit-immutable) |
| ST-14 | S2 | Legacy-evidence check treats an unreadable old apps/ folder as no evidence; old approvals need re-granting | OPEN (fails safe) |
| ST-15 | S2 | Older binaries ignore newer store files and the new lock; power-loss directory sync only on publish path | OPEN (FOLLOWUPS) |
| ST-16 | S4 | Manager eagerly fetches package JSON per card on one worker; errors discarded (`ext-manager/src/store.rs:191-198`) | OPEN |
| ST-17 | S5 | Manager: no per-app active/pending version display; current and active conflated | OPEN (K2 follow-up) |
| ST-18 | S5 | Manager consent window has no Escape and no initial focus; cards and details have no automation ids | Escape and initial focus FIXED on `plugins` 5b68e47 (log 15); automation ids OPEN; log 15 (run-1129) |
| ST-19 | S5 | Manager Turn on in app scope, blank permission reason, uneven cards, filler "Permissions shown before install", tier as coloured text, no catalogue age | FIXED (K2 4f96c34f; `model.rs:398` toggles, `backend.rs:29` summary) |
| ST-20 | S5 | `Incompatible::Older` says "or later" even for bounded or exact ranges (`compat.rs:23`) | FIXED on `run/BUG-ST-20` (6b22b81) |
| ST-21 | S5 | Bundle digest still named `Bundle::digest()`; no catalogue dir / cached-revocations reader exposed; no Discover search by exact id | OPEN (FOLLOWUPS) |
| ST-22 | S1 | Same-user processes with suite write access can alter consents, cache, digest folders and locks (cooperative store) | OPEN (by design, documented) |

## kit-cli (craft-ext)

| ID | Sev | Problem | Status |
|---|---|---|---|
| CLI-1 | S3 | `craft-ext new` pins `craft-plugin` to `branch = "kit"` on the old repo URL (`cli/src/new.rs:20`): floats, and the branch is now `plugins` | FIXED (5045889: `cli/src/new.rs` writes `KIT_URL` with the compile-time `rev`) |
| CLI-2 | S5 | New plugins get `com.example.<name>` (`new.rs:74`) and `check` does not warn | FIXED on `run/BUG-CLI-2` (843ac28) |
| CLI-3 | S3 | No `render`, `dev`, `bench`, `publish`, `catalogue`; these live in EC `xtask plugin` (duplicate toolchain) | PARTLY FIXED: `render`, `bench`, `dev` landed (470b4ca) and `craft-ext store index` builds, signs and verifies; no `publish`; catalogue resign only on WIP:catalogue-tool; EffectCraft `xtask plugin` not yet deleted |
| CLI-4 | S3 | `check` fixtures cannot set time, scale, float, masks, aux or per-layer images; 8-bit compare; refuses native-only plugins | PARTLY FIXED (db80e41, landed 470b4ca: fixtures set time, scale, float, masks and layer pictures); left: aux planes, a compare finer than 8-bit, `check` on native-only plugins |
| CLI-5 | S2 | Release selection: newest before platform check, no id/version check | FIXED (K2 f974b1de, shared `offer`/`checked_manifest`) |
| CLI-6 | S4 | `craft-ext build` lacked simd128 | FIXED (P4, merge 542b69a); note: `CARGO_ENCODED_RUSTFLAGS` overrides `.cargo/config.toml` rustflags |
| CLI-7 | S5 | `pin --check` skips invalid TOML manifests (EC `xtask/templates/Cargo.toml` still exists) | OPEN (A-P1 deviation; templates not moved) |
| CLI-8 | S1 | CLI accepts catalogue URL/trust overrides in release builds and shares the suite cache | unverified (now namespaced by K2; override still allowed) |

## effectcraft-adapter (crates/plugin, engine)

| ID | Sev | Problem | Status |
|---|---|---|---|
| EA-1 | S1 | Export hooks skipped by Lottie, AEP, Blender, template, Collect Files, XML copy, `render.frame`, `render_output`; AEP and Blender bypass the output guard; `saveCopy` skips the save hook | FIXED; F5a ec f231715b2 (log 6), commit 1b752e429 (run-1129) |
| EA-2 | S3 | Hooks run with an empty `Host` (`crates/plugin/src/hooks.rs:6-8`) | FIXED; F5a, 0e45f86c1 (read-only hook host); H1e on the break (run-1129) |
| EA-3 | S2 | Autosave and `saveCopyAsXml` serialise the project directly; recovered autosave cannot name a missing plugin | FIXED; F5a, 4a5e70f32 (one project writer records plugins) (run-1129) |
| EA-4 | S2 | Store poll records an "Update Plug-in Effects" undo step and dirty flag; Ctrl-Z reverts the upgrade (`manage.rs:563`) | FIXED; F5a, e133b7cd3 (store upgrade without undo or dirty flag) (run-1129) |
| EA-5 | S4 | GPU decline not remembered: `supports()` ignores `gpu_stopped`/declined (`gpu/src/effects.rs:13-18`), whole frame re-renders on CPU each frame; `gpu_stopped` is a OnceLock; decline shown as a permanent error banner (`effects.rs:594`) | OPEN; WIP:correct e199851c2 (unfinished, unchecked) |
| EA-6 | S2 | GPU eligibility probed once at default params 256x256; `mark_gpu_planned` sticky | OPEN |
| EA-7 | S3 | Failed or trapped `Layout` call swallowed by `unwrap_or_default` (`effects.rs:528`), error never reported | OPEN |
| EA-8 | S3 | Headless `plugin.run` blocks the session thread up to 60 s with no cancel (`panels.rs:73` `run_now`); `wait_for_tasks` busy-polls 2 ms up to 600 s (`manage.rs:1095-1101`) | PARTIAL: `plugin.run` uses `run_blocking` with a deadline (F3bc, log 25); `wait_for_tasks` still polls 2 ms; F3bc e0c0beed8 (run-1129) |
| EA-9 | S4 | `Plugin::open` runs under the global `Plugins` mutex; `Bound::check` and per-row `plugin_param` take it; a reload stalls UI and workers | OPEN |
| EA-10 | S3 | `static PLUGINS: OnceLock` (`manage.rs:805`): second `install()` is a silent no-op, tests coupled | OPEN (kit `Lifecycle` has no statics; EC not adopted) |
| EA-11 | S4 | Plugin command asking for a frame renders it synchronously on the session thread; `frame_job`/`source_job` take no cancel (`gate.rs:343`) | unverified |
| EA-12 | S3 | `Gesture::admits` checks concurrency only for button presses; one command can leave two undo steps | FIXED; F3bc e0c0beed8 (log 25), `a_command_that_edits_twice_is_one_undo_step` (run-1129) |
| EA-13 | S2 | `stamp_folders` stops at 256 files in `read_dir` order: cache churn or stale cache (`effects.rs:22` `MAX_STAMPED_FILES`) | FIXED; F5b part 1 ec 1c86892a6 (log 27), `a_data_file_past_the_256th_changes_the_stamp` (run-1129) |
| EA-14 | S2 | Overlay context hard-codes scale 1, offset 0 (`viewer.rs:70,77`): handles drift at reduced preview resolution | PARTIAL: overlays laid out on preview pixels (U6, e0c0beed8, log 25); tools get no render scale, offset still 0; board decision U6 (run-1129) |
| EA-15 | S5 | `plugin_refs.rs:30` always writes `digest: None`; "different build, same version" undetectable | OPEN |
| EA-16 | S3 | `plugin.run` passes `forms=false`, so commands cannot open forms | unverified |
| EA-17 | S5 | CLI never sets the plugin locale; headless output English | unverified |
| EA-18 | S3 | EC does not use any kit work after df49f49: lifecycle, forward, wgpu crate, GpuProgram, render context, masks, doc API, choices, invoke, runtime/K1 fixes, K2 store fixes | FIXED; F3a bca48cc0e (log 21), int2 e0c0beed8 (pin 35f639e), int3 218920984 (pin c562077) (run-1129) |
| EA-19 | S3 | When EC re-pins: `MaskPath` and `AudioRequest` struct literals break (`masks()`, `comp` field); must implement `mask_coverage`, `doc_read/doc_edit`, `DocRead::Effect`; `Plugin::call` now needs `'static` reply types | FIXED: masks and `mask_coverage` (M1e, log 26); doc API through S-DOCe (replaces `doc_read/doc_edit`); int3 218920984 (run-1129) |
| EA-20 | S2 | Render cache keys of dependent layers and comp thumbnail omit the sampled layer's plugin revision; data-file changes not seen by the cache | unverified (issues.md) |
| EA-21 | S2 | Late plugin start skips parameter migration for instances in a project opened while disabled | unverified (issues.md) |
| EA-22 | S2 | A batch can change which effect `effects/#1/x` names after the type check ran | unverified (issues.md) |
| EA-23 | S1 | `text.fonts {rescan}` lists installed fonts to any plugin with `document.read`; `layer.setText {font}` writes settings as a side effect | unverified (issues.md) |
| EA-24 | S3 | Background jobs (`camera.analyze`, scene detection) apply outside the plugin's batch and undo step | unverified (issues.md) |
| EA-25 | S2 | Revocation change restarts only affected bundles, but each store change re-hashes every installed bundle | FIXED restart (IMPROVE #4 2722976ee); re-hash OPEN, unverified |
| EA-26 | S3 | Catalogue poll keys on mtime only; equal-mtime replacement missed; pending release not migrated | OPEN (E3 follow-up) |
| EA-27 | S3 | `Host::finish_writes()` defaults to true; EC finish quantises, so no dirty-row saving | unverified (FOLLOWUPS) |
| EA-28 | S5 | Engine: `keys.setEase` changes the other side; influence floor 0.1 %; `keys.info` gaps; no path length | unverified (issues.md) |
| EA-29 | S5 | Plugin render error keeps Effect Controls repainting every 500 ms | unverified (issues.md) |

## effectcraft-ui

| ID | Sev | Problem | Status |
|---|---|---|---|
| EU-1 | S3 | Keyboard: typed text only when `ui.focused == kind`; floating panels unproven; no Tab/Shift-Tab/Escape test into a plugin panel or form | FIXED: works; Tab, Shift-Tab, floating and Escape paths tested (U9 6339f014d, `run/BUG-EU-1` 1cadf875d) |
| EU-2 | S5 | "Save preset…" name prompt missing; Plugins menu labels untranslated; "Install Folder…" and unsandboxed toggle removed | OPEN (FOLLOWUPS) |
| EU-3 | S5 | Custom Effect Controls rows: height cached per uid, first frame after reload draws at old height | unverified |
| EU-4 | S5 | Possibly dead `show_result_errors` branch and test fixture using removed `effect.installBundle` | STALE: `show_result_errors` is called from two places; nothing in `ui-egui` mentions `effect.installBundle` |
| EU-5 | S5 | A click made just before a tab is hidden is delivered when it reopens; plugin labels lack automation ids | STALE: covered by `plugin_labels_get_automation_ids_in_draw_order_that_hold_their_text`; click-before-hide covered by the kit `Retained` test |
| EU-6 | S5 | Docs still describe the removed plug-in system and dead links (`docs/gaps.md`, `docs/agents.md:698,779` and 9 more) | unverified (issues.md) |

## effectcraft-gpu

| ID | Sev | Problem | Status |
|---|---|---|---|
| EG-1 | S3 | WGSL literal `3.40282347e+38` > f32::MAX disabled host GPU passes on Metal | FIXED: `plugin_kernels.wgsl:464` (prooffix) |
| EG-2 | S4 | GPU upload happens before the plugin is asked; a decline at position j replays the prefix: O(j²) (`gpu/src/effects.rs:248`, `render/pipeline.rs:1012`) | OPEN (D-PERF F5) |
| EG-3 | S4 | CPU-only plugin in a GPU comp adds 4.5-5.9 ms; spotlight/beam have no GPU plan; posterize CPU is one guest band | OPEN (Map on WIP:map is the fix) |
| EG-4 | S4 | New uniform buffer per dispatch; per-effect loop flag copy | OPEN (D-PERF F6, IMPROVE #7) |
| EG-5 | S1 | A plugin kernel that loops can time out the GPU context; on WebGPU a bad shader is not contained; shader cache keeps unloaded plugins' entries | unverified (issues.md) |
| EG-6 | S4 | Viewer ROI not on GPU; no per-effect GPU timestamps | OPEN (IMPROVE #6, #20) |
| EG-7 | S5 | EC keeps its own `common.wgsl` and the kit crate has a copy; must call `uses()` before `run`, submit at 256 dispatches | OPEN (X5b follow-up) |
| EG-8 | S2 | Exact GPU pixel digest failed on any Mesa update; `yuv_pipe` counted outside creation | FIXED (E2 259a34cd3, b191169b4) |

## reference-plugins (EC `plugins/`)

| ID | Sev | Problem | Status |
|---|---|---|---|
| RP-1 | S2 | Time Warp: frame = `time * speed * rate` (`timewarp/src/lib.rs:25`), not the integral of speed | FIXED; C1e / PINUP in int2 e0c0beed8 (log 25): Time Warp integrates speed, `reads_param_history` (run-1129) |
| RP-2 | S2 | Pulse: null, effect and keys as three commands (`pulse/src/analyse.rs:83,85,94`): three undo steps, orphan null on failure; `AudioRequest` has no comp | WIP:run/api3-land; DOC-P (pulse) merged by API3-INT, ec ecf3c86e3 (run-1129) |
| RP-3 | S2 | Glide: `keys.interpolation` runs on the whole selection, clears flags on skipped keys (`glide/src/apply.rs:120`) | WIP:run/api3-land; DOC-P (glide), ec ecf3c86e3 (run-1129) |
| RP-4 | S4 | Ember: with expressions `param_history()` is None and every frame simulates from 0 (`ember/src/lib.rs:53`) | OPEN (unverified beyond grep) |
| RP-5 | S2 | Forge 3D: `cache_put` failure ignored but keys returned (`forge-3d/src/lib.rs:24`) | FIXED: F4 07a5a4175 (`a_mesh_the_cache_refused_gives_no_keys`) |
| RP-6 | S4 | Curves: failed thumbnail upload retried every UI frame (`curves/src/presets.rs:122`); per-instance state never pruned; preset apply is 2 undo steps | PARTIAL: thumbnails sent once, ec 51fde3abc; preset apply as one undo step and per-instance pruning OPEN |
| RP-7 | S2 | Tracker reads its own params by display name `effects/Track and Stabilise/min` (`tracker/src/stabilise.rs:5`) | FIXED: F4 07a5a4175 (reads its own effect by id) |
| RP-8 | S5 | Cookbook posterize ignores pass `origin`; measure task hard-codes 10 fps (`measure.rs:8`); Pin tool splits undo | FIXED: F4 07a5a4175 (posterize origin, measure fps from `comp.info`, pin in one undo step) |
| RP-9 | S3 | All 13 plugins plus checks pin `craft-libs-plugin-beta` 9b93c99, a different repo and SDK from the hosted kit; goldens prove an old SDK against a new host | FIXED: F4 07a5a4175 (all 13 on the kit SDK, `"api": 2`) |
| RP-10 | S5 | `plugins/README.md` has duplicate `## Ember`, `## Curves`, `## Retro` | FIXED: F4 07a5a4175 (headings renamed; no check) |
| RP-11 | S5 | Reference plugins hand-roll uniform layouts, defaults helpers (5 copies), parity harnesses (3), image helpers | OPEN (capabilities 6.1) |

## launcher

| ID | Sev | Problem | Status |
|---|---|---|---|
| LA-1 | S1 | Kit by `branch = "kit"` on the old repo URL, lock 53ae3c9 (75 commits behind); store changes since then (K2 compat, cache) absent; a `cargo update` can move it anywhere | FIXED; LAUNCH-PIN launcher 6166e8a (log 17): pins kit 0b87b0f by rev on the new URL (run-1129) |
| LA-2 | S3 | At re-pin: `Backend::catalogue` return type changed, `Word::PermissionsBeforeInstall` removed, `StoreBackend::open` needs typed app versions | FIXED; LAUNCH-PIN 6166e8a builds against 0b87b0f (49/49) (run-1129) |
| LA-3 | S5 | Manager words not routed through launcher i18n; 14 machine translations need review | OPEN (FOLLOWUPS) |
| LA-4 | S3 | Resets its model when the app list changes but does not poll shared generation; old worker can still mutate the store | unverified |
| LA-5 | S5 | Duplicate manager runner (job thread, generation) in launcher and EC `plugin_store.rs` | PARTIAL: EffectCraft uses the kit manager `Runner` (U12-EC, int3, log 26); the launcher's copy remains; U12-K 1101ee2 (log 13) (run-1129) |

## catalogue (craft-plugins)

| ID | Sev | Problem | Status |
|---|---|---|---|
| CAT-1 | S1 | Index serial 3 expires 2026-12-28 05:34:59 UTC; signing only on the owner's archbox key, no CI re-sign, no expiry alert | OPEN |
| CAT-2 | S3 | `MAINTAINERS.md` and `README.md` call `craft-ext catalogue check/build/sign/resign`; the kit CLI on `plugins` has no `catalogue` command (only WIP:catalogue-tool, old crate) | OPEN |
| CAT-3 | S1 | One compiled public key, no TUF roles, no threshold roots, no mirrors; first use or cache loss has no minimum serial | OPEN (deferred by owner) |
| CAT-4 | S3 | Index has no permissions, so Discover cards and "Find plugin" show no permissions until download | OPEN |
| CAT-5 | S5 | No `.github/workflows`; submission gates documented but not automated; Film Looks listing only | OPEN |

## tests

| ID | Sev | Problem | Status |
|---|---|---|---|
| T-1 | S3 | Five `lifecycle::` tests fail every run: `probe_bundle` writes `plugin.json` without `"api": 2` (`tests/it/lifecycle.rs:99`) | FIXED; F1 kit 81d94cf (log 2): lifecycle test manifests at api 2, nextest 83/83 (run-1129) |
| T-2 | S5 | Native-helper tests timing out at 400 ms under load | FIXED (T-flake 7da873c: 30 s load limit, short work only for deadline tests) |
| T-3 | S5 | Probe copy race (`fs::copy` of relinked `libprobe.dylib` NotFound) | FIXED (T-flake once-guard under file lock) |
| T-4 | S4 | Each nextest process still does a no-op probe build (10-20 s under load); cold builds made `it` tests fail at ~108 s | OPEN (T-flake, U1 follow-ups) |
| T-5 | S3 | EC adapter suite runs under `cargo test`, not nextest (`pluginkit.yml:80`), with global `PLUGINS` | OPEN |
| T-6 | S3 | Untested: writers without hooks, autosave identity, store-poll undo, decline loop, Layout error, headless blocking, floating keyboard, packaged native CLI, plugins on the hosted kit, manager in EC scope | OPEN (except where WIP:correct adds tests) |
| T-7 | S5 | `ui-egui` test `a_panel_key_waits_while_a_file_dialog_is_up` (re-pinned fixture) never run | OPEN (E3) |
| T-8 | S5 | `effectcraft-media --test it` hangs on the Mac (upstream too), so the full `xtask ci` gate cannot finish there | OPEN |
| T-9 | S5 | Host fixture wasm files have no `target_features` section; tests inject one | OPEN (P4) |
| T-10 | S5 | `map-1080p` bench case `pending` in baseline | WIP:map |
| T-11 | S5 | Mass review of 11-28 run never done; many units reviewed by their own runs only | OPEN (STATUS "left" 6) |

### Known-flaky tests and why

- Kit host `it` tests loading the native helper: 400 ms helper start under load average 40-165 (A-C1, I1, M1, P1,
  K1, U8 reports). Fixed by T-flake; any test still on `load_with_short_work` stays timing-bound by design.
- `an_effect_reads_masks_another_layer_...`, `a_plugin_describes_its_effects_panels_and_commands`,
  `a_panel_keeps_its_state_between_frames_...`, `a_panel_timer_fires_ten_times_...`: failed alone at load 76-144
  (M1, U8); never re-run quiet after T-flake.
- EC `crates/plugin/tests/it/render.rs:119`: 600 ms sleep against `STAMP_LIFETIME` 500 ms (`effects.rs:23`).
- EC `panels.rs:1071-1093` frame-budget test with 20 ms sleeps on the global queue; `tests/it/panels.rs` 5,000 x 2 ms
  polls and 50/200/1,000 ms hold-file timers; `trust.rs:90` 40-step rename race; `controls.rs:40`, `viewer.rs:24`
  1-2 ms polls; `glide_tests.rs:47,88` step loops with sleeps; `ui_locked_color` 5 ms retry.
- ui-egui under load: `the_camera_tracker_block_is_named_and_works_from_the_keyboard`,
  `ui_gpu::the_interface_draws_and_composites_on_the_cpu_while_the_gpu_compositor_is_built`.
- GPU tests sharing two process GPU slots without `frames::gpu_slot_test()`; band-split tests depend on core count.

## tooling/process

| ID | Sev | Problem | Status |
|---|---|---|---|
| TP-1 | S3 | CI triggers on `kit`/`pluginkit`/`ci/**` (`craft-extensions/.github/workflows/kit.yml:5`, EC `pluginkit.yml:5`), but the branches are now `plugins`: pushes to `plugins` run no CI. Every recent commit is also `[skip ci]` | OPEN |
| TP-2 | S3 | Repo renamed to `plugins-craft-extensions`, but EC, launcher, plugins and `craft-ext new` use `craft-extensions-plugin-beta` URLs | OPEN (resolves only while GitHub redirects) |
| TP-3 | S3 | EC CI step `python3 plugins/relock-checks.py --check` fails with 25 mismatches until RP-9 moves: plugins job red | OPEN |
| TP-4 | S2 | `plugins/e2e.sh` checks only that 2 frames changed; goldens render through the kit harness, not the app | OPEN (renamed honestly by E2; app-path goldens not done) |
| TP-5 | S5 | `lib.sh` uses a provided `CLI` with no helper beside it silently | OPEN |
| TP-6 | S5 | EC `docs/plugin-system.md:37` documents `cargo xtask plugin new`, which xtask does not have | STALE: `xtask plugin new` exists (`effectcraft/xtask/src/plugin/mod.rs:277`); the real problem is two toolchains, WORKFLOWS W6 |
| TP-9 | S3 | EC CI `kit` job is permanently broken: `pluginkit.yml:174` greps `?branch=kit#` from a lock that now pins `?rev=df49f49`, and checks out the OLD repo (`:179`) | OPEN (WORKFLOWS W3) |
| TP-10 | S3 | `craft-ext pin` enforces the OLD repo: `KIT_URL` (`craft-extensions/crates/cli/src/pin.rs:6`) and `craft-ext new` (`new.rs:20`, `branch = "kit"`) name `craft-extensions-plugin-beta` | FIXED; F2 kit 5045889 (log 1): `KIT_URL` is `plugins-craft-extensions`, `craft-ext new` writes a compile-time rev (run-1129) |
| TP-11 | S1 | The catalogue's only package (`film-looks`) has an old `schema = 2` manifest and an all-zero commit, so kit apps likely cannot install it; the re-sign tool lives only on an orphaned branch; the local catalogue clone has no GitHub remote | OPEN (WORKFLOWS W1-W2) |
| TP-7 | S5 | Packaging: macOS, Flatpak, nfpm, Nix never built; riscv64 helper and shared nightly producer unchecked; `package` CI job runs the test binary, not `bin/effectcraft-cli` | OPEN |
| TP-8 | S5 | Upstream patch: 199 modified and 32 deleted upstream files (helper-host, Plug-in Library); 1-2 day rejoin per week of upstream | OPEN (purge and smaller patch not started) |
| TP-9 | S5 | Two parallel 11-28 merges half done and uncommitted (ae-choices, ae-cx into kit); caps2 mid-merge; map and correct have unchecked WIP commits | OPEN |
| TP-10 | S5 | wasmtime (Apache-2.0 WITH LLVM-exception) and libloading (ISC) licences not checked against house list | FIXED; F2 kit 5045889 (log 1): `KIT_URL` is `plugins-craft-extensions`, `craft-ext new` writes a compile-time rev (run-1129) |

### Version drift

| Consumer | Kit source | Behind `plugins` 6201ea9 | Missing |
|---|---|---|---|
| EffectCraft | rev df49f49 (old URL) | 48 commits | k/runtime, k/store, k/pin, k/simd, k/gpuprog, k/forward, k/wgpu, k/ui-testkit, k/flake, k/ae-doc, k/ae-masks |
| Launcher | `branch = "kit"`, lock 53ae3c9 | 75 commits | the above plus lifecycle, ui-l10n, ui-reply, ec-store2 consent |
| 13 reference plugins + 1 check crate | craft-libs-plugin-beta 9b93c99 | other repo | manifest v2 is serde-default; API 2 report, choices, invoke will need code changes |
| `craft-ext new` template | `branch = "kit"` (old URL) | floats | |

### Never run

- The windowed app: not run since the 2026-11-28 morning Mac proof. Nothing from the 11-28 run has been seen in
  the app, because EC uses none of it (EA-18).
- `windowed-checks.md`, not done: ROI seams at 400 % (Neon, Halo half off-screen), autosave title and Save target,
  Halo and Plasma Beam handle drags with one undo, Glide panel follow/Tab/file drop, `plugin dev` live reload
  steps 1-6, interactive freeze check, quickstart steps (My Tint, Allow and Enable, tool null), held probe panel
  stays responsive, flicked handle lands under the pointer. Plugin UI items 1-8 passed on 2026-11-27, except a real
  pen stroke (synthetic events only).
- STATUS "Prove it in the app": install and render all 13 plugins, plugin vs built-in bench, windowed check.
- Kit full suite after the 11-28 merges; EC full adapter (175) and UI (75) suites; all reports ran filters only.
- E2: `e2e.sh`, `goldens.sh`, `gpu_bench`, CI. E3: the modal-key ui-egui test. U2: EC build against the l10n kit.
- Cross-app store (launcher writes, EC reads) on the same kit rev.

### Non-Rust scripts still present (rule: Rust only)

- **Kit:** `docs/mutation_check.py` (named in `AGENTS.md:76` and `README.md:34-35`).
- **EffectCraft, added by the plugin patch (15):** `plugins/{bench-app,bench-projects,bench-start,e2e,goldens,lib,
  new-plugin-check}.sh`, `plugins/bench-start.py`, `plugins/relock-checks.py`, `plugins/{curves,glide,pulse}/
  verify.sh`, `plugins/retro/bench.sh`, `packaging/helper.sh`, `packaging/linux/nightly-arch-cli-launch.sh`. CI
  runs `e2e.sh`, `goldens.sh` and `relock-checks.py`.
- **EffectCraft, inherited from upstream (63 more):** packaging `*.sh`/`*.py`/`*.ps1`, web `*.js`/`*.mjs`, AEP
  fixture tools, `blender_scene.py`, `tools/sam2_reference.py`, JS preludes. Some are runtime code (JS preludes,
  web workers), not scripts.
- **Launcher (21, upstream):** packaging `*.sh`, `*.ps1`, `dmg/generate.py`.
- **Catalogue:** none (`bin/resign` and `bin/verify` replaced, but by a Rust tool that is not on the kit `plugins`
  branch, CAT-2).
