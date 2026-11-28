# SoundCraft, AniCraft, upstream EffectCraft, the four host-less apps, and the command spine

Date: 2026-11-28

Revisions read (no cargo run, read-only):
- soundcraft `main` 865baa99; anicraft `main` e1e212f0; designcraft `main` abd403995; lightcraft `main` 448b9cce1;
  materialcraft `main` e78378a6; texturecraft `main` c80f93ef; filmcraft `main` d409bd8a; photocraft `main` f7d76f5be;
  figcraft `main` d95c6a91; vectorcraft `main` d35b46e311
- craft-libs `main` 4fbe743a6 (SoundCraft pins 8fa4db64a; `crates/scraft-format` differs from it in 3 files)
- effectcraft `plugins` b4db6c323 and `upstream/main` 3137db1ed; removal commit 267b56c92
- kit `craft-extensions` `plugins` 8420bd8 (`cx/` = `craft-extensions/crates/`)

Clean room: only the Craft apps' own host code was read. No vendored SDK headers or `ffi` bindings were opened beyond
the hosts' doc comments and safe wrappers.

**Short answer**
1. Every app in this survey has a web build, not three. D-SUITE F1's "Web build: no" is wrong for SoundCraft, AniCraft,
   DesignCraft, LightCraft, MaterialCraft, TextureCraft and FilmCraft, so S-WASMI gates every adapter, not only three.
2. SoundCraft's plugin seam is block-rate. Parameters change once per block at offset 0. Notes and MIDI carry sample offsets.
   Tail is never used by the mixer. The audio-rt profile must also carry metering, a sample source, off-thread state
   reads and editor-originated edits, which §2.10 leaves out.
3. AniCraft documents are safe without plugins. Eases are baked into the document, and a missing frame script only prints
   a message at play time. Its macros are app automation, not plugins: drop them from the purge (≈1.5k lines).
4. Upstream's helper-host now also holds a hardware video encode helper (`src/video/`) that is not a plugin system. The
   fork deleted the whole crate, so the next upstream merge must keep that part.
5. "One `CommandSpec` copy-pasted in all eleven" is true in spirit, false in detail. Two apps have no `enabled`, one has no
   menu or shortcut fields, two have no edits-document flag, and `journal` means "record for replay", not "edits the
   document". craft-libs has still no shared command registry.

## 1. Where D-SUITE is wrong or incomplete

| D-SUITE claim | What the code says | Evidence |
|---|---|---|
| F1: web build "no" for SoundCraft, AniCraft, LightCraft, TextureCraft, MaterialCraft, DesignCraft (and FilmCraft) | Each has a web app. AniCraft runs plugins in the browser but refuses to install them there | `soundcraft/apps/soundcraft-web`, `lightcraft/apps/lightcraft-web`, `texturecraft/apps/texturecraft-web`, `materialcraft/apps/materialcraft-web`, `designcraft/apps/designcraft-web`, `filmcraft/apps/filmcraft-web`; `anicraft/src/web.rs:1`, `anicraft/crates/engine/tests/wasm.rs:62`, `anicraft/src/platform.rs:633` |
| F1: SoundCraft hosts are 3.2k / 4.4k / 1.9k + 0.8k glue | Non-test source is CLAP 3,561, VST3 4,841, AU 1,905; tests add 2,892; glue ≈ 870 | `wc -l` over `soundcraft/crates/{clap,vst3,au}-host/src`, `mix/src/instances.rs`, `ui-egui/src/mix_window/plugin_menu.rs`, `ui-egui/src/app/plugins.rs`, `engine/src/cmd/{clap,vst3}.rs`, `playback/src/callback.rs:914-1075` |
| F1 / §2.9: "scanning loads every binary" | True for CLAP and VST3. False for AU, which lists the system registry without instances. Scans run on the UI thread when the user clicks "Scan", not at launch | `clap-host/src/registry.rs:54-57`, `vst3-host/src/registry.rs:58-61`, `ui-egui/src/mix_window/plugin_menu.rs:116,150-156` |
| §2.9 omits | Learning a plugin's parameters instantiates it in-process on the UI thread too, so moving only the scan into the helper leaves a crash path | `clap-host/src/registry.rs:200-213`, `ui-egui/src/mix_window/plugin_menu.rs:317-319` |
| §2.10: "SoundCraft already silences NaN, `mix/strip.rs:503`" | The function is at 505. It also takes the plugin out until the next engine reset, with a failure count | `soundcraft/crates/mix/src/strip.rs:505-516`, `mix/src/instances.rs:96-108` |
| F7 / §2.10: param ramps with sample offsets | SoundCraft has none. Automation is sampled once per block at the block start, and CLAP param events are all at time 0 | `mix/src/strip.rs:560-595`, `clap-host/src/plugin.rs:288-302` |
| §2.10 omits | Gain-reduction metering, a shared sample source for sample players, state readable from the UI thread while the audio thread processes, editor-originated parameter edits, plugin-formatted value text, instance creation and drop off the audio thread | `dsp/src/lib.rs:217-264,270-301`, `mix/src/lib.rs:23-40` |
| F1: AniCraft must not lose `FrameScript::Plugin` documents | Documents keep loading. A missing frame-script plugin prints one line in the Output panel at play time | `anicraft/crates/actions/src/lib.rs:639-668`, `anicraft/crates/engine/src/player.rs:57` |
| F1 / §3: AniCraft purge "≈4.9k incl. macros 1k" | Macros are recorded command lists, app automation like DesignCraft scripts. The plugin code is ≈4.7k with tests and examples | `anicraft/crates/engine/src/cmds_macro.rs:1-16`; counts in §3.1 |
| F4: four names for "edits the document": `journal` (EC), `undoable`, `history`, `mutates` | `journal` means "record the call for replay". In EC, FilmCraft, PhotoCraft, VectorCraft and LightCraft undo comes from calling `Session::edit` inside `run`. MaterialCraft and TextureCraft have no flag at all | §5 table |
| F4: shape `CommandSpec { …, enabled, … }` in all eleven | AniCraft and FigCraft have no `enabled`. FigCraft keeps menu and shortcut in a separate catalogue | `anicraft/crates/engine/src/lib.rs:135-147`, `figcraft/crates/engine/src/cmd.rs:36-53` |
| F0 "no app has a dynamic command row" | AniCraft already has one generic row, `plugin.run {id, params}`, as one undo step. That is the `CommandBridge` pattern | `anicraft/crates/engine/src/cmds_plugin.rs:21` |
| §3 row 3: DesignCraft needs an open tool slot | DesignCraft tools are already trait objects made by a string-keyed factory. It needs a fallback arm, not a new enum variant | `designcraft/crates/tools/src/lib.rs:500,545` |
| §3 row 4: LightCraft `Photo` data | The catalogue changes only through `Op`s with a versioned journal. Plugin data needs a new `Op` variant and a journal `VERSION` bump | `lightcraft/crates/catalog/src/lib.rs:1-12,95`, `catalog/src/journal.rs:115` |
| §3 row 6: TextureCraft "texture-set ids" | Confirmed. `TextureSet` has a name and an index, no id. The session tracks `active_set: usize` | `texturecraft/crates/core/src/project.rs:49`, `engine/src/session.rs:447` |
| §3 row 8: SoundCraft `Tool::Plugin` | No `Tool` enum was found in SoundCraft. Panels are a closed `Panel` enum | `soundcraft/crates/ui-egui/src/docking.rs:24` |
| §2.5 `PanelSlots`: "one variant `Plugin(SlotId)` per app" | Every `Panel`/`Tool` enum read is `Copy`. The slot id must be a `Copy` index, not a `String` | `anicraft/src/dock.rs:18`, `texturecraft/crates/ui-egui/src/docking.rs:28`, `soundcraft/crates/ui-egui/src/docking.rs:22` |

