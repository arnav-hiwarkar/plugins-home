# Study of the three apps whose plugins run on the web (PhotoCraft, FigCraft, VectorCraft)

Date 2026-11-28. Read-only source study. No cargo, tests or app launches.

Revisions read:
- PhotoCraft `main` f7d76f5be
- FigCraft `main` d95c6a91
- VectorCraft `main` d35b46e311
- kit `craft-extensions` `plugins` 8420bd8
- home repo `docs/reference/designs/D-SUITE.md` as of 09a74d7

Paths are relative to each repo. `pc/` = photocraft, `fc/` = figcraft, `vc/` = vectorcraft, `cx/` = `craft-extensions/crates/`.

**Short answer**
1. All three run their own wasmi 2.0.0 interpreter, but only VectorCraft uses a Web Worker, and only for filters and install checks. PhotoCraft and FigCraft run plugins on the page thread, and VectorCraft runs live effects there inside drawing.
2. The kit's desktop runtime cannot be moved to the web as is. Host calls, forms and file pickers are synchronous re-entrant calls (`cx/plugin-host/src/runtime/wasm.rs:155-159`, `host.rs:115-121`). S-WASMI must be built on resumable host calls (pause, answer, resume), which FigCraft and VectorCraft already use.
3. Capabilities D-SUITE does not list are VectorCraft's JavaScript-runtime filters (`vc/crates/plugins/src/js.rs:1-24`), generators, the heavy-budget consent and the grants file sealed with a MAC. FigCraft adds offer-a-file saving and its team plugin directory. PhotoCraft adds N-channel pixels in every colour mode.
4. D-SUITE's widget profile is wrong in shape. A FigCraft widget plugin returns a node description that the app builds into real, locked document layers. Collaboration syncs those layers. Peers never re-run the plugin (`fc/crates/engine/src/extensions/widgets.rs:1-14,240-270`).
5. In each app, re-point the existing `plugin.run`, `plugin.<id>` and widget hooks to the adapter, pass the named proofs below, then delete. VectorCraft's JS engine stays as app automation, but its plugin use (`runtime: "js"`) needs an owner decision.

## 1. D-SUITE claims checked

| D-SUITE claim | Verdict | Evidence |
|---|---|---|
| F1 PhotoCraft: wasmi 2.0 filter ABI v1 + `plugin_cmds` + menus, ≈3.4k incl. tests | Correct | `pc/crates/plugins/Cargo.toml` (wasmi 2.0.0), `runtime.rs:14` (`ABI_VERSION = 1`). All plugin files total 3,352 lines, of which 3,050 are Rust (1,879 src, 1,171 tests) |
| F1 FigCraft: ABI v6, fuel, 64 MB, 14 imports, ≈8.3k | Numbers right, size low | `fc/crates/plugin/src/manifest.rs:11` (API 6), `sandbox.rs:49-64` (14 imports), `:94` (64 MiB). Rust total 9,703 (5,425 src incl. 868 SDK and examples, 4,278 tests) plus 561 doc lines. The `sandbox.rs:5` doc comment still says "version 4" |
| F1 VectorCraft (A) 18.9k + 4.4k glue + 8.3k tests | Low | `vc/crates/plugins` 19,560 (11,598 src, 7,962 tests). Glue 7,147 src (the table in §9), and about 17k lines of plugin tests in engine and UI |
| F1 VectorCraft (B) JS engine 56.9k + host 11.4k; (C) scriptcheck 7.4k | Grown | `vc/crates/js` 62,471 (44,387 src, 18,084 tests). Host `vc/crates/engine/src/script` 12,610 plus `cmd/scripts.rs` 852. scriptcheck 7,387 (4,886 src) |
| F1 VectorCraft "web worker" | Partial | Workers run filters and install checks only (`vc/crates/ui-egui/src/plugin_runs.rs:19-28`). Live effects run inside drawing (`vc/crates/effects/src/geometry.rs:464-468`). No worker path exists for live effects, exporters, importers or generators (**inferred** from `effect.rs`, `export.rs`, `import.rs`, `generate.rs`) |
| F0 "No app has a dynamic command row" | Wrong for these three | Each has one `plugin.run {id, …}` row: `pc/crates/engine-core/src/cmd/plugin_cmds.rs:297-306`, `fc/crates/engine/src/extensions/plugins.rs:697`, `vc/crates/engine/src/cmd/plugin.rs:2425`. PhotoCraft already inserts per-plugin menu rows `plugin.filter.<id>` (`pc/crates/ui-egui/src/menus/plugin_ui.rs:25-49`) |
| F3 "photo … apps have no time at all" | Wrong for PhotoCraft | `pc/crates/doc/src/lib.rs` `Document.timeline: Option<Timeline>`, `video.rs:61` (fps, duration, current frame), `Layer.video` frames (`video.rs:24`) |
| §2.4 "Data lives on any node, namespaced by plugin id. That covers FigCraft's node plugin data" | Incomplete | FigCraft data is a free `BTreeMap<String, String>` on every node with no namespace (`fc/crates/doc/src/node.rs:568`). Importers write `penpot.*` keys into it (`fc/crates/engine/src/cmd/file/load.rs:420-497`), and widgets reserve `figcraft.widget*` (`widgets.rs:28-41`). Values are strings, not bytes. VectorCraft data is document-level only, JSON, inside `Document.unknown["pluginData"]` (`vc/crates/doc/src/plugin_data.rs:14-46`) |
| §2.6 wasmi "module runs in a Web Worker when the app has one" | Incomplete | Render-time calls (VectorCraft live effects, any raster render) are synchronous inside the draw. They cannot move to a worker without changing the draw to async. See §5 |
| §2.6 only `runtime/` is swapped on wasm | Incomplete | `lifecycle` and `cache` are compiled out too (`cx/plugin-host/src/lib.rs:2-3,10-11`), and the store is file-system based. Without a web lifecycle there is no install, consent or load on the web |
| §2.10 widget: "`render(state) → display list` … deterministic so collaboration replays it" | Wrong | The plugin hands back a node description (`fc/crates/plugin/src/widget.rs:30-45`). FigCraft builds locked layers from it (`widgets.rs:240-270`). Those layers and the state key sync like any node edit (`fc/crates/collab/src/change.rs:183`). A callback gets a fresh sandbox so its output depends only on the state (`widgets.rs:185-192`). No client replays the plugin |
| §3 row 7 PhotoCraft touch points `filters.rs:228`, `execute.rs:381`, `targeting.rs:248`, `filter_dialog.rs`, `trim_name` | Correct, incomplete | Add `install.rs:112,176`, `menus/facts.rs:230`, `filter_dialog.rs:366-368` (wasm file picker), `selection_cmds.rs:653-660` (the `trim_name` user) |
| §3 row 10 FigCraft `EffectKind::Plugin`, `ToolId::Plugin`, `ExportFormat::Plugin` | New capability, not a loss | FigCraft plugins have no raster, tool or exporter kind today. `save_file` is the only output path (`plugins.rs:347-366`) |
| §3 row 11 VectorCraft "effect registry instead of string `match`" | Not needed | Plugin effects already enter by id prefix `plugin.<id>` before the `match` (`geometry.rs:464-468`). The adapter keeps that hook |
| §3 row 11 "closed `Overlay` opened" | Probably not needed | `vc/crates/tools/src/lib.rs:77` already has generic marks (path, line, anchor, handle, label, highlight). Kit viewer marks can map onto them (**inferred**) |
| Brief: "manifest in `crates/ext-core`" | Wrong path | The plugin manifest is `cx/plugin-sdk/src/manifest.rs:14-46`. `ext-core` holds ids, catalogue, signature and palette |

## 2. PhotoCraft (f7d76f5be)

### 2.1 How it works end to end

- **ABI v1.** The module exports `memory`, `pc_abi_version` (must return 1), `pc_manifest` (packed `len<<32|ptr`), `pc_alloc` and `pc_filter(buf, len, w, h, channels, format, params, params_len)`. It has no imports at all, and any import refuses the module (`pc/crates/plugins/src/runtime.rs:208-214`, `docs/plugins.md` ABI table).
- **Limits** (`runtime.rs:43-57`):
  - module 32 MiB;
  - memory 512 MiB per instance, and 2 GiB per run across parallel bands (`parallel_bands`, `:63-66`);
  - band 4 MiB;
  - fuel 50 M per call plus 4,000 per sample, handed out in 20 M slices (`:17`, `:274-297`);
  - recursion 1,024;
  - wall clock 60 s on native only. The web build has fuel alone (`:38-40`, `:96-100`).
