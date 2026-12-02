# Roadmap: every plugin on the list, buildable in EffectCraft

As of 2026-11-28. Kit `craft-extensions` `plugins` 8420bd8 (+ `origin/wip/*`), EffectCraft `plugins` b4db6c323
(pins kit df49f49), upstream EffectCraft `origin/main` 143a8357d. Plugin list: [AE-PLUGINS.md](AE-PLUGINS.md)
(100 entries). Designs this plan builds on: [D-SUITE](reference/designs/D-SUITE.md) (how the system is shared across
all eleven Craft apps), [D-AE](reference/designs/D-AE.md), [D-PERF](reference/designs/D-PERF.md),
[D-UI](reference/designs/D-UI.md), [D-ARCH](reference/designs/D-ARCH.md). How the work is run, checked and released:
[WORKFLOWS.md](WORKFLOWS.md). No code was changed or run to write this.

Paths: `cx/` = `craft-extensions/crates/`, `ec/` = `effectcraft/`.

## 0. Goal and definition of done

**Goal:**
1. An author can build every one of the 100 entries in [AE-PLUGINS.md](AE-PLUGINS.md) as a Craft plugin on the kit
   SDK, and it runs in EffectCraft.
2. Every other Craft app adopts the same kit through a small adapter (target ≤ 2,500 lines, proven by a shared
   conformance suite), and its own plugin system is purged without losing a capability.
3. A plugin that needs only shared profiles runs unchanged in every app that offers them (D-SUITE §2.1 R4).

Phases 0-6 below serve goal 1. The adoption track (§7a) serves goals 2 and 3 and starts once Phase 1 has landed.

**An entry counts as "Can"** when all three hold:
1. Every capability it needs is in the kit SDK, served by the kit runtime, and answered by the EffectCraft adapter.
2. A reference plugin in `ec/plugins/` uses that capability, with a test through the public surface.
3. That reference plugin has been installed from the catalogue and run in the windowed app (RULES 21).

**Where we start and where each phase gets us:**

| After | Entries buildable | Added | What the phase is |
|---|---|---|---|
| today (unproven in app) | 34 | - | effects, panels, tools, tasks on the current pin |
| Phase 0 Foundation | 34 (proven) | 0 | one kit revision everywhere, EffectCraft on kit head, 13 reference plugins proven in the app |
| Phase 1 Document and context | 56 | +22 | EffectCraft answers the document API; invocation context; render context; typed params; full masks; project-item ops |
| Phase 2 Speed | 62 | +6 | Map kernel on CPU and GPU, SIMD, bands, memory budget, native lanes, native on Windows |
| Phase 3 New roles and UI | 74 | +12 | transitions, second outputs, audio effects, importers and exporters, supervision, UI programme |
| Phase 4 Render-time reads and GPU state | 87 | +13 | audio and geometry while rendering, glyphs and text animators, shape operators, persistent simulation, GPU compute |
| Phase 5 Machine learning | 94 | +7 | inference served by the app, sandboxed, on every OS |
| Phase 6 Owner-gated | 100 | +6 | declared network access, background render service, licensing policy |
| Adoption track (§7a, from Phase 1 on) | - | - | the ten other Craft apps adopt the kit one by one through the adapter kit; old plugin systems purged |

Phases 0 to 5 need no owner decision beyond those already listed in the designs. Phase 6 exists only if the owner
lifts RULES 16 (no network) and the catalogue policy on paid plugins. Phase 6 is fully designed here so it is ready
if that happens.

## 1. Structure: how the system is layered, and the rules every unit follows

### 1.1 Layers

```
 author's plugin crate (wasm32 or native)
        │  craft-plugin (SDK): Plugin, Effect, Cx, Frame, Plan, doc, invoke, audio, io, text, infer
        ▼
 wire.rs: Call (app → plugin) / HostCall (plugin → app), JSON, additive, versioned by API
        ▼
 craft-plugin-host (runtime, in the app process)
        ├─ runtime/: wasm (Wasmtime), serve (dispatch), gate (permission + origin rules), doc, journal
        ├─ lifecycle.rs: Lifecycle<A: AppAdapter>, one PluginStatus per plugin
        ├─ forward.rs: app-thread queue and per-plugin lanes
        ├─ kernels/: host kernels, Map, GpuProgram
        └─ Host trait: what the app must answer        craft-plugin-wgpu: GPU executor
        ▼                                               craft-plugin-helper: native sandbox process
 EffectCraft adapter (ec/crates/plugin): implements AppAdapter + Host, one module per capability
        ▼
 EffectCraft subsystems: effects registry, render, gpu, project, engine commands/undo, ui-egui, text, media, audio
```

### 1.2 Target module layout

The adapter grows one module per capability, so each unit touches its own file:

| Module | Answers | Lands in |
|---|---|---|
| `lifecycle.rs` (replaces most of `manage.rs`) | `AppAdapter` for D-ARCH `Lifecycle` | Phase 0 |
| `effects.rs` | registry, render host, layout, migrate | today |
| `values.rs` | saved ↔ wire params (Choice, Int, hidden, File) | Phase 1 |
| `doc.rs` | `doc_read`, `doc_edit` (one `engine.batch`) | Phase 1 |
| `invoke.rs` | `Invoke` from menus, context menus, shortcuts, `plugin.run`; topics; timers | Phase 1 |
| `masks.rs` | full masks, `mask_coverage` | Phase 1 |
| `catalogue.rs` | effect, command and preset catalogue | Phase 1 |
| `files.rs` | file params, grants kept with the project | Phase 1 |
| `hooks.rs` | hooks with a read-only document | Phase 1 |
| `outputs.rs` | named outputs as layer sources and track mattes | Phase 3 |
| `audio_fx.rs` | plugin audio effects in the mixer | Phase 3 |
| `io.rs` | plugin importers (media) and exporters (render queue) | Phase 3 |
| `supervise.rs` | parameter supervision and value text | Phase 3 |
| `reads.rs` | audio, geometry and file reads at render time, with cache keys | Phase 4 |
| `text.rs` | glyphs and text animators | Phase 4 |
| `shapes.rs` | plugin shape operators | Phase 4 |
| `expr.rs` | plugin expression functions | Phase 4 |
| `persist.rs` | persistent simulation cache in `render/src/disk_cache.rs` | Phase 4 |
| `infer.rs` | inference service over `ec/crates/sam2` / `segment` / a model runtime | Phase 5 |
| `net.rs` | network broker | Phase 6 |

The kit SDK gets the matching modules: `invoke.rs`, `options.rs`, `audio.rs`, `io.rs`, `text.rs`, `geometry.rs`,
`infer.rs`, `net.rs`. `doc.rs`, `mask.rs` and `kernels.rs` already exist.

### 1.3 Rules every capability unit follows

1. **One capability = one kit unit + one EffectCraft unit + one proof plugin, landed together** (RULES 23-24). A
   kit unit is not done until the EffectCraft pin moves to it and the proof plugin runs in the app.
2. **Types first.** Each capability is one wire addition: a `HostCall` or `Call` variant, a spec field, or a
   `ParamKind`. The types make wrong states unrepresentable. The kit validates at the boundary; the app only
   translates.
3. **Render stays pure.** A rendering effect can read something only if it declares it, so the cache can key on
   it. That is how `reads_scene` and `reads_aux` work today (`cx/plugin-sdk/src/wire.rs:294-302`, gate
   `undeclared`). Phase 4 adds audio, geometry, files and persistent memos. All of them go through **one**
   declaration set (see 1.4), never through more booleans.