## 2. SoundCraft

### 2.1 Architecture of the hosted-plugin path

| Aspect | How it works | Evidence |
|---|---|---|
| The seam | One trait `soundcraft_dsp::Plugin: Send`. Built-ins and hosted plugins implement it alike. `process` must not allocate or panic | `crates/dsp/src/lib.rs:190-265` |
| Hosts | CLAP, VST3, AU are each one crate with `unsafe` only in a private `ffi` module. They are in-process with no crash containment, and say so | `clap-host/src/lib.rs:7-11`, `vst3-host/src/lib.rs:11-14`, `au-host/src/lib.rs:12-17` |
| Ids | `clap:<id>`, `vst3:<32 hex>`, `au:<type>:<subtype>:<mfr>`. Parameter ids are the format's ids as decimal strings | `clap-host/src/lib.rs:51-56`, `vst3-host/src/lib.rs:60-70`, `au-host/src/lib.rs:6-9` |
| Scanning | CLAP and VST3 open every bundle in the search paths in-process. The first plugin with an id wins. The scan is cached in a process-wide `Mutex` | `clap-host/src/registry.rs:16-30,52-79` |
| Parameter discovery | `plugin_info` instantiates once to read parameters. `PluginInfo` is leaked as `&'static` per type. Failed ids are not retried | `clap-host/src/registry.rs:113-160,163-213` |
| Threads | Realtime: the UI (control) thread creates and prepares hosted instances and hands them over with `MixEngine::adopt`. Replaced instances go to a retired list and are dropped on the control thread. Offline renders create them inline | `mix/src/lib.rs:23-40`, `playback/src/callback.rs:1034-1075` |
| Parallel strips | Strips render on rayon workers marked as the audio thread when there are 4 or more. A plugin may be processed on different threads from block to block | `mix/src/threads.rs:1-40` |
| Block size | Playback renders 512-frame blocks. `MixEngine` accepts 16..16,384. The CLAP host activates for up to 65,536 and splits longer calls | `playback/src/lib.rs:46`, `mix/src/lib.rs:170-171`, `clap-host/src/plugin.rs:9-10,309-355` |
| Channels and buses | Planar `f32` in place, up to 16 channels per strip (surround to 9.1.6). Only the main audio port is fed. Sidechain and extra buses are not hosted. A mono instrument renders stereo and folds | `mix/src/lib.rs:9-21,105`, `clap-host/src/plugin.rs:187,201-227`, `vst3-host/src/lib.rs:39-41`, `au-host/src/lib.rs:27-28`, `mix/src/strip.rs:372-383` |
| Multi-out instruments | The session format has `Route::Instrument { track, bus }`. No use was found in `mix/src` (**inferred**: not rendered yet) | `craft-libs/crates/scraft-format/src/mixer.rs:420-429` |
| Parameter automation | Block-rate. Each block, every stored parameter is sent if its value changed. Automation lanes `AutoParam::Plugin { slot, param }` are read at the block start | `mix/src/strip.rs:543-595`, `craft-libs/crates/scraft-format/src/automation.rs:61-65` |
| Events and MIDI | `note_on`/`note_off`/`midi([u8;3])` carry sample offsets. The CLAP queue is fixed-capacity with 128 slots kept for note releases, so a reset can always release held keys | `dsp/src/lib.rs:223-229`, `clap-host/src/plugin.rs:13-16,93-130` |
| Transport | `set_transport` before each block: playing, recording, tempo, meter, samples, seconds, quarters, bar | `dsp/src/lib.rs:172-188,222` |
| Latency | Queried per block. Delay compensation aligns strips, capped at 2^20 samples so a bogus value cannot stall renders | `mix/src/strip.rs:71-73,395-418`, `mix/src/lib.rs:414-470` |
| Tail | `tail_samples` exists. The mixer never calls it. Only whole-clip offline processing uses it. Clip-effect tails stop at -180 dBFS or 10 s | `dsp/src/offline.rs:809`, `mix/src/offline.rs:138-146,211` |
| Offline bounce | Same mix code. `set_offline(true)` is passed before `prepare` (CLAP render mode, VST3 process mode) | `mix/src/offline.rs:58-61`, `mix/src/instances.rs:70-94`, `clap-host/src/plugin.rs:275-278` |
| NaN and inf | A branch-free check per block. A failing plugin's output is zeroed and the slot is bypassed until the next reset. It stops adding latency | `mix/src/strip.rs:503-516`; tests `mix/src/tests.rs:683,704,727,748` |
| State | Opaque bytes per insert, base64 in the session. Restored before the first block. Session parameter values are applied on top. A refused state is logged and kept, not overwritten | `scraft-format/src/mixer.rs:433-478`, `mix/src/instances.rs:82-93`, `playback/src/tests.rs:539` |
| State capture | The UI reads every hosted plugin's state through `state_reader` before save and bounce and stores it with `mix.insert_state`. Editor gestures are captured once per gesture and merged into one undo step | `ui-egui/src/app/plugins.rs:1-24,41-62,91-123` |
| GUIs | CLAP: plugin-floating window everywhere; embedded editors get a host window on Windows and X11 but not on macOS. VST3: attached to a host `NSWindow`, `HWND` or X11 window. AU: no editor yet. Editor handles run on the main thread while the instance processes | `clap-host/src/lib.rs:20-30`, `vst3-host/src/lib.rs:27-37`, `au-host/src/lib.rs:27-28`, `dsp/src/lib.rs:255-294` |
| Missing plugin on load | `create_instance` returns `None`. The slot passes audio through. The insert, its parameters and its state stay in the session | `mix/src/lib.rs:32`, `mix/src/instances.rs:110-124` |
| Web | The hosts compile to stubs on wasm32 | `clap-host/src/lib.rs:18,35-42` |

### 2.2 Capabilities and their replacement proof