- **Engine.** wasmi with fuel, `EnforcedLimits::strict()` and portable dispatch (`runtime.rs:204-206`). Portable dispatch is chosen because the tail-call dispatcher can overflow the host stack (`docs/plugins.md`). A pre-check refuses a crafted code section that panics wasmi 2.0 (`runtime.rs:146-168`).
- **Fresh instance per band** (`runtime.rs:259-271`, `:301-336`). No state survives a call.
- **Pixels.** Interleaved normalised `f32` samples in the document's own colour model. `format` packs depth, the alpha flag and the mode code (Bitmap, Gray, Indexed, RGB, CMYK, Multichannel, Duotone, Lab), see `apply.rs:12-33`. Bands are tile-aligned rows, read with clamped edges and grown by the manifest `overlap` up to 256 px (`apply.rs:50-71,107-133`, `manifest.rs:13`). The host injects `_image` (x, y, size, canvas size, mode, depth, alpha, channels) into the params JSON (`apply.rs:174-181`).
- **Selection.** The output area is cut to the selection bounds, and each pixel is mixed by the selection coverage, the same as a built-in filter (`apply.rs:79-91,195-218`). NaN and Inf output keep the original sample, and integer depths and alpha are clamped (`apply.rs:205-212`).
- **Targeting.** `plugin.run` follows the Channels panel target (alpha channel, Quick Mask, layer mask) through `channel_surface_for_filter` (`plugin_cmds.rs:116-119`, `targeting.rs:112-120,248`). It honours Lock Transparency (`plugin_cmds.rs:120-131`) and is refused in Bitmap mode (`execute.rs:378-381`).
- **Destructive vs smart.** On a pixel layer the surface is replaced inside `s.edit(label, …)`, one undo step (`plugin_cmds.rs:113-132`). On a smart object it appends `SmartFilter { command: "plugin.run", params: {id, params} }` (`plugin_cmds.rs:133-141`, `pc/crates/doc/src/lib.rs:635-642`). Re-render dispatches from `apply_filter_to_surface_in` (`pc/crates/engine-core/src/filters.rs:227-230`) to `apply_to_surface` (`plugin_cmds.rs:152-158`). A missing or failing plugin returns `None`, so the cached pixels stay.
- **Persistence.** Smart filters are saved in `.pcraft` as generic command plus JSON (`pc/crates/format/src/manifest.rs:329`). PSD export writes only known filters. Others become a warning, "smart filter … was not written to PSD" (`pc/crates/io/src/smart_map/export.rs:364-372`), and a plugin id is not known there (**inferred** from `item_for_filter`, `:290`). No plugin data lives in documents. The installed set is process-wide (`registry.rs:14`), loaded from a preference folder on native (`plugin_cmds.rs:206-217`).
- **UI.** Filter › Plug-ins gets one row per plugin (`plugin_ui.rs:25-49`). A plugin with params opens the generated filter dialog with live preview (`plugin_ui.rs:72-75`). The preview runs on a reduced proxy, and `"unit": "px"` params are divided by the proxy factor (`manifest.rs:281-306`, `filter_dialog.rs:145-146,1312-1316`).
- **Web.** Install takes base64 `data`. Path and folder installs are refused on wasm (`plugin_cmds.rs:191-199,227-230`). Bands run one at a time on the page thread (`apply.rs:145-156`). Nothing persists across page loads (**inferred**: no web store in `pc/apps/photocraft-web/src`).

### 2.2 Capabilities (PhotoCraft f7d76f5be)

| Capability | Code path | Author gets | Kit contract | Adapter work | Replacement proof |
|---|---|---|---|---|---|
| Destructive filter on pixel layer | `plugin_cmds.rs:105-132` | in-place pixels, one undo step | raster `Render` (`cx/plugin-sdk/src/wire.rs:18`), D-SUITE raster mode `Destructive` | run kit render inside `s.edit` | `example_invert_matches_builtin_invert_and_round_trips_the_registry` (`plugin_cmds/tests.rs:88`) through the kit |
| Smart (live) filter on smart object | `plugin_cmds.rs:133-158`, `filters.rs:227-230` | re-run on every re-render | raster mode `Live` (D-SUITE §2.10), missing in kit | record `SmartFilter{command:"plugin.run"}` with kit id; re-render calls kit | the existing smart-object case (`plugin_cmds/tests.rs:116-124`) plus a **new** `a_plugin_smart_filter_survives_save_and_reopen` (none exists today) |
| N channels in document colour mode | `apply.rs:12-46` | CMYK, Lab, Gray, Multichannel, Duotone, Indexed samples, alpha flag | missing, as kit `Pixel = [f32; 4]` (`cx/plugin-sdk/src/wire.rs:14`); D-SUITE channel-model descriptor | declare accepted models; host converts or refuses | `example_invert_inverts_colour_at_every_depth` (`tests/it/abi.rs:79`) extended to CMYK and Lab documents |
| Selection feather and area | `apply.rs:79-91,195-218` | output limited and mixed by selection | none in kit; app-side | adapter mixes after render | `bands_are_seamless_and_selection_blends` (`abi.rs:100`) |
| Channel, mask, Quick Mask target | `targeting.rs:112-120,248` | filter a single channel surface | none; app-side | adapter passes the target surface as a 1-channel image | in-app check that runs it on an alpha channel and on Quick Mask |
| Neighbourhood (`overlap`) and canvas area | `manifest.rs:13,25-31,108-129` | halo up to 256 px, canvas fill | kit halo and ROI (`cx/plugin-host/src/plugin.rs` band windows) | map overlap to input reach | `params_and_image_context_reach_the_plugin` (`abi.rs:124`) |
| Param schema with px units and preview scaling | `manifest.rs:36-43,281-306` | slider, int, bool, choice; px params scaled in proxy | kit `ParamKind` (`wire.rs:524`), `RenderCx.scale` (`wire.rs:731`) | adapter sets `scale`; keep host `preview_factor` floor | `preview_scales_the_plugin_pixel_params` (`plugin_cmds/tests.rs:182`) |
| Hostile-module safety | `runtime.rs:146-168,192-235`, `apply.rs:185-187` | errors, never panics | kit validate + runtime traps | none | `hostile_modules_fail_quickly`, `malformed_and_oversized_modules_are_refused`, `a_code_section_claiming_no_functions_but_many_bytes_is_refused` (`abi.rs:161,190,284`) on both backends |
| Lock Transparency, Bitmap refusal | `plugin_cmds.rs:120-131`, `execute.rs:378-381` | built-in parity | none; app-side | keep the id in those lists | `locked_layers_refuse_plugin_filters`, `bitmap_documents_refuse_plugin_filters_but_keep_plugin_management` (`plugin_cmds/tests.rs:235,354`) |
| Menu rows and dialog | `plugin_ui.rs:25-76` | Filter › Plug-ins row, generated dialog | D-SUITE `CommandBridge` | feed bridge catalogue to the rows | `installed_plugins_appear_under_filter_plugins_and_run`, `plugin_menu_path_stays_untranslated_in_other_languages` (`plugin_ui.rs:83,111`) |
| Install from bytes on web | `plugin_cmds.rs:169-199` | base64 install | kit store, desktop only | web store (§5) | in-app web check that installs and runs the invert example in the web build |
| Folder and preference loading | `registry.rs:103-117`, `plugin_cmds.rs:206-246` | Additional Plug-ins Folder | kit `ext-store` registry + lifecycle | none | `preference_folder_is_loaded` (`plugin_cmds/tests.rs:333`) replaced by a kit install test |

## 3. FigCraft (d95c6a91)

### 3.1 How it works end to end

