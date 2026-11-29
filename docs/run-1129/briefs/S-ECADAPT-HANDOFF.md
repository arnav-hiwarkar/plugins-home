# S-ECADAPT handoff (Spine on archbox to the Mac, ~13:45)

`run/S-ECADAPT` fa3aedea7. Base `origin/wip/api3-ec` 68b45a81f, plus `wip/sdoce` 76de98e8d merged as e78be2a82.

Done:
- Step 1, 74762bbb8: `AccessTable` from `census.tsv` (query guard `AccessTable::run`); `Session::begin_group`/`end_group`, `UndoGroup`.
- Step 2, 80e7b24a4: `Session.plugins: Arc<dyn PluginSide>`, `SavedRefs`, EA-15 digest.
- Step 3, c66df02cd: `Guarded` for exports and saves.
- Step 4a, fa3aedea7: `static PLUGINS` gone. Plugins live on the session, and every function takes it.

Verified: steps 1-3 (fmt, clippy, engine and plugin groups). 4a: clippy on plugin, ui-egui, engine, script and both apps, plus the plugin trust, panels, controls and two-sessions tests. Not run after 4a: the ui-egui plugin tests, and the full plugin suite after the last test edits.

Red on this base: `lumen::`, `forge::`, `reference::` (32), because the reference plugins are not on API 3 there; the break fixes them. `controls::a_queued_press_stops_when_its_effect_is_removed_or_another_edit_lands_while_it_runs` flaked once under load.

Left, in order, one push each:
- 4b: `CLIPBOARD` (`panels.rs`), `FILE_PICKER` (`gate.rs`), `APPLIED` (`locale.rs`) move into `Ec`; `PENDING`/`NEXT` (`forms.rs`) move onto the lifecycle tickets.
- 4c: dock `IDS` become `Slots`/`SlotId` and `Tool::Plugin(SlotId)`; test `a_plugin_panel_reopens_from_a_saved_layout`.
- 4d: the schema cache `static BUILT` (`engine/src/docs.rs:81`) becomes a `Session` field.
- 5: conformance `Subject` in `plugin/tests/it/conformance.rs`.
- Later, its own unit S-ECADAPT-REG: the registry statics `REGISTRY`, `GENERATION`, `SPECS`, `STORE` (197 call sites, including `gpu/**`).

Orchestrator decisions:
- `DataBag` gets `Hash` in the kit (QW-DATABAGHASH, Kit-2). `plugin_data` switches to `DataBag` once it is in `run/integ`; until then it stays as it is.
- The project keeps its own `PluginUse` and the engine converts it. Pulling `craft-plugin-host` into `effectcraft-project` is worse.
- The registry move is its own unit after 4b-5 land. `PLUGIN_RUNS` (CLI exit handles) and the `SHARED_PLUGINS` test lock stay until it lands.

Traps:
- Do not end the run in `Drop for Plugins`. Dropping without `end_run` is how the kit detects an unclean exit (`trust::a_native_run_marker…`).
- A second `install` replaces a session's plugins, so tests hand over `session.plugins`.
- `panels.rs` reaches worker threads through `Wake.plugins` (a `OnceLock` set by `Panels::attached`). S-DOCe's `impl DocHost for Remote` relay is untouched.
- The up-front export asks stay in `render_queue.rs:671`, `cmd/render_queue.rs:860`, `cmd/file_more.rs:482` and `cmd/timeline.rs:214` (those writers take paths, not bytes).
- Mark every nested `Cargo.lock` skip-worktree: test builds rewrite them, and they got committed by mistake twice.

Files outside the brief: engine `cmd/app_more.rs`, `cmd/file_more.rs`, `settings/session_settings.rs` (`project_json` takes plugins); script `src/tests.rs`; ui-egui `app/frame.rs`, `dock_ui.rs`, `effect_controls/{panel,rows}.rs`, the UI test loaders; the `native-lanes-probe` fixture (already on TimeCx); census (30 `family.*` refused rows, and the `text.fonts` row is now `document.read`).

Kit: after the break, merge `run/integ` (or EffectCraft `plugins`) in, and the scratch kit patch goes away. Until then, build against kit `run/api3-land` 60571ca, which has sconf, motion-keys and testhost-scene.