4. **The app declares what it can answer** (see 1.5). A plugin that needs a capability the app lacks is refused at
   install with a clear reason, never with a runtime "malformed host call".
5. **API versions.** `craft_plugin::API` goes up whenever host calls are added. The host refuses `sdk_api > API`
   (landed, 5006bc4). Breaking changes happen once, at API 3 (Phase 1). After that, every addition is additive with
   `serde(default)`.
6. Every proof plugin gets a golden or relation test, a bench case if it is an effect, and a windowed check before
   the phase closes.

### 1.4 Structural change 1: one `Reads` set instead of `reads_*` booleans (at API 3)

```rust
pub enum Read {
    OtherFrames,
    Scene,
    Aux(Channel),
    ParamHistory,
    Audio(ParamRef),
    Geometry(ParamRef, GeometryKind),
    File(ParamRef),
    Persistent,
    Model(String),
}
pub struct EffectSpec { pub reads: BTreeSet<Read>, /* ... */ }
```

- The gate checks every render-time host call against `reads`. The cache key is built from `reads` in one
  function. EffectCraft maps each `Read` to the dependency it already tracks: `heard_layers` for audio,
  mask/shape revisions for geometry, file digest, model digest.
- The old builder methods (`.reads_scene()` and the rest) stay as sugar that inserts into the set.
- This turns "forgot to key the cache" into a type error, not a stale-frame bug.

### 1.5 Structural change 2: app capability negotiation

```rust
pub enum AppCap { Doc, DocStructure, Invoke, MaskDetail, Outputs, Transitions, AudioFx, Importers, Exporters,
                  AudioRead, Geometry, Glyphs, TextAnimators, ShapeOps, ExprFns, Persistent, GpuStorage,
                  FloatTextures, Infer, Network }
pub trait AppAdapter { fn caps(&self) -> BTreeSet<AppCap>; /* ... */ }
```

- The kit derives a plugin's needs from its `Contributions`: its reads, roles, contributions and permissions
  (`document.write` implies `Doc`).
- The manager shows "needs a newer EffectCraft" before install. `Host` methods for caps the app lacks are never
  reachable.
- This also replaces today's pattern, where `Host` defaults return an error at runtime
  (`cx/plugin-host/src/host.rs:87,167-175`).

## 2. Phase 0: Foundation (no new capability; everything after depends on it)

**Exit:**
- One kit revision in EffectCraft, the launcher, the 13 reference plugins and the `craft-ext new` template.
- EffectCraft on kit head with no duplicated kit code.
- The 13 packaged plugins installed and rendered in the windowed app.
- Plugin vs built-in bench recorded.

Catalogue re-signing and the live catalogue install check are deferred release work. Package installation and
rendering can be proved with local packages while signing is deferred. See [the work queue](NEXT-WORK.md).

| Unit | Repo | Size | What changes | Check |
|---|---|---|---|---|
| F0 catalogue | craft-plugins, kit | S | Fold keyless verification from `wip/catalogue-tool` into `craft-ext` on `plugins`. Add a daily `catalogue verify --min-days 25` job and a `catalogue build` that refuses non-kit manifests. Validate a replacement for `film-looks` or plan to delist it (WORKFLOWS W1-W2). Defer signing and publication of the changed index. | Local integration test covers scaffold, build, catalogue, and install. Reading a new serial and installing from the public catalogue remain release checks. |
| F0b CI | kit, ec, launcher | S | Triggers on `plugins`, `wip/**`, `ci/**`; fix EffectCraft's broken `kit` job (`pluginkit.yml:174`); upstream full-suite workflows off for the forks; `xtask ci --affected` instead of commit-message parsing (WORKFLOWS W3, §5) | a push to `plugins` runs targeted jobs only |
| F1 kit-green | kit | S | Fix the five lifecycle tests (test manifest lacks `"api": 2`). Merge `wip/store-import` after its check. | `cargo nextest run -p craft-plugin-host lifecycle` |
| F2 pins | kit, ec, launcher | M | Every pin points at `plugins-craft-extensions` by `rev`, not at the OLD repos (`KIT_URL` in `cx/cli/src/pin.rs:6` today names the OLD repo).<br>`craft-ext new` writes a `rev` embedded at compile time (today `branch = "kit"`, `cx/cli/src/new.rs:20`).<br>`craft-ext pin --check` becomes the only checker and covers `ec/plugins/*`. Delete `ec/xtask/src/kit_rev.rs` (it accepts mixed revisions, `:61-66`) and `plugins/relock-checks.py`. | `craft-ext pin --check ec launcher` fails on any mismatch |
| F3 integrate | ec (`wip/integrate`) | L | Move EffectCraft to kit head:<br>• `StoreBackend::open(Vec<App>)` in `ui-egui/src/panels/plugin_store.rs:35` and the launcher's `plugins.rs:20`.<br>• Adopt `Lifecycle<A: AppAdapter>` (replaces the state maps in `manage.rs`).<br>• Adopt `plugin-host::forward` (delete `panels.rs:20-86,435-470`).<br>• Adopt `craft-plugin-wgpu` and `GpuProgram` (delete `gpu/src/plugin_draw.rs`, `guard.rs`, `fx_plugin.rs`, `shaders/plugin*.wgsl`).<br>• Pick up atomic render, per-row cancel, load validation, store compatibility and serial floor, translation of plugin text, the reply rule, row keys and SIMD builds. | `effectcraft-plugin` it suite (targeted), GPU goldens, the store migrates a beta store |
| F4 reference plugins | ec | M | The 13 plugins move from craft-libs `9b93c99` to the kit SDK at the pinned revision; wasm fixtures rebuilt; goldens rerun. Fix `plugins/README.md` duplicates. | each plugin's own tests, `xtask plugin check` |
| F5 correct | ec (`wip/correct`) | M | Export hooks on every path, autosave identity, no phantom undo, GPU decline memory (finish the WIP commit). | tests named on the branch |
| F6 one toolchain | kit, ec | M | `craft-ext` gains `render`, `dev`, `bench`, and fixtures with time, scale, masks, aux and per-layer images (D-ARCH toolchain units). `cargo xtask plugin` becomes a thin call into the kit CLI library, or goes away. Author guides move from `ec/docs/plugin-*.md` to the kit. | `craft-ext check` on all 13 |
| F7 prove | ec | M | Install the 13 from packages, render each in the windowed app, benchmark against built-ins, and record in STATUS. | RULES 21 |
| F8 scripting decision | owner | - | Keep EffectCraft's JavaScript/ScriptUI engine (`ec/crates/script`) as an app feature until Phase 1 closes. Upstream's scripts are today the only typed, undoable document automation (~93% of AE scripting, `docs/scripting-parity.md:11` upstream). Removing it first would break RULES 2. Revisit after the rig-assistant proof. | owner note in RULES |
| F9 upstream watch | ec | S | Upstream PRs storytold/effectcraft #4225 and #3138 add a `craft-plugin-host` whose crate names collide with ours. Decide the response (rename ours or treat theirs as purge targets on merge) before the next `main` → `plugins` merge. | merge of `main` compiles |

Order: F0 ∥ F1 → F2 → F3 → F4 → F5 ∥ F6 → F7. Lanes: one kit lane (F1, F2 kit side, F6), one EffectCraft lane
(F3 → F4 → F5 → F7). Two agents at most.

## 3. Phase 1: Document and context (+22 entries → 56)