- **ABI.** The module exports `memory` and `figcraft_run(input_len) -> i32`. It imports from module `figcraft`: `call`, `selection`, `reply_len`, `reply_read`, `log`, `notify`, `set_output`, `ui_show`, `ui_close`, `setting_get`, `setting_set`, `setting_delete`, `widget_render`, `save_file` (`fc/crates/plugin/src/sandbox.rs:49-64`). Imports are checked by name and exact signature (`:282-314`). Input is JSON `{api, command, params, selection}` plus `event`/`values` for panels and `widget` for widgets (`:28-30`).
- **Limits** (`sandbox.rs:89-103`):
  - fuel 1e9 per call, plus 10,000 per host call, plus 1 per byte copied (`:423-441`);
  - memory 64 MiB, module 16 MiB;
  - 100,000 host calls and 16 MiB per message;
  - 1,000 log lines, 8 KiB per line, 1 MiB of log.
  There is **no wall clock** on any platform. Fuel is the only stop.
- **Pause and resume.** A host function stores a `Request` and traps. The run loop answers it with `&mut dyn Host`, then resumes (`sandbox.rs:173-184,352-386`). So the wasmi store never borrows the host. This is the shape a web backend needs (§5).
- **Instances.** A run gets a new `Instance`. An open panel keeps its instance, so module memory persists across callbacks (`plugins.rs:72-83`, `sandbox.rs:32-33`). A widget callback always gets a fresh one (`widgets.rs:185-192`).
- **Permissions.**
  - `access: read|write`, plus `commands: ["id", "prefix*"]` (`manifest.rs:88-112`), plus `saveFile` (API 4, `:363-364`).
  - A hard denylist covers files, docs, versions, app, prefs, plugins, libraries, undo/redo, batches, collab and window (`plugins.rs:117-143`).
  - Param-aware refusals cover `path` keys, nested previews and widget data at any depth (`plugins.rs:148-211`).
  - Read-only is checked after the fact. The command runs in a nested group, and if the document `Arc` changed the call is rolled back (`plugins.rs:261-272`).
- **One undo step.** `call_plugin` wraps the whole run in `s.grouped(label, …)`, which rolls back on any failure (`plugins.rs:561-582`). `grouped` holds live sync for the group (`fc/crates/engine/src/session/undo.rs:266-296`, `sharing/live/sync.rs:85-89`), so collaborators receive one batch (**inferred** from `live_hold`).
- **Declarative panels.** `Panel { title, controls: Vec<Param> }` with text, number, boolean, select, colour, list, slider, button, note and image (`manifest.rs:162-180,401-445`). The plugin is called back with `event` and `values`. A field keeps the user's value when the plugin redraws without one (`Panel::values`, `manifest.rs:435`).
- **Canvas widgets** (API 3-6). The plugin returns `WidgetRender` (frame, text, rectangle, ellipse, image, line, svg). Limits are 256 nodes, depth 16, 16 KiB state, 4 MiB description and 1 MiB per image (`widget.rs:9-45`).
  - **Render.** The engine deletes the widget's children and builds layers from the description, locked (`widgets.rs:240-270`).
  - **State.** State and menu sit in node plugin data `figcraft.widget.state` and `figcraft.widget.menu`. Click targets, fields and hover styles are plugin-data markers on child layers (`widgets.rs:28-41`).
  - **Hit-test.** The canvas tool asks `target_at`/`field_at`, which walk the widget subtree for marked parts under the point (`widgets.rs:55-81`, called from `fc/crates/engine/src/canvas/tools/click.rs:74,187`, `pointer.rs:277-295`, `textedit.rs:120-130`).
  - **Hover.** Hover is a local preview that is not undone, saved or synced (`widgets.rs:118-131`).
  - **Sync.** It works because the built layers are ordinary nodes (`widgets_tests.rs:352` `widget_state_syncs_in_a_live_session`). Plugins cannot write `figcraft.widget*` keys (`plugins.rs:166-169`).
- **Per-node data.** `node.set {pluginData: {k: v}}` writes free string keys (`fc/crates/engine/src/cmd/props.rs:1116-1123`). Collaboration syncs the field as `Prop::PluginData` (`collab/src/change.rs:183`) and merges keyed maps by key, not position (`collab/src/merge.rs:191-194`). There is no document-level slot (`fc/crates/doc/src/lib.rs:200-250`); pages carry it instead (`plugin_data_tests.rs`).
- **Settings.** Settings are kept in preferences per plugin, 64 KiB cap (`plugins.rs:22-23,317-345`, `prefs.rs:72-78`).
- **Save file.** The plugin offers bytes, a name and a MIME type. The host shows its own save dialog, or a download in the browser. The plugin never sees a path. One file per run, 16 MiB (`plugins.rs:216-232,347-366`).
- **Directory server.** It is a real store on the team's own `figcraft-server`:
  - bundles published with the server key, listed, searched and fetched;
  - hash-named on disk, SHA-256 checked on fetch;
  - a version is refused unless newer; caps on versions and bytes, a serve budget of 32 MiB/s (`fc/apps/figcraft-server/src/directory.rs:1-60`);
  - on the client, install needs `confirm: true` and a matching hash, the module is compiled and never run (`fc/crates/engine/src/extensions/plugin_directory.rs:1-11`);
  - no signatures and no publisher accounts (`docs/plugins.md:549-552`);
  - scripts cannot reach it in the browser (`plugin_directory.rs:29`).
- **Web.** The same engine runs on the page thread. There is no plugin code in `fc/apps/figcraft-web/src`. Import takes `{manifest, wasm}` base64 and lasts for the page only (`plugins.rs:40-42`, `docs/plugins.md:153,217-220`).

### 3.2 Capabilities (FigCraft d95c6a91)

| Capability | Code path | Author gets | Kit contract | Adapter work | Replacement proof |
|---|---|---|---|---|---|
| Commands with params, menus | `manifest.rs:33-58`, `plugins.rs:534-558` | menu commands, typed params | kit `CommandSpec`, forms | `CommandBridge` rows | `parameters_defaults_and_notifications_reach_the_plugin` (`plugins_tests.rs:278`) |
| Call any app command | `sandbox.rs:490-497`, `plugins.rs:254-288` | the full command surface | `CoreHostCall::Command` via `Host::access` (`cx/plugin-host/src/runtime/gate.rs:58`) | `AccessTable` from `DENIED` + param refusals | `files_dialogs_history_and_plugins_are_off_limits`, `read_only_plugins_and_allowlists_are_enforced` (`plugins_tests.rs:181,132`) |
| Prefix allowlist | `manifest.rs:104-112` | narrowed command set | missing in kit manifest (`cx/plugin-sdk/src/manifest.rs:14-46`) | manifest field read by `AccessTable` | same as above |
| Read-only by post-check | `plugins.rs:261-272` | read access really cannot edit | missing; kit trusts `Access` class | `UndoGroup` compares document identity | `read_only_plugin_cannot_publish_to_server` (`plugins.rs:723+`) |
| One undo step, rollback, collab batch | `plugins.rs:561-582`, `undo.rs:266-296` | atomic run | D-SUITE `UndoGroup`, `DocEdit` | map to `grouped` | `a_run_reads_the_selection_and_its_edits_are_one_undo_step`, `traps_endless_loops_and_memory_hogs_roll_back` (`plugins_tests.rs:104,228`) |
| Declarative panel, persistent instance | `plugins.rs:72-112`, `manifest.rs:401-445` | panel with callbacks, memory kept | kit panels `Widget` (`cx/plugin-sdk/src/wire.rs:2107`), retained panels | none beyond dock slot | `a_panel_round_trip_keeps_state_and_edits_are_one_undo_step_per_callback` (`plugin_panels_tests.rs:120`) |
| Settings | `plugins.rs:317-345` | per-plugin JSON store | kit settings (`manifest.settings`) | none | `settings_persist_across_runs_per_plugin_and_are_capped` (`plugin_panels_tests.rs:176`) |
| Offer a file to save | `plugins.rs:347-366` | export without a path, works in browser | partial, as kit `PickFile` + `WriteFile` (`gate.rs:27-40`) needs a path | new core call "offer file" | `save_file_tests.rs` cases through the kit; in-app browser download |
| Canvas widget | `widgets.rs`, `widget.rs` | plugin-owned layer, clicks, fields, menu, hover, panel (API 5), lines and SVG (API 6) | missing (D-SUITE widget profile, shape wrong) | adapter keeps `build`, hit-test hooks | `a_widget_is_inserted_and_clicked_as_one_undo_step_each`, `widgets_survive_save_reload_duplicating_and_export`, `widget_state_syncs_in_a_live_session` (`widgets_tests.rs:161,198,352`), `a_field_edit_syncs_in_a_live_session` (`widget_input_tests.rs:194`) |
| Per-node data, synced | `node.rs:568`, `props.rs:1116`, `change.rs:183` | key/value on any layer or page | kit `Place` only project/layer (`wire.rs:1621-1625`); DOC-CORE `Data` | map `(plugin, key)` to a string key | `node_get_reports_the_layer_data_node_set_wrote` (`plugin_data_tests.rs`) plus a live-session data sync check |
| Team plugin directory | `apps/figcraft-server/src/directory.rs`, `plugin_directory.rs` | publish, browse, update on own server | kit store + signed catalogue (`cx/ext-store`, `cx/ext-core/src/signature.rs`); no self-hosted source | owner decision | `installing_needs_confirm_and_a_matching_download` (`plugin_directory_tests.rs:147`) if kept |
| Web execution | page thread, same engine | plugins in browser | missing (S-WASMI) | web store, page backend | in-app web check that runs `swatch-grid` and the `counter` widget in the web build |

