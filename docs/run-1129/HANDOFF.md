# run-1129 handoff

**Where things stand.**
- **Heads on `plugins`:** kit 68bd8c3, EffectCraft fd39adc29 (S-ECADAPT-REG and the CLI progress fix, landing log 38, plus the CI apt fix, log 39), launcher 2be53f1.
- **CI:** `run-gate.yml` gates every `run/**`, `integ/**` and `plugins` push on GitHub. EffectCraft Tier 2 is red only on the 2 pre-existing cryptomatte tests until QW-CRYPTO (next run). EffectCraft, its plugins and the launcher pin kit 85982bb (landing log 36). 68bd8c3 adds only CI files (log 37).
- **39 of 39 units landed.** Plugin API 3 is the only API: an api 2 plugin is refused with rebuild advice (D-API3 §8).
- **Never run this run:** the windowed app. ORCH-SYSTEM §6 keeps it out of runs, so every in-app proof (RULES 21) is still owed; see section 2.
- **Known pre-existing failures,** not plugin code (board, Blockers):
  - two `effectcraft-gpu` cryptomatte upload tests (`fx_depth.rs:332,353`);
  - three `effectcraft-media` tests under this Mac's FFmpeg 9.0.2.

## 1. What a plugin author can do today

### The SDK (kit `crates/plugin-sdk`, API 3)
- **Effects.**
  - CPU raster effects, through `RasterCx` with `TimeCx`.
  - Typed params:
    - `Choice`, saved by option id (`a_reordered_choice_keeps_saved_projects`);
    - `Int` and hidden params;
    - `File` (`FileRef`: path, SHA-256 and size, relinked on open; N-FILEP, 17aaf59).
  - Declared reads, `spec.reads` (`wire.rs:418`): `OtherFrames`, `Scene`, `Aux`, `Masks`, `ParamHistory`, `File`, `Persistent`.
    - The cache key hashes each declared read (c848ad7).
    - An undeclared read is refused.
  - Full Bézier masks and `mask_coverage` (M1e, 218920984).
  - Shutter, seed, pixel aspect and working space (C1, 307b3bb).
- **GPU effects.** WGSL kernels run through `craft-plugin-wgpu`, with the kit's `COMMON_WGSL` prelude (QW-PRELUDE fc2e3e8). The loop-cap stop list is per `PluginGpu` (QW-WGPUSTOP).
- **Commands.**
  - `command_on` (`plugin.rs:147`) receives `Invoke`: trigger, scope, selected nodes, keys, time and automation `args`, as `NodeRef`s. It returns a value to automation (I1, 10e4c90; I1e, log 36).
  - Listeners (`on(topics)`) and timers (`every(name, ms)`) run with no panel open.
- **Panels and tools.**
  - `craft-plugin-ui` widgets, the theme and keyboard input.
  - Open with state: selection, time, comp, project (U4).
- **Forms and file picking.** They answer as tickets (`Answer::Later`) on lanes, so a save never waits behind an open form (`a_save_while_a_command_waits_on_a_form_does_not_block`).
- **Hooks.** `BeforeSave`, `BeforeExport`, `AfterOpen`, `BeforeClose` and `AfterRender`.
  - Each gets a read-only document.
  - An export veto writes nothing; a save veto still writes and shows the reason (H1, H1e).
- **Tasks.** Start, progress and cancel, with per-run caps (RT48, 2ad7123).
- **Plugin data.** Kept on the project and on layers. Caps: 16 MiB per value, 1,024 keys, 256 MiB per plugin (B1, a8d9613).
- **Document API, DOC-CORE** (`doc_core.rs`; `doc_core::read`, `doc_core::edit`).
  - One `DocEdit` is one undo step. A failing op leaves the document unchanged.
  - Later ops in an edit name nodes made earlier in it by `Ref`.
  - The `motion` wrapper (`doc_core/motion.rs`) covers project, comp, layer, effect, mask, marker, expression, folder, footage and shape-group/path/fill/stroke.
  - Its keys carry spatial, path-length and auto-ease data (motion-keys 0f81858).
  - `DocRead::Catalogue` lists the effects, commands and presets the app can run, and needs no permission (N-CAT). A preset entry names the effect property that applies it (`apply_prop`, QW-SCHEMAPRESET 33cbdec).
  - The kit checks every read and edit against the app's schema before the app sees it (`plugin-host/src/doc_check.rs`).

### The adapter kit (kit `crates/plugin-adapter`)
- **Pieces:** `AccessTable` (default-deny, census-backed), `SavedRefs` (missing-plugin placeholders with digest), `Guarded` (every save and export asks the hooks), `DataBag`, `Slots`/`SlotId`, and `UndoGroup`.
- **`conformance::run`** checks the seven D-SUITE §2.5 cases. EffectCraft passes them (S-ECCONF, log 36).