| Capability | Code path | What the plugin author gets | Kit contract | Adapter work | Replacement proof |
|---|---|---|---|---|---|
| Run third-party CLAP/VST3/AU effects and instruments | `mix/src/instances.rs:110-124` | Their binary runs unchanged | `foreign` backend (D-SUITE §2.9), missing | Route `clap:`/`vst3:`/`au:` ids to the helper | existing `clap_insert_renders_through_the_mix` (`engine/tests/it/clap_e2e.rs:47`) passes with the instance in the helper |
| Scan without crashing the app | `clap-host/src/registry.rs:54-57` | - | S-FOREIGN | Scan and parameter discovery both in the helper | `a_crashing_binary_at_scan_is_listed_as_failed_and_the_app_lives` (S-FOREIGN), plus a crashing `plugin_info` case |
| Block processing with sample-offset notes and MIDI | `dsp/src/lib.rs:207-229` | prepare, process, reset, notes, MIDI 1.0 | audio-rt (§2.10), missing | Map strip buffers to `Block`; instrument stereo fold | `synth_plays_notes_at_their_offsets` (`clap-host/tests/it/fixture_e2e.rs:84`) against a kit synth |
| Note releases on reset | `clap-host/src/plugin.rs:107-174` | Every held key is released | audio-rt event array, missing | Reserve release capacity in the kit event array | `reset_delivers_the_releases_of_held_notes` (`fixture_e2e.rs:122`) |
| Latency and compensation | `mix/src/strip.rs:395-418` | Report latency, host aligns | audio-rt `latency`, missing | Feed kit latency to the strip | `a_hosted_instruments_latency_is_compensated` (`mix/src/tests.rs:1066`), `a_plugins_bogus_latency_is_capped` (`:1026`) |
| Opaque state in the session | `scraft-format/src/mixer.rs:446-449` | Save and load bytes | audio-rt `save/load` + `Insert.state` | None in the format. Kit plugins reuse `Insert.state` | `clap_state_is_captured_stored_and_restored_before_the_first_block` (`clap_e2e.rs:84`) for a kit plugin |
| State read while processing | `dsp/src/lib.rs:261-264,296-301` | Host reads state off the audio thread | missing in §2.10 | Expose a reader handle | `state_reader_reads_while_another_thread_processes` (`fixture_e2e.rs:234`) |
| Offline render mode | `dsp/src/lib.rs:197-202` | Know it is a bounce | audio-rt offline flag | Pass the flag before `prepare` | `offline_renders_set_the_render_mode` (`fixture_e2e.rs:176`) |
| NaN containment | `mix/src/strip.rs:503-516` | Host silences and bypasses | audio-rt failure rule | Keep SoundCraft's check, or let the kit do it | `an_insert_that_puts_out_nan_is_taken_out_until_the_next_reset` (`mix/src/tests.rs:683`) |
| Editor GUI with edits back to the session | `ui-egui/src/app/plugins.rs:91-123` | Own window, edits land as undo steps | kit panels for kit plugins; foreign GUI for native | Gesture merge key per slot | `a_refused_state_is_kept_until_the_editor_opens` (`playback/src/tests.rs:539`); new `an_editor_drag_is_one_undo_step` |
| Gain-reduction meter | `dsp/src/lib.rs:217-220` | A meter on the strip | missing | Read a fixed output field per block | new `a_compressor_reports_gain_reduction_to_the_strip` |
| Sample player input | `dsp/src/lib.rs:230-236,309-322` | Recorded audio shared from the pool, never copied | missing (`AudioHost` has transport and layout only) | Map `SampleSource` to a read-only plane | new `a_kit_sampler_plays_a_session_source` |
| Whole-clip offline process | `dsp/src/offline.rs:809`, `PluginInfo.audiosuite` `dsp/src/lib.rs:160-162` | Render a clip with its tail | audio-rt offline mode (D-AE A1) | Use `tail` | existing `crates/dsp/tests/it/offline_meters.rs` cases for a kit effect |

### 2.3 Session format and where plugin data goes

- The session document is `craft-scraft-format` in craft-libs (`soundcraft/crates/model/src/lib.rs:1-7`,
  `craft-libs/crates/scraft-format/src/session.rs:346-389`). D-SUITE is right that it lives in craft-libs.
- Per-instance plugin data needs no format change. `Insert.state` is already opaque, base64, size-free bytes
  (`mixer.rs:446-449`). A kit audio-rt plugin stores its `save` blob there.