## 4. VectorCraft (d35b46e311)

### 4.1 The wasm plugin system (A)

- **Kinds.** Filter, Effect (live), Exporter, Importer, Generator (`vc/crates/plugins/src/manifest.rs:228-245`). The runtime is `wasm` or `js` (`:355-362`).
- **ABI v1.** Exports `vc_abi_version`, `vc_manifest` (or a manifest custom section), `vc_alloc`, `vc_run(input, len, params, len) -> len<<32|ptr` (`runtime.rs:17,333,398-411`). API levels 1-3 add host imports, painted and appearance output, `inputs`, `writes` and `context` (`permissions.rs:15-41`).
- **Imports** from module `env`, each gated by a permission (`host.rs:32,234-255`):
  - `vc_progress`, `vc_cancelled`, `vc_log`;
  - `vc_settings_get/set/delete`, `vc_cache_read/write/clear`;
  - `vc_call`, `vc_call_result`.
- **Wasm features** are pinned with wasmparser before wasmi reads the module. Allowed are mutable globals, sign extension, saturating conversions, multi-value, bulk memory, reference types, tail call, extended const, floats. SIMD, memory64 and multi-memory are off (`runtime.rs:37-47,89-106`).
- **Limits** (`runtime.rs:157-173`):
  - module 32 MiB, memory 512 MiB (input plus params may use half), output 64 MiB;
  - fuel 50 M plus 4,000 per input byte, slices of 20 M;
  - wall 60 s, measured with `web-time` on the web (`:143-145`);
  - heavy filters 1e9 fuel and 300 s, granted once at install (`:111-114`, `manifest.rs:334-343`);
  - "Large" preference 250 M (`:119`);
  - live effect 5 s (`effect.rs:34`), first view 2 s shared (`deferred.rs:27`).
  Compiling costs no fuel, so a first run is not charged for translation (`runtime.rs:22-29`).
- **Resumable runs.** `begin_run` and `resume_run` return `Step::Call { command, args }` or `Step::Done` (`runtime.rs:208-214,815-838`). The page answers each command call and the run goes on. Desktop uses the same path with a bridge closure (`:788-808`).
- **Permissions.** Ten: `doc.read`, `doc.write`, `state`, `effect.render`, `export.write`, `import.read`, `progress`, `settings`, `cache`, `commands` (`permissions.rs:59-107`).
  - A manifest without permissions gets the ones its kind implies.
  - `ui.panel` and `ui.tool` are reserved and refused (`:55`).
  - A grant records id, module SHA-256 and permissions. Other bytes need new approval (`permissions.rs:283-295`, `registry.rs:60-66`).
  - The grants file carries a generation and a MAC from the user key store (`vc/crates/engine/src/store.rs:17-25`).
- **Command calls.** `commandAllowlist` lists exact ids and needs the `commands` permission (`manifest.rs:684,876-885`).
  - A denied prefix list covers plugin, script, action, files, clipboard, prefs, view, app and undo (`vc/crates/engine/src/cmd/plugin_call.rs:12-20,33`).
  - Everything else must be in a reviewed allow list, so a new command is refused until someone decides (`plugin_call/reviewed.rs`, 769 lines).
  - File-naming arguments are refused at any depth.
- **Live geometry effects.** The effect id is `plugin.<id>` inside a node's `Appearance` stack. Drawing calls it from `apply_unchecked` (`vc/crates/effects/src/geometry.rs:464-468`).
  - The plugin gets the geometry plus read-only fills and strokes (`effect.rs:1-16`).
  - Results are cached by installation, params, input geometry and paints: 512 entries, about 50 MB of anchors (`effect.rs:36-41`).
  - Failures are cached and draw the input. The first view defers stages past its budget (`deferred.rs:1-19`).
  - `paintOutput` returns pieces with their own paints. `appearanceOutput` adds opacity, blend and built-in effects (`painted.rs:1-19`).
- **Filters.** Input is JSON objects, the selected paths with geometry and paints, plus type, image and symbol instance when `inputs` asks (`manifest.rs:263-271`, `lib.rs:21-30`). Output is keep, change or add, applied as one edit. Data kept per plugin goes to `Document.unknown["pluginData"][id]` with the `state` permission (`vc/crates/doc/src/plugin_data.rs:14-46`).
- **Generators.** Art drawn from params is kept with them in a generated-art group and redrawn on edit. Opening, drawing and exporting never run the plugin (`vc/crates/engine/src/cmd/plugin_generated.rs:1-14`).
- **Exporters and importers.** They add formats to File › Export and File › Open while installed (`cmd/fileio/formats.rs:992-1005`). The exporter gets the native file's JSON (`engine/tests/plugin_export.rs:74`).
- **Safe Mode.** No plugin loads or runs. Effects draw their input and are kept (`effect.rs:54-58`, `safe_mode.rs`).
- **Worker protocol (web)**, `PROTOCOL = 2` (`worker.rs:28-58`):
  - page to worker: `Check{module}`, `Run{module, manifest, input, params, limits, calls}`, `Answer(result)`;
  - worker to page: `Ready{protocol}`, `Checked`, `Progress{done,total}`, `Call{command,args}`, `Done(result, logs)`;
  - framing is a `u32` length, a JSON header and blobs (`:61-71`), posted as a transferred `Uint8Array` (`vc/apps/vectorcraft-plugin-worker/src/main.rs`, `vc/apps/vectorcraft-web/src/plugin_workers.rs:60-70`);
  - one worker per check or run, at most 4 workers and 8 queued;
  - terminated on Cancel, or 5 s past its budget (`plugin_runs.rs:52-59`);
  - a calling filter holds the session's undo step and refuses other edits until it ends (`plugin_runs.rs:25-27`);
  - web filter dialogs have no Preview (`vc/crates/ui-egui/src/dialogs/plugin.rs:15,716`).

### 4.2 Capabilities (VectorCraft d35b46e311)