### `craft-ext` (kit `crates/cli`, usage at `main.rs:20`)
- **`new <name> --template effect|gpu-effect|panel|tool|task|data`.** It pins the kit commit only when that commit is pushed and the kit tree is clean (QW-NEWCLEAN 7683508).
- **`build`, `check [--bless]`.** `check` reports a misplaced builder modifier as a load error (QW-MISPLACED) and reads typed load errors (QW-CHECKTYPED).
- **Testing and running:** `render` (`--set`, `--pattern`, `--compare`, `--native`), `bench`, `dev --bridge`.
- **Packaging:** `pack [--native] [--out]`, which includes `assets/` (QW-PACK df5909e).
- **`pin <rev>` and `pin --check`.** `--check` names any manifest it cannot read (QW-PINCHECK).
- **`store` subcommands:**
  - `install <file|id>` installs a file, or an id from a fresh catalogue;
  - `list` prints each bundle's digest;
  - `enable <id> --digest <hex> [--full-access]` (QW-ENABLE) and `disable`;
  - `index keygen|build|sign|verify` (`cli/src/store.rs:93-100`).

### Testing without the app (kit `plugin-host/src/testing.rs`, `testing/doc.rs`)
- **`TestPlugin`:**
  - renders with layers, masks, a scene, aux planes, `params_at` and history, audio, placement, time, scale and cancel (QW-PARAMSAT, QW-TESTAUDIO, QW-PLACEMENT);
  - runs commands with an `Invoke`, events and timers;
  - drives panels through `PanelTest`.
- **`FakeDoc`:**
  - answers the document protocol over the motion family and records `undo_steps()`;
  - holds a catalogue;
  - sets layer in-points (QW-FAKEDOC);
  - puts the plugin's own effect params in its schema (QW-OWNPARAMS).
- **The probe plugin** (`plugin-host/tests/probe`) drives the conformance suite.

### What EffectCraft exposes
- **Adapter wiring.** EffectCraft runs plugins through the kit `Lifecycle` held by the session; S-ECADAPT removed every plugin process static.
  - Plugin effects live in the session's `Effects` registry (S-ECADAPT-REG, log 38).
  - Plugin access follows `crates/plugin/src/gate/census.tsv` through `AccessTable`.
- **Document schema.** `engine/src/docs.rs` and `docs/edit.rs` (S-DOCe; N-DOC2e, log 32):
  - footage can be imported from a `FileRef` and its file replaced;
  - comps can be duplicated deep;
  - the catalogue includes presets and plugin commands (N-CATe, log 35).
- **UI.**
  - Effect Controls rows for choices, ints and files.
  - Docked plugin panels on `SlotId`, which reopen from a saved layout.
  - Plugin tools.
  - Commands in menus, context menus (with the right-clicked layer), the palette and shortcuts.
  - `plugin.run {plugin, command, args, timeout}` for automation.
  - The store and manager window.
- **Saved projects.** Plugin references are written as `plugin/item` with the bundle digest. Reopening names a missing plugin or another build (EA-15; `a_project_from_another_build_of_the_same_version_says_so`).

### The plugins in the tree (ec `plugins/<name>`, all api 3)
There are 17 folders: the 13 reference plugins plus the P1 proofs stroke, presets, organiser and palette. Ember was extended for P1-PARTICLES. The board's "16 plugin crates" predates palette.

| Plugin | What it shows |
|---|---|
| `cookbook` | every recipe of `docs/plugin-cookbook.md` as one tested plugin |
| `curves` | per-channel tone curves drawn in Effect Controls; a preset panel |
| `ember` | deterministic 3D particles: point, box, sphere, mask or layer-alpha emitters; checkpoints keyed by `param_history` |
| `forge-3d` | lit, depth-correct 3D models (primitives or OBJ) under the comp camera and lights |
| `generate` | generators that read no layer: ramp, noise, dots |
| `glide` | bézier easing applied to the selected keys as one `DocEdit` (DOC-P) |
| `halo` | lens flares |
| `lumen-glow` | a multi-scale glow with choices saved by id |
| `organiser` | files the project into folders, or duplicates a comp deep, in one undo step |
| `palette` | finds any effect, command or preset by name and runs it on the selection |
| `plasma-beam` | beams between points or along Bézier masks |
| `presets` | applies a keyed preset to every selected layer in one undo step |
| `pulse` | turns a frequency band of a layer's audio into slider keys, in one undo step |
| `retro` | CRT and neon effects with matching GPU and CPU renders |
| `stroke` | a capped, tapered line along Bézier masks, trimmed by arc length |
| `timewarp` | speed changes with motion-vector in-betweens; integrates speed (RP-1) |
| `tracker` | point tracking, stabilise, or drive another layer with keys |

