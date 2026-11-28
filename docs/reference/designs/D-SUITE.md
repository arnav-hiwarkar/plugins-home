# D-SUITE: one plugin system for every Craft app

Design only. Written 2026-11-28 from a read of:
- kit `craft-extensions` `plugins` 8420bd8
- EffectCraft `plugins` b4db6c323
- craft-libs `main` a1a29eb8d
- shallow clones of the ten other apps on upstream main: photocraft, filmcraft, vectorcraft, anicraft, soundcraft,
  figcraft, designcraft, lightcraft, materialcraft, texturecraft

No cargo was run. Paths are relative to each repo; `cx/` = `craft-extensions/crates/`, `ec/` = `effectcraft/`.

Clean room: commercial products are named only to say which category of plugin people expect. No third-party SDK,
GPL source or install was read. Format names (CLAP, VST3, AU, OFX) are named as interoperability targets only.

Companion documents:
- [ROADMAP.md](../../ROADMAP.md): when this work happens.
- [WORKFLOWS.md](../../WORKFLOWS.md): how it is built, released and run.
- [D-ARCH](D-ARCH.md): `AppAdapter`, `Lifecycle`, `forward`, the GPU crate.
- [D-AE](D-AE.md): the EffectCraft capability units.

## 0. The short answer

The kit was built for one app, and it shows in exactly three places:
1. **One flat wire.** `Call` and `HostCall` (`cx/plugin-sdk/src/wire.rs:18,1629`) are single enums that mix
   app-neutral calls (commands, panels, data, files, tasks) with EffectCraft's comp vocabulary (layer, source,
   scene, placement, comp time).
2. **One fat `Host` trait** (`cx/plugin-host/src/host.rs:61-175`) with the same mix. Every method an app cannot
   answer defaults to an error at runtime.
3. **A document API shaped like a motion-graphics comp** (`cx/plugin-sdk/src/doc.rs`: comps, layers, keyframes,
   expressions). Only `Command`, `Rename` and `Remove` mean anything in the other ten apps.

Everything else is already app-neutral and should stay shared:
- manifest, store, signed catalogue, manager
- lifecycle, runtime, gate, forward queue
- panels, forms, commands, tasks, hooks, files, data, settings, presets, localisation
- the author CLI

The other ten apps are far more alike than different:
- **One command spine in all eleven.** Every app has the same command shape: a static `CommandSpec { id, label,
  menu, shortcut, params, enabled, run: fn(&mut Session, &Value) }` table, one `Session::execute`, a
  snapshot-style undo with a grouping primitive, and an MCP or JSON-lines control channel over that table. It is
  copy-pasted in all eleven (e.g. `ec/crates/engine/src/cmd.rs:107`,
  `photocraft/crates/engine-core/src/registry.rs:16`, `figcraft/crates/engine/src/cmd.rs:36`).
- **One toolkit.** All use egui 0.37 (the storytold fork), wgpu, and the same craft-libs crates for window, keymap,
  theme, update and host.
- **No hook for plugins.** No app has a dynamic command row (`run` is a bare `fn`), a plugin-data field on its
  document (except FigCraft and VectorCraft), or an open tool/panel enum.

So the plan has five parts:
1. Split the wire and the host into a **core** every app answers plus **profiles** an app opts into, and let the
   app's adapter *be* its capability list.
2. Replace the comp-shaped document API, before any app answers it, with a **schema-driven node/property document
   core**. EffectCraft's comp model becomes one schema family on top.
3. Give every app the same three small changes (one `plugin.run` command row, one data bag, open tool and panel
   slots). Ship an **adapter kit** with a conformance suite, so a new adapter is mostly tables and the kit's tests
   prove it correct.
4. Add the two runtimes the suite needs and the kit lacks: **wasm32 for web builds** and a **real-time audio
   contract**. Keep **native format hosting** (CLAP, VST3, AU) as a named exception that moves behind the helper.
5. Adopt app by app, cheapest and most-sharing first:
   - FilmCraft: same video-effect binaries as EffectCraft, nothing to purge.
   - Then DesignCraft, LightCraft, MaterialCraft, TextureCraft.
   - Then the apps with a plugin system to purge: PhotoCraft, SoundCraft, AniCraft, FigCraft, VectorCraft.

## 1. Findings

### F1. Every app and its plugin surface