| Capability | Code path | Author gets | Kit contract | Adapter work | Replacement proof |
|---|---|---|---|---|---|
| Object filter (vector in, out) | `objects.rs`, `objects/writes.rs` | edit, add, delete objects, one undo step | D-SUITE vector profile + DOC-CORE `vector-tree`; missing | objects JSON ↔ schema table | `object_filter_recolours_the_selection_as_one_undo_step`, `object_filters_add_replace_and_generate_objects` (`engine/src/tests/plugins.rs:65,138`) |
| Live geometry effect | `effect.rs`, `geometry.rs:464-468` | re-run on edit, cached, expandable | D-SUITE vector effect; missing | keep `plugin.<id>` hook; kit memo | `live_effect_plugins_reshape_editable_art_and_expand`, `live_effects_are_given_their_object_s_paints` (`plugins.rs:390,451`) |
| Painted output with appearance | `painted.rs` | per-piece paints, opacity, blend | missing | piece decode stays app-side | `a_painted_live_effect_draws_its_pieces_with_their_own_paints` (`plugins.rs:579`), `crates/render/src/tests/paintedbrush.rs` |
| First-view budget, deferral | `deferred.rs`, `engine/src/doc_state.rs:185-186` | heavy docs open responsive | missing | adapter or kit memo with budget | `the_first_view_defers_plug_in_effects_past_its_budget` (`plugins.rs:1638`) |
| Generator | `generate.rs`, `plugin_generated.rs` | regenerable art, params in doc | vector generator (D-SUITE §2.10 lists it); missing | keep `GeneratedArt` | `engine/tests/plugin_generate.rs` |
| Exporter / importer | `export.rs`, `import.rs`, `formats.rs:992-1005` | new file formats | D-SUITE io profile (D-AE X1); missing | register formats from kit | `an_exporter_adds_a_write_only_format_while_it_is_installed`, `an_importer_adds_a_read_only_format_while_it_is_installed` (`plugin_export.rs:49`, `plugin_import.rs:92`) |
| Document data per plugin | `plugin_data.rs:14-46` | JSON kept with doc; exporters read all | DOC-CORE `Data { node: None }`; kit `Place::Project` (`wire.rs:1621`) | map to `unknown["pluginData"]` | `filters_keep_their_data_with_the_document` (`plugins.rs:2006`), `an_exporter_finds_what_filters_keep_with_the_document` (`plugin_export.rs:149`) |
| Command calls with reviewed allowlist | `plugin_call.rs`, `reviewed.rs` | scripted edits | `Host::access` + D-SUITE `AccessTable` | seed table from `reviewed::ALLOWED` | `calls_see_each_others_changes_and_make_one_undo_step`, `a_call_whose_arguments_name_a_file_is_refused` (`engine/tests/plugin_call.rs:79,202`) |
| Progress, Cancel, log | `host.rs` | progress bar and Cancel | kit tasks `Progress`, `Cancel` (`gate.rs:8`) | none | `a_filter_that_reports_progress_shows_a_bar_and_sees_cancel` (`ui-egui/src/tests/plugin_runs.rs:307`) |
| Settings and cache | `storage.rs`, `engine/src/store.rs` | private settings and clearable cache | kit settings and `CacheGet/Put` (`gate.rs:51-55`) | none | `engine/tests/plugin_clear_cache.rs` |
| Heavy budget with consent | `manifest.rs:334-343`, `runtime.rs:111-114` | minutes of work, background, Cancel | missing (kit `Limits.work` 60 s fixed, `cx/plugin-host/src/plugin.rs:210-219`) | per-plugin budget tier in consent | `cancel_stops_a_heavy_filter_shown_in_its_progress_window` (`plugin_runs.rs:270`) |
| Grants per module hash, sealed file | `permissions.rs:283-295`, `store.rs:17-25` | re-approval on new bytes | kit `approve_digest` (`cx/ext-store/src/registry`) | none | kit registry tests |
| Safe Mode | `safe_mode.rs` | start with no plugins | kit lifecycle `safe_mode` (`cx/plugin-host/src/lifecycle.rs:179`) | wire app flag | `engine/tests/plugin_safe_mode.rs` |
| Web worker runs with command calls | `worker.rs`, `plugin_runs.rs` | page stays responsive | missing (S-WASMI) | host on page, guest in worker | the `on_the_web_*` tests (`plugin_runs.rs:586,632,654,790,878`) |
| JS-runtime object filter | `js.rs:1-24`, `runtime.rs:185-188` | write a filter in plain JS | fits no profile; no kit JS runtime | owner decision (§6) | `engine/tests/plugin_js.rs` |

### 4.3 The JS engine, automation or plugin system

Line counts (`wc -l` over `*.rs`; tests are files named `*test*` or under `tests/` plus inline `#[cfg(test)] mod` blocks):

| Part | Total | Src | Tests |
|---|---|---|---|
| `vc/crates/js` (ES5.1 interpreter, bytecode, GC, regex, Date, JSON) | 62,471 | 44,387 | 18,084 |
| `vc/crates/engine/src/script` (runner, DOM, ScriptUI, File/Folder, includes, startup) | 12,610 | 12,350 | 260 inline; the rest are in `engine/src/tests/script_io.rs` (2,631) and `engine/tests/script_*.rs` |
| `vc/crates/engine/src/cmd/scripts.rs` | 852 | 852 | 0 |
| `vc/crates/scriptcheck` (static `.jsx` checker) | 7,387 | 4,886 | 2,501 |

What `.jsx` automation does (`script/mod.rs:1-49`, `cmd/scripts.rs` `script.run` spec):
- `vc.run(id, params)` over every command not on the run's deny list, as one transaction with one undo step per changed document.
- A host-class document object model with `app`, documents, selection and page items (`script/dom.rs:1-17`). It follows an illustration app's published scripting model.
- `alert`/`confirm`/`prompt` and ScriptUI dialogs. `File`/`Folder` read in the script's own folder and write to temp, the script's data folder and dialog-granted paths. Grants are sealed by SHA-256 of the script.
- `#include`, `#targetengine` persistent named engines (desktop only), a Startup Scripts folder, and a Scripts menu.

Judgment:
- **Plain app scripting.** That covers the DOM, `vc.run`, ScriptUI, File/Folder, startup scripts, named engines and scriptcheck. These are compatibility with existing `.jsx` files, which a kit plugin cannot replace without the same engine. They match EffectCraft's kept scripting (ROADMAP F8). Keep them as app automation, outside the plugin system (D-SUITE decision 5 holds).
- **Plugin system.** `runtime: "js"` filters (`vc/crates/plugins/src/js.rs`) are a second plugin runtime in system (A). They have the same manifest, permissions, grants and budgets, a fresh realm per run, no `$`, `File` or `app`, and no clock (`js.rs:11-17`). A kit plugin must replace this or the owner must drop it.
- **What a kit plugin must replace from the JS side.** Only the JS filter runtime. Its abilities (objects in, objects out, progress, cancel) are the vector profile's. The missing piece is the guest language, not the contract.

## 5. Web runtime requirements (answer 1)

### 5.1 What runs where today

| | PhotoCraft | FigCraft | VectorCraft |
|---|---|---|---|
| wasmi | 2.0.0, `std, validate, stable, portable-dispatch` (`pc/crates/plugins/Cargo.toml`) | 2, same features (`fc/Cargo.toml:136`) | 2.0.0, same features (`vc/Cargo.toml:103`) + wasmparser 0.228 feature pin |
| Thread on web | page, one band at a time (`apply.rs:145-156`) | page | filters and install checks in Web Workers; live effects, export, import, generate on the page (**inferred**) |
| Fuel | 50 M + 4,000/sample, 20 M slices | 1e9 flat + 10k/host call + 1/byte | 50 M + 4,000/byte (heavy 1e9), 20 M slices, free compile |
| Wall clock on web | none (`runtime.rs:38-40`) | none anywhere | `web-time` `performance.now()` between slices (`vc/crates/plugins/Cargo.toml`, `runtime.rs:143-145`) |
| Memory cap | 512 MiB per instance, 2 GiB per run | 64 MiB | 512 MiB |
| Host calls | none | 14 imports, sync pause/resume on one thread | 12 imports; `vc_call` pauses across the worker boundary (`Step::Call`) |
| Data across | f32 samples copied into guest memory per band | JSON strings through a reply buffer | JSON objects in, JSON out; in a worker the module, input and params are copied in one message |
| Instance life | fresh per band | fresh per run, kept for an open panel | fresh per run or realm |
| Persistence on web | none (**inferred**) | page only | none (**inferred**: `attach_plugin_store` takes a `PathBuf`, `vc/crates/engine/src/store.rs:821`) |

### 5.2 What the kit does on desktop