### Not there yet
Each item has a design for the next run in `docs/run-1129/designs/`.
- **An effect cannot read audio.** The gate refuses audio in render (`plugin-host/src/runtime/gate.rs`). Only commands and tasks hear audio. Design: N-ARND.
- **Param history is `None` when any param has an expression** (`render/src/fx_host.rs` `param_history`), so a sim re-runs from frame 0. Design: RP4-HISTORY.
- **Text layers have no source-text prop** in EffectCraft's schema. Design: P1-ENTRIES, unit DOC-TEXT.
- **An expression cannot be parented to a shape node.** Design: the end of P1-ENTRIES.
- **The selection read returns no props or keys.** Selected keys arrive through `Invoke.keys`.
- **Test-host gaps:** `PropSpec` has no limits, and `FakeDoc` cannot store a colour (QW-FAKECOLOR, briefed, not built).
- **Native plugins.**
  - No Windows sandbox or wasm-in-helper (HLP-3).
  - No CPU, memory or disk budget on the helper (RT-6).
  - macOS parent death is a 250 ms poll (RT-7).
- **Kit plugins do not run in EffectCraft's web build** (D-SUITE F6).
- **P1-RIG and the 14 Phase 1 entries in P1-ENTRIES are not built.**

## 2. Proofs owed (in the windowed app, RULES 21)

None has been run. The next run's harness, `cargo xtask proof <id>` (`designs/PROOF-APP.md`), makes each one a pass/fail check. Until then, a person runs them. Passing means the stated relation holds, with a screenshot.

**Plugins and benches**
- [ ] **F7: the plugins installed from packages.**
  - Do: `craft-ext pack` each of the 17 plugins, then install, enable, apply and render it.
  - Pass: every plugin renders with no error banner, its frame differs from the frame without it, and the project saves and reopens with the effect intact.
- [ ] **The plugin versus built-in benchmark.**
  - Do: `cargo xtask bench app|projects|start|retro` (BENCH-RS; never run past its argument checks).
  - Pass: each completes and its figures are recorded with the machine. Include Pulse's timing figure.

**The in-app steps of landed units**
- [ ] **Lifecycle and store window.** Install from a file, approve with the digest shown, disable, roll back. Pass: each state shows on the card, and a rollback renders the old version.
- [ ] **Panels and forms by keyboard (U9).** Pass: Tab and Enter reach every control and Escape closes the form.
- [ ] **Overlays at half preview resolution (U6).** Pass: a handle sits on the same comp point at full and at half resolution.
- [ ] **Theme sizes (U7).** Pass: plugin text follows the app's text size setting.
- [ ] **Masks (M1e).** Pass: plasma-beam and stroke follow a curved, feathered mask.
- [ ] **Time Warp on a 200 % stretched layer (C1e).** Pass: frames advance by the integral of speed, with no jump at the stretch.
- [ ] **Export and save hooks (F5a, H1e, `Guarded`).** Pass: a vetoing probe stops an export on every writer (render queue, Lottie, AEP, Collect Files), and a vetoed save still writes and shows the reason.
- [ ] **Glide follows the selection.** Pass: the panel updates with the selected keys, and Apply is one undo step.
- [ ] **Context menu, shortcut and palette (I1e).** Pass: the right-clicked unselected layer reaches the command, and a listener runs with no panel open.
- [ ] **Docked plugin panel layout (S-ECADAPT 4c).** Pass: it reopens from a saved layout after a restart.
- [ ] **Missing plugin (EA-15).** Pass: reopening a project saved with another build of the same version names it.
- [ ] **File param (N-FILEP).** Pass: after moving the file inside the project folder, reopening relinks it by digest.
- [ ] **Saved choices (P1e).** Pass: a project saved before API 3 opens with its choice values.

**Phase 1 proofs**
- [ ] **P1-STROKE.** Pass: the stroke follows an animated Bézier mask.
- [ ] **P1-PRESETS.** Pass: a keyed preset on two selected layers is removed by one Ctrl-Z.
- [ ] **P1-ORGANISER.** Pass: a deep comp duplicate is one undo step and no copied layer points at an original precomp. This is the ROADMAP Phase 1 exit.
- [ ] **P1-PALETTE.** Pass: built-in and plugin effects are listed once each, and one applies to the selection from the shortcut.
- [ ] **P1-PARTICLES.** Pass: Ember with an expression on a param scrubs back to its checkpoints. Blocked until RP-4 (RP4-HISTORY) lands.
- [ ] **P1-RIG.** Pass: bones, nulls and expressions in one undo step. Not built; needs I1e (landed) and the plugin.

