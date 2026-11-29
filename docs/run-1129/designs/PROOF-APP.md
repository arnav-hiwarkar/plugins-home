# PROOF-APP: in-app proofs as a Rust harness over the control protocol

**Goal.** Every owed in-app proof runs as `cargo xtask proof <id>` on the Mac and leaves checkable evidence:
`docs/run-1129/proofs/<id>/{result.json, transcript.jsonl, *.png}`. A proof is code that passes or fails, not a
person's screenshot. This covers F7, the in-app step of each landed unit, and the P1 proofs.

**What exists.** The app takes `--control <port>` (`apps/effectcraft/src/main.rs:238`), a JSON-lines localhost server.
`ui-egui/src/control.rs` answers:
- `engine.execute` and `ui.menu.invoke`;
- `ui.inspect` and `ui.elements`;
- `ui.click`, `ui.drag`, `ui.key` and `ui.type`;
- `ui.viewer.locate` and `ui.timeline.locate`;
- `ui.screenshot` and `render.frame`;
- `app.quit`.

A reply starting with `RETRY` (`\u{1}`) resolves on a later frame. `docs/control-protocol.md` is the reference. Automation ids exist for panels and manager cards (ST-18). Nothing in `xtask` drives the app today: `xtask bench` drives the CLI only.

**Shape.**
```rust
// xtask/src/proof.rs        `xtask proof --list | <id> | all`, writes the evidence folder, exit code = pass/fail
// xtask/src/proof/app.rs    pub struct App { child: Child, conn: Conn, out: Evidence }
impl App {
    fn launch(opts: Launch) -> Result<App>;            // temp HOME (copy the isolation crates/plugin/tests/support/process_dir.rs uses), --control on a free port
    fn call(&mut self, method: &str, params: Value) -> Result<Value>;  // retries RETRY replies; 60 s bound only as a failure, never a pass condition
    fn exec(&mut self, command: &str, params: Value) -> Result<Value>; // engine.execute
    fn shot(&mut self, name: &str) -> Result<PathBuf>;                 // ui.screenshot into the evidence folder
    fn frame(&mut self, comp: u64, time: f64) -> Result<Picture>;      // render.frame base64, decoded
    fn check(&mut self, name: &str, holds: bool, detail: impl Display); // recorded in result.json; any false fails the proof
}
// xtask/src/proof/cases/*.rs   pub const PROOFS: &[(&str, fn(&mut App) -> Result<()>)]
```
- **Plugins.** Before launch, the harness runs `craft-ext pack` on each plugin the proof names, then `craft-ext install` and `enable --digest` (QW-ENABLE) into the temp store, so no consent window is needed. One proof covers the in-app consent path by clicking its automation ids.
- **Checks are relations.** Examples: "the frame with the effect differs from the frame without it"; "one `edit.undo` removes all three layers"; "the overlay handle is at the same comp point at full and half resolution" (through `ui.viewer.locate`). Undo steps come from the engine's history command through `exec`.
- **Build.** The `effectcraft` binary is built in the dev profile through `cslot`. No release build is needed, because no check is a timing. The plugin-vs-built-in bench stays in `xtask bench` (CLI).
- **Evidence.** `transcript.jsonl` holds every request and reply. `result.json` holds `{id, pass, checks, app_rev, kit_rev}`. The orchestrator reads `result.json` and the PNGs.

**Proof list.** The first batch is F7-13:
- install, apply and render each of the 13 packaged plugins;
- STROKE-MASK and DEEP-DUP-UNDO;
- PRESET-UNDO and PULSE-UNDO;
- GLIDE-SELECTION and TIMEWARP-200;
- OVERLAY-HALF, PANEL-KEYBOARD and HOOK-VETO.

After I1e and RP-4: RIG-UNDO, PALETTE and PARTICLES-EXPR.

**Steps (M each; each gates `xtask` and lands on its own).**
1. `App`, `Conn` and `Evidence`, plus the test `the_client_retries_a_retry_reply_and_fails_past_its_bound` (a fake TCP server, no app). Then one real proof, F7 for Time Warp.
2. F7-13: pack and install all 13 plugins, one check per plugin.
3. The undo family: DEEP-DUP-UNDO, PRESET-UNDO, PULSE-UNDO.
4. UI: OVERLAY-HALF, PANEL-KEYBOARD, GLIDE-SELECTION, TIMEWARP-200.
5. HOOK-VETO and STROKE-MASK, plus the `all` runner and a summary table written to `proofs/README.md`.

**Owns.** `xtask/src/proof*`, plus one `xtask/src/main.rs` arm. **Not:** app code. A proof that needs a control method the app lacks names it in the report; the method then becomes its own unit in `control.rs`.

**Who runs it.** The integrator on the Mac, after each landed batch, with no other build running (it needs a window and Metal). It never runs on CI or archbox.