- wasmtime with a process-wide engine and an epoch thread ticking every 50 ms (`cx/plugin-host/src/runtime/wasm.rs:22,39-61`). The web has no threads to tick.
- Wall-clock budgets of 2 s interactive and 60 s work (`plugin.rs:210-219`). There is no fuel.
- Memory 3 GiB per instance and replies up to 64 MiB (`wasm.rs:23-24`). A wasm32 page cannot give one guest 3 GiB.
- One import, `craft.host_call(ctx, req, len, bulk, bulk_len, out)`, and exports `craft_plugin_abi/call/alloc/free` (`wasm.rs:78,96-103`).
- A host call is answered **synchronously and re-entrantly**. A scoped thread-local closure calls `serve::guarded` while the guest is on the stack (`wasm.rs:155-159,226-228`).
- Persistent main and tool instances, plus a render pool sized by rayon threads (`runtime/mod.rs:80-82,304-314`).
- Compiled-module disk cache (`wasm.rs:76`). Lifecycle, cache and the runtime are all compiled out on wasm (`lib.rs:2-3,10-11,18-22`). `unavailable.rs` says "plugins run in the desktop app only".

### 5.3 What S-WASMI must match so no capability is lost

1. **Resumable host calls.** Build the wasmi backend on `call_resumable` with a host trap per `host_call`, as FigCraft (`sandbox.rs:352-386`) and VectorCraft (`runtime.rs:815-838`) do. The same guest then runs inline on the page (answer at once) or in a worker (answer by message). The kit's `HOST` thread-local closure must become a request/answer state machine on this backend.
2. **Fuel slices with a clock.** Fuel in slices of about 20 M, checking `performance.now()`, the cancel flag and the deadline between slices (VectorCraft). Keep the kit's budgets (2 s, 60 s) as wall time, plus a fuel ceiling for builds with no clock. Charge host calls and copied bytes (FigCraft `sandbox.rs:423-441`). Do not charge compilation (`vc/crates/plugins/src/runtime.rs:22-29`).
3. **Memory.** A per-instance cap of 512 MiB at most on the web, and a per-run total like PhotoCraft's 2 GiB budget (`pc/crates/plugins/src/runtime.rs:26-29,63-66`). The kit's 3 GiB cannot hold on wasm32.
4. **Module checks before wasmi.** Pin features with a validator (`vc/.../runtime.rs:37-106`). Refuse the code-section shape that panics wasmi 2.0 (`pc/.../runtime.rs:146-168`). Use strict limits and portable dispatch. The kit SDK must not emit SIMD for web targets, or `backend_parity` will diverge (**inferred**: wasmtime runs with relaxed SIMD on, `wasm.rs:45`).
5. **Worker split by origin.** Commands, tasks, imports, exports and install checks go in a worker (VectorCraft protocol). Render calls stay on the page, because drawing is synchronous (`vc/crates/effects/src/geometry.rs:464-468`). They need a shared first-view budget (`deferred.rs:27`) and a memo. The gate's existing origin split (`gate.rs:6-65`) is the natural seam.
6. **No threads.** The render pool and band parallelism are one-at-a-time on the web (`pc/.../apply.rs:145-148`). Tasks (`runtime/tasks.rs`) cannot use threads. They become worker jobs or page slices.
7. **Web lifecycle and store.** Install from bytes, consent, safe mode and an in-memory or browser-storage registry. Today all three lose installs on reload. Keeping installs across reloads would be better than any of them.
8. **Pixels and geometry across a worker.** Transfer buffers, do not copy them (VectorCraft posts a transferred `Uint8Array`, `plugin_workers.rs:60-63`). For raster, the band or plane layout must be identical on both backends.

### 5.4 Calls that make one synchronous kit API hard on the web

- `Host::form` and `Host::pick_file` return the user's answer synchronously (`cx/plugin-host/src/host.rs:115-121`). The wait is counted as `paused` (`runtime/serve.rs:405-422`). The page thread cannot block for a modal. These must be resumable.
- `HostCall::Command` re-enters the app session while the guest is paused (`gate.rs:58`). In a worker, the page must hold the undo group open across frames and refuse other edits, as VectorCraft does (`plugin_runs.rs:25-27`).
- Render reads such as `Layer`, `Source`, `Scene` and `Masks` (`gate.rs:41-50`) need the document during the call. They are fine inline on the page, and impossible in a worker without copying the document in.
- Blocking a worker on the page with `SharedArrayBuffer` and `Atomics.wait` would need cross-origin isolation headers. None of the three apps does this (**guess**: no such code found).

## 6. Profiles (answer 2)

| Capability | Profile | Note |
|---|---|---|
| PhotoCraft destructive and smart filter | raster (mode `Destructive | Live`) | Smart filter also needs the app to persist `{plugin id, params}` |
| PhotoCraft N-channel colour modes | raster channel-model descriptor | D-SUITE §2.10 has it; it must include Indexed, Duotone, Bitmap refusal |
| PhotoCraft canvas-area generator filter | raster (generator) | maps to kit generator effects |
| FigCraft commands, panels, settings, notify, log | core | |
| FigCraft command calls with prefix allowlist | core (`AccessTable` + manifest allowlist) | kit manifest lacks the allowlist |
| FigCraft offer-a-file | core | missing as a path-free call |
| FigCraft canvas widget | widget | must be "describe nodes, host builds them", needs DOC-CORE `vector-tree` writes inside the widget node |
| FigCraft per-node data | DOC-CORE `Data` | string-key mapping |
| FigCraft team directory | none (distribution) | fits no profile; it is a store source |
| VectorCraft filter, live effect, painted output, generator | vector | appearance output also needs DOC-CORE paints |
| VectorCraft `inputs` (type, image, symbol instance), `context` (artboards, layers, swatches) | DOC-CORE `vector-tree` + text | |
| VectorCraft exporter, importer | io (output kind `Document`) | exporter wants the whole native JSON |
| VectorCraft progress, settings, cache, safe mode, grants | core | |
| VectorCraft heavy budget consent | core | missing tier in kit limits |
| VectorCraft JS-runtime filter | **none** | a guest language, not a contract |
| VectorCraft `.jsx` automation | none (app automation) | outside the kit |
| Brush (PhotoCraft, VectorCraft) | brush | new; none of the three has brush plugins today |
| Infer (PhotoCraft) | infer | new; nothing to lose |

## 7. Document model (answer 3)

| | PhotoCraft | FigCraft | VectorCraft |
|---|---|---|---|
| Root | `Document` with `layers: LayerTree`, bottom to top (`pc/crates/doc/src/lib.rs:947-956`) | `Document.pages: Vec<NodeId>`, `nodes: OrdMap<NodeId, Arc<Node>>` (`fc/crates/doc/src/lib.rs:200-210`) | `Document.layers: Vec<Arc<Node>>`, `artboards: Vec<Artboard>`, `symbols` (`vc/crates/doc/src/lib.rs:183-235`) |
| Ids | `LayerId(u64)` (`lib.rs:63`); channels have none | `NodeId(u64)` (`fc/crates/doc/src/lib.rs:66`) | `NodeId(u64)` (`vc/crates/doc/src/node/ids.rs:6`); artboards `u32` (`artboard.rs:5`) |
| Parenting | `Group { children: Vec<Layer> }` inline (`lib.rs:331-333`), index derived (`layer_tree.rs:13,48`) | parent pointer + `children: Vec<NodeId>` (`node.rs:466-468`), `insert(node, parent, index)` (`lib.rs:495`) | inline `children: Vec<Arc<Node>>` in `Layer` and `Group` (`node/kind.rs:34-58`), no parent pointer |
| Node kinds | Raster, Group, Adjustment, Fill, Text, Shape, Smart (`lib.rs:658-666`) | Page, Frame, Group, Section, Rectangle, Ellipse, Polygon, Star, Line, Vector, Text, BooleanOp, Component, ComponentSet, Instance, Slice (`node.rs:84-146`) | Layer, Group, Path, Compound, Text, Image, SymbolInstance, Blend, Envelope, Mesh, Repeat, PlacedDocument, Intertwine, RulerGuide (`kind.rs:32-128`) |
| Non-node parts | alpha channels by index (`lib.rs:897`), selection as a surface (`:964`), masks as layer fields, smart filters as a list on `SmartObject` | styles, variables, images, comments at document level | appearance stack per node (`node.rs:68`), swatches, styles |
| Plugin data | none | `plugin_data: BTreeMap<String,String>` on every node (`node.rs:568`) | document-level only (`plugin_data.rs:14`) |
| Time | optional video timeline (`video.rs:61`) | prototype flows only | none |