This phase makes every rigging, preset, assistant and project tool buildable. Most of it is already
written in the kit; the work is in the app.

| Unit | Size | Design | What changes | Proof plugin and test |
|---|---|---|---|---|
| C1 + C1e render context | S + S | D-AE §2.2, `wip/ae-cx` | Merge `wip/ae-cx`. `render_cx` (`ec/crates/plugin/src/effects.rs:336-351`, 11 fields today) fills seed, shutter, working space, pixel aspect, layer span and comp duration from `EffectEnv`. `ParamsAt.comp_time`; `cx.cancelled()`. Fix Time Warp's speed integral (`plugins/timewarp/src/lib.rs:25`). | Time Warp: `cx_at_on_a_200_percent_layer_reads_twice_the_comp_time`; Ember uses shutter and seed |
| P1 + P1e typed params, **API 3** | M + M | D-AE §2.1, `wip/ae-choices` | `Choice` (saved by id) replaces `Popup`; `Int`; `hidden` on any param. EffectCraft migrates saved popup indices once in `values.rs`. The same release brings the `Reads` set (§1.4), `AppCap` negotiation (§1.5) and the wire split into core + profiles (S-WIRE), so API 3 is the only break. | lumen-glow, halo, generate, ember switched; `a_reordered_choice_keeps_saved_projects` |
| M1e full masks | M | D-AE §2.7 (kit M1 landed) | `MaskShape` gains tangents, mode, feather, expansion and opacity from `render/src/masks.rs`; `EffectHost::mask_coverage`; adapter `masks()` stops flattening (`effects.rs:403-412`). | plasma-beam follows Béziers; `plugin_mask_coverage_equals_the_layer_mask_cut` |
| I1 + I1e invocation | M + M | D-AE §2.4, `wip/ae-invoke` | Merge, deduplicating ids against `doc.rs`. Commands get `&Invoke` (clicked layers, selection, args) and return a value. `Plugin::on(topic)` and `every(ms)` work without a panel. `plugin.run` passes args and opens forms. | Glide uses the context; `a_context_menu_command_gets_the_right_clicked_layer` |
| **S-WIRE + S-HOST** suite split | L + M | D-SUITE §2.2-2.3 | `Call`/`HostCall` become core + profile enums; `Host` splits into `CoreHost` plus profile traits with no defaults; `AppAdapter` profile accessors; `AppCap` computed from them. Lands in API 3 with P1. | `a_plugin_needing_a_missing_profile_is_refused_at_install`; all existing it tests on the new wire |
| **S-DOC + S-DOCe** document core (replaces D1e) | L + L | D-SUITE §2.4 | DOC-CORE protocol (node refs, schema, typed props, time as a capability, data on any node); D1's comp types become the `motion` family wrapper. EffectCraft answers with a schema table over its commands; one `DocEdit` = one `engine.batch` with rollback. Port Pulse, Glide, Curves presets, Cookbook Pin and Tracker. | `a_doc_edit_is_one_undo_step`, `a_failing_step_rolls_back_and_leaves_no_layer`, `keys_are_refused_on_a_schema_without_time` |
| **S-ADAPT + S-CONF** adapter kit | M + M | D-SUITE §2.5 | `craft-plugin-adapter`: command bridge, access table, undo group, data bag, schema table builder, panel and tool slots, hook points, theme/locale/dialog/menu bridges; `conformance::run::<A>()`; EffectCraft's adapter moves onto it (S-ECADAPT) | conformance green for EffectCraft; it fails for a deliberately broken fake adapter, case by case |
| B1 + B1e project data | S + S | D-AE §2.9 | `PluginData` as `Arc<[u8]>` (`project/src/plugin_data.rs`). Caps become 16 MiB per value, 1024 keys, 256 MiB per plugin (owner decision 3 in D-AE). | Tracker stores a 10,000-frame track |
| H1 + H1e hooks | S + S | D-AE §2.11 | `AfterOpen`, `BeforeClose`, `AfterRender` hooks with `&Invoke`. Every hook gets a read-only document host instead of the empty one (`ec/crates/plugin/src/hooks.rs:6-8`). `RenderHost` gains `notify`. | `a_before_export_hook_can_read_the_comp` |
| **N-DOC2** project structure | S + M | §8.1 | Comp, folder, footage and shape-content kinds in EffectCraft's schema so DOC-CORE's `Create`/`Duplicate`/`Move` cover comps, precompose, folders, import and replace source | Project organiser and comp duplicator reference plugin |
| **N-CAT** catalogue | S + S | §8.2 | `DocRead::Catalogue` of effects, commands and presets. | Command palette reference plugin (FX Console / KBar class) |
| **N-FILEP** file param | S + S | §8.3 | `ParamKind::File`, saved as path + digest, relinked on open, readable at render through `Read::File`. | LUT-file and chart-from-CSV reference plugins |