- Session-level plugin data (a non-audio plugin's settings) needs a new field. `Session` has no catch-all map
  (`session.rs:348-389`).
- Unknown JSON fields are skipped on load (`session.rs:789-793,818`). So an added
  `#[serde(default, skip_serializing_if = "…")] plugin_data` is readable by older builds, which drop it. Newer
  `format_version` values are refused (`session.rs:411,815-817`), so the field must not bump the version.
- Options: (a) a craft-libs fork branch carrying the field (RULES 5 keeps upstream read-only); (b) a sidecar entry in
  the session bundle. Option (b) is lost when a plain `.json` session is saved (**inferred** from `bundle.rs` existing;
  not traced). Prefer (a), with a test that a session written by the fork opens in upstream's reader.

### 2.4 What audio-rt (§2.10) and foreign (§2.9) must provide

audio-rt must carry everything the `Plugin` trait carries today, or SoundCraft's built-ins and mixer lose features:
1. `prepare(rate, max_block, channels)` with `set_offline` before it (`dsp/src/lib.rs:197-202`).
2. Planar in-place buffers up to 16 channels; `frames ≤ max_block` varies per call (`mix/src/lib.rs:105,386`).
3. Parameters by string id with `ParamInfo { min, max, default, unit, taper, choices }`, NaN to default
   (`dsp/src/lib.rs:72-118`). Block-rate set is enough for parity; sample-offset ramps are an improvement the mixer
   must also learn to emit.
4. Transport per block, notes, MIDI 1.0, all-notes-off, all with sample offsets (`dsp/src/lib.rs:172-229`).
5. `latency` that may change while running, and `tail` (`clap-host/src/plugin.rs:262-267`).
6. Gain reduction or other per-block meter values (**§2.10 misses**).
7. A shared read-only sample source for samplers (**§2.10 misses**).
8. State save and load callable from the UI thread while the audio thread processes (**§2.10 misses**).
9. Creation, prepare and drop off the audio thread, with the instance `Send` across worker threads
   (`mix/src/lib.rs:23-40`, `mix/src/threads.rs:32-40`) (**§2.10 misses**).
10. A failure rule that matches SoundCraft: silence, bypass, one retry at reset (`mix/src/tests.rs:704`).
11. Plugin-formatted value text (`dsp/src/lib.rs:288-293`) (**§2.10 misses**).
12. Roles: effect, instrument, generator (`dsp/src/lib.rs:361-364`), whole-clip offline.

foreign must provide, beyond §2.9:
1. Parameter discovery in the helper, not only the scan (`clap-host/src/registry.rs:200-213`).
2. Editors that report parameter edits and "state changed" back, at UI rate (`dsp/src/lib.rs:270-294`), including
   X11 timer and fd servicing (`clap-host/src/lib.rs:26-28`).
3. State capture policy after a helper crash. Today state is captured at save, bounce and gesture end only
   (`ui-egui/src/app/plugins.rs:41-62`). A helper restart restores the last captured state; edits since then are lost.
   The kit should capture on `state_changed` too and say so in the UI.
4. Calls from several worker threads in one block, since strips render in parallel (`mix/src/threads.rs:32-40`).
5. Offline bounces with no deadline (`dsp/src/lib.rs:197-201`).

## 3. AniCraft

### 3.1 Inventory (real line counts)

| Part | Files | Lines | Verdict |
|---|---|---|---|
| Runtime, manifest, registry | `crates/plugins/src/{runtime,manifest,registry,lib}.rs` | 1,406 | purge |
| Runtime tests | `crates/plugins/tests/{abi,kinds}.rs` | 567 | purge |
| Engine glue | `engine/src/cmds_plugin.rs` 310, `plugin_export.rs` 282, frame-script host in `player.rs:1-140`, `plugin_eases` in `cmds_ease.rs:325-332` | ≈ 750 | purge |
| Engine tests | `plugin_tests.rs` 325, `plugin_kinds_tests.rs` 204, `tests/example_plugins.rs` 82 | 611 | purge after replacement |
| UI | `src/plugins_ui.rs` 418, `src/plugin_export_ui.rs` 394, tests 174 | 986 | purge |
| Examples | `examples/plugins/*` (Rust) | 548 | port to the kit |
| Saved commands (macros) | `cmds_macro.rs` 542, `macro_tests.rs` 353, `src/macros_ui.rs` 451, tests 150 | 1,496 | **keep** (automation) |

Plugin code total ≈ 4.9k without macros, close to D-SUITE's figure, but D-SUITE counted macros inside it.

### 3.2 Capabilities

| Capability | Code path | What the author gets | Kit contract | Adapter work | Replacement proof |
|---|---|---|---|---|---|
| Command plugins with a typed parameter dialog and live preview | `crates/plugins/src/manifest.rs:72-104`, `engine/src/plugin_tests.rs:274` | Number/Int/Bool/Choice/Color params, selection gating | core commands + forms (`cx/plugin-sdk/src/wire.rs:25,1650`) | Map `SelectionNeed` to the command's enabled state | `a_run_is_one_undo_step_named_after_the_plugin` (`plugin_tests.rs:87`) on a kit plugin |
| Run is atomic and one undo step | `engine/src/cmds_plugin.rs:1-4`, `engine/src/lib.rs:986-1000` | Nested commands, rollback on error | DOC-CORE `DocEdit` + `UndoGroup` | `group` over `execute_nested` | `a_failing_run_leaves_the_document_untouched` (`:116`) |
| Deny-by-namespace command access | `cmds_plugin.rs:28-78` | Plugins edit the document, never files, clipboard, history, prefs | `AccessTable` (S-ADAPT) | Port the table as data | `every_command_namespace_has_a_plugin_policy` (`:176`), `plugins_cannot_reach_files_history_the_clipboard_or_other_plugins` (`:140`) |
| Document reads | `cmds_plugin.rs:84-160` | `document`, `elements` views | DOC-CORE `motion` subset | Schema table; scenes need ids (`doc/src/lib.rs:1956`) | `schema_round_trips_get_after_set_for_every_writable_prop` |
| Exporters on evaluated frames | `engine/src/plugin_export.rs:1-9,125-215` | `movie` and `frame` display lists, cancel, progress | io profile with vector display list output | Display-list wire type | `an_exporter_reads_evaluated_frames_and_its_file_is_written` (`plugin_kinds_tests.rs:59`), `progress_counts_frames_read_and_cancel_stops_before_anything_is_written` (`:145`) |
| Eases baked at load | `crates/plugins/src/runtime.rs:28,318,327-356`, `doc/src/easing.rs:894-944` | Pure `f(t)`, sampled into 257 values the tween keeps | function profile | Sample once, store `Easing::Sampled` as today | `a_plugin_ease_drives_a_tween_and_the_document_keeps_its_curve` (`:168`) |
| Frame scripts at player time | `engine/src/player.rs:1-95`, `actions/src/lib.rs:486-508,639` | Read player state, emit actions, no commands | function profile + deterministic runtime | `ScriptHost` impl over the kit | `frame_scripts_read_the_player_and_emit_actions` (`tests_actions.rs:149`), `a_runaway_frame_script_costs_one_frames_budget_and_the_movie_goes_on` (`:175`) |
| Plugins in the browser | `engine/tests/wasm.rs:62` | Same module runs on the web | S-WASMI | Install path for web (today refused, `src/platform.rs:633`) | `backend_parity` + the wasm test above |

### 3.3 Frame-script determinism and missing plugins

- Documents store `FrameScript::Plugin(PluginScript { id, entry })` (`actions/src/lib.rs:486-492,639-646`). Load keeps
  any well-formed id (`:648-659`).
- A missing plugin, a wrong kind or a missing entry returns a message and no actions (`player.rs:55-64`). The movie plays
  on. So the purge breaks no file; it stops those scripts running until a kit function plugin answers the same id.
- Each frame shares one fuel budget among its scripts (`player.rs:24-35,50-53`; 20M instructions, `runtime.rs:78-90`).
- Native builds also stop a run at 100 ms wall time (`runtime.rs:56-58,81`). That makes play-time results depend on
  machine speed near the limit. The web build uses fuel only. The kit function profile should use fuel or epoch counts
  only, never wall time, for anything a document replays.
- No clock, randomness or WASI imports are allowed (`crates/plugins/src/lib.rs:6-13`). Instances are fresh per run.

The id migration D-SUITE §4.6 wants is small: map each old `PluginScript.id` to a kit plugin id and entry. Proof: a
document saved with an old id opens, plays and emits the same actions after migration.

### 3.4 Good parts of AniCraft's plugins

| Decision | Where | Verdict | Why |
|---|---|---|---|
| Fresh instance per run, no state survives | `crates/plugins/src/lib.rs:12` | adopt for function | Replay and collaboration need it |
| Limits presets per kind (command, frame script, exporter) | `runtime.rs:47-116` | adopt | One budget table per role is simpler than per-call knobs |
| Fuel metered in slices, cancel checked at every slice and request | `runtime.rs:6-7,195-230` | adapt | The kit has epochs; keep "cancel within milliseconds" as a test |
| Traffic caps, including total request bytes that bound document growth | `runtime.rs:59-72` | adopt | Cheap defence the kit gate lacks (**inferred**; not checked in `gate.rs`) |
| Run = one undo step through nested commands | `cmds_plugin.rs:1-4` | adopt | Same as DOC-CORE's `DocEdit` |
| Unknown namespaces refused until classified, with a test | `cmds_plugin.rs:28-31`, `plugin_tests.rs:176` | adopt | Makes `AccessTable` fail closed when apps add commands |
| Documents keep baked ease curves | `easing.rs:926-944` | adopt | Files never depend on a plugin being installed |
| Exporter sees only evaluated frames | `plugin_export.rs:4-9` | adopt for io | No document coupling, works for every app |
| Frame scripts emit actions, cannot call commands | `player.rs:5-10` | adopt | Player-time code must not edit documents |

Done badly: wall-clock deadline for replayed code (`runtime.rs:56-58`); JSON request and response through two imports
for everything (`lib.rs:6-8`); no signature, consent or quarantine (install copies a `.wasm`, `cmds_plugin.rs:17`); the
web build can run but not install plugins (`src/platform.rs:633`).

## 4. Upstream EffectCraft

### 4.1 Removal confirmed

`git show --stat 267b56c92` deletes `crates/effects/src/plugin.rs` (726), `crates/engine/src/system/library.rs` (1,431),
`crates/helper-host/*` (1,974 with tests), 310 lines of `engine/src/cmd/effect.rs`, `crates/host/tests/it/{plugins,library}.rs`
(825) and `examples/plugins/posterize-bands`. Upstream has since grown: `crates/plugin/src/{lib,wasm,tests}.rs` (975, the
wasmi loader moved there, `upstream/main:crates/plugin/src/lib.rs:1-30`) and `crates/helper-host/src/video/*` (1,819), a
hardware video encode helper.

The video helper is not a plugin system. It finds only `helpers/` next to the executable, never a user folder
(`upstream/main:crates/helper-host/src/video/mod.rs:26-31`). It is not wired into any caller yet; the only use of
`helper_host` outside the crate is `stop_all` (`upstream/main:crates/host/src/lib.rs:173`). The fork's `plugins` tree has
no `helper-host` at all. The next merge of `main` into `plugins` must keep `video/` (upstream wins outside plugin areas,
RULES 8) while keeping the effect-helper parts deleted.

### 4.2 Capabilities of the removed systems against the kit

| Capability | Upstream path | Kit now | Gap and proof |
|---|---|---|---|
| Effect with typed params, premultiplied f32 RGBA in place | `upstream/main:crates/effects/src/plugin.rs:1-25,391-395` | raster render (`cx/plugin-sdk/src/wire.rs:21`) | none; covered by the 13 reference ports |
| Param kinds: slider (integer, decimals), angle, checkbox, popup, point, point3, colour, layer, text, hidden | `plugin.rs:56-121` | `ParamKind` (`wire.rs:524-579`): point3, layer, text, custom; no integer or decimals on `Slider` | small gap: integer display. Proof `an_integer_slider_shows_whole_numbers` |
| Padding / region beyond the layer | `plugin.rs:398-405` | `Call::Layout` (`wire.rs:20`) | none |
| Input at another time, another layer, params at another time | `plugin.rs:296-315` | `HostCall::Source`, `Layer`, `ParamsAt` (`wire.rs:1633-1634,1652`) | none |
| Neighbouring frames (wasm ABI 2) | `upstream/main:crates/plugin/src/lib.rs:12-19` | `Source { time }` | none |
| Stable instance key, frame rate, layer source range | `plugin.rs:316-327` | `RenderCx.instance`, `frame_rate` (`wire.rs:725-738`); range only via doc `LayerInfo.span` (`cx/plugin-sdk/src/doc.rs:293`) | range at render time is missing; proof `a_retimer_reads_its_source_range_while_rendering` |
| Render cache keyed on time when other times are read | `plugin.rs:420-424,464-467` | ROADMAP `Reads` (D-SUITE §2.5 conformance) | open until `Reads` lands |
| Render error shown on the effect | `plugin.rs:435-456` | not found on `plugins` by grep (**open**) | proof `a_failing_render_shows_its_error_on_the_effect` |
| Deterministic floats, no imports, fuel per pixel, 1 GiB memory | `upstream/main:crates/plugin/src/wasm.rs:12-19,91-94` | wasmtime with epochs, memory budget, deterministic relaxed SIMD (`cx/plugin-host/src/runtime/wasm.rs:45`) | none |
| Out-of-process native effects that restart after a crash | `upstream/main:crates/helper-host/src/lib.rs:1-23` | helper runtime with crash limit 4 (`cx/plugin-host/src/runtime/helper.rs:22,85,124-130`) | none |
| Crash block list kept across launches | `helper-host/src/blocklist.rs:1-17` (3 crashes) | quarantine per digest in the store (`cx/ext-store/src/registry.rs:244-256`) | none |
| Third-party native video effects through a helper program | `helper-host/src/lib.rs:12-14` (`effectcraft-helper-ofx`) | `foreign` (D-SUITE §2.9 step 4) | missing; owner decision 3 |
| Catalogue with per-release SHA-256, API and minimum app version | `upstream/main:crates/engine/src/system/library.rs:6-10,34-44` | signed catalogue pinning sha256 and size (`cx/ext-core/src/catalogue.rs:1-6,180-182`) | kit is stronger (signature) |
| Downloads only from listed hosts, no network code linked | `library.rs:16-19,38` | store-side (**inferred**, not traced) | check in the EffectCraft completion review |
| Offline catalogue cache, `restartNeeded` on remove | `library.rs:11-15,1077-1078` | not checked | open |
| Animated preview of an effect on a sample frame before install | `library.rs:903-915`, `library.preview` | missing | proof `a_catalogue_entry_previews_its_effect_before_install` |
| Find catalogue packages for effects a project uses but lacks | `library.rs:1081-1109`, `library.missing` | missing (kit has `MissingPolicy` only, `cx/plugin-sdk/src/saved.rs:29-41`) | proof `opening_a_project_with_a_missing_effect_offers_its_package` |
| A plugin bundle installing ScriptUI panels | `upstream/main:crates/automation/src/confine.rs:49-52` (comment) | kit panels are native | none (kit panels replace it) |

### 4.3 Scripting paths left on `plugins`: plugin system or app automation

| Path | What it is | Classification | Reason |
|---|---|---|---|
| `script.run`, Run Script File, Script Console, `effectcraft-cli script`, MCP `run_script` | User-started JavaScript with a host object model; edits go through engine commands; undo groups fold steps (`crates/script/src/lib.rs:1-60`, `script/src/runtime.rs:264-295`) | app automation, keep (ROADMAP F8) | Runs only when a person or agent asks; no install, no persistent UI |
| Installed scripts in `Scripts/` listed in File ▸ Scripts | Third-party code installed into a folder, given menu entries (`engine/src/cmd/scripts.rs:3-9,473-491`) | plugin-like | Install + menu entry is a plugin system's shape; kept only under F8 |
| ScriptUI Panels folder, restored at launch | Installed code that owns dockable panels and runs on events (`scripts.rs:7-8,28,501-511`) | plugin system (RULES 1 purge target) | Persistent third-party UI; the kit's panels do the same job |
| Startup and Shutdown scripts | Code that runs by itself at launch and quit (`scripts.rs:10-12,30-31,519-528`) | plugin system | Runs without the user asking |
| `app.scheduleTask` repeating tasks | Background code (`script/src/lib.rs:16-17`, `script.runTasks`) | plugin system | Kit tasks cover it |
| `Socket` over TCP | Network from scripts behind a preference (`script/src/lib.rs:47-48`, `script/src/socket.rs`) | plugin-like | Conflicts with RULES 16's intent for third-party code; record in the F8 decision |
| `crates/automation` MCP server, JSON-lines bridge, `confine.rs` | Agent control with file roots and a refused list (`automation/src/lib.rs:1-14`, `confine.rs:1-15,45-80`) | app automation, keep | Drives the app's own commands; RULES 1 does not reach it |
| `refuse_scripts` for plugins | Kit plugins may not run scripts (`engine/src/cmd/plugin.rs:18`) | keep | Prevents a plugin from escaping into the script engine |

Recommendation: record in F8 that the ScriptUI Panels folder, Startup/Shutdown scripts and scheduled tasks are the
plugin-system part, to be purged when the kit offers panels, tasks and DOC-CORE edits for those scripts. User-started
scripts and the MCP channel stay. Note that `prelude.js` (2,152) and `scriptui.js` (977) are JavaScript in an upstream
crate (`crates/script/src/`), outside RULES 11's reach while upstream owns them.

## 5. The four apps with no plugin host

### 5.1 DesignCraft (abd403995)

| Extension point | Where | Shape | Adapter hook |
|---|---|---|---|
| Object effects | `crates/doc/src/item/effects.rs:101-125` | Closed struct of fixed effects (shadow, feather, glows, bevel, satin) | Add `plugins: Vec<PluginEffect>` with an outset (D-SUITE ref `:103` is right) |
| Effect reach (outset) | `crates/render/src/fx.rs:42-50`, `render/src/types.rs:4` | `fn outset(&Item)` | Add the plugin outset from the raster `Layout` |
| Print flattening | `crates/pdf/src/pdfx1a.rs:10-24` via craft-prepress | Flattens to raster at a dpi | Plugin effects rasterise at the export dpi; proof `a_plugin_effect_flattens_in_pdfx1a` |
| PDF walk of effects | `crates/pdf/src/export/walk.rs:153,212,317` | Reads fixed effect fields | New arm for plugin effects |
| Document | `crates/doc/src/lib.rs:964-1010` | No extension map; only `Asset.data` is bytes | Add `ext: DataBag`; the on-disk envelope is craft-libs `designcraft-format` but the model is the app's (`craft-libs/crates/designcraft-format/src/lib.rs:1-4`) |
| Tools | `crates/tools/src/lib.rs:500,545` | `trait Tool` + string factory | Fallback arm `plugin.<id>` → kit tool proxy (already open) |
| Panels | `crates/ui-egui/src/dock.rs:10-14` | `DOCK_TABS`, `ICON_PANELS`, `FLOATING_PANELS` consts | Chain the kit's `PanelSlots` |
| Preflight | `crates/engine/src/cmd/preflight.rs:1-3,19,265,295` | Fixed checks returning `Issue` | Append plugin issues from a hook; proof `a_plugin_preflight_issue_shows_in_the_panel` |
| Export | `crates/engine/src/cmd/export_batch.rs:31-37` | `ExportFormat { Pdf, Png, Jpeg }` for batch versions only | io exporters as commands, not enum arms |
| Command scripts | `crates/engine/src/script.rs:1-14` | JSON steps with result references | automation, keep |
| Commands and undo | `crates/engine/src/cmd.rs:88-100`, `lib.rs:681,709-711` | `undoable` + `journal`; nested commands join the outer undo step | `UndoGroup` = run inside one undoable command |

### 5.2 LightCraft (448b9cce1)

| Extension point | Where | Shape | Adapter hook |
|---|---|---|---|
| Develop settings | `crates/develop/src/settings.rs:157-165` | Versioned struct, `serde(default)` | `plugin_steps: Vec<Step { stage, plugin, params }>`; bump `version` |
| Pipeline stages | `crates/pipeline/src/lib.rs:7-15,344,750-760` | Fixed order: geometry, scene-linear, tone map, colour, display; per-stage cache | Insert plugin steps after a named stage; key `StageCache` by them |
| GPU renderer | `crates/pipeline/src/lib.rs:365,456`, `crates/gpu/src/render.rs` | Shares cache keys with the CPU path | Hybrid fallback when a stage is a plugin (D-SUITE row 4 is right) |
| Catalogue model | `crates/catalog/src/model.rs:337-361` (`Photo`), `catalog/src/lib.rs:1-12,95` (`Op`) | Changes only by `Op`; journal replays; `VERSION = 14` (`journal.rs:115`) | New `Op::SetPluginData`; bump `VERSION`; proof `plugin_data_replays_from_the_journal` |
| Undo | `crates/engine/src/lib.rs:733,869,895` | `commit(label, Op)`, `merge_undo(n)` | `UndoGroup` = commit ops then `merge_undo` |
| Export | `crates/engine/src/export/options.rs:5-12`, `export/batch.rs:17` | Closed `ExportFormat` | io exporter path beside the enum; no `AfterExport` hook exists today |
| Panels | `crates/ui-egui/src/docking.rs:14-19` | `Panel { Canvas, Library, Tools, Presets }` | `Plugin(u32)` |

### 5.3 MaterialCraft (e78378a6)

| Extension point | Where | Shape | Adapter hook |
|---|---|---|---|
| Node catalogue | `crates/nodes/src/catalog.rs:5-12` | `OnceLock<Vec<NodeDefinition>>` built once from `atomic::defs` | Make it a registry that can take kit nodes after start (D-SUITE ref right) |
| Node definition | `crates/nodes/src/node_definition.rs:5-23` | ports, params, `generator`, `cook: Cook` | `cook` is `fn(&CookContext) -> CookResult` (`nodes/src/lib.rs:41-42`); needs a boxed trait object for plugins |
| Port kinds | `crates/nodes/src/port_kind.rs:3-9` | `Gray, Color, Any, Value` | Matches D-SUITE's node `Port` kinds |
| Saved graph | `crates/core/src/node.rs:8-35` | `Node.def: String` + param overrides | Plugin nodes save as `plugin.<id>.<node>`; no data bag on `Node` |
| Missing node | `crates/eval/src/node_execution.rs:471`, `engine/src/node_cmds.rs:54,186` | Load works; cook and edits error "unknown node" | Keep the node, show it as missing; proof `a_graph_with_a_missing_plugin_node_opens_and_says_so` |
| Undo | `crates/engine/src/session.rs:228,247-260` | `edit(label, f)`, `begin_group`/`end_group` | `UndoGroup` maps directly |
| Stub | `crates/ui-egui/src/plugin_manager.rs:1-2` (55 lines) | Empty window | replace with the kit manager |

### 5.4 TextureCraft (c80f93ef)

| Extension point | Where | Shape | Adapter hook |
|---|---|---|---|
| Layer effects | `crates/core/src/layer.rs:2169-2200` | Closed `EffectKind` enum with serde | `EffectKind::Plugin { id, params }` (D-SUITE row 6 right) |
| Compose | `crates/compose/src/eval.rs:484-492` | `match` on `EffectKind` | New arm that calls the raster profile per channel |
| Channels | `crates/core/src/channel.rs:7,235` | `Channel`, `ChannelFormat` | Raster channel-model descriptor |
| Texture sets | `crates/core/src/project.rs:49-60`; `engine/src/session.rs:447` | name + index, no id | Add stable ids before plugin data can point at a set |
| Project | `crates/core/src/project.rs:474-500` | No extension map | Add `plugin_data` |
| Brush input | `crates/paint/src/stroke.rs:74,101`, `paint/src/presets.rs:8` | Stamps from screen position and pressure | brush profile |
| Tools, panels | `crates/engine/src/session.rs:95`, `crates/ui-egui/src/docking.rs:28` | Closed `Copy` enums | `Plugin(u32)` |
| Placeholders | `crates/ui-egui/src/menus.rs:129` | `pythonConsole`, `plugins` greyed | Remove when the kit lands |
| Export | `crates/formats/src/export/mod.rs:95,356` | `FileFormat`, `ExportPreset` | io exporters beside the enum |
| Undo | `crates/engine/src/session.rs:704-730` | `edit`, `edit_merging` by label; no multi-command group found | `UndoGroup` = one `edit` closure |

## 6. The command spine (D-SUITE F4)

| App | `CommandSpec` | Fields beyond id/label/params/run | Execute | Grouping | Edits-document flag | Control |
|---|---|---|---|---|---|---|
| EffectCraft | `ec/crates/engine/src/cmd.rs:107` | menu, shortcut, alt_shortcuts, enabled, journal | `session/dispatch.rs:9` | `Session::edit(label, merge)` `session/edit.rs:10`; script groups `script/src/runtime.rs:266` | none (`journal` = replay) | MCP + JSON lines `crates/automation/src/lib.rs:5-9` |
| FilmCraft | `filmcraft/crates/engine/src/commands.rs:23` | menu, shortcut, enabled, journal, named | `engine/src/lib.rs:851` | `edit`, `edit_merged`, `edit_group` `lib.rs:1040,1061,1082` | none (`journal`) | JSON lines `ui-egui/src/control.rs`; `crates/automation` |
| PhotoCraft | `photocraft/crates/engine-core/src/registry.rs:16` | menu, shortcut, enabled, journal | `session/execute.rs:14` | `edit(label, f)` `execute.rs:220`; no multi-command group found | none (`journal`) | `ui-egui/src/services.rs`; `crates/automation/src/rpc.rs:290` |
| VectorCraft | `vectorcraft/crates/engine/src/cmd.rs:137` | menu, shortcut, enabled, journal, schema | `session/execute.rs:61` | `begin_undo_group`/`end_undo_group(cancel)` `session/undo.rs:10,83` | none (`journal`) | `crates/mcp/src/server.rs` |
| FigCraft | `figcraft/crates/engine/src/cmd.rs:36` | history; menu and shortcut come from `catalog` | `session/exec.rs:72` | `grouped(label, f)` `session/undo.rs:266`; `batch` `:204` | `history` | `crates/mcp/src/server.rs` |
| AniCraft | `anicraft/crates/engine/src/lib.rs:135` | menu (a string), shortcut, mutates; no `enabled` | `lib.rs:769` | `begin_gesture`/`end_gesture` `lib.rs:662-664`; `execute_nested` `:986` | `mutates` | `crates/cli/src/{mcp,control}.rs` |
| SoundCraft | `soundcraft/crates/engine/src/cmd.rs:76` | menu, shortcut, enabled, journal, undoable, view; `run` takes `&mut Engine` | `engine/src/lib.rs:440` | `execute_merged(key)`, `hold_merge` `lib.rs:510,533` | `undoable` | `ui-egui/src/control.rs`; `crates/automation/src/mcp.rs` |
| DesignCraft | `designcraft/crates/engine/src/cmd.rs:88` | menu, shortcut, enabled, journal, undoable | `engine/src/lib.rs:681` | nested commands join the outer step (`in_undo_step`, `lib.rs:709-711`) | `undoable` | `crates/mcp/src/{server,headless}.rs` |
| LightCraft | `lightcraft/crates/engine/src/cmd.rs:59` | menu, shortcut, enabled, journal, explicit_targets | `engine/src/lib.rs:607` | `commit(label, Op)` + `merge_undo(n)` `lib.rs:733,869` | none (`journal`) | `crates/mcp/src/{server,backend}.rs` |
| MaterialCraft | `materialcraft/crates/engine/src/commands.rs:12` | menu, shortcut, enabled | `commands.rs:105` (free fn) | `edit`, `begin_group`/`end_group` `session.rs:228,247,254` | none | `crates/automation/src/bridge.rs` |
| TextureCraft | `texturecraft/crates/engine/src/commands.rs:14` | menu, shortcut, enabled | `commands.rs:202` (free fn) | `edit`, `edit_merging` `session.rs:704,709` | none | `crates/automation/src/{server,bridge}.rs` |

Verdict on "copy-pasted in all eleven":
- **Holds:** every app has a static table of `fn` pointers keyed by a string id with a params doc string, one
  execute entry, snapshot undo with rollback on error, and MCP or JSON-lines control over the same ids.
- **Differs:** `enabled` is missing in AniCraft and FigCraft. `menu` is a slice in nine apps, a `&str` in AniCraft and
  external in FigCraft. `run` takes `&mut Engine` in SoundCraft and `Value` by value in EffectCraft, FilmCraft and
  PhotoCraft. MaterialCraft and TextureCraft execute through a free function. Extras such as `named`,
  `explicit_targets`, `schema`, `view` and `alt_shortcuts` are local.
- **Edits-document flag:** only four apps declare it (`undoable` ×2, `history`, `mutates`). Five decide undo inside
  `run` by calling an edit closure. Two have nothing. So `AccessTable` cannot derive `EditDocument` from the spec in
  seven apps; adapters must list it, or the conformance suite must detect it by diffing the document around a probe call.
- **Grouping:** every app has a primitive that makes one undo step from a closure or a span of calls, but the span forms
  differ (closure, begin/end, merge key, nested-in-command). PhotoCraft and TextureCraft offer only a single `edit`
  closure. The `UndoGroup` trait is a closure, so both fit.

craft-libs at 4fbe743a6 has no shared command registry. The shared pieces are `craft-keymap::CommandDef` with
`CommandRef` (`craft-libs/crates/keymap/src/keymap/command.rs:73-90`), `craft-menu` over `CommandRef`
(`crates/menu/src/lib.rs:1-8`), `craft-control-protocol` (authenticated JSON-lines framing,
`crates/control-protocol/src/lib.rs:1`), `craft-automation` and `craft-mcp-server`. VectorCraft feeds runtime
`CommandDef`s from its plugin snapshot (`vectorcraft/crates/ui-egui/src/keymap.rs:209`), as D-SUITE says. D-SUITE R1
(kit independent of craft-libs) still fits: `CommandBridge` emits plain rows that each adapter turns into
`CommandDef`s.

## 7. Good parts of SoundCraft's hosts

| Decision | Where | Verdict | Why |
|---|---|---|---|
| One trait for built-in and hosted processors; `process` never allocates or panics; sizes fixed in `prepare` | `dsp/src/lib.rs:10-12,190-208` | adopt as audio-rt's shape | Proven on 31 built-ins (`dsp/src/plugins.rs:20`) and three formats |
| Create, prepare and drop instances off the audio thread; adopt and retire lists | `mix/src/lib.rs:23-40`, `instances.rs:28-35` | adopt | The only safe way to host code that allocates on load |
| Branch-free NaN/inf check, silence and bypass until reset, failure count for the UI | `mix/src/strip.rs:503-516`, `instances.rs:96-108` | adopt | Cheap and already tested |
| Latency clamp so a bogus report cannot stall a bounce | `mix/src/strip.rs:71-73` | adopt | Same guard for kit plugins |
| Fixed event queue with reserved release slots | `clap-host/src/plugin.rs:13-16,93-106` | adopt for audio-rt event arrays | Stuck notes are the worst audio bug |
| Refused state kept, never overwritten by defaults | `playback/src/callback.rs:1004-1018`, `playback/src/tests.rs:539` | adopt | Protects user data when a plugin version changes |
| Editor edits coalesced per gesture, state read once per gesture | `ui-egui/src/app/plugins.rs:1-24,116-123` | adopt | One undo step per drag |
| State reader usable while the instance processes | `dsp/src/lib.rs:296-307` | adopt | Saves never wait on the audio thread |
| `unsafe` only in a private `ffi` module per host | `clap-host/src/lib.rs:8-9` | adopt for `foreign` | Keeps the audit surface small |
| Leaked `&'static PluginInfo` per type | `clap-host/src/registry.rs:113-160` | reject | Fine in-process, wrong for a store that installs and removes |

Done badly: in-process scanning (`registry.rs:54-57`); instantiating to learn parameters on the UI thread
(`registry.rs:200-213`); synchronous scan on a button click (`plugin_menu.rs:150-156`); main bus only; block-rate
parameters; tail ignored by bounces; CLAP has no tail and AU has no editor; process-wide `Mutex` registries; no crash
containment (`clap-host/src/lib.rs:10-11`).

## 8. Purge list with replacement proofs

| App | Delete | Blocked on | Proofs that must pass first |
|---|---|---|---|
| SoundCraft | Nothing if owner decision 3 (§2.9) passes; the three host crates move into the kit's `foreign` backend | S-AUDIO, S-FOREIGN | the `fixture_e2e.rs` suites of `clap-host` and `vst3-host` run against the helper; `clap_e2e.rs:47,73,84`; `mix/src/tests.rs:611,683,704,727,748,831,1026,1066`; `a_crashing_binary_at_scan_is_listed_as_failed_and_the_app_lives`; the §2.2 new tests |
| SoundCraft (if decision 3 fails) | `crates/{clap,vst3,au}-host` (10.3k src + 2.9k tests), `mix/src/instances.rs` third-party arms, `plugin_menu.rs` hosted rows, `engine/src/cmd/{clap,vst3}.rs` | owner | none can pass: users lose their instruments (RULES 2). Do not purge |
| AniCraft | `crates/plugins` (1,973), `cmds_plugin.rs`, `plugin_export.rs`, `player.rs` plugin host, `plugins_ui.rs`, `plugin_export_ui.rs`, their tests; port `examples/plugins/*` | S-FUNCTION, io display lists, DOC-CORE `motion` subset, S-WASMI | `plugin_tests.rs:87,116,140,176,209,274,299`; `plugin_kinds_tests.rs:59,97,127,145,168`; `example_plugins.rs:33,59`; `tests_actions.rs:149,175`; `wasm.rs:62`; frame-script id migration test (§3.3) |
| AniCraft | keep `cmds_macro.rs`, `macros_ui.rs` | - | - |
| EffectCraft upstream | already deleted on `plugins` (267b56c92); keep upstream `helper-host/src/video/` on the next merge | merge of `main` | `a_catalogue_entry_previews_its_effect_before_install`, `opening_a_project_with_a_missing_effect_offers_its_package`, `a_failing_render_shows_its_error_on_the_effect` close the three capability gaps in §4.2 |
| EffectCraft scripting | ScriptUI Panels folder, Startup/Shutdown scripts, scheduled tasks (later, under F8) | DOC-CORE, kit panels and tasks | the bundled `Layer Tools.jsx` panel (`engine/src/cmd/scripts.rs:128`) rebuilt as a kit panel and checked in the app |
| MaterialCraft | `ui-egui/src/plugin_manager.rs` (55) | kit manager | kit manager window opens from Tools ▸ Plugin Manager |
| TextureCraft | `menus.rs:129` placeholders | kit panels | the menu items run |

## Open questions

1. Does SoundCraft's session bundle (`craft-libs/crates/scraft-format/src/bundle.rs`) keep entries it does not know, so a
   sidecar could carry plugin data? Not traced.
2. Is `Route::Instrument { track, bus }` rendered anywhere outside `mix/src`? A grep of `mix/src` found no use.
3. Does any SoundCraft edit tool exist as a closed type, so `Tool::Plugin` means something? None was found.
4. Does the kit gate cap total request bytes per run the way AniCraft does (`runtime.rs:64-65`)? `cx/plugin-host/src/runtime/gate.rs`
   was not read for this.
5. Does EffectCraft on `plugins` show a kit effect's render error on the effect, as upstream did? Not found by grep.
6. Does the kit store keep an offline catalogue cache and report "restart needed" on remove, as the Plug-in Library did?
   Not checked.
7. PhotoCraft's grouping beyond one `edit` closure, and whether its `batch` (`crates/automation/src/rpc.rs:290`) is one
   undo step, were not traced.
8. Do AniCraft exporters see frames after frame scripts run (player state) or the raw timeline? `plugin_export.rs:268`
   suggests the timeline frame index; not confirmed.