Fit with D-SUITE §2.4 families:
- **`raster-layers` fits PhotoCraft's layer tree.** Three parts do not fit the "node with props" model. Channels have no id, so the schema needs synthetic refs by index. The selection is a coverage surface, not a node. Smart filters are an ordered list without ids, which needs `Ref` by index or new ids. The family also needs an optional `TimeBase::Frames` for video documents.
- **`vector-tree` mismatches on artboards.** In FigCraft a page contains frames, and a frame is a container. In VectorCraft an artboard is a region with a `u32` id outside the node tree, and art lives in layers (`artboard.rs:4-8`, `kind.rs:34`). "page/artboard" cannot be one container kind across both. Make `artboard` a non-container kind with a rect, and make `page` or `layer` the container.
- **Component vs symbol.** FigCraft `Component`/`Instance` hold node trees in the document. VectorCraft `SymbolInstance` points into `Document.symbols`, outside the tree. The family wrapper must allow a ref to a definition that is not a child.
- **Per-node data for VectorCraft is new app work.** `Node.extras` is the natural home (`node/extras.rs:11`). FigCraft data needs a key mapping `"<plugin id>.<key>"` with string values. It must keep refusing writes to `figcraft.widget*` and leave importer keys (`penpot.*`) alone.
- **Appearance.** A VectorCraft node's look is an ordered stack of fills, strokes and effects that live effects sit in. DOC-CORE needs `List(Struct)` props that are writable per item, or the vector profile cannot place a live effect.

## 8. Good parts (answer 4)

| Decision | Where | Verdict | Why |
|---|---|---|---|
| Resumable host calls (pause, answer, resume) | `fc/.../sandbox.rs:173-184,352-386`; `vc/.../runtime.rs:815-838` | **adopt** | The only design that runs one guest inline on the page and in a worker. Kit wasm.rs uses a re-entrant thread-local closure instead |
| Worker protocol framing (u32 header + blobs, transferred buffers, `PROTOCOL` version check in `Ready`) | `vc/.../worker.rs:28-71` | **adopt** | Small, versioned, zero-copy; refuses a stale cached worker |
| Fuel in slices with clock and cancel checks between | `pc/.../runtime.rs:274-297`, `vc/.../runtime.rs` | **adopt** for wasmi | Gives deadlines without an epoch thread |
| Compile charged no fuel | `vc/.../runtime.rs:22-29` | **adopt** | A first run otherwise fails where the slice boundary fell |
| Feature pin with a validator before wasmi | `vc/.../runtime.rs:37-106` | **adopt** | Same module accepted on both backends; errors name the proposal |
| Pre-check for the wasmi 2.0 panic shape, portable dispatch | `pc/.../runtime.rs:146-168,204-206` | **adopt** | Known interpreter panics and stack overflow must be refused before wasmi |
| Format hint for non-wasm files (PE, ELF, Mach-O, zip) | `pc/.../runtime.rs:174-188` | **adopt** | Good install error for people dropping native plugins |
| Per-run total memory budget bounding parallel bands | `pc/.../runtime.rs:26-29,63-66` | **adopt** | Fixes the kit's unbounded aggregate residency (runtime study defect 3) |
| Prefix allowlist in the manifest | `fc/.../manifest.rs:88-112` | **adapt** | Put it in the kit manifest; combine with a default-deny table |
| Reviewed default-deny allowlist for command calls | `vc/.../plugin_call.rs:12-20`, `reviewed.rs` | **adopt** | A new app command is refused until reviewed; FigCraft's denylist is default-allow |
| Param-aware refusals at any depth (`path`, widget keys) | `fc/.../plugins.rs:148-211`; `vc/.../plugin_call.rs` `names_file` | **adopt** | Command ids alone are not a safe boundary |
| Read-only enforced by document identity after the call | `fc/.../plugins.rs:261-272` | **adopt** | Catches commands mislabelled as queries |
| One undo step and collab batch per run or callback | `fc/.../plugins.rs:561-582`, `undo.rs:266-296` | **adopt** | That is D-SUITE `UndoGroup`, with live-hold included |
| Fresh instance per widget callback (state is the only memory) | `fc/.../widgets.rs:185-192` | **adopt** for widget | Two clients clicking get the same result from the same state |
| Widget as described nodes built by the host, plugin-data markers for hit parts | `fc/.../widgets.rs:240-270,55-81` | **adapt** | Sync, save, undo and export come free; the widget profile should hand a node description to DOC-CORE, not a display list |
| Offer a file, never a path | `fc/.../plugins.rs:347-366` | **adopt** | Works in the browser and needs no file permission |
| Grant tied to module SHA-256, grants file sealed with a MAC | `vc/.../permissions.rs:283-295`, `vc/crates/engine/src/store.rs:17-25` | **adapt** | Kit has `approve_digest`; add tamper evidence to the consent file |
| Heavy budget asked once at install | `vc/.../manifest.rs:334-343` | **adopt** | Legitimate long work without raising everyone's budget |
| Live-effect result cache keyed by params, geometry, paints; failures cached | `vc/.../effect.rs:11-13,36-41` | **adopt** | Same as kit memo; caching failures stops retry storms in drawing |
| First-view shared budget with listed deferrals | `vc/.../deferred.rs:1-27` | **adopt** | Opening a heavy file stays responsive, and the user sees what was skipped |
| Host scales px params for proxy previews and floors the proxy factor | `pc/.../manifest.rs:281-306` | **adapt** | Kit passes `RenderCx.scale`; keep the host floor so a minimum feature size is not clamped |
| Panel field values kept across redraw | `fc/.../manifest.rs` `Panel::values` | **adopt** if kit `Retained` lacks it (**unverified**) | Users do not lose typed values |
| Process-wide registry with a revision counter for menu caches | `pc/.../registry.rs:14-55` | **reject** | Kit lifecycle owns installs; global statics fight tests (`plugin_ui.rs:12-22` needs a mutex) |
| No imports at all (PhotoCraft) | `pc/.../runtime.rs:208-214` | **reject** | Too narrow, with no progress, cancel or log |
| Team directory with key-only publishing, no signatures | `fc/apps/figcraft-server/src/directory.rs` | **reject as is** | Kit's signed catalogue is the model; a self-hosted source could be a second signed catalogue (owner) |

What they do badly (do not copy):
- **No wall clock in FigCraft, and none on the PhotoCraft web build.** 1e9 fuel on the page thread can freeze the tab for many seconds (**inferred**). PhotoCraft gives 4,000 fuel per sample, so a large image gets a budget of minutes on the web (**inferred**).
- **Ignored cancellation.** PhotoCraft smart-filter re-render ignores the job's cancel context (`plugin_cmds.rs:152-158` takes no `JobCtx`). It also drops the error silently (`.ok()` at `:157`).
- **Web installs lost on reload** in all three.
- **No preview for web filters in VectorCraft** (`dialogs/plugin.rs:15,716`).
- **Three manifest formats, three permission vocabularies, three ABIs** (`doc.read` vs `access: read` vs none).
- **Free-form, unnamespaced node data in FigCraft.** Any plugin can read or overwrite another plugin's keys (`props.rs:1116-1123`).
- **A shell script in the example** (`pc/examples/plugins/invert-rs/build.sh`), against RULES 11.

## 9. Purge list and replacement proofs (answer 5)

Line counts are `wc -l`. "Rust" excludes docs and fixtures.

**PhotoCraft (3,352 lines in total; 3,050 Rust: 1,879 src, 1,171 tests)**

| Delete | Lines |
|---|---|
| `crates/plugins/` (src 1,546 incl. 268 inline tests; examples 80; `tests/it` 480; fixture `invert.wasm`) | 2,121 |
| `crates/engine-core/src/cmd/plugin_cmds.rs` + `plugin_cmds/tests.rs` | 312 + 375 |
| `crates/ui-egui/src/menus/plugin_ui.rs` | 127 |
| `crates/engine/examples/bench_plugin_invert.rs` | 49 |
| `examples/plugins/invert-rs/` | 145 |
| `docs/plugins.md` | 190 |
| Edits, not deletes: `Cargo.toml:39`, `engine-core/Cargo.toml:41`, `ui-egui/Cargo.toml:31`, `cmd.rs:104`, `lib.rs:134`, `install.rs:112,176`, `filters.rs:227-230`, `facts.rs:230`, `filter_dialog.rs:145-146,366-368,1312-1316`, `selection_cmds.rs:653-660` | |