## 3. What store publishing still needs

### Works now
- **Install** from a file or from a catalogue id. The app's store: kit `ext-store` (`Registry`). The CLI `store install` needs a fresh catalogue (`cli/src/store.rs:278`).
- **Download checks.** A download is used only when its size and archive SHA-256 match the signed index record (`ext-market/src/lib.rs:1-8`).
- **The signed index.**
  - It is verified against the compiled `TRUSTED_KEYS` (`ext-core/src/catalogue.rs:30`; one key).
  - An expired index is refused.
  - A serial lower than the recorded floor is refused (`ext-market/src/lib.rs:288-317`).
  - The last good copy is kept for offline use.
- **Consent.**
  - Each plugin is enabled per app, bound to its bundle digest (`approve_digest`, `registry.rs:1414`).
  - A plugin with both builds asks for the full-access choice once (`approve_choosing`).
  - The CLI requires `--digest` (QW-ENABLE).
- **Revocations** from the index block the revoked releases (`registry.rs:972-982`).
- **Rollback** to a kept archive (`roll_back`, `registry.rs:1527`). Each staging file is private (QW-STAGING).
- **A corrupt `store.json` is an error,** not an empty store (QW-STORECORRUPT).
- **Vendor tiers.** Official, Verified vendor and Community come from the catalogue's vendor table (`ext-core/src/catalogue.rs:37,278`). A file install shows "Not reviewed (local file)" (craft-plugins `README.md`).
- **Manager UI** (`ext-manager`), used by EffectCraft and the launcher:
  - automation ids on every control (ST-18);
  - fetch errors on the card (QW-MANAGERFETCH).
- **Index tooling:** `craft-ext store index keygen|build|sign|verify`.

### Missing before other people can get a plugin from the store
1. **Owner decision: the signing key.** No key-handling design is made here.
   - The index (`craft-plugins/dist/index.json`, serial 3) expires **2026-12-28 05:34:59 UTC**.
   - It is signed only with the owner's key on archbox, and apps compile in one public key.
   - There are no roles, no threshold, no rotation and no mirror (CAT-1, CAT-3).
   - For the owner to decide: who signs, how often to re-sign before expiry, and whether a second key is compiled in.
2. **The catalogue tool.**
   - `MAINTAINERS.md` and `README.md` in craft-plugins call `craft-ext catalogue check|build|sign|resign|verify`.
   - The kit CLI on `plugins` has only `store index …`, with no `check` and no `resign` (CAT-2).
   - The Rust `catalogue` command, with keyless `verify`, exists only on `wip/catalogue-tool` 68091d8, against the old CLI crate. It must be folded into `craft-ext`.
3. **The listed content.**
   - The only package, `io.github.arnav-hiwarkar.film-looks`, has an old `schema = 2` manifest and an all-zero commit, so kit apps cannot install it (TP-11).
   - Nothing at api 3 is listed. The 17 plugins would need packaging and listing.
4. **Permissions in the index.** The index carries none, so Discover and "Find plugin" show permissions only after download (CAT-4).
5. **Hosting.**
   - The index URL is GitHub raw on `main` (`ext-market/src/lib.rs:25` `DEFAULT_INDEX`).
   - Package archives sit beside it under `packages/<id>/<version>.craftplugin`.
   - There is no release-asset hosting, no size policy for archives, and no mirror.
6. **Review.**
   - One maintainer checks each listing by hand (`MAINTAINERS.md`).
   - Submission is a pull request (`SUBMITTING.md`).
   - No gate is automated (CAT-5).
   - Reports and the kill list are a manual label (`MAINTAINERS.md` "Reports").
7. **Store bugs still open** (BUGS.md):
   - ST-5: same-serial content changes are accepted.
   - ST-6: rollback ignores quarantine.
   - ST-10: the digest walker skips symlinks rather than refusing them.
   - ST-11: no monotonic check on install and rollback.
   - ST-12, ST-14, ST-15, ST-17.
   - EA-26: the catalogue poll keys on mtime only.
   - ST-22: a same-user process can alter the store. This is by design.
8. **Native builds.** Native plugins run with no CPU, memory or disk budget (RT-6), have no Windows sandbox (HLP-3), and macOS parent death is a 250 ms poll (RT-7). Until those land, listing wasm-only plugins for others is the safe default. That is for the owner to confirm.
9. **App versions.** The launcher treats every installed app as running the current plugin API, so it may offer a release an older app cannot run (board decision).