Order (revised 2026-11-29; the one order is D-SUITE §5): Phase 1 starts only after F7 has all 13 plugins proven in
the app on API 2. C1/C1e → M1e → S-SPIKE → P1/P1e + S-WIRE + S-HOST (API 3, Reads, AppCap, request-and-answer host
calls, profile-free core types; ends by re-running F7) → S-ADAPT → S-CONF → S-ECADAPT → S-DOC → S-DOCe → I1/I1e →
B1e → H1e → N-DOC2 → N-CAT → N-FILEP. M1e moves before API 3 because it uses landed M1 and survives S-WIRE as a type
move. D-AE's D1e is never written: S-DOCe replaces it (D-SUITE §2.4, owner decision 1). The EffectCraft Phase 0 units
are [effectcraft-completion §7](reference/studies/effectcraft-completion.md#7-proposed-sequence) units 1 to 13.
Lanes: kit merges (C1, P1, I1, B1, H1, N-* kit halves) and EffectCraft halves. `effects.rs` is touched by C1e, P1e,
M1e and N-FILEP; run at most two of those at once.

**Proof plugins for Phase 1** (AE-PLUGINS §4):
- Rig assistant (Duik class): DOC, UNDO, EXP, INV end to end.
- Preset pack applier with thumbnails (Animation Composer class).
- Stroke and saber along masks.
- Particle system v2 (extend Ember; full Can lands in Phase 4).
- Project organiser and comp duplicator.
- Command palette.

**Exit:** the rig assistant creates bones, nulls and expressions in one undo step in the windowed app; a deep
comp duplicate is one undo step; the 22 entries in §10 marked Phase 1 have their proof.

## 4. Phase 2: Speed (+6 entries → 62)

Heavy temporal and per-pixel plugins need wasm near built-in speed, and Windows needs native plugins.

| Unit | Size | Design | What changes |
|---|---|---|---|
| PERF-P1, P2 Map kernel | M + M | D-PERF §2.1, `wip/map` | One programmable host kernel on the CPU, lowered to WGSL (GPU lowering unfinished: the last commit is WIP). |
| PERF-P3, P11 | M | D-PERF §2.2 | Simple reference plugins on plans; neon and beam on host plans. |
| PERF-P4 | S | D-PERF §2.3 | SIMD builds everywhere (`craft-ext check` already refuses modules without simd128). |
| PERF-P5, P7, P8 | M | D-PERF §2.4-2.5 | Copy floor, band sizing, one deadline per render. |
| PERF-P6, P10 | M | D-PERF §2.7 | GPU preflight, kept prefix, uniform arena (EffectCraft GPU side, now in `craft-plugin-wgpu`). |
| PERF-P9 | M | D-PERF §2.6 | One wasm memory budget for every guest. |
| PERF-P12 | S | D-PERF | Precompile in the background (cold start). |
| K3 native lanes | L | D-PERF §2.8, `wip/native` | Shared memory with a fixed extent, lanes; target ≤ 1.2x on Retro CRT, otherwise native stays off (D-PERF decision 2). |
| **N-NATW** native on Windows | L | §8.14 | Helper over named pipes, job object + restricted token / AppContainer, file-mapping shared memory. |
| **N-LIMS** caps | S | §8.13 | After P9: `MAX_SOURCE_FRAMES` 4 → 16, `MAX_TEXTURES` 16 → 32, `MAX_PADDING` 4096 → 16384, all under the memory budget (`cx/plugin-sdk/src/wire.rs:911,944,946`). |

**Proof plugins:** temporal denoise (Neat class) and flow retime + motion blur (Twixtor / RSMB class).

**Exit:** denoise with a 5-frame window at 1080p within the D-PERF target, on CPU and GPU; native lanes or the
documented decision to turn native off; a native fixture runs on Windows CI.

## 5. Phase 3: New roles and the UI programme (+12 entries → 74)

| Unit | Size | Design | What changes | Proof |
|---|---|---|---|---|
| T1 + T1e transitions | S + S | D-AE §2.5 | `EffectSpec::transition()`; EffectCraft lists plugin transitions with its own and skips them at 0 % | `plugins/wipe`, a transition pack |
| O1 + O1e outputs | M + L | D-AE §2.6 | Named outputs; "Show" choice; "Output: name" as layer-param source and track matte (`render/src/layers.rs`) | `plugins/keyer` (matte + despilled image) |
| A1 + A1e audio effects | M + M | D-AE §2.8 | `AudioEffect` trait; the mixer dispatches by registry instead of the `ec.audio.` prefix (`project/src/layer.rs:191-193`) | `plugins/echo` |
| X1 + X1e import/export | L + L | D-AE §2.10 | `Importer`/`Exporter` traits; plugin footage in `media`; plugin output modules in the render queue. First give the app one export choke point (NEXT). | `plugins/flipbook`; then a glTF scene importer (#15) and a GIF/WebP exporter (#94) |
| S1 supervision | M + L | D-AE S1e, D-UI U10 | Land `wip/caps2`'s kit side with its five fixes (capabilities study §4: the fitted value is thrown away, `Range` not stored, formatting failures cached, NaN accepted, no instance id); EffectCraft side: supervisor runs inside the edit, one undo step, skipped on playback and undo; value text shown and parsed | lumen-glow Simple/Advanced, look designer (#24) |
| D-UI U1-U13 | M-L | D-UI §3 | Reply rule, localisation of every plugin string, open-with-state, widget additions (`wip/ui-widgets`), manager fixes, overlay scale, theme helpers, author panel test kit, keyboard and accessibility, places, manager runner | Look designer, Mocha-class editor |
| **N-CODE** code editor widget | S | §8.12 | `Widget::Code` with highlighting and diagnostics | Expression editor (#88) |

Order: T1 (cheapest) → O1 → S1 + U-series (UI lane in parallel) → A1 → X1.

**Proof plugins:** transition pack, clean keyer, look designer, surface tracker with corner pin and mask export
(Mocha lite: needs O1 + B1 + S-DOCe), echo, flipbook, glTF importer, GIF exporter, expression editor.

**Exit:** a plugin keyer's matte drives a track matte in the app; a plugin exporter appears in the render queue;
an echo plugin changes playback audio.

## 6. Phase 4: Render-time reads and GPU state (+13 entries → 87)

This phase lifts the "render is walled off" rule safely: every new read is declared in `Reads` and keyed in the
cache.

| Unit | Size | Section | What it unlocks |
|---|---|---|---|
| N-SIMP persistent simulation cache | M + S | §8.4 | Particular / Stardust class at full fidelity, datamosh, AutoFill, long simulations surviving reopen |
| N-ARND audio while rendering | M + M | §8.5 | Audio spectrum/waveform effects, audio-reactive Form |
| N-GEO other layers' geometry | M + M | §8.6 | Plexus, Element 3D extrude masks and shapes |
| N-GLY glyphs + text animators | L + L | §8.7 | Per-character text animators, Saber on text, extruded live text |
| N-SHOP shape operators | M + L | §8.8 | Live shape-stack plugins (taper, zigzag-like, procedural repeaters) |
| N-EXPF expression functions | M + M | §8.9 | Expression libraries for rigs (no entry is blocked; it improves Duik-class work) |
| N-GPUC GPU compute with kept buffers | L + L | §8.10 | GPU particle, fluid and cloth simulation |
| N-TEXF float textures, 16k images | S + S | §8.11 | HDR environment maps, float LUT textures for the model renderer |

Order: N-SIMP → N-ARND → N-GEO → N-GLY → N-SHOP → N-TEXF → N-GPUC → N-EXPF. Two lanes: render reads (SIMP,
ARND, GEO, TEXF, GPUC) and text/shape/expr (GLY, SHOP, EXPF).

**Proof plugins:**
- Audio spectrum.
- Network-of-points (Plexus class).
- Per-character cascade animator.
- Extruded text in forge-3d.
- Taper shape operator.
- GPU smoke.
- Particle system v2 with persistent cache.
- Model renderer (Element 3D class).

## 7. Phase 5: Machine learning (+7 entries → 94)

| Unit | Size | Section | What it unlocks |
|---|---|---|---|
| N-ML inference service | L + L | §8.15 | AI roto, upscale, depth, captions, inpainting, learned frame interpolation, AI colour match |

**Proof plugins:** AI roto that writes masks (uses the app's SAM 2.1); upscale with a user-picked model file;
depth as a named output (needs O1).

**Exit:** the same AI roto plugin runs on Linux, macOS and Windows, sandboxed, with its memory under the budget.

## 7a. Adoption track: every other Craft app (D-SUITE §3)

This track starts when Phase 1 has landed: wire split, DOC-CORE, adapter kit and conformance suite. It runs beside
Phases 2-5 as a third lane. Each app is one unit: the adoption workflow in [WORKFLOWS.md](WORKFLOWS.md) §3, the
conformance suite green, a proof plugin, and a windowed check. An app with an existing plugin system retains it
until every capability it replaces has a proof (RULES 2). FilmCraft can add profiles in stages.

| Order | App | Needs first (kit) | Purge | Proof | Gate |
|---|---|---|---|---|---|
| A1 | FilmCraft | Phase 1 for raster; T1 and T1e for transitions; S-AUDIO for real-time audio | none | Unchanged EffectCraft glow first, then the wipe when T1 and T1e land | after Phase 1 for raster |
| A2 | DesignCraft | Phase 1; text profile layout reads; io | none | preflight hook, data merge | after A1 |
| A3 | LightCraft | raster develop-stage (D-SUITE §2.10); io + `AfterExport` | none | film-look stage, keyword exporter | after A1 |
| A4 | MaterialCraft | node profile (S-NODE) | 55-line stub | noise and blend nodes | after S-NODE |
| A5 | TextureCraft | raster channel model + mesh-map aux; brush profile (S-BRUSH) | placeholders | channel filter, scatter brush | after S-BRUSH |
| A6 | PhotoCraft | raster channel model + live/destructive modes; brush; **wasmi backend** (S-WASMI) | ≈3.4k wasmi filter system | existing invert example, then a smart filter | after S-WASMI |
| A7 | SoundCraft | audio-rt (S-AUDIO); foreign backend scanning (S-FOREIGN) | none: native hosts move behind the helper (owner decision) | gain, synth, analyser; one CLAP plugin through the helper | after S-AUDIO |
| A8 | AniCraft | function profile (eases, frame scripts); vector display-list exporters | ≈4.9k + `FrameScript::Plugin` id migration | custom ease, sprite-sheet exporter | after S-FUNCTION |
| A9 | FigCraft | widget profile (S-WIDGET); wasmi backend; collaboration-safe edits | ≈8.3k | voting widget, linting panel | after S-WIDGET, S-WASMI |
| A10 | VectorCraft | vector profile (S-VECTOR); wasmi backend; owner decision on `.jsx` | ≈31k wasmi plugins (JS engine only if dropped) | roughen effect, SVG importer | after S-VECTOR, S-WASMI |
| - | craft-launcher | already on the kit; moves with every pin bump | - | manager in suite scope | Phase 0 |

**Exit of the track:**
- all eleven apps on one kit revision;
- every old plugin system purged or turned into a named exception;
- each adapter at or under its size target;
- one plugin binary installed once and running in at least three apps.

## 8. New capability designs (not covered by the existing designs)

Each is the smallest shape that fits §1.3. Kit half first, EffectCraft half second, then the proof.

### 8.1 N-DOC2: project structure in the document API (Phase 1)

Today `DocOp` has `NewLayer, ApplyEffect, SetValue, SetKeys, RemoveKeys, SetExpression, SetMarker, SetMask, Rename,
Remove, Parent, Command` (`cx/plugin-sdk/src/doc.rs:336-348`). Comps and project items are reachable only through
the untyped `Command`.

**Under DOC-CORE (D-SUITE §2.4), N-DOC2 adds no protocol ops.** It adds kinds and props to EffectCraft's schema
table, so the generic `Create`, `Duplicate`, `Move`, `Set` and `Delete` reach them:

| Kind (`motion` family) | Props | Ops it allows | EffectCraft command it lowers to |
|---|---|---|---|
| `folder` | name | create, move, delete | project folder commands |
| `comp` | name, size, rate, duration, background | create, duplicate (deep), move, set | `comp.*` |
| `footage` | name, file (`FileRef`), missing | create (import from a `FileRef`), move, set file (replace) | `file.import`, replace footage |
| `layer` gains `source: Ref(comp \| footage)` | - | set (replace source), `Command` `layer.precompose` | `layer.*` |
| `shape-group`, `shape-path`, `shape-fill`, `shape-stroke`, operators | per item | create, move, set, delete | shape contents commands |

- `Ref` keeps "made by an earlier step", so a deep duplicate followed by replacing sources is one edit and one
  undo step.
- Import takes a `FileRef` from a picked file or a file param (N-FILEP), so it needs no `files.read`.
- Render-queue editing stays on `DocOp::Command`, as D-AE §2.12 decided.
- EffectCraft lowers each op to its existing engine commands inside one `engine.batch` (S-DOCe).
- Tests:
  - `a_deep_duplicate_and_source_swap_is_one_undo_step`
  - `precompose_moves_the_layers_and_returns_the_new_comp`
  - `set_shapes_round_trips_a_shape_tree_read`

### 8.2 N-CAT: what the app can run (Phase 1)

```rust
DocRead::Catalogue { kinds: BTreeSet<CatalogueKind> }
  -> Vec<CatalogueItem { id: String, name: String, category: String, kind: CatalogueKind, owner: Option<String> }>
pub enum CatalogueKind { Effect, Command, Preset, Transition }
```

- No permission needed: the catalogue is public UI.
- EffectCraft answers from the built-in effect table, the dynamic registry (`ec/crates/effects/src/dynamic.rs`),
  the menu and command tables (`engine/src/menus.rs`) and user and contributed presets.
- Running an item uses `DocOp::ApplyEffect` or `DocOp::Command`.
- Test: `catalogue_lists_built_in_and_plugin_effects_once`.

### 8.3 N-FILEP: file and asset params (Phase 1)

```rust
ParamKind::File { extensions: Vec<String>, kind: FileKind }   // Data | Image | Lut | Model | Font
saved value: FileRef { path: String, digest: [u8; 32], size: u64 }
cx.file(param) -> Result<Bytes>                                 // needs Read::File(param)
```

- The grant lives with the project, next to `plugin_refs`, so a reopened project reads its own LUT or model
  without `files.read`. Today a picked file is readable only for the session (`runtime/serve.rs:86-99`).
- On open, a moved or changed file goes through EffectCraft's missing-footage relink flow, matched by digest.
- The cache key includes the digest.
- EffectCraft already has a file `ParamUi` (`ec/crates/project/src/props.rs:53`).
- Tests:
  - `a_reopened_project_reads_its_file_param_without_files_read`
  - `a_changed_file_redraws_cached_frames`

### 8.4 N-SIMP: persistent simulation cache (Phase 4)

```rust
cx.persist(key: &str, bytes: &[u8])         // needs Read::Persistent
cx.restore(key: &str) -> Option<Bytes>
cx.nearest_checkpoint(key_prefix, time) -> Option<(f64, Bytes)>
```

- The host scopes every key by plugin id, effect version, instance id and a digest of the **evaluated** parameter
  history up to that frame.
- Keying on evaluated history fixes Ember's lost checkpoints when expressions exist (AE-PLUGINS #1).
- Stored in EffectCraft's disk cache (`ec/crates/render/src/disk_cache.rs`), under the same budget and eviction.
- Random access finds the nearest earlier checkpoint and simulates forward.
- Tests:
  - `a_reopened_project_resumes_from_the_saved_checkpoint`
  - `an_edit_before_a_checkpoint_invalidates_it_and_later_ones`

### 8.5 N-ARND: audio while rendering (Phase 4)

```rust
Read::Audio(param)                    // a layer param, or the own layer
HostCall::AudioAt { source: AudioSource, time: f64, window: f64, form: AudioForm }
pub enum AudioForm { Samples { rate: u32 }, Bands { count: u16, scale: BandScale }, Level }
```

- The gate allows `AudioAt` in `Origin::Render` only when the source is declared in `reads`. Today audio is
  refused in render (`cx/plugin-host/src/runtime/gate.rs:12-14`).
- EffectCraft answers from `render/src/audio.rs`. It adds the source to `Project::heard_layers`, which already makes
  audio edits invalidate frames for its built-in waveform and spectrum effects (`project/src/layer.rs:185-188`).
- Tests:
  - `audio_at_is_refused_unless_declared`
  - `muting_the_source_redraws_a_spectrum_frame`

### 8.6 N-GEO: other layers' geometry (Phase 4)

```rust
Read::Geometry(param, GeometryKind)   // Masks | Shapes | TextOutlines (after N-GLY)
HostCall::Geometry { param, time, kind } -> Vec<Outline { path: BezierPath, closed: bool, placement: LayerPlacement }>
```

- EffectCraft answers from `render/src/masks.rs` (masks), `render/src/shapes.rs` (shape contents) and text layout
  (outlines).
- The cache keys on that layer's geometry revision.
- Test: `editing_the_source_mask_redraws_the_reader`.

### 8.7 N-GLY: glyphs and text animators (Phase 4)

(a) Read:

```rust
HostCall::Glyphs { param, time } -> TextLayout {
    lines: Vec<Line>,
    glyphs: Vec<Glyph { index, char, word, line, outline: BezierPath, advance, baseline: [f32; 2] }>,
}
```

(b) Contribute:

```rust
Contributions.text_animators: Vec<AnimatorSpec { id, name, params }>
Call::Animate { animator, params, chars: Vec<CharInfo { index, word, line, selected: f32 }>, time }
    -> Vec<CharDelta { transform: Affine, fill: Option<[f32; 4]>, opacity: f32, blur: f32 }>
```

- EffectCraft calls the contribution from `ec/crates/text/src/selectors.rs`, next to its built-in animators, with
  one call per layer per frame (batched, not per character), under the interactive deadline.
- `CharDelta` is validated: finite values, at most `chars.len()` entries.
- Tests:
  - `an_animator_moves_only_selected_characters`
  - `a_nan_delta_is_refused_and_the_layer_renders_unanimated`

### 8.8 N-SHOP: shape operators (Phase 4)

```rust
Contributions.shape_ops: Vec<ShapeOpSpec { id, name, params }>
Call::ShapeOp { op, params, paths: Vec<ShapePath>, time } -> Vec<ShapePath>
```

- EffectCraft adds a "plugin operator" item to the shape contents stack (`project/src/build.rs` defines the
  built-in operators; `render/src/shapes.rs` evaluates them).
- Output is capped in point count. The result is cached per shape revision and time.
- Test: `a_plugin_operator_sits_in_the_stack_and_later_operators_see_its_output`.

### 8.9 N-EXPF: expression functions (Phase 4)

```rust
Contributions.expr_fns: Vec<ExprFnSpec { name: String, args: Vec<ExprType>, returns: ExprType }>
Call::Expr { name, args: Vec<ExprValue> } -> ExprValue
```

- Functions must be pure.
- Names are namespaced by plugin (`pluginname.fn`), so they never shadow built-ins.
- EffectCraft's `ec/crates/expr` dispatches an unknown namespaced call to the plugin, memoised per frame, under
  the interactive deadline. A failed call is a normal expression error.
- Test: `a_plugin_easing_function_drives_a_property_and_a_timeout_is_an_expression_error`.

### 8.10 N-GPUC: GPU compute with kept buffers (Phase 4)

```rust
PlanData::Storage { size: u64, keep: Option<String> }    // kept per instance between frames
PlanPass::Compute { shader, workgroups: [u32; 3], storage: Vec<Binding { slot, access: Read | ReadWrite }> }
```

Rules:
- An effect with compute passes must also give a CPU path. This is validated when the plan is built.
- Kept buffers are dropped on device loss, a parameter change before that frame, or a cache budget eviction. After
  a drop, the simulation restarts from the nearest N-SIMP checkpoint.
- The executor lives in `cx/plugin-wgpu` (sizes under the D-PERF P9 budget).

Tests:
- `kept_storage_carries_state_to_the_next_frame`
- `device_loss_falls_back_to_cpu_with_equal_output_within_tolerance`

### 8.11 N-TEXF: float textures and 16k images (Phase 4)

- `upload_image` takes a format `Rgba8 | Rgba16F | Rgba32F`.
- `MAX_IMAGE_SIDE` goes from 8192 to 16384 under the memory budget (`cx/plugin-sdk/src/host.rs:134`).
- `GpuTexture.format` is added in `plugin-wgpu`.
- Test: `a_float_texture_keeps_values_above_one`.

### 8.12 N-CODE: code editor widget (Phase 3)

- `Widget::Code { text, language: Expr | Json | Plain, diagnostics: Vec<Diag { line, col, message }> }`.
- Drawn in `cx/plugin-ui` as an egui text edit with a highlighting layouter.
- Edits arrive as ordinary text events under the reply rule (U1).
- Test: headless panel test with the U8 author kit.

### 8.13 N-LIMS: source-frame, texture and padding caps (Phase 2)

- Raise the three constants after PERF-P9. Each request is checked against the memory budget, not a fixed number.
- Test: `a_plan_over_budget_is_refused_with_its_size`.

### 8.14 N-NATW: native plugins on Windows (Phase 2)

- `cx/plugin-helper`: named pipe instead of a Unix socket (`native.rs:136`); file-mapping shared memory with a
  fixed extent (same rule as K3).
- Sandbox: job object (no child processes, memory limit) plus a restricted token / AppContainer with no network
  capability.
- Windows CI job for the helper fixture.
- Removes the Windows refusal in `ec/crates/plugin/src/manage.rs:482`.
- Tests:
  - `a_native_fixture_renders_on_windows`
  - `the_helper_cannot_open_a_socket` (Windows variant of the Linux check)

### 8.15 N-ML: inference served by the app (Phase 5)

The shape:

```rust
HostCall::Infer { model: ModelRef, inputs: Vec<Tensor> } -> Vec<Tensor>
pub enum ModelRef { App(String), Bundle(String), File(FileRef) }
pub struct Tensor { shape: Vec<u32>, dtype: DType, data: TensorData }   // data: bytes or a plane already in the host
Read::Model(name)                                                        // allowed in render only when declared
```

- `App(name)` names a model the app ships, for example the app's SAM 2.1 segmenter (`ec/crates/sam2`, candle
  0.9.2) or `segment`.
- `Bundle` and `File` run in a pure-Rust model runtime chosen by the owner (RULES 11 allows only Rust). It runs on
  the CPU first, then on the GPU through the app's wgpu device.
- Weights come only from the bundle or a picked file (no network). Each model counts against the D-PERF P9 memory
  budget.
- Tasks and panels may always infer. Effects may infer only when they declare `Read::Model`, and the cache keys on
  the model digest.
- EffectCraft answers in `infer.rs`.

Tests:
- `infer_is_refused_in_render_unless_declared`
- `a_model_over_budget_is_refused`
- `sam2_app_model_segments_the_fixture_like_the_built_in`

Owner decision: which runtime serves `Bundle`/`File` models (D-AE leaves ML unplanned). Recommendation: ship
`App` models first; that is enough for AI roto, depth and captions if the app ships those models. Add the generic
runtime second, for upscale and colour match.

## 9. Phase 6: owner-gated capabilities (+6 entries → 100)

None of this starts until the owner changes RULES 16 or the catalogue policy.

| Unit | Design | Unlocks |
|---|---|---|
| N-NET declared network | `Permission::Network { domains: Vec<String> }` in the manifest; listed in the signed catalogue and shown before install; per-domain consent. `HostCall::Fetch { url, method, headers, body } -> Response` through a host broker (the kit already fetches the catalogue with the system curl in `cx/ext-market`). Never from render; size and rate caps; every request logged. Native helpers keep their network namespace. | Overlord-class links (#50), map tiles (#96), stock browsers (#97), cloud AI (#99), online preset libraries (#51) |
| N-PROC background render service | Not arbitrary processes. EffectCraft gains a background render worker: a second EffectCraft process driven by `ec/crates/engine/src/render_queue.rs`. Plugins control it through `DocOp::Command` render-queue ids plus `HostCall::RenderJob { comp, range, output } -> JobId` and job events (I1 topics). | BG Renderer (#54); render-farm managers (#95) with N-NET |
| LIC licensing | Catalogue policy only: paid plugins, licence keys, activation. Technically needs N-NET and per-user plugin data. | paid-library parts of #51, #97 |

## 10. Every entry → the units it needs → the phase it becomes buildable

`Now` = buildable today (it still needs the Phase 0 in-app proof). Unit names as above; `PERF` = D-PERF units.

| # | Entry | Needs | Phase |
|---|---|---|---|
| 1 | Trapcode Particular | C1, P1, PERF, N-SIMP | 4 |
| 2 | Trapcode Form | P1, N-ARND | 4 |
| 3 | Trapcode Mir | - | Now |
| 4 | Trapcode Tao | M1e | 1 |
| 5 | Trapcode Shine | - | Now |
| 6 | Trapcode Starglow | - | Now |
| 7 | Trapcode 3D Stroke | M1e | 1 |
| 8 | Trapcode Lux | - | Now |
| 9 | Trapcode Echospace | S-DOCe, I1 | 1 |
| 10 | Trapcode Horizon | - | Now |
| 11 | Element 3D | M1e, N-FILEP, O1, N-GEO, N-GLY, N-TEXF | 4 |
| 12 | Stardust | C1, P1, PERF, N-SIMP | 4 |
| 13 | Plexus | M1e, N-GEO | 4 |
| 14 | Newton | S-DOCe, I1 | 1 |
| 15 | 3D scene import (open formats) | X1, S-DOCe | 3 |
| 16 | Optical Flares | - | Now |
| 17 | Saber | M1e, N-GLY | 4 |
| 18 | Deep Glow | - (N-LIMS for glows wider than 4096 px) | Now |
| 19 | Red Giant Universe | C1, P1, T1 | 3 |
| 20 | Sapphire | C1, M1e, PERF, T1, O1 | 3 |
| 21 | Continuum | C1, M1e, PERF, T1, O1 | 3 |
| 22 | Heat Distortion | - | Now |
| 23 | Twitch | - | Now |
| 24 | Magic Bullet Looks | C1, S1, U3/U4/U10 | 3 |
| 25 | Colorista | - | Now |
| 26 | Mojo | - | Now |
| 27 | FilmConvert-style emulation | - | Now |
| 28 | Neat Video | PERF, N-LIMS, N-NATW | 2 |
| 29 | LUT tools | - (N-FILEP for per-instance files) | Now |
| 30 | Twixtor | C1, PERF | 2 |
| 31 | ReelSmart Motion Blur | - | Now |
| 32 | RE:Flex | M1e, PERF | 2 |
| 33 | Frame interpolation | PERF (flow), N-ML (learned) | 5 |
| 34 | Optical-flow retiming | C1 | 1 |
| 35 | Mocha Pro | S-DOCe, M1e, B1, O1, U-series | 3 |
| 36 | Silhouette | S-DOCe, M1e, B1, O1 | 3 |
| 37 | Keylight | - | Now |
| 38 | Primatte | - | Now |
| 39 | IBK-style keyers | - | Now |
| 40 | AI roto | S-DOCe, B1, N-ML | 5 |
| 41 | Animation preset packs | S-DOCe, I1 | 1 |
| 42 | Text animators | N-GLY | 4 |
| 43 | Shape plugins | S-DOCe, N-DOC2, N-SHOP | 4 |
| 44 | Duik | S-DOCe, I1 | 1 |
| 45 | Rubberhose | S-DOCe | 1 |
| 46 | Joysticks 'n Sliders | S-DOCe, I1 | 1 |
| 47 | Motion (Mt. Mograph) | S-DOCe, I1 | 1 |
| 48 | Ease and Wizz | S-DOCe, I1 | 1 |
| 49 | Flow | - (moves to S-DOCe) | Now |
| 50 | Overlord | N-NET | 6 |
| 51 | Animation Composer | S-DOCe, I1, T1 (online library: N-NET, LIC) | 3 |
| 52 | Lockdown | S-DOCe, B1, PERF | 2 |
| 53 | Lottie exporter | X1 | 3 |
| 54 | BG Renderer | N-PROC | 6 |
| 55 | Script launchers | S-DOCe, I1, N-CAT | 1 |
| 56 | Topaz-style upscale | N-ML | 5 |
| 57 | Depth from video | O1, N-ML | 5 |
| 58 | Speech-to-text captions | S-DOCe, N-ML | 5 |
| 59 | Object removal | M1e, B1, PERF, N-ML | 5 |
| 60 | Sound Keys | - (moves to S-DOCe) | Now |
| 61 | Audio spectrum | N-ARND | 4 |
| 62 | Audio effects | A1 | 3 |
| 63 | Orb | - | Now |
| 64 | VC Reflect | - | Now |
| 65 | VC Color Vibrance | - | Now |
| 66 | Knoll Light Factory | - | Now |
| 67 | Data Glitch / Glitchify | - | Now |
| 68 | Pixel Sorter | - | Now |
| 69 | Datamosh | PERF, N-SIMP | 4 |
| 70 | Damage / VHS stylisers | - | Now |
| 71 | FreeForm Pro | - | Now |
| 72 | 360/VR toolkits | - | Now |
| 73 | Lenscare-class DOF | - | Now |
| 74 | Lens distortion matchers | - | Now |
| 75 | Supercomp-class compositing | - | Now |
| 76 | Cast-shadow effects | - | Now |
| 77 | Magic Bullet Cosmo | - | Now |
| 78 | Magic Bullet Denoiser / DE:Noise | PERF, N-LIMS | 2 |
| 79 | Magic Bullet Film / Renoiser | - | Now |
| 80 | Particle Illusion | C1, P1, PERF | 2 |
| 81 | 3D Invigorator / ProAnimator | N-FILEP, N-GLY | 4 |
| 82 | GPU fluid / smoke | N-SIMP, N-GPUC | 4 |
| 83 | Camera rigs | S-DOCe, I1 | 1 |
| 84 | TypeMonkey / Text Evo | S-DOCe, I1 | 1 |
| 85 | AutoFill-class | M1e, N-SIMP | 4 |
| 86 | Explode Shape Layers-class | S-DOCe, N-DOC2 | 1 |
| 87 | Ray Dynamic Color / Texture | S-DOCe, I1 | 1 |
| 88 | Expression editor | S-DOCe, N-CODE | 3 |
| 89 | Expression packs | S-DOCe, I1 | 1 |
| 90 | Comp duplicator | N-DOC2 | 1 |
| 91 | Project organisers | S-DOCe, N-DOC2 | 1 |
| 92 | FX Console-class | S-DOCe, I1, N-CAT | 1 |
| 93 | Templater-class | S-DOCe, N-DOC2, N-FILEP | 1 |
| 94 | GIF/WebP exporters | X1 | 3 |
| 95 | Render farm managers | N-PROC, N-NET | 6 |
| 96 | Map plugins | N-NET | 6 |
| 97 | Stock browsers | N-NET, LIC | 6 |
| 98 | Data-driven charts | N-FILEP | 1 |
| 99 | Cloud generative AI | N-NET | 6 |
| 100 | AI colour match | N-ML | 5 |

Count per phase: Now 34, Phase 1 22, Phase 2 6, Phase 3 12, Phase 4 13, Phase 5 7, Phase 6 6 = 100.

**Units ranked by how many entries they gate** (an entry counts for every unit it needs):

| Rank | Unit | Entries gated |
|---|---|---|
| 1 | S-DOCe | 26 |
| 2 | I1 | 14 |
| 3 | PERF | 13 |
| 4 | M1e | 12 |
| 5 | C1 | 9 |
| 6 | N-ML | 7 |
| 7 | O1 | 6 |
| 8 | P1, B1, N-DOC2, N-SIMP | 5 each |
| 9 | N-NET (owner-gated) | 5 |
| 10 | T1, N-GLY, N-FILEP | 4 each |
| 11 | X1 | 3 |
| - | everything else | 1-2 each |

S-DOCe alone gates a quarter of the list. That is why Phase 1 starts with it as soon as Phase 0 has EffectCraft on kit
head.

## 11. What changes where: summary by repository

### Kit (`plugins-craft-extensions`)

| Crate | Changes across the phases |
|---|---|
| plugin-sdk | API 3: `Choice`/`Int`/hidden, `Reads`, `Invoke`; then `doc.rs` additions (N-DOC2, N-CAT), `ParamKind::File`, `audio.rs` (A1), `io.rs` (X1), outputs and transition role, `text.rs` (N-GLY), shape ops, expression functions, `PlanData::Storage`/`PlanPass::Compute`, texture formats, `infer.rs`; Phase 6 `net.rs` |
| plugin-host | gate rules per `Read`; dispatch arms; `AppAdapter::caps`; persistent cache API; audio/geometry/glyph/infer `Host` methods; deadlines for animators, shape ops and expression functions; author test harness (`testing.rs` `FakeDoc` and new fakes) |
| plugin-wgpu | Map lowering, preflight, uniform arena, compute passes, kept storage, float textures |
| plugin-helper | native lanes (K3), Windows transport and sandbox (N-NATW) |
| plugin-ui | reply rule, localisation, new widgets, `Widget::Code`, keyboard and accessibility |
| ext-store / ext-market / ext-manager | needs-vs-caps shown before install; catalogue refresh at start and every 6 h; Phase 6 network domains in the signed index. Second trusted key deferred. |
| **plugin-adapter (new)** | adapter kit and conformance suite (D-SUITE §2.5): command bridge, access table, undo group, data bag, schema table, panel and tool slots, hook points, theme/locale/dialog/menu bridge traits |
| **runtime backends** | `Backend` trait; `wasmi` for web builds with a parity suite (S-WASMI); `foreign` native-format backend in the helper (S-FOREIGN) |
| **profiles** | wire and host split into core + profiles (S-WIRE, S-HOST); DOC-CORE (S-DOC); audio-rt with a fixed-layout hot-path ABI (S-AUDIO); node, brush, vector, widget, function profiles as their first app needs them |
| cli (`craft-ext`) | `render`, `dev`, `bench`, `test`, `publish`, `catalogue build/sign/verify/resign/check-submission/rebuild`, `adapter new/size/doc`, `schema` check, richer fixtures, `check` lints for reads, profiles and permissions; one pin checker pointing at `plugins-craft-extensions` |

### EffectCraft (`plugins-effectcraft`)

| Area | Changes |
|---|---|
| `crates/plugin` (adapter) | the modules in §1.2; deletes its copies of kit code in Phase 0 |
| `crates/effects` | `MaskShape` detail, `mask_coverage`, audio-effect dispatch by registry, layer-param output sources |
| `crates/render` | named outputs in `layers.rs`, geometry and audio reads with dependency keys, persistent cache in `disk_cache.rs` |
| `crates/gpu` | uses `craft-plugin-wgpu` only |
| `crates/project` | `Arc<[u8]>` plugin data, file-param grants with the project, choice migration |
| `crates/engine` | `engine.batch` for `DocEdit`, project-structure commands for N-DOC2, `plugin.run` args, more hooks, one export choke point, background render worker (Phase 6) |
| `crates/text` | text-animator contribution point in `selectors.rs`, glyph outlines |
| `crates/media`, `crates/export` | plugin importers and output modules |
| `crates/expr` | namespaced plugin functions |
| `crates/ui-egui` | supervision rows, outputs "Show" choice, transitions in the browser, plugin shape operator item, D-UI work |
| `plugins/` | 13 ported plus about 30 new proof plugins (§12) |

### Launcher and catalogue
- Launcher: pin by revision; store API; needs-vs-caps display.
- Catalogue: daily keyless verification, pull-request checks, capability and profile needs in the index from
  API 3, and network domains if Phase 6 lands. Signing and key work are deferred.

### The ten other apps
Each gets the three patches (plugin command row, data bag, open panel and tool slots), an adapter on the adapter
kit, its profiles, and the purge listed in D-SUITE §3 (§7a here).

## 12. Proof plugins to build, by phase

| Phase | Proof plugin (our names) | Proves |
|---|---|---|
| 0 | the 13 existing | the system works in the app on one kit revision |
| 1 | Rig assistant, Preset applier, Stroke & saber, Project organiser, Command palette, Chart-from-data | DOC, UNDO, EXP, INV, masks, N-DOC2, N-CAT, N-FILEP |
| 2 | Temporal denoise, Flow retime + motion blur | PERF, N-LIMS, native lanes |
| 3 | Wipe pack, Clean keyer, Echo, Flipbook, Scene importer (glTF), GIF exporter, Look designer, Surface tracker, Expression editor | T1, O1, A1, X1, S1, UI, N-CODE |
| 4 | Spectrum, Point network, Cascade text animator, Extruded text, Taper operator, GPU smoke, Particle system v2 | N-ARND, N-GEO, N-GLY, N-SHOP, N-GPUC, N-SIMP, N-TEXF |
| 5 | AI roto, Upscale, Depth (as an output) | N-ML |
| 6 | Map tiles, Background render panel | N-NET, N-PROC |

## 13. Owner decisions needed, in the order they block work

1. F8: keep scripting until the end of Phase 1 (recommended), then decide.
2. F9: the response to the colliding upstream plugin-host PRs.
3. API 3 is the single breaking release: `Choice` replaces `Popup` with no shim, and `Reads` and `AppCap` arrive in
   the same release (D-AE decision 2, extended).
4. Data caps of 16 MiB per value and 256 MiB per plugin (D-AE decision 3).
5. Native plugins: keep them if K3 meets 1.2x; Windows support (N-NATW) is worth it only if native stays.
6. N-ML model runtime for bundle and file models; which models the app ships.
7. Phase 6: network with declared domains, the background render service, paid plugins.
8. D-SUITE §4, in its order: DOC-CORE replaces the comp-shaped protocol before EffectCraft answers it; the wire split
   rides API 3; the native-format exception to RULES 1; the `wasmi` web backend; VectorCraft `.jsx`; AniCraft frame
   scripts; the kit stays free of craft-libs dependencies. The owner selected FilmCraft as the next adopter.

## 14. How the work runs

The full workflows (capability units, app adoption, upstream merges, CI, authoring, catalogue, testing,
operations) are in [WORKFLOWS.md](WORKFLOWS.md). In short:

- **Lanes and agents.** Two lanes at a time, at most three agents (RULES 22): a kit lane and an EffectCraft lane,
  working on the same capability. From Phase 1's exit, the adoption track (§7a) can take the third lane.
- **Worktrees.** One worktree per unit under `~/Projects/artCraft/plugins/wt/`. EffectCraft builds against the kit branch
  with a `--config patch` override until the kit half lands; then `craft-ext pin <sha>` in the same commit
  (RULES 24).
- **Landing.** A unit lands only when the merged tree compiles, its targeted tests pass, and the proof plugin
  renders in the app.
- **Status.** STATUS.md records each landing. This roadmap's §10 table is updated when an entry turns to Can, with
  the commit.
- **Scope rule.** No new capability unit starts while the previous phase's in-app proof is missing (LESSONS: "prove
  in the app first, then add capabilities").