Proofs, all through the kit adapter, before deletion:
- the eleven named tests in §2.2;
- a new `a_plugin_smart_filter_survives_save_and_reopen` (`.pcraft` round trip; PSD export warns);
- the invert example on 8, 16 and 32-bit RGB, CMYK and Lab;
- the in-app web check, installing from bytes and running under Filter › Plug-ins with preview in the web build.

**FigCraft (9,703 Rust: 5,425 src, 4,278 tests; plus 561 doc lines)**

| Delete | Lines |
|---|---|
| `crates/plugin/` (bundle 206, lib 25, manifest 495, sandbox 614, widget 439, tests 1,127) | 2,906 |
| `crates/engine/src/extensions/{plugins,widgets,plugin_directory}.rs` | 1,749 |
| `crates/engine/src/{plugins,plugin_panels,plugin_directory,plugin_data,widgets,widget_*}_tests.rs` | 2,182 |
| `crates/ui-egui/src/dialogs/plugins_ui.rs`, `canvas/widget_bar.rs`, `plugin*_tests.rs` | 794 + 113 + 529 |
| `apps/figcraft-server/src/directory.rs` + tests (only if the owner drops the directory) | 298 + 264 |
| `plugins/` (SDK 392, 4 examples 476) | 868 |
| `docs/plugins.md` | 561 |
| Edits: `collab/src/message.rs:784-850,980-982,1055`; server `store.rs:54,132,358,499,624`, `config.rs:11,313`; `engine/src/lib.rs:161`; `session/new.rs:31`; `prefs.rs:72-80`; `sharing/live/types.rs:343,492` | |

Proofs:
- the named tests in §3.2, run through the adapter;
- a live-session test where a widget click on one client changes state and layers on another, and undo on the clicking client reverts only its step;
- the in-app web check running the four examples (`plugins/examples/*`) in the web build.

**VectorCraft (A only; 19,560 crate + 7,147 glue src + about 17,000 glue tests)**

| Delete | Lines |
|---|---|
| `crates/plugins/` (11,598 src, 7,962 tests) | 19,560 |
| `crates/engine/src/cmd/plugin.rs`, `plugin/context.rs`, `plugin_call.rs`, `plugin_call/reviewed.rs`, `plugin_generated.rs` | 2,506 + 147 + 953 + 769 + 275 |
| `crates/ui-egui/src/dialogs/plugin.rs`, `plugin_runs.rs`, `dialogs/safe_mode.rs`, `dialogs/failed_plugins.rs` | 1,218 + 807 + 268 + 95 |
| `apps/vectorcraft-plugin-worker/`, `apps/vectorcraft-web/src/plugin_workers.rs` | 37 + 72 |
| Tests: `engine/src/tests/plugins.rs` 8,332, `engine/tests/plugin_*.rs`, `ui-egui/src/tests/plugins.rs` 1,027, `tests/plugin_runs.rs` 1,262, `dialogs/tests_plugin_*.rs`, `ui-egui/tests/safe_mode.rs` | ≈17,100 |
| Edits: `effects/src/geometry.rs:464-468`, `engine/src/doc_state.rs:185-186,617`, `engine/src/store.rs` plugin sections, `cmd/fileio/formats.rs:992-1005`, `engine/src/lib.rs:369-370` | |
| Keep: `crates/js`, `engine/src/script`, `cmd/scripts.rs`, `crates/scriptcheck` (app automation) | 0 |

Proofs:
- the named tests in §4.2, re-pointed;
- a kit roughen live effect drawn, edited, saved, reopened and expanded;
- an SVG importer and an exporter registered from the kit;
- the `on_the_web_*` behaviour in the web build (worker run, command calls holding the undo step, time-budget termination, install check in a worker);
- `the_first_view_defers_plug_in_effects_past_its_budget`.

The JS filter runtime goes only after the owner decides (§11).

## 10. App-side changes beyond D-SUITE's three patches (answer 6)

**PhotoCraft**
- Keep the `plugin.run` id in the filter class lists so plugins keep built-in parity: `execute.rs:381` (Bitmap refusal), `targeting.rs:248` (channel routing), `filters.rs:228` (smart re-render). Re-point their bodies to the adapter.
- Pass `JobCtx` into the plugin re-render. `filters.rs:200-230` has it, and `plugin_cmds.rs:152` drops it.
- Add `plugin_data` on `Document` (`lib.rs:947`) and `Layer` (`lib.rs:691`). Persist it in `format/src/manifest.rs` and `convert.rs:185,539,562`.
- Give smart filters a stable id or accept index refs. `SmartFilter` has no id (`lib.rs:635-642`).
- Move `trim_name` and `printable_name` out of `crates/plugins/src/manifest.rs:410-421` for `selection_cmds.rs:653-660`.
- `Tool` is a closed enum (`ui-egui/src/state/tool.rs:4`). Open it only when the brush profile lands.

**FigCraft**
- Map kit data keys to `"<plugin id>.<key>"` in `Node.plugin_data` (`node.rs:568`). Keep the `figcraft.widget*` guard (`plugins.rs:166-169,201-211`).
- Pick a document-level data home. Either the first page node or a new `Document` field with a collab `Prop` (`change.rs:183` pattern).
- Keep the widget builder and the canvas hooks (`widgets.rs:240-270`, `click.rs:74,187`, `pointer.rs:17-34,277-295`, `drag.rs:81-90`, `textedit.rs:120-130,406-408`), fed by the kit widget profile.
- Build the `AccessTable` from `DENIED`/`ALLOWED` (`plugins.rs:117-145`) and from the param refusals.
- `ToolId` (`canvas/tools.rs:42`), `EffectKind` (`props.rs:847`) and `ExportFormat` (`props.rs:1312`) are closed. Open them only for the new raster, tool and io profiles.
- Plugin prefs `plugins` and `plugin_settings` (`prefs.rs:72-78`) go to the kit store and settings, with no migration (RULES 1).

**VectorCraft**
- Keep `plugin.<id>` effect ids in `Appearance`, and keep the hook at `geometry.rs:464-468`. Saved files then keep their effect records, and a missing plugin draws the input as today.
- Keep `GeneratedArt` (`doc/src/generated.rs`, node wire `node/wire.rs:21,117,507`) and regenerate through the kit.
- Add per-object data in `NodeExtras` (`node/extras.rs:11`). Keep document data in `unknown["pluginData"]` (`plugin_data.rs:14`).
- Register kit importers and exporters at `cmd/fileio/formats.rs:992-1005`.
- Plugin tools go through the factory `make_tool(id)` (`engine/src/tooling.rs:523`) and draw with the existing `Overlay` variants (`tools/src/lib.rs:77`).
- The web worker app stays, running the kit's wasmi guest side.

## 11. Open questions

1. Can a PhotoCraft or FigCraft web user install a plugin from the UI, or only through automation with base64? `filter_dialog.rs:366-368` uses a path picker, and `load_path` refuses on wasm (`plugin_cmds.rs:196-199`). I did not trace the web file dialog.
2. Do VectorCraft live effects, exporters, importers and generators really run on the page in the web build? I found no worker path in their modules, but did not trace every caller.
3. Does any of the three persist installed plugins in the browser? I found no browser storage, but did not read every web file.
4. Is the kit's `Retained` panel state equivalent to FigCraft's `Panel::values` rule? Not read.
5. Owner decisions this study adds:
   - Keep VectorCraft JS-runtime filters? They would need a kit guest-language story, or authors move to wasm.
   - Keep FigCraft's self-hosted directory as a second signed catalogue source?
   - Old saved references (`SmartFilter{command:"plugin.run", params.id}`, `plugin.<id>` effects, `GeneratedArt.plugin`) will name ids that no kit plugin has. They will draw from cache or input, as for a missing plugin today. Is that acceptable?
6. Two clients clicking the same widget at once both write `figcraft.widget.state`. The keyed merge keeps one of them (**inferred** from `merge.rs:191-194`). Is that the intended conflict rule?