| App | Domain | Plugin system today (purge target) | Lines | Web build | Must not lose |
|---|---|---|---|---|---|
| EffectCraft | motion graphics | kit adapter (upstream's wasmi loader already purged); JS/ScriptUI scripting kept | 4.6k adapter | yes, plugins off | scripting until DOC-CORE answers (ROADMAP F8) |
| FilmCraft | video editing | none (`engine/src/prfpset.rs:8`); empty "Plugins" settings page | 0 | no | - |
| SoundCraft | audio workstation | in-process CLAP (3.2k), VST3 (4.4k), AU (1.9k) hosts plus 0.8k glue; unsandboxed; scanning loads every binary | 10.3k | no | third-party audio plugins users own |
| PhotoCraft | raster editing | `crates/plugins` wasmi 2.0 filter ABI v1 + `plugin_cmds` + menus (≈3.4k incl. tests) | 3.4k | yes | filters in web build, smart-filter round trip |
| LightCraft | photo catalogue + develop | none (presets, LUT, DCP profiles are data) | 0 | no | - |
| TextureCraft | 3D texture painting | none (greyed `pythonConsole`, `plugins` placeholders) | 0 | no | - |
| MaterialCraft | node-based materials | none (55-line `plugin_manager.rs` stub) | 0 | no | - |
| VectorCraft | vector illustration | (A) `crates/plugins` wasmi (18.9k + 4.4k glue + 8.3k tests): filters, live geometry effects, importers, exporters, permissions, per-plugin doc data, web worker; (B) ES5 engine with an illustration-app-style DOM `crates/js` 56.9k + host 11.4k; (C) `scriptcheck` 7.4k | ≈105k | yes (+ plugin worker app) | vector-in/vector-out effects, web execution, `.jsx` scripts (owner) |
| FigCraft | collaborative UI design | `crates/plugin` wasmi ABI v6 (fuel, 64 MB, 14 imports), declarative panels, **canvas widgets** synced live, directory server (≈8.3k) | 8.3k | yes (+ server) | web execution, canvas widgets, collab-safe edits, synced node data |
| DesignCraft | page layout | none; JSON command scripts (`engine/src/script.rs`) are automation, not plugins | 0 | no | - |
| AniCraft | 2D animation | `crates/plugins` wasmi (1.4k + 2.5k glue): commands, frame scripts, exporters, **eases**; macros 1k | 4.9k | no | documents storing `FrameScript::Plugin` (`crates/actions/src/lib.rs:639`) |

### F2. What each app's plugins need from the host

| Plugin kind (category reference) | Apps | Profile it needs |
|---|---|---|
| Pixel effect / filter / adjustment (motion, editing, photo filters) | EC, Film, Photo, Ani, Texture, Fig, Design | **raster** |
| Time-aware layer effect (other frames, other layers, comp camera) | EC, Film, Ani | raster + **motion** |
| Transition (A/B + progress) | Film, EC | raster + transition role |
| Develop stage (pure per-pixel in a declared colour space and pipeline stage) | Light | raster (stage subset) |
| Typed-port node (gray/colour/value in, many outputs) | Material, later Texture | **node** |
| Brush / dab engine with pressure | Photo, Texture, Ani, Vector | **brush** |
| Vector effect (paths in, paths out), shape operator, live geometry | Vector, EC shapes, Ani, Fig, Design | **vector** |
| Text: glyph geometry, per-character animators, story ranges | EC, Design, Fig, Vector | **text** |
| Real-time audio effect, instrument, MIDI effect, analyser | Sound, Film, EC | **audio-rt** |
| Offline audio (clip render) | EC, Film, Sound | audio-rt in offline mode |
| Canvas widget (plugin-owned interactive node) | Fig | **widget** |
| Ease / interpolation function | Ani, EC (expressions) | **function** (pure, deterministic) |
| Player-time script | Ani | function + deterministic runtime |
| Importer / exporter / output module | all | **io** |
| Panels, commands, palette, tools, tasks, hooks, presets, settings | all | core |
| Document automation (rigs, organisers, data merge, linting) | all | core + **DOC-CORE** + app schema |
| Catalogue and metadata (ratings, keywords, export services) | Light | DOC-CORE with the catalogue schema |
| ML (segmentation, upscale, denoise, transcription, faces) | EC, Photo, Light, Film, Sound | **infer** |
| Third-party native formats (CLAP/VST3/AU; OFX later) | Sound (Film, EC for OFX) | **foreign** (exception, §2.9) |

### F3. The kit couples app-neutral and comp-specific code in three places

- **Wire.**
  - `Call::{Layout, Render, Input, Pass, Overlay, Drag, Button, Migrate}` carry `RenderCx` (`wire.rs:726`:
    `comp_time`, `layer_size`, `instance`).
  - `HostCall::{Layer, Source, Masks, MaskCoverage, Scene, SceneAt, Placement, ParamsAt, Aux}` are comp reads,
    mixed into the same enum as `Command`, `ReadFile` and `ShowPanel`.
- **Host trait.** One trait (`cx/plugin-host/src/host.rs:61`) with 30 methods, each with a default that errors or
  returns `None`. An app that forgets a method compiles. A plugin that needs it fails at runtime with "malformed"
  or "no document API".
- **Document.** `doc.rs` ids are `CompId`/`LayerId`, keys are seconds, `LayerKind` is the comp's layer kinds, and
  `DocOp::Parent` means transform parenting. Across the other apps:
  - Parenting means containment-with-index in FigCraft and VectorCraft.
  - Time is integer ticks in FilmCraft, samples in SoundCraft and frames in AniCraft.
  - Layout, photo and material apps have no time at all.

There is one existing negotiation hook: `EffectRegistry::supports(&ParamKind)` with `admit`
(`cx/plugin-host/src/app.rs:13-40`). It refuses a plugin at load when a param kind is unsupported. That is the
pattern to generalise.

### F4. The command spine is shared in shape but not in code

- **Commands.** Eleven copies of `CommandSpec`, and four names for "this command edits the document": `journal`
  (EC), `undoable` (Sound, Design), `history` (Fig), `mutates` (Ani).
- **Permissions.** Each app writes its own permission list (EC `crates/automation/src/confine.rs` `REFUSED`). The
  kit writes another (`cx/plugin-host/src/runtime/gate.rs:58` `access`).
- **Plugin command allowlists.** Three apps invented their own: VectorCraft (per-command allowlist), FigCraft
  (`permissions.commands: ["prefix*"]`) and AniCraft (namespace policy test).
- **Grouping.** Every app's grouping primitive is one call: `Session::edit`, `grouped(label, f)`,
  `begin/end_undo_group`, `begin/end_gesture`, Begin/Preview/Commit.
- **No shared registry.** craft-libs has transports (automation, control, jsonrpc, mcp-server, ipc) but no shared
  command registry. `craft-keymap::CommandDef` is the only shared catalogue, and it is UI-side; it does accept
  runtime entries (VectorCraft generates them, `vectorcraft/crates/ui-egui/src/keymap.rs:209`).

### F5. The kit duplicates five craft-libs foundations and depends on none

| Concern | Kit | craft-libs |
|---|---|---|
| Theme file | `cx/ext-core/src/palette.rs` | `craft-theme` `craft-design-theme` format + `craft-theme-store` |
| Locale | `cx/plugin-host/src/locale.rs`, a global `RwLock<String>` | `craft-i18n` (ICU fallback, `match_tags`) |
| Signed catalogue | `cx/ext-core/src/signature.rs` | `craft-update/src/catalog.rs` |
| Suite folder | `cx/ext-store/src/location.rs` | computed in five craft-libs crates |
| Presets | `cx/ext-store/src/presets.rs` | `craft-settings::PresetFolder` |
| App identity | `ext-core::AppId` | three more across craft-libs |

The kit depends on no craft-libs crate, which keeps it pinnable by every app. Apps pin different craft-libs revs
and different egui fork revs (kit `b977090`, craft-libs `932a73b`). That independence is worth keeping.

### F6. Web builds run plugins today in three apps; the kit cannot

`cx/plugin-host/src/lib.rs:18-21` compiles the runtime out on `target_family = "wasm"`. VectorCraft, FigCraft and
PhotoCraft run their wasmi plugins in their web apps (VectorCraft even has a `vectorcraft-plugin-worker` app).
Replacing them with the kit as it is would lose a capability (RULES 2).

### F7. Audio needs a contract the kit does not have

D-AE §2.8's `AudioEffect` is stateless (`&self`), uses a preroll from cleared state, `BTreeMap<String, Value>`
params, interleaved stereo and a deadline per call over JSON. That suits offline clip effects in EffectCraft and
nothing else:
- SoundCraft's seam (`soundcraft/crates/dsp/src/lib.rs:195-264`) and FilmCraft's (`audio-dsp/src/lib.rs:123`) are
  stateful.
- They need: prepare/process/reset, planar buses up to 16 channels, sample-offset events and MIDI, latency and tail,
  no allocation, failure contained to silence.

### F8. Purge risks the owner must decide

1. **Native audio formats** (SoundCraft). The kit cannot run those binaries, so purging loses users' instruments.
2. **ExtendScript-style scripting** (VectorCraft, 57k-line JS engine). Dropping it loses `.jsx` compatibility.
3. **Saved plugin ids in documents** (AniCraft `FrameScript::Plugin`). Purging breaks those files unless the kit
   hosts frame scripts.
4. **Web plugin execution** (VectorCraft, FigCraft, PhotoCraft). Covered by §2.6.
5. **EffectCraft scripting.** Already decided to keep until DOC-CORE answers (ROADMAP F8).

## 2. Target design

### 2.1 Layers and what each owns

```
L0  craft-libs (unchanged by us; read-only upstream)     theme, i18n, keymap, ui, host, window, update, timeline
L1  kit core (app-neutral)                               manifest, store, catalogue, manager, lifecycle, runtimes,
                                                         gate, forward, commands, panels, forms, tasks, hooks,
                                                         files, data, settings, presets, locale tables, DOC-CORE
L2  kit profiles (opt-in, one module each, SDK + host)   raster, motion, transition, audio-rt, node, brush,
                                                         vector, text, widget, function, io, infer, foreign
L3  document schemas                                     per app: a schema table; per family: typed wrappers
L4  app adapter (~1.5-2.5k lines)                        bridges, schema table, profile impls, app seams
```

Rules:
- **R1. Kit core never depends on craft-libs.** craft-libs-flavoured pieces are behind small kit traits that the
  adapter implements in a few lines each (§2.8). This keeps one kit revision usable by apps on different craft-libs
  and egui revisions.
- **R2. A profile is all-or-nothing.** If an app offers a profile, it answers every call in it. The type system
  enforces this (§2.3).
- **R3. A plugin declares the profiles it requires.** The kit derives the rest from its contributions. Install is
  refused, with a reason, in an app that lacks a profile. The catalogue offers a plugin to every app whose profiles
  cover it. `manifest.apps` becomes an optional extra restriction, not the gate.
- **R4. One binary, many apps.** A plugin that uses only raster + transition runs unchanged in EffectCraft and
  FilmCraft, and as a filter in PhotoCraft and AniCraft when it does not read time.

### 2.2 Wire split (at API 3)

```rust
pub enum Call {
    Core(CoreCall),
    Raster(RasterCall),
    Motion(MotionCall),
    Audio(AudioCall),
    Node(NodeCall),
    Brush(BrushCall),
    Vector(VectorCall),
    Text(TextCall),
    Widget(WidgetCall),
    Function(FunctionCall),
    Io(IoCall),
}
pub enum HostCall {
    Core(CoreHostCall),
    Doc(DocCall),
    Raster(RasterHostCall),
    Motion(MotionHostCall),
    Audio(AudioHostCall),
    Infer(InferCall),
}
```

- `CoreCall` = Describe, Panel, Command(Invoke), Task, Hook, Event, Timer, Controls, Tool, Migrate.
- `CoreHostCall` = Log, Notify, Command, files, cache, tasks, PickFile, Form, ShowPanel, ClosePanel,
  CommandState, Clipboard, Data, Locale, UploadImage.
- `RasterCall` = Layout, Render, Input, Pass, Overlay, Drag, Button, carrying `RasterCx`: the app-neutral part of
  today's `RenderCx` (params, size, scale, offset, instance, float, colour model, working space, seed).
- `MotionCx` adds `time`, `comp_time`, `frame_rate`, shutter, span, and `MotionHostCall` = Layer, Source,
  ParamsAt, Scene, SceneAt, Placement, Aux, Masks, MaskCoverage.

Why this shape:
- Each profile module owns its types. Adding a profile adds one enum arm, not twenty.
- The gate's origin rules (render vs interactive) stay where they are and apply per profile.
- Hot paths (audio blocks, pixel passes) do not go through JSON (§2.7).
- Cost: one breaking change. It belongs in API 3, together with `Choice`, `Reads` and `AppCap` from ROADMAP §1.4-1.5,
  so authors rebuild once.

### 2.3 Host split and capability by construction

```rust
pub trait CoreHost { /* commands, notify, files, forms, panels, data, clipboard, locale, undo group */ }
pub trait RasterHost { fn layer(..); fn masks(..); fn mask_coverage(..); fn aux(..); fn finish(..); }
pub trait MotionHost: RasterHost { fn scene(..); fn scene_at(..); fn placement(..); fn params_at(..); fn source(..); }
pub trait DocHost { fn schema(&self) -> &Schema; fn read(..); fn edit(..); }
pub trait AudioHost { /* transport, bus layout, offline flag */ }
/* NodeHost, BrushHost, VectorHost, TextHost, WidgetHost, IoHost, InferHost */

pub trait AppAdapter: CoreHost + Send + Sync + 'static {
    fn app(&self) -> AppId;
    fn raster(&self) -> Option<&dyn RasterRegistry> { None }
    fn motion(&self) -> Option<&dyn MotionRegistry> { None }
    fn doc(&self) -> Option<&dyn DocHost> { None }
    fn audio(&self) -> Option<&dyn AudioRegistry> { None }
    /* one accessor per profile */
}
```

- **No default methods inside a profile trait.** Implementing `RasterHost` means answering all of it, so a missing
  method is a compile error, not a runtime "malformed host call".
- `AppCap` (ROADMAP §1.5) is computed from which accessors return `Some`. It cannot disagree with what the app
  actually implements.
- The store and manager read the computed set to decide install and offer (R3).
- `EffectRegistry::supports(ParamKind)` (`cx/plugin-host/src/app.rs:15`) stays as the per-profile finer check.

### 2.4 DOC-CORE: one document protocol, per-app schemas, per-family typed wrappers

This replaces the comp-shaped `doc.rs` as the protocol. It is decided now because **no app answers D1 yet**:
EffectCraft's pin predates it. This is the cheapest moment there will ever be.

```rust
pub struct NodeRef(pub u64);
pub struct Schema {
    pub app: AppId,
    pub version: u32,
    pub kinds: Vec<KindSpec>,
    pub time: Option<TimeBase>,
    pub families: Vec<String>,
}
pub struct KindSpec {
    pub name: String,
    pub props: Vec<PropSpec>,
    pub children: Children,
    pub ops: BTreeSet<OpKind>,
}
pub struct PropSpec { pub name: String, pub ty: PropType, pub animatable: bool, pub writable: bool }
pub enum PropType { Number { unit: Unit }, Int, Bool, Text, Color, Point(u8), Transform, Path, Enum(Vec<String>),
                    Ref(String), List(Box<PropType>), Struct(Vec<PropSpec>), Bytes }
pub enum TimeBase { Seconds, Ticks { per_second: u64 }, Frames { rate: f64 }, Samples { rate: u32 } }

pub enum DocRead {
    Root,
    Children { node: NodeRef },
    Parent { node: NodeRef },
    Get { node: NodeRef, props: Vec<PropPath>, at: Option<Time> },
    Keys { node: NodeRef, prop: PropPath },
    Find { kind: Option<String>, under: Option<NodeRef>, where_: Option<Filter> },
    Selection,
    Data { node: Option<NodeRef>, key: String },
}
pub enum DocOp {
    Create { kind: String, parent: Ref, index: Option<u32>, props: Vec<(PropPath, DocValue)> },
    Delete { node: Ref },
    Move { node: Ref, parent: Ref, index: Option<u32> },
    Duplicate { node: Ref, deep: bool },
    Set { node: Ref, prop: PropPath, value: DocValue },
    SetKeys { node: Ref, prop: PropPath, keys: Vec<Key>, replace: bool },
    RemoveKeys { node: Ref, prop: PropPath, times: Vec<Time> },
    Select { nodes: Vec<Ref> },
    SetData { node: Option<Ref>, key: String, value: Option<Bytes> },
    Command { id: String, params: Value },
}
pub struct DocEdit { pub label: String, pub ops: Vec<DocOp> }
```

How it behaves:
- **One `DocEdit` = one undo step.** The adapter maps it to the app's grouping primitive (F4). In FigCraft it is one
  collaboration batch, so collaborative documents stay consistent.
- `Ref` keeps D1's "made by an earlier step" references, so create-then-set is one edit.
- **Schema checks happen in the kit**, before the app sees anything: kind exists, prop exists and is writable, value
  matches `PropType`, op allowed for the kind, time only if the schema has a `TimeBase`. Adapters never see a
  malformed edit.
- **Time is a capability, not a base type.** Only schemas with `time` accept `SetKeys`. Values are carried in the
  app's own `TimeBase` (ticks, frames, samples) with exact integers, so there are no f64 rounding drifts on
  sample- or tick-based timelines.
- **Data lives on any node**, namespaced by plugin id. That covers FigCraft's node plugin data, VectorCraft's
  document plugin data and the kit's layer/project data with one API. `Place` (project, layer) becomes
  `node: None | Some(n)`.

Typed wrappers per family:
- A family is a named schema subset that several apps share, with typed Rust wrappers in the SDK, so authors keep
  compile-time types.
- **Families:**
  - `motion`: comp, layer, effect, mask, key, expression. EffectCraft, part of AniCraft.
  - `timeline`: sequence, track, clip, transition, marker, following `craft_timeline`. FilmCraft, SoundCraft,
    EffectCraft's timeline.
  - `raster-layers`: document, layer by kind, mask, selection, channel. PhotoCraft.
  - `vector-tree`: page/artboard, group, path, text, symbol/component, instance. VectorCraft, FigCraft, part of
    DesignCraft.
  - `layout`: spread, page, frame, story, text range, style, table. DesignCraft.
  - `graph`: graph, node, port, edge, param. MaterialCraft.
  - `material-stack`: texture set, layer, effect, channel, mesh map. TextureCraft.
  - `catalogue`: photo, album, keyword, rating, develop control. LightCraft.
- Today's `doc.rs` types (`CompInfo`, `LayerInfo`, `Key`, `MaskPath` and the rest) become the `motion` family
  wrapper. **D1's work is kept**: it moves from protocol to wrapper.
- Wrappers are written by hand where the family is small. A Rust `craft-ext schema` command checks that each
  wrapper's kinds and props exist in every schema that claims the family. That is a test, not documentation.

Lowering onto the app:
- The adapter answers DOC-CORE with a **schema table**: kind → props → getter/setter closures, most of which call
  the app's existing commands (FigCraft's `node.get/set`, VectorCraft's `apischema`-described commands,
  EffectCraft's `layer.*`/`keys.*`).
- `DocOp::Command` stays the escape hatch for anything the schema does not model.
- This keeps adapters small. The schema table is data; the app keeps doing the edits it already knows how to do.

Proof tests (kit):
- `an_edit_that_sets_an_unknown_prop_is_refused_before_the_app`
- `keys_are_refused_on_a_schema_without_time`
- `a_made_ref_resolves_in_step_order`
- `data_is_namespaced_by_plugin`

Proof tests (adapter conformance, §2.5):
- `a_doc_edit_is_one_undo_step`
- `a_failed_step_rolls_back`
- `schema_round_trips_get_after_set_for_every_writable_prop`

### 2.5 The adapter kit: easy to write, hard to get wrong

New kit crate `craft-plugin-adapter`, depending only on the kit, with the pieces every adapter needs:

| Piece | What it does | Replaces in each app |
|---|---|---|
| `CommandBridge` | One app command `plugin.run { plugin, command, invoke }` plus a generated catalogue of plugin commands, as plain data (id, label, menu path, shortcut, enabled/checked) that the adapter feeds into its menus, palette, keymap `CommandDef`s and MCP tool list | dynamic command rows (every app's `CommandSpec.run` is a bare `fn`) |
| `AccessTable` | Maps app command ids or prefixes to an access class (`Query`, `EditDocument`, `WriteFiles`, `RunsCode`, `OpensApps`, `Refused`). `Host::access` and the plugin manifest's command allowlist (`permissions.commands: ["layer.*"]`) both read it | per-app `REFUSED` lists; three home-made allowlists |
| `UndoGroup` trait | `fn group<R>(&mut self, label: &str, f: impl FnOnce(&mut Self) -> Result<R>) -> Result<R>`; on `Err` the app restores the snapshot | per-app grouping calls |
| `DataBag` | Serde-ready `BTreeMap<(plugin, key), Arc<[u8]>>`, to embed in the app's document and nodes; caps from B1 | missing plugin-data fields |
| `SchemaTable` builder | Kinds, props, getters and setters, family claims; answers DOC-CORE | hand-written document glue |
| `PanelSlots` / `ToolSlots` | A list of open plugin panels and tools, with stable ids `plugin.<owner>.<id>`, for the app's dock and tool bar to iterate | closed `Panel`/`Tool` enums (one variant `Plugin(SlotId)` added per app) |
| `HookPoints` | `before_save(path)`, `after_open(path)`, `before_export(target)`, `after_export(files)`, `before_close`, each returning `Proceed`/`Veto(reason)` | ad-hoc hook calls |
| `Bridges` traits | `ThemeSource` (paint token → colour), `LocaleSource` (language tags), `FileDialogs`, `Jobs` | kit's own theme and global locale |
| **`conformance::run::<A>()`** | A generic test suite every adapter runs in its own tests | per-app re-testing of kit behaviour |

The conformance suite is the enforcement mechanism. It drives the adapter through the kit's own probe plugin and
checks:
- one edit = one undo step; a failing step leaves the document unchanged;
- refused commands are refused for plugins;
- plugin data survives save → load → duplicate → undo;
- hooks fire at every registered point;
- a render with undeclared reads is refused, and a declared read changes the cache key;
- panels open with initial state; commands receive their `Invoke`;
- every profile the adapter claims answers every call in it.

An adapter that passes is correct by the kit's definition. Each new requirement becomes a conformance case, not a
paragraph.

Author tooling: `craft-ext adapter new <app>` writes the adapter crate with the module layout of ROADMAP §1.2, the
three app patches as a checklist, and a test calling `conformance::run`. `craft-ext adapter size` reports the
adapter's lines; the target is ≤ 2,500 per app (RULES 3 says about 2,000).

### 2.6 Runtimes

| Backend | Where | Isolation | Speed | State |
|---|---|---|---|---|
| `wasmtime` | desktop app process | wasm sandbox, epoch deadlines, memory budget | JIT, SIMD | works |
| `wasmi` | web builds (wasm32) | interpreter with fuel; module runs in a Web Worker when the app has one | interpreted | **new** |
| `helper` | native plugins, separate process | seccomp/landlock, sandbox-exec, (Windows: job object + restricted token) | native | Linux/macOS; Windows N-NATW |
| `foreign` | third-party native formats in the helper | same as helper | native | **new**, §2.9 |

- **One trait** `Backend { instantiate, call, deadline, memory }` behind `runtime/`. Today `unavailable.rs` is
  swapped in on wasm (`cx/plugin-host/src/lib.rs:18-21`); `wasmi` replaces that.
- **Behaviour is identical.** One kit test suite runs against `wasmtime` and `wasmi` (`backend_parity`), so a
  plugin that passes on desktop passes on web.
- **Determinism** for frame scripts, eases and anything saved in documents comes from the function profile (§2.10):
  no host time, seeded randomness only, NaN canonicalisation (Wasmtime's `relaxed_simd_deterministic` is already on,
  `runtime/wasm.rs:45`).
- **Faster web execution** through the browser's own WebAssembly engine is possible later. It needs instrumented
  fuel for deadlines. It is out of scope until the `wasmi` backend has shipped and been measured.

### 2.7 Hot-path ABI

JSON over the wire is fine for UI, commands and documents. It is wrong for:
- audio blocks (real time, no allocation);
- per-pass pixel windows (already partly raw through `abi.rs` and planes).

Rule: a profile may define **fixed-layout calls**:
- `#[repr(C)]` headers;
- planes in guest linear memory, allocated once at `prepare`;
- event arrays of fixed capacity;
- no serde on the hot path.

The audio profile is the first user. The raster `Pass` call can move onto it later if D-PERF measurements show JSON
overhead.

### 2.8 craft-libs: reuse without depending

Under R1 the kit uses small traits; each adapter implements them with its own craft-libs revision (about 30 lines
in total):

| Kit trait | Adapter implements with | Removes |
|---|---|---|
| `ThemeSource::color(Paint) -> Rgba` | `craft_theme::Tokens` (every `Paint` maps to a token, `Series(n)` → `data.series[n]`) | `plugin-ui::Theme::dark/light`, `ext-manager::ui::Theme` |
| `LocaleSource::tags() -> Vec<String>` | `craft_i18n::I18n::match_tags` via `craft_host::Host` | global `locale::set_locale` |
| `FileDialogs` | `craft-dialogs` | app-specific picker glue |
| `MenuSink` | `craft_keymap::CommandDef` (runtime entries, as VectorCraft does) | per-app plugin menu code |

Remove the duplicates:
- **Theme contributions.** Drop `ext-core::palette::ThemeFile`. A theme extension ships a `craft-design-theme` file;
  the adapter's `register_data` installs it into the app's `craft-theme-store`. One theme format for the suite.
- **Suite folder.** One cross-check test in each adapter asserts that `ext-store::location` equals the craft-libs
  suite-folder computation the app already uses. Disagreement fails CI rather than silently splitting the store.
- **Signed catalogue.** Keep the kit's verifier (the kit must not depend on `craft-update`). Add a test vector shared
  with `craft-update` so the two never drift on canonicalisation.
- **App identity.** `ext-core::AppId` stays the kit's id. Adapters map it from `craft_host::AppInfo` in one line.

**Plugin UI on two renderers:**
- `Widget → UiEvent` stays the single contract.
- `cx/plugin-ui/src/conformance.rs` is the gate for any painter.
- The egui painter stays in the kit.
- The craft-ui framework painter (built once, `archive/pk/libs-ui2-fw` in craft-libs) is revived as an adapter-side
  crate when PhotoCraft or VectorCraft adopts the kit, because those two are deep framework users.
- Kit CI builds against both egui fork revisions in use (`b977090` and `932a73b`).

### 2.9 Native format hosting: a named exception (owner decision)

**Proposal.** RULES 1 gets one dated exception: *third-party native plugin formats are interoperability, not a
competing Craft plugin system*. They are hosted by the kit's `foreign` backend inside the helper process, never
in-process.

Steps:
1. **SoundCraft, first.** Move *scanning* of CLAP/VST3/AU into `plugin-helper`: a one-shot describe per binary, so a
   bad binary cannot crash the app at scan (today scanning loads every bundle in-process,
   `soundcraft/crates/clap-host/src/registry.rs:54-57`).
2. **Then.** Run the instances in the helper with shared-memory audio rings. This costs one block of latency, or a
   synchronous wake in the callback, selectable per track. GUIs are helper-owned floating windows on macOS and
   reparented on X11 and Windows.
3. The existing host crates (~10k lines) become the `foreign` backend's format modules in the kit. Their code is
   kept, moved and sandboxed, not rewritten.
4. **OFX for video** (FilmCraft, EffectCraft) uses the same backend later, if the owner wants it.

### 2.10 New profiles, briefly

| Profile | Contract | First app | Proof |
|---|---|---|---|
| **audio-rt** | `AudioProcessor { prepare(layout, rate, max_block), process(&mut self, Block) -> Status, reset, latency, tail, save/load }`, all on the hot-path ABI. `Block` = planar buses (main, sidechain), fixed-capacity events (param ramps with sample offsets, notes, MIDI 1.0), transport, offline flag. Epoch deadline at a fraction of the buffer period; on overrun or NaN, output silence and mark the plugin failed (SoundCraft already silences NaN, `mix/strip.rs:503`). Roles: effect, instrument, MIDI effect, analyser (read-only, lock-free stream to a panel). D-AE A1's stateless `AudioEffect` becomes offline mode of this profile. | SoundCraft, then FilmCraft and EffectCraft | gain, echo, synth voice, spectrum analyser |
| **node** | `NodeSpec { inputs: Vec<Port>, outputs: Vec<Port>, params, generator, tiling, seed }`, `Port { name, kind: Gray \| Color \| Value(ValueType) \| Any, format }`, `cook(&NodeCx) -> Outputs` with N inputs and M outputs. Value/function nodes as a sub-kind | MaterialCraft (`crates/nodes/src/node_definition.rs`) | a noise generator, a two-input blend, a value node |
| **brush** | `BrushSpec`; `stroke_begin/sample(pressure, tilt, velocity)/end` → dabs `{ position, size, angle, flow, tip: Plane }`; the app composites the dabs | PhotoCraft, TextureCraft | a scatter brush |
| **vector** | Vector effect: `paths_in → paths_out` with appearance (VectorCraft's live geometry effects, `effects/src/geometry.rs:464`); shape operator (ROADMAP N-SHOP); generators | VectorCraft, then EffectCraft shapes | roughen, offset path |
| **text** | Glyph geometry and text animators (ROADMAP N-GLY) plus layout reads (story, range, style) for layout apps | EffectCraft, DesignCraft | cascade animator, text linting |
| **widget** | A plugin-owned canvas node: `render(state) → display list`, hit regions, editable fields, property menu; state in node data; deterministic so collaboration replays it (FigCraft's model) | FigCraft | voting widget |
| **function** | Pure deterministic functions: eases (AniCraft), expression functions (ROADMAP N-EXPF), frame scripts (AniCraft player-time) | AniCraft, EffectCraft | custom ease, frame-script migration |
| **io** | `Importer`/`Exporter` (D-AE X1), extended with output kinds `Pixels \| Vector display list \| Audio \| Document`, and `AfterExport` | all | flipbook, SVG frame exporter |
| **infer** | ROADMAP N-ML | EffectCraft, PhotoCraft, LightCraft | AI roto |
| **raster** additions | Channel-model descriptor (`Rgba`, `Gray`, `Cmyk`, `Lab`, `Multichannel(n)`) with host conversion when the plugin accepts only RGBA (PhotoCraft has 8 colour modes, `photocraft/crates/color/src/lib.rs:28`); mode `Destructive \| Live` for filter vs adjustment layer; `Stage { space, point }` for develop pipelines (LightCraft); overlay coordinate space `Canvas2d \| Viewport3d \| Graph` | PhotoCraft, LightCraft, TextureCraft | - |

## 3. Per-app adoption plans

Each adoption is one adapter branch plus the app's three patches (plugin command row, data bag, open panel and
tool slots), proven by the conformance suite and one proof plugin. "Profiles" lists what the app's adapter returns
`Some` for.

| Order | App | Profiles | App changes beyond the three patches | Purge | Proof plugin | Adapter est. |
|---|---|---|---|---|---|---|
| 1 | EffectCraft | core, raster, motion, transition, audio-rt (offline), vector (shapes), text, io, infer | ROADMAP Phases 0-5 | done (scripts kept, F8) | the 13 + ROADMAP proofs | 4.6k today → shrink with the adapter kit |
| 2 | **FilmCraft** | core, raster, transition, audio-rt, io, DOC-CORE `timeline` | `EffectDef` registry from `&'static` to dynamic (`project/src/effect.rs:886`); `Tool::Plugin`; `export::Format::Plugin`; `Project.plugin_data` | none | Unchanged EffectCraft glow first, then the unchanged wipe when T1 and T1e land. See [the work queue](../../NEXT-WORK.md#filmcraft-is-the-next-adopter). | 2.5-3k |
| 3 | DesignCraft | core, raster (rasterised effects), text, io, DOC-CORE `layout` | `Effects.plugins` list + outset + PDF/X raster rule (`item/effects.rs:103`); `Document.ext`; dynamic `DOCK_TABS` | none | preflight hook, data merge from CSV | 2-2.5k |
| 4 | LightCraft | core, raster (develop stage), io, DOC-CORE `catalogue` | `DevelopSettings.plugin_steps` at a named stage + GPU hybrid fallback; `Photo` data; exporter registration; `AfterExport` | none | film-look stage, keyword exporter | ~2k |
| 5 | MaterialCraft | core, node, io, DOC-CORE `graph` | dynamic `NodeDefinition` registry (`cook` as trait object, `crates/nodes/src/catalog.rs:5`) | 55-line stub | noise node, blend node | ~2k |
| 6 | TextureCraft | core, raster (channels + mesh-map aux), brush, io, DOC-CORE `material-stack` | `EffectKind::Plugin` through compose and serde; texture-set ids | placeholders | channel filter, scatter brush | ~2.5k |
| 7 | PhotoCraft | core, raster (channel model, destructive + live), brush, io, infer, DOC-CORE `raster-layers`; wasmi backend for web | `plugin_data` on `Document`/`Layer`; replace `photocraft_plugins` uses (`filters.rs:228`, `execute.rs:381`, `targeting.rs:248`, `filter_dialog.rs`); move `trim_name` | `crates/plugins`, `plugin_cmds`, `plugin_ui.rs`, examples, docs (≈3.4k) | its existing invert example, then a smart filter | 2.5-3k |
| 8 | SoundCraft | core, audio-rt, foreign, io, DOC-CORE `timeline` (samples) | session data field in `craft-scraft-format` (lives in craft-libs: needs a fork branch or an app-side extension map); `Tool::Plugin` | none purged (exception §2.9); hosts move behind the helper | gain, synth, analyser; one CLAP plugin through the helper | 2-2.5k |
| 9 | AniCraft | core, raster (instance filters), function (eases, frame scripts), io (vector display lists), DOC-CORE `motion` subset; scenes need ids | `SceneId`; open `Panel`/`Tool`; filter plugin variant; migrate `FrameScript::Plugin` ids to kit function plugins | `crates/plugins`, macros (≈4.9k) | custom ease, sprite-sheet exporter | 3-3.5k |
| 10 | FigCraft | core, raster, widget, io, DOC-CORE `vector-tree`; wasmi backend | `EffectKind::Plugin`, `ToolId::Plugin`, `ExportFormat::Plugin`; document-level collaboration property for plugin data | `crates/plugin`, extensions, dialogs, directory (≈8.3k) | voting widget, linting panel | 2.5-3k |
| 11 | VectorCraft | core, vector, raster, brush, text, io, DOC-CORE `vector-tree`; wasmi backend | effect registry instead of string `match`; `Tool` factory slot; closed `Overlay` opened | (A) wasmi plugins ≈31k; (B)/(C) JS engine and checker only if the owner drops `.jsx` | roughen effect, SVG importer | 3-4k |

Why this order:
- **FilmCraft second.** It proves the core claim, one binary in two apps, with nothing to purge and the nearest
  domain.
- DesignCraft, LightCraft, MaterialCraft and TextureCraft prove DOC-CORE on four very different schemas, again with
  nothing to purge.
- The five apps with existing plugin systems come last, once the kit has every capability they would otherwise
  lose: web runtime, canvas widgets, vector effects, eases, native formats.

## 4. Owner decisions (in the order they block work)

1. **DOC-CORE replaces the comp-shaped protocol before EffectCraft answers it.** D1 becomes the `motion` family
   wrapper. Recommended yes; ROADMAP Phase 1 changes accordingly.
2. **API 3 carries the wire split** (§2.2), together with `Choice`, `Reads` and `AppCap`: one rebuild for authors.
   Recommended yes.
3. **Native format exception** (§2.9) in RULES 1, scoped to third-party formats hosted in the helper. Recommended
   yes.
4. **Web runtime** (`wasmi` backend) before adopting PhotoCraft, FigCraft or VectorCraft. Recommended yes. The
   alternative, dropping plugins on the web, breaks RULES 2 for three apps.
5. **VectorCraft `.jsx` compatibility**: keep the JS engine as app automation (like EffectCraft's scripting), or
   drop it. Recommended: keep as app automation, out of the plugin system, revisited later.
6. **AniCraft saved frame scripts**: migrate to kit `function` plugins, with a one-time id migration. Recommended
   yes.
7. **Kit stays free of craft-libs dependencies** (R1), with adapter-side bridges. Recommended yes. The alternative
   (a craft-libs fork branch with a shared `craft-command` crate) would unify eleven `CommandSpec` copies, but means
   carrying a craft-libs fork for every app.

The owner selected FilmCraft as the next adopter.

## 5. Units (sizes: S < 1 day, M 1-3 days, L longer)

| Unit | Repo | Size | Depends on | Check |
|---|---|---|---|---|
| S-WIRE wire split into core + profiles, API 3 | kit | L | P1, Reads, AppCap landing together | `an_api2_plugin_is_refused_with_rebuild_advice`; every existing it test passes on the new wire |
| S-HOST host split, `AppAdapter` profile accessors, computed `AppCap` | kit | M | S-WIRE | `a_plugin_needing_a_missing_profile_is_refused_at_install` |
| S-DOC DOC-CORE protocol, schema validation, `motion` wrapper from D1 types | kit | L | S-WIRE | §2.4 tests |
| S-DOCe EffectCraft schema table + DOC-CORE answers (replaces D1e) | ec | L | S-DOC | `a_doc_edit_is_one_undo_step` via conformance |
| S-ADAPT `craft-plugin-adapter` (bridges, slots, data bag, access table, hook points, undo group) | kit | M | S-HOST | adapter conformance suite passes for a fake app |
| S-CONF conformance suite | kit | M | S-ADAPT | it fails on a deliberately broken fake adapter for each case |
| S-ECADAPT EffectCraft adapter onto the adapter kit; size report | ec | M | S-ADAPT, S-CONF | conformance green; adapter ≤ 4k lines |
| S-WASMI `wasmi` backend and `backend_parity` suite | kit | L | - | probe plugin identical on both backends |
| S-AUDIO audio-rt profile, hot-path ABI | kit | L | S-WIRE | `a_block_never_allocates` (counting allocator), `overrun_outputs_silence_and_marks_failed` |
| S-FOREIGN helper scanning for native formats; later hosting | kit + Sound | M, then L | owner decision 3 | `a_crashing_binary_at_scan_is_listed_as_failed_and_the_app_lives` |
| S-NODE, S-BRUSH, S-VECTOR, S-WIDGET, S-FUNCTION profiles | kit | M each | S-WIRE | proof plugin per profile in its first app |
| S-BRIDGE theme/locale/dialogs/menu traits; theme files into craft-theme-store; suite-folder cross-check | kit + adapters | S | S-ADAPT | `ext_store_location_matches_the_suite_folder` per adapter |
| A-FILM … A-VECTOR one adoption unit per app (§3) | app | L each | S-ADAPT, S-CONF + that app's profiles | conformance + proof plugin + windowed check |

Order: S-WIRE → S-HOST → S-DOC → S-ADAPT → S-CONF → S-DOCe → S-ECADAPT, all inside ROADMAP Phase 1. Then A-FILM. Then
S-WASMI, S-AUDIO and the profiles, each landing with the app that first needs it (RULES 23).
