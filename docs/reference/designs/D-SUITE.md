# D-SUITE: one plugin system for every Craft app

Design only. Written 2026-11-28 from a read of:
- kit `craft-extensions` `plugins` 8420bd8
- EffectCraft `plugins` b4db6c323
- craft-libs `main` a1a29eb8d
- shallow clones of the ten other apps on upstream main: photocraft, filmcraft, vectorcraft, anicraft, soundcraft,
  figcraft, designcraft, lightcraft, materialcraft, texturecraft

Revised 2026-11-29 after the four source studies in [studies/](../studies/): [apps-web](../studies/apps-web.md)
(PhotoCraft, FigCraft, VectorCraft), [apps-native](../studies/apps-native.md) (SoundCraft, AniCraft, upstream
EffectCraft, the four apps with no plugin host, the command spine), [effectcraft-completion](../studies/effectcraft-completion.md)
and [filmcraft](../studies/filmcraft.md). Corrections are made in place. The decisions the studies forced are in
§2.11, and §4 and §5 are reordered to match. Where a study and this document disagree, the study has the source
reference.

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
- **One command spine in all eleven, alike in shape, not in detail.** Every app has a static table of `fn`
  rows keyed by a string id (`CommandSpec` or similar), one execute entry, snapshot undo with rollback, a grouping
  primitive, and MCP or JSON-lines control over the same ids (e.g. `ec/crates/engine/src/cmd.rs:107`,
  `photocraft/crates/engine-core/src/registry.rs:16`, `figcraft/crates/engine/src/cmd.rs:36`). The fields differ:
  AniCraft and FigCraft have no `enabled`, only four apps flag "edits the document", and `journal` means "record for
  replay" ([apps-native §6](../studies/apps-native.md#6-the-command-spine-d-suite-f4)).
- **One toolkit.** All use egui 0.37 (the storytold fork), wgpu, and the same craft-libs crates for window, keymap,
  theme, update and host.
- **Few hooks for plugins.** PhotoCraft, FigCraft, VectorCraft and AniCraft already have one generic `plugin.run`
  row; the other seven have none (`run` is a bare `fn`). Only FigCraft (per node) and VectorCraft (per document) have
  a plugin-data field. Tool and panel enums are closed and `Copy` everywhere except DesignCraft's tools.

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
5. Adopt app by app, cheapest and most-sharing first (FilmCraft is next, by owner choice):
   - FilmCraft: same video-effect binaries as EffectCraft, nothing to purge.
   - Then DesignCraft, LightCraft, MaterialCraft, TextureCraft.
   - Then the apps with a plugin system to purge: PhotoCraft, SoundCraft, AniCraft, FigCraft, VectorCraft.

The 2026-11-29 survey kept this plan and changed its order and four contracts (§2.11): EffectCraft finishes on API 2
before API 3 and DOC-CORE; the host answers calls by request and answer so the same plugin runs on the web; a widget
is a node description the host builds; replayed code is metered by fuel only.

## 1. Findings

### F1. Every app and its plugin surface

| App | Domain | Plugin system today (purge target) | Lines | Web build | Must not lose |
|---|---|---|---|---|---|
| EffectCraft | motion graphics | kit adapter (upstream's wasmi loader, Plug-in Library and effect helper already purged, `267b56c92`); JS scripting kept; ScriptUI Panels folder, Startup/Shutdown scripts and scheduled tasks are the plugin-system part of scripting | ≈8.7k (4.6k in `crates/plugin`, 4.1k in ui, gpu, engine, effects; plus ≈1.3k edits in upstream files) | yes, plugins off | scripting until DOC-CORE answers (ROADMAP F8) |
| FilmCraft | video editing | none (`engine/src/prfpset.rs:8`); empty "Plugins" settings page | 0 | yes, no plugins | - |
| SoundCraft | audio workstation | in-process CLAP (3.6k), VST3 (4.8k), AU (1.9k) hosts plus ≈0.9k glue, 2.9k tests; unsandboxed; CLAP and VST3 scans load every binary on the UI thread, and learning parameters instantiates in-process too (AU lists the system registry only) | 10.3k | yes, no plugins | third-party audio plugins users own |
| PhotoCraft | raster editing (optional video timeline) | `crates/plugins` wasmi 2.0 filter ABI v1, no imports, + `plugin_cmds` + per-plugin menu rows (3,050 Rust incl. 1,171 tests) | 3.4k | yes, plugins on the page thread | filters in web build, smart-filter round trip, N-channel pixels in every colour mode |
| LightCraft | photo catalogue + develop | none (presets, LUT, DCP profiles are data) | 0 | yes | - |
| TextureCraft | 3D texture painting | none (greyed `pythonConsole`, `plugins` placeholders, `ui-egui/src/menus.rs:129`) | 0 | yes | - |
| MaterialCraft | node-based materials | none (55-line `plugin_manager.rs` stub) | 0 | yes | - |
| VectorCraft | vector illustration | (A) `crates/plugins` wasmi (19.6k incl. 8.0k tests, + 7.1k glue + ≈17k glue tests): filters, live geometry effects, generators, importers, exporters, JS-runtime filters, permissions with a sealed grants file, heavy-budget consent, document-level plugin data; Web Workers for filters and install checks only; (B) ES5 engine `crates/js` 62.5k + host 13.5k; (C) `scriptcheck` 7.4k | ≈130k | yes (+ plugin worker app) | vector-in/vector-out effects, web execution, `.jsx` scripts (owner) |
| FigCraft | collaborative UI design | `crates/plugin` wasmi ABI v6 (fuel, 64 MiB, 14 imports, no wall clock), declarative panels, **canvas widgets** (plugin describes nodes, the app builds locked layers that sync like any layer), unnamespaced per-node data, offer-a-file saving, team directory server (9.7k Rust incl. 4.3k tests) | 9.7k | yes (+ server), plugins on the page thread | web execution, canvas widgets, collab-safe edits, synced node data |
| DesignCraft | page layout | none; JSON command scripts (`engine/src/script.rs`) are automation, not plugins; tools are already open (string-keyed factory, `crates/tools/src/lib.rs:500,545`) | 0 | yes | - |
| AniCraft | 2D animation | `crates/plugins` wasmi (1,973) + glue: one `plugin.run` row, commands, frame scripts, exporters, **eases** (≈4.7k with tests and examples); macros (≈1.5k) are recorded command lists, app automation, not purged | 4.7k | yes, runs plugins but cannot install them | documents storing `FrameScript::Plugin` (`crates/actions/src/lib.rs:639`); they load and play without the plugin, eases are baked |

Every app has a web build (`apps/<app>-web` in FilmCraft, SoundCraft, DesignCraft, LightCraft, MaterialCraft and
TextureCraft; AniCraft and EffectCraft build for wasm32 from their root crates). Only PhotoCraft, FigCraft,
VectorCraft and AniCraft run plugins there today, so only those four lose a capability if the kit cannot run on the
web ([apps-native §1](../studies/apps-native.md#1-where-d-suite-is-wrong-or-incomplete)).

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

- **Commands.** Eleven copies of `CommandSpec`. Only four apps flag "this command edits the document": `undoable`
  (Sound, Design), `history` (Fig) and `mutates` (Ani). `journal` (EC, Film, Photo, Vector, Light) means "record
  the call for replay"; those apps decide undo inside `run` by calling an edit closure. MaterialCraft and TextureCraft
  have no flag. So the adapter cannot derive `EditDocument` from the spec in seven apps: the adapter lists it, and the
  conformance suite checks the list by comparing the document revision around a probe call (§2.11 K8).
- **Permissions.** Each app writes its own permission list (EC `crates/automation/src/confine.rs` `REFUSED`). The
  kit writes another (`cx/plugin-host/src/runtime/gate.rs:58` `access`).
- **Plugin command allowlists.** Three apps invented their own: VectorCraft (per-command allowlist), FigCraft
  (`permissions.commands: ["prefix*"]`) and AniCraft (namespace policy test).
- **Grouping.** Every app's grouping primitive makes one undo step from a closure or a span: `Session::edit`,
  `grouped(label, f)`, `begin/end_undo_group`, `begin/end_gesture`, `commit` + `merge_undo`, nested commands joining
  the outer step. PhotoCraft and TextureCraft offer only one `edit` closure, so `UndoGroup` stays a closure.
- **No shared registry.** Still true at craft-libs 4fbe743a6. craft-libs has transports (automation, control, jsonrpc, mcp-server, ipc) but no shared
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

### F6. Web builds run plugins today in four apps; the kit cannot, and its host calls block

- `cx/plugin-host/src/lib.rs:2-22` compiles `runtime`, `lifecycle` and `cache` out on `target_family = "wasm"`;
  `unavailable.rs` says plugins run in the desktop app only.
- PhotoCraft, FigCraft, VectorCraft and AniCraft run wasmi 2.0 plugins in their web apps. PhotoCraft and FigCraft run
  them on the page thread. VectorCraft runs filters and install checks in Web Workers and live effects on the page
  inside drawing (`vectorcraft/crates/ui-egui/src/plugin_runs.rs:19-28`, `effects/src/geometry.rs:464-468`).
- The kit answers a host call **synchronously and re-entrantly**: a scoped thread-local closure serves the call while
  the guest is on the stack (`cx/plugin-host/src/runtime/wasm.rs:155-159`). `Host::form` and `Host::pick_file` wait
  for the user inside that call (`host.rs:115-121`). A page thread cannot do either. FigCraft and VectorCraft instead
  pause the guest at each host call and resume it with the answer (`figcraft/crates/plugin/src/sandbox.rs:352-386`,
  `vectorcraft/crates/plugins/src/runtime.rs:815-838`).
- The kit's limits do not fit a browser: an epoch thread (no threads on the page), 3 GiB per instance (wasm32 cannot
  give it), no per-run total. FigCraft has no wall clock anywhere and PhotoCraft none on the web, so both can freeze
  a tab. None of the four keeps installed plugins across a page reload.

Replacing them with the kit as it is would lose a capability (RULES 2). Details:
[apps-web §5](../studies/apps-web.md#5-web-runtime-requirements-answer-1).

### F7. Audio needs a contract the kit does not have

D-AE §2.8's `AudioEffect` is stateless (`&self`), uses a preroll from cleared state, `BTreeMap<String, Value>`
params, interleaved stereo and a deadline per call over JSON. That suits offline clip effects in EffectCraft and
nothing else:
- SoundCraft's seam (`soundcraft/crates/dsp/src/lib.rs:195-264`) and FilmCraft's (`audio-dsp/src/lib.rs:123`) are
  stateful.
- They need: prepare/process/reset, planar buses up to 16 channels, sample-offset notes and MIDI, latency and tail,
  no allocation, failure contained to silence.
- SoundCraft also relies on block-rate parameters (set once per block at offset 0, `mix/src/strip.rs:560-595`), gain
  reduction meters, a shared sample source for samplers, state save and load from the UI thread while audio runs,
  instance creation and drop off the audio thread, editor-originated parameter edits and plugin-formatted value text
  (`dsp/src/lib.rs:217-301`, `mix/src/lib.rs:23-40`). Its NaN guard is at `mix/src/strip.rs:505-516`: silence, bypass
  until the next engine reset, and a failure count.

### F8. Purge risks the owner must decide

1. **Native audio formats** (SoundCraft). The kit cannot run those binaries, so purging loses users' instruments.
2. **`.jsx` scripting** (VectorCraft, 62.5k-line JS engine). Dropping it loses `.jsx` compatibility. Separately,
   VectorCraft plugins may declare `runtime: "js"` filters that run on that engine (`vectorcraft/crates/plugins/src/js.rs:1-24`):
   a guest language, not a profile.
3. **Saved plugin ids in documents** (AniCraft `FrameScript::Plugin`). Not a file-breaking risk: documents load and
   play without the plugin, and the script prints one line in the Output panel (`anicraft/crates/engine/src/player.rs:55-64`).
   Purging only stops those scripts running until a kit function plugin answers the same id.
4. **Web plugin execution** (VectorCraft, FigCraft, PhotoCraft, AniCraft). Covered by §2.6 and §2.11 K4.
5. **EffectCraft scripting.** Already decided to keep until DOC-CORE answers (ROADMAP F8). The survey splits it:
   user-started scripts, the Script Console and the MCP channel are app automation (keep); the ScriptUI Panels
   folder, Startup/Shutdown scripts and `app.scheduleTask` act as a plugin system (purge once kit panels, tasks and
   DOC-CORE cover them); the scripts' TCP `Socket` conflicts with the intent of RULES 16
   ([apps-native §4.3](../studies/apps-native.md#43-scripting-paths-left-on-plugins-plugin-system-or-app-automation)).
6. **Upstream EffectCraft's video helper.** Upstream grew `crates/helper-host/src/video/` (1,819 lines, a hardware
   encode helper, `6002e6214`). It is not a plugin system. The fork deleted the whole crate in `267b56c92`, so the next
   merge of `main` into `plugins` keeps `video/` and keeps the effect-helper parts deleted (RULES 8).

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
| `wasmi` | web builds (wasm32) | interpreter with fuel in slices and a clock between them; resumable host calls; commands, tasks and io in a Web Worker, renders on the page (§2.11 K4) | interpreted | **new** |
| `helper` | native plugins, separate process | seccomp/landlock, sandbox-exec, (Windows: job object + restricted token) | native | Linux/macOS; Windows N-NATW |
| `foreign` | third-party native formats in the helper | same as helper | native | **new**, §2.9 |

- **One trait** `Backend { instantiate, call, deadline, memory }` behind `runtime/`. Today `unavailable.rs` is
  swapped in on wasm (`cx/plugin-host/src/lib.rs:18-21`); `wasmi` replaces that.
- **Behaviour is identical.** One kit test suite runs against `wasmtime` and `wasmi` (`backend_parity`), so a
  plugin that passes on desktop passes on web.
- **Determinism** for frame scripts, eases and anything saved in documents comes from the function profile (§2.10):
  fuel only on both backends (never epochs or wall time, §2.11 K5), no host time, seeded randomness only, NaN
  canonicalisation (Wasmtime's `relaxed_simd_deterministic` is already on,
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
| **widget** | A plugin-owned canvas node: the plugin returns a node description (frames, text, shapes, images) that the host builds as locked nodes inside the widget node; hit targets are marked in node data; state lives in the widget node's data; each callback runs in a fresh instance and is one undo step and one collaboration batch; peers never re-run the plugin (§2.11 K6) | FigCraft | voting widget |
| **function** | Pure deterministic functions: eases (AniCraft), expression functions (ROADMAP N-EXPF), frame scripts (AniCraft player-time) | AniCraft, EffectCraft | custom ease, frame-script migration |
| **io** | `Importer`/`Exporter` (D-AE X1), extended with output kinds `Pixels \| Vector display list \| Audio \| Document`, and `AfterExport` | all | flipbook, SVG frame exporter |
| **infer** | ROADMAP N-ML | EffectCraft, PhotoCraft, LightCraft | AI roto |
| **raster** additions | Channel-model descriptor (`Rgba`, `Gray`, `Cmyk`, `Lab`, `Multichannel(n)`) with host conversion when the plugin accepts only RGBA (PhotoCraft has 8 colour modes, `photocraft/crates/color/src/lib.rs:28`); mode `Destructive \| Live` for filter vs adjustment layer; `Stage { space, point }` for develop pipelines (LightCraft); overlay coordinate space `Canvas2d \| Viewport3d \| Graph` | PhotoCraft, LightCraft, TextureCraft | - |

### 2.11 Decisions forced by the 2026-11-29 survey

Each decision names its evidence and the proof that settles it. K1 to K3 change the order or shape of work already
planned. K4 to K13 add to or correct the design above. The FilmCraft adoption design is in §3.1.

**K1. EffectCraft finishes Phase 0 on API 2. API 3 and DOC-CORE come after F7, and D1e is never written.**
EffectCraft uses nothing from `doc.rs` today (`doc.rs` arrived after the df49f49 pin; no `doc_read` or `doc_edit` in
`ec/`). The pin move needs neither decision, and `Host` defaults let EffectCraft compile on kit head. API 3 touches the
same 33 `Call` sites, 3 `RenderCx` sites and 6 host impls whether they sit on df49f49 or head, and F3 deletes the GPU
and lifecycle code API 3 would otherwise also touch. Writing D1e and then S-DOCe would build the EffectCraft document
adapter twice and port Pulse, Glide, Curves presets, Cookbook Pin and Tracker twice
([effectcraft-completion §5](../studies/effectcraft-completion.md#5-interplay-with-d-suite-decisions-1-and-2)).
The cost is accepted: the 13 plugins are rebuilt twice (F4 is a pin and manifest change, API 3 a mechanical
rebuild), and F3c's move onto `AppQueue`/`Lanes` is touched again when K3 lands. Proof: F7's in-app check of all 13
plugins on kit head passes before the first API 3 commit, and is re-run when the API 3 bundle lands.

**K2. Core types carry no profile ids.** Two motion ids already leak into what S-WIRE would call core:
`AudioRequest.comp: Option<doc::CompId>` (`cx/plugin-sdk/src/wire.rs:1527`) and `Invoke { comp, layers, keys }` on
`wip/ae-invoke` (`cx@ae-invoke:crates/plugin-sdk/src/invoke.rs:8-15`). In API 3 both carry DOC-CORE `NodeRef`s and
the selection. Proof: S-CONF's fake app implements `CoreHost` and no profile, and passes every core case. A core call
that needs a comp id cannot be answered by it.

**K3. The kit's host-call boundary becomes request and answer, inside S-HOST, after a spike proves the guest side.**
On the host side, a call is a `HostCall` value the backend hands out and an answer it resumes with. `Host::form`,
`Host::pick_file` and a command forwarded from a worker answer `Now(value)`, `Later(ticket)` or `Refused`.
- **Which calls may answer `Later`.** Only calls that run on a worker lane with the app's frame loop still running:
  panel callbacks and commands through the forward queue's `Lanes`. Calls on any other path keep today's rule, "no
  window here, refuse". That covers `run_blocking`, which spins on the app thread and paints no frames
  (`cx/plugin-host/src/forward.rs:126-153`), and headless runs. EffectCraft refuses forms there today
  (`ec/crates/plugin/src/panels.rs:326-328`). Wasmtime answers `Later` by blocking the plugin's own lane thread
  until the ticket is answered. Wasmi parks the guest with `call_resumable` and resumes it on a later frame.
- **Hooks must not wait behind a parked call.** Hooks run on the saving thread (`ec/crates/plugin/src/hooks.rs:17`) and
  today share `Instance::Main` (`cx/plugin-host/src/plugin.rs:916`), whose slot mutex a command holds for its whole
  call (`runtime/mod.rs:293-301`). A command parked on a form would block every save and autosave. Hooks get their
  own fresh instance (`Instance::Hook`). They are short, stateless checks. Proof:
  `a_save_while_a_command_waits_on_a_form_does_not_block`.
- **Whether the guest ABI can stay unchanged is not proven.** The kit's `host_call` re-enters the guest
  (`alloc.call`) to place a large reply (`runtime/wasm.rs:256-268`). FigCraft resumes with plain return values and
  never re-enters a parked guest (`figcraft/crates/plugin/src/sandbox.rs:367-376`). The helper backend
  (`runtime/helper.rs:334`) has its own call path. So the S-SPIKE prototype (K4) also runs one host call that returns
  a large reply through a parked wasmi guest, before S-HOST freezes the shape. If it cannot, API 3 changes the reply
  placement, which costs a rebuild authors already make at API 3.

Doing this inside S-HOST costs little, since S-HOST rewrites the trait anyway. Doing it later breaks every adapter a
second time. Proof: `a_form_answered_on_a_later_frame_resumes_the_plugin` on wasmtime in S-HOST, and on wasmi in
S-WASMI through `backend_parity`.

**K4. The web backend (S-WASMI) follows the three apps that already run plugins on the web.**
- Resumable host calls (K3), as FigCraft (`sandbox.rs:352-386`) and VectorCraft (`runtime.rs:815-838`) do.
- Fuel in slices of about 20 M instructions, with `performance.now()`, the cancel flag and the deadline checked between
  slices. Keep the kit's 2 s and 60 s budgets as wall time and add a fuel ceiling for builds with no clock. Charge
  host calls and copied bytes. Do not charge compilation.
- At most 512 MiB per instance and a per-run total, as PhotoCraft does (`runtime.rs:26-29,63-66`).
- A feature-pinning validator before wasmi, and PhotoCraft's pre-check for the code shape that panics wasmi 2.0
  (`runtime.rs:146-168`).
- **SIMD is unresolved, and so is the resumable reply (K3).** `craft-ext build` always emits `+simd128` (`cx/cli/src/build.rs:11`), and all three apps run
  wasmi 2.0 with `std, validate, stable, portable-dispatch` and no SIMD feature (`vectorcraft/Cargo.toml:103`).
  Either wasmi takes the SIMD module or `craft-ext` builds a second, non-SIMD module per plugin. Settle both with one
  throwaway prototype (S-SPIKE) before S-HOST: load one SIMD reference plugin into wasmi 2.0, and run one host call
  that returns a large reply through a parked guest. Do not decide either on paper.
- Split by origin. Commands, tasks, import, export and install checks run in a worker using VectorCraft's framing
  (u32 header, transferred buffers, a `PROTOCOL` check in `Ready`, `worker.rs:28-71`). Render calls stay on the page,
  because drawing is synchronous. The gate's origin split (`gate.rs:6-65`) is the seam.
- Installs persist in browser storage. None of the four apps keeps them across a reload today.

When S-WASMI is needed: before purging PhotoCraft, FigCraft, VectorCraft or AniCraft, since those run plugins on the
web today. Not before EffectCraft or FilmCraft, whose web builds have no plugins to lose. They ship desktop-first with
"plugins off" on the web, as EffectCraft does now.

**K5. Code a document replays runs on one interpreter everywhere, metered by its fuel, never by time.**
AniCraft stops native frame scripts at 100 ms of wall time (`anicraft/crates/plugins/src/runtime.rs:81`), so playback
depends on machine speed. The kit's wasmtime has no fuel at all, only epochs from a 50 ms timer thread
(`cx/plugin-host/src/runtime/wasm.rs:39-61`), which has the same flaw. Turning on wasmtime fuel is an engine-wide
setting: the single static engine would tax every render, or replayed code would need a second engine and compile
cache. And wasmtime and wasmi count fuel differently, so a script near its limit would stop on one backend and not
the other. So replayed code (eases, frame scripts, expression functions) runs on the wasmi backend on every platform,
desktop included, in a fresh instance with no clock or randomness imports and seeded randomness from the host. The
fuel ceiling is the guard, and the stop point is the same everywhere. Replayed functions are small, so interpreter
speed is acceptable (**guess**; measure with AniCraft's ease examples). Widget callbacks are not replayed (K6: peers
never re-run the plugin), so they need a fresh instance but not this rule. Proof:
`a_frame_script_stops_at_the_same_step_on_every_platform`.

**K6. A widget is a node description the host builds, not a display list.** FigCraft's widget plugin describes
frames, text, shapes and images. The app builds them as locked layers inside the widget frame, keeps the widget's id
and JSON state in that layer's data, and syncs, saves, undoes and exports them like any layer. Peers never re-run the
plugin. A click calls the plugin back in a fresh sandbox with the state, as one undo step
(`figcraft/crates/engine/src/extensions/widgets.rs:1-14,185-192,240-270`). So the widget profile hands a DOC-CORE
`vector-tree` subtree to the host, scoped to the widget node. Proof: a voting widget clicked on one client updates on
another that has no copy of the plugin.

**K7. DOC-CORE corrections from the three document trees surveyed** ([apps-web §7](../studies/apps-web.md#7-document-model-answer-3)):
- Children without ids get adapter-minted refs by index: PhotoCraft alpha channels and smart filters, TextureCraft
  texture sets until they get ids.
- `artboard` is a non-container kind with a rect. FigCraft artboards are frames that contain nodes, and VectorCraft
  artboards are `u32` regions outside the node tree (`artboard.rs:4-8`). The container is `page` or `layer`.
- A `Ref` may point at a definition outside the tree: VectorCraft symbols live in `Document.symbols`.
- `List(Struct)` props are writable per item. A VectorCraft node's appearance is an ordered stack of fills, strokes and
  effects, and a live effect is placed inside it.
- `raster-layers` has an optional `TimeBase::Frames` for PhotoCraft's video timeline (`video.rs:61`).
- The kit namespaces data keys as `<plugin id>.<key>` and refuses app-reserved keys (FigCraft `figcraft.widget*`).
  It leaves importer keys such as `penpot.*` alone. FigCraft's node data has no namespace today, so any plugin can
  overwrite another's keys (`props.rs:1116-1123`).
- The kit's D1 test harness (`cx/plugin-host/src/testing/doc.rs`, 369 lines, and `tests/it/doc.rs`, 207) becomes the
  `motion` wrapper's tests. Count it in S-DOC.

**K8. The adapter kit (S-ADAPT) takes five tested patterns from the apps.**
- `AccessTable` is default-deny and census-backed. Every app command has a recorded class, an unclassified command is
  refused, and a test fails when a new command has no decision. EffectCraft's `gate/census.tsv` with its test
  (`gate.rs:509`), VectorCraft's reviewed allowlist (`plugin_call.rs:12-20`) and AniCraft's unknown-namespace test
  (`plugin_tests.rs:176`) are the same idea three times. The manifest's `permissions.commands` prefixes
  (FigCraft `manifest.rs:88-112`) narrow it per plugin. Refusals look inside params (paths, widget keys).
- A `Query` command that changes the document is rolled back and refused. `CoreHost` gains `revision()`. FigCraft
  checks document identity after each read-only call (`plugins.rs:261-272`). The conformance suite uses the same check
  to catch adapters that list a writing command as `Query` (F4). It probes only the census rows classed `Query`, in a
  scratch document, so no probe writes files or exports.
- `SavedRefs` keeps missing-plugin placeholders with a digest: params and keys survive save without the plugin, and
  reopening names it (`ec/crates/engine/src/plugin_refs.rs:68-118`, EA-15). FilmCraft needs it first.
- One guarded writer for every file the app writes, so `BeforeSave` and `BeforeExport` fire on every path. EffectCraft's
  `output_guard.rs:537` on `wip/correct` is the model. It becomes the conformance case "hooks fire at every registered
  point".
- No process statics. Adapter state lives in an app-held `Arc<Lifecycle<A>>`. EffectCraft's twelve statics (`PLUGINS`,
  `FORWARDED`, `CLIPBOARD`, `REGISTRY` and the rest) couple its tests (EA-10, T-5).

Two smaller corrections: panel and tool slot ids are `Copy` (`Plugin(u32)`), because every app's `Panel` and `Tool`
enums are `Copy`; and DesignCraft needs a factory fallback arm, not a new tool variant.

**K9. Core gains what users of the old systems already have.**

| Addition | From | Why |
|---|---|---|
| Offer a file for saving, with no path | FigCraft `plugins.rs:347-366` | Works in a browser and needs no file permission |
| Heavy-budget consent asked once at install | VectorCraft `manifest.rs:334-343` | Long jobs without raising everyone's budget |
| Per-run caps on total request bytes and on memory across pooled instances | AniCraft `runtime.rs:59-72`, PhotoCraft `runtime.rs:26-29` | Bounds document growth; fixes RT-8 |
| The render memo caches failures | VectorCraft `effect.rs:36-41` | Stops retry storms while drawing |
| A render error shows on the effect | upstream EC `effects/src/plugin.rs:435-456` | Not found on `plugins`; proof `a_failing_render_shows_its_error_on_the_effect` |
| Preview a catalogue entry before install; offer packages for missing effects | upstream EC `system/library.rs:903-915,1081-1109` | Lost in the purge; proofs in [apps-native §4.2](../studies/apps-native.md#42-capabilities-of-the-removed-systems-against-the-kit) |
| Whole-number sliders | upstream EC `plugin.rs:56-121` | `an_integer_slider_shows_whole_numbers` |

Deferred with signing: tamper evidence on the consent file (VectorCraft seals its grants with a MAC,
`engine/src/store.rs:17-25`).

**K10. Audio.** audio-rt keeps block-rate parameters for parity and treats sample-offset ramps as an improvement the
mixer must also learn to emit. It adds the six items in F7. The `foreign` backend moves parameter discovery and
editors into the helper, not only the scan, and captures plugin state on every `state_changed` as well as at save
([apps-native §2.4](../studies/apps-native.md#24-what-audio-rt-210-and-foreign-29-must-provide)).

**K11. Patterns the kit does not copy.** Process-wide plugin registries with revision counters (PhotoCraft
`registry.rs:14-55`). Fuel with no clock on a page thread for work that is not replayed (K5 is the deliberate exception, bounded by a
fuel ceiling). Unnamespaced node data. Wall-clock limits for replayed code.
Three manifest formats and three permission vocabularies. A plugin directory that publishes with a key and no
signature (FigCraft `apps/figcraft-server/src/directory.rs`); a self-hosted source would be a second signed catalogue
(owner, after signing work).

**K12. The kit stays free of craft-libs (R1).** craft-libs 4fbe743a6 still has no shared command registry, so there is
nothing to share yet. `CommandBridge` emits plain rows that each adapter turns into `craft-keymap::CommandDef`s, as
VectorCraft already does for its plugins (`ui-egui/src/keymap.rs:209`).

**K13. FilmCraft's findings.**
- The `motion` profile splits into **time reads** (other frames of the source, other tracks or layers at a time,
  params at a time) and **scene** (camera, lights, 3D placement). FilmCraft has no scene. It answers other frames of
  the source and params at a time, but other tracks only at the current time, because `FxEnv::track` has no time
  (`filmcraft/crates/render/src/vfx.rs:49-50`, G6). A read of another track at another time is refused until a
  FilmCraft host change adds it.
- Saved plugin ids use the kit's form `plugin/item` (`cx/plugin-sdk/src/saved.rs:49-55`) in every app. EffectCraft
  still writes the older `{plugin}.{item}` (`ec/crates/engine/src/plugin_refs.rs:65`); `PluginRef::parse_saved` reads
  it, and EffectCraft switches to writing `plugin/item` in F3. The two-app proof (same digest, save and reopen) needs
  one form.
- `RasterCx` gains a working-space descriptor. FilmCraft grades HDR in PQ or HLG normalised to HDR white
  (`filmcraft/crates/render/src/effects.rs:37-38`); the kit knows only `linear`.
- The SDK states the colour space of colour params. Glow decodes sRGB and FilmCraft stores display-encoded values,
  so they agree by accident today.
- Mask policy is part of `Reads`. FilmCraft masks every effect itself (`mask.rs:188-200`). If a plugin declares it
  reads masks, the host skips its own masking; otherwise `masks()` answers empty. Without this, an effect is masked
  twice.
- audio-rt adds pre-roll after seek and an instance budget (FilmCraft runs up to 4 chains × 256 keys,
  `audio_fx.rs:390-397`).
- Effects can grow their layer. FilmCraft clips glow's halo at the clip edge today. The host change adds a margin;
  the kit's `Layout` already reports it.

## 3. Per-app adoption plans

Each adoption is one adapter branch plus the app's three patches (plugin command row, data bag, open panel and
tool slots), proven by the conformance suite and one proof plugin. "Profiles" lists what the app's adapter returns
`Some` for.

| Order | App | Profiles | App changes beyond the three patches | Purge | Proof plugin | Adapter est. |
|---|---|---|---|---|---|---|
| 1 | EffectCraft | core, raster, motion, transition, audio-rt (offline), vector (shapes), text, io, infer | ROADMAP Phases 0-5; the sequence in [effectcraft-completion §7](../studies/effectcraft-completion.md#7-proposed-sequence) | done (`267b56c92`); scripting's plugin-system part later under F8 | the 13 + ROADMAP proofs | ≈8.7k today → ≈5.7k after F3 → less with the adapter kit |
| 2 | **FilmCraft** | core, raster, time reads (no scene, K13), transition, audio-rt, io, DOC-CORE `timeline` (ticks) | a second leaked, deduplicated def registry beside the `&'static` built-ins (not `Arc`); one render seam in `filmcraft-render` that the nine closed id lists ask; layer margin so effects can grow; `EffectInstance.uid` and a plugin-data bag; schema v20 in a craft-libs `fcproj-format` fork branch; missing-plugin row and preset skip; `PanelKind::Plugin`/`Tool::Plugin` saved by string id; plugin exporters as an export target, not `Format::Plugin` (`Format` is `Copy`). About 1.1k lines ([filmcraft §4](../studies/filmcraft.md#4-host-changes-in-filmcraft)) | none | the same glow digest EffectCraft ships at the shared kit pin, then the wipe when T1 and T1e land | 2.5-3k adapter + ≈1.1k host changes |
| 3 | DesignCraft | core, raster (rasterised effects), text, io, DOC-CORE `layout` | `Effects.plugins` list + outset (`item/effects.rs:101-125`, `render/src/fx.rs:42-50`) + PDF walk arm (`pdf/src/export/walk.rs:153`) + PDF/X raster rule; `Document.ext`; chain `DOCK_TABS`; tool factory fallback arm (`tools/src/lib.rs:545`); plugin issues appended to preflight | none | preflight hook, data merge from CSV | 2-2.5k |
| 4 | LightCraft | core, raster (develop stage), io, DOC-CORE `catalogue` | `DevelopSettings.plugin_steps` after a named stage (`develop/src/settings.rs:157`, `pipeline/src/lib.rs:7-15`) keyed into `StageCache` + GPU hybrid fallback; `Op::SetPluginData` with a journal `VERSION` bump (`catalog/src/journal.rs:115`); exporter path beside `ExportFormat`; a new `AfterExport` point; `Panel::Plugin(u32)` | none | film-look stage, keyword exporter | ~2k |
| 5 | MaterialCraft | core, node, io, DOC-CORE `graph` | node registry open after start (`nodes/src/catalog.rs:5-12`), `cook` as a boxed trait object (`nodes/src/lib.rs:41-42`); plugin nodes saved as `plugin.<id>.<node>`; missing nodes kept and shown as missing (`eval/src/node_execution.rs:471`) | 55-line stub | noise node, blend node | ~2k |
| 6 | TextureCraft | core, raster (channels + mesh-map aux), brush, io, DOC-CORE `material-stack` | `EffectKind::Plugin` through compose (`compose/src/eval.rs:484`) and serde; stable texture-set ids (`core/src/project.rs:49`); `Project.plugin_data`; `Plugin(u32)` tool and panel | placeholders (`menus.rs:129`) | channel filter, scatter brush | ~2.5k |
| 7 | PhotoCraft | core, raster (channel model incl. Indexed/Duotone/Bitmap refusal, destructive + live, generator), brush, io, infer, DOC-CORE `raster-layers` (optional frames time base); wasmi backend | `plugin_data` on `Document`/`Layer`; ids or index refs for channels and smart filters (K7); re-point `plugin.run` and the `plugin.filter.<id>` menu rows to the adapter; smart-filter re-render takes the job's cancel | `crates/plugins`, `plugin_cmds`, `plugin_ui.rs`, examples incl. `build.sh`, docs (≈3.4k) | its existing invert example, then a smart filter | 2.5-3k |
| 8 | SoundCraft | core, audio-rt, foreign, io, DOC-CORE `timeline` (samples) | session data field in `craft-scraft-format` (in craft-libs: a fork branch or an app-side extension map; whether the bundle keeps unknown entries is open); `Panel::Plugin(u32)` (there is no `Tool` enum) | none purged (exception §2.9); scan, parameter discovery, instances and editors move behind the helper | gain, synth, analyser; one CLAP plugin through the helper | 2-2.5k |
| 9 | AniCraft | core, raster (instance filters), function (eases, frame scripts), io (vector display lists), DOC-CORE `motion` subset; wasmi backend; scenes need ids | `SceneId`; open `Panel`/`Tool` with `Plugin(u32)`; filter plugin variant; map old `FrameScript::Plugin` ids to kit function plugins; re-point the existing `plugin.run` row (`cmds_plugin.rs:21`) | `crates/plugins` (1,973) and its glue, ≈4.7k with tests; macros stay | custom ease, sprite-sheet exporter, an old frame-script document that plays the same | 3-3.5k |
| 10 | FigCraft | core, raster, widget (K6), io, DOC-CORE `vector-tree`; wasmi backend | `EffectKind::Plugin`, `ToolId::Plugin`, `ExportFormat::Plugin`; map `plugin_data` keys to `<plugin>.<key>` and keep refusing `figcraft.widget*`; re-point `plugin.run` and the widget hooks | `crates/plugin`, extensions, dialogs (≈9.7k with tests); the team directory waits on an owner decision (K11) | voting widget, linting panel | 2.5-3k |
| 11 | VectorCraft | core, vector, raster, brush, text, io, DOC-CORE `vector-tree`; wasmi backend | per-node plugin data in `Node.extras` (`doc/src/node/extras.rs:11`); `Tool` factory slot; appearance items writable (K7). It needs neither an effect registry nor an opened `Overlay` | (A) wasmi plugins ≈26.7k src + tests; the `runtime: "js"` filters and (B)/(C) JS engine and checker only by owner decision | roughen effect, SVG importer | 3-4k |

Why this order:
- **FilmCraft second.** It proves the core claim, one binary in two apps, with nothing to purge and the nearest
  domain.
- DesignCraft, LightCraft, MaterialCraft and TextureCraft prove DOC-CORE on four very different schemas, again with
  nothing to purge.
- The five apps with existing plugin systems come last, once the kit has every capability they would otherwise
  lose: web runtime (four of them run plugins in the browser), canvas widgets, vector effects, eases, native formats.
- Every app has a web build (F1). Apps 1 to 6 ship plugins desktop-first with "plugins off" on the web, which loses
  nothing because they have no web plugins today. S-WASMI lands before app 7 and turns plugins on in every web build.

### 3.1 FilmCraft adoption design (summary)

Full trace and design: [studies/filmcraft.md](../studies/filmcraft.md).

- **Pixels already match.** FilmCraft layers are premultiplied linear f32 RGBA on the CPU (`filmcraft/crates/render/src/image.rs:1`)
  and `Rgba32Float` on the GPU (`gpu/src/fx.rs:21`), the kit's `FORMAT` (`cx/plugin-wgpu/src/prelude.rs:7-8`).
- **Registry.** Keep `&'static EffectDef`. About 390 mentions of the registry types and lookups would change under
  `Arc`, on the most edited upstream files. Plugin defs go in a second leaked registry, deduplicated per spec, with
  a generation counter folded into frame and preview cache keys, as EffectCraft's `effects/src/dynamic.rs:178-229`
  does. Plugin effect ids use the kit's saved form `plugin/item`, which built-in ids never contain.
- **The render seam is the hard part.** About nine closed id lists decide render, GPU, recursion, cost, preview hash
  and frame cache. `filmcraft-render` owns an `ExternEffect` trait registry the adapter fills, and every list asks it
  first. `filmcraft-render` does not depend on the adapter.
- **Format.** Stable instance ids, a data bag, a choice-by-id value and schema v20. The schema table lives in craft-libs
  (`craft-fcproj-format`, pinned at `filmcraft/Cargo.toml:68`), so this needs a craft-libs fork branch, as SoundCraft
  does. Today Effect Controls hides an effect with no definition and a preset with one unknown effect fails to load,
  so a missing plugin is invisible. `SavedRefs` (K8) fixes that.
- **Stages.** Only S0 to S3 can start now: the fork, the plugin def registry, the render seam with a fake in-repo
  effect, and format v20. S0 needs the owner's craft-libs fork decision. S3's choice-by-id value waits for that owner
  decision and for the kit's `Choice` in API 3, so S3 saves indices behind a version field until then. S4 to S6 and S9
  (glow on a clip, missing plugin, cache keys, GPU) start after EffectCraft F3a and F4. Today's glow builds against
  `craft-libs-plugin-beta 9b93c99` with no `"api"` field (`ec/plugins/lumen-glow/Cargo.toml:11`), so kit head refuses
  it once rebuilt, and S4's stored reference frame needs EffectCraft rendering at the same pin. S7 and S8 (commands,
  access, manager, panels) wait for S-ADAPT so EffectCraft's 1.7k-line manager is not copied. The raster proof (S10) is
  the same glow digest EffectCraft ships at the shared pin, applied, keyed, saved, reopened, played and exported. An
  API 2 binary is refused after API 3, so "unchanged" means "same digest as EffectCraft at the same pin". Transitions
  (S11) wait for T1/T1e, audio (S12) for S-AUDIO. FilmCraft work counts against RULES 22's three agents: one
  FilmCraft lane, only while EffectCraft runs two or fewer.
- **Before S10, from [filmcraft §8](../studies/filmcraft.md#8-gaps):**
  - FilmCraft's cancel flag is thread-local in craft-media-source (`media/src/cancel.rs:26,86-100`); the adapter needs
    an `Arc<AtomicBool>` view of it for `Host::cancel` (G10).
  - Effects FilmCraft can render that EffectCraft plugins may not expect: NaN "auto" points, a decimated `scale` in
    previews, and adjustment layers that have no `FxEnv` (§8.2). Each needs a conformance case or a refusal.
  - The kit pools render instances with no cap on how many stay live (`cx/plugin-host/src/runtime/mod.rs:303-316`),
    each up to 3 GiB (`wasm.rs:23`, RT-8). FilmCraft's frame workers plus an export multiply that, so K9's per-run
    memory total lands before S10.
- **FilmCraft pins a third egui fork revision** (`f5025284`). Kit CI builds `plugin-ui` against all three.

## 4. Owner decisions (in the order they block work)

Revised 2026-11-29. Decisions 1 and 2 now come after EffectCraft's Phase 0 (§2.11 K1). Signing and catalogue keys are
deferred by the owner and are not listed.

1. **DOC-CORE replaces the comp-shaped protocol, and D1e is never written.** D1 becomes the `motion` family
   wrapper. It starts after F7, so EffectCraft's pin move does not wait on it. Recommended yes.
2. **API 3 is one break.** It carries the wire split (§2.2), the host split with request-and-answer host calls (K3),
   profile-free core types (K2), `Choice`, `Reads` and `AppCap`, so authors rebuild once. Recommended yes.
3. **Native format exception** (§2.9) in RULES 1, scoped to third-party formats hosted in the helper, including
   parameter discovery and editors (K10). Recommended yes. SoundCraft cannot adopt without it.
4. **Web runtime** (`wasmi` backend, K4) before adopting PhotoCraft, FigCraft, VectorCraft or AniCraft, not before
   FilmCraft. Recommended yes. Dropping plugins on the web breaks RULES 2 for those four.
5. **VectorCraft `.jsx` compatibility**: keep the JS engine as app automation, out of the plugin system, revisited
   later. Recommended. **New:** VectorCraft's `runtime: "js"` plugin filters run third-party code on that engine.
   Recommended: purge them with VectorCraft's wasm plugins, since a kit plugin can do the same work.
6. **AniCraft saved frame scripts**: migrate ids to kit `function` plugins. Recommended yes. Lower stakes than first
   thought, because documents already play without the plugin.
7. **Kit stays free of craft-libs dependencies** (R1, K12). Recommended yes.
8. **New. EffectCraft scripting split** (F8 item 5): keep user-started scripts and MCP; purge the ScriptUI Panels
   folder, Startup/Shutdown scripts and scheduled tasks once kit panels, tasks and DOC-CORE replace them; decide
   whether scripts keep their TCP `Socket`. Recommended as stated, not before S-DOCe.
9. **New. FilmCraft's three format calls**: a craft-libs fork branch for `fcproj-format` (S0); choices saved by id
   or by index until API 3 (S3); plugin exporters as an export target rather than `Format::Plugin`. Recommended: fork
   branch yes, indices behind a version field until `Choice` lands, separate export target. Also approve FilmCraft
   S4 to S6 and S9 on API 2 before S-WIRE, as input to `RasterCx` ([filmcraft §7](../studies/filmcraft.md#7-stages-with-proofs)).
10. **New. FigCraft's team plugin directory** (K11): drop it, or rebuild it as a second signed catalogue after the
   signing work. Recommended: drop it from the purge plan for now and decide with signing.

The owner selected FilmCraft as the next adopter.

## 5. Units (sizes: S < 1 day, M 1-3 days, L longer)

| Unit | Repo | Size | Depends on | Check |
|---|---|---|---|---|
| S-WIRE wire split into core + profiles, API 3 | kit | L | P1, Reads, AppCap landing together | `an_api2_plugin_is_refused_with_rebuild_advice`; every existing it test passes on the new wire |
| S-HOST host split, `AppAdapter` profile accessors, computed `AppCap`, request-and-answer host calls (K3), profile-free core types (K2) | kit | M | S-WIRE | `a_plugin_needing_a_missing_profile_is_refused_at_install`; `a_form_answered_on_a_later_frame_resumes_the_plugin` |
| S-DOC DOC-CORE protocol, schema validation, `motion` wrapper from D1 types | kit | L | S-WIRE | §2.4 tests |
| S-DOCe EffectCraft schema table + DOC-CORE answers (replaces D1e) | ec | L | S-DOC, S-CONF | `a_doc_edit_is_one_undo_step` via conformance |
| S-ADAPT `craft-plugin-adapter` (bridges, `Copy` slots, data bag, default-deny census-backed access table, query rollback, `SavedRefs`, guarded writer, hook points, undo group; no statics, K8) | kit | M | S-HOST | adapter conformance suite passes for a fake app |
| S-CONF conformance suite | kit | M | S-ADAPT | it fails on a deliberately broken fake adapter for each case |
| S-ECADAPT EffectCraft adapter onto the adapter kit; size report | ec | M | S-ADAPT, S-CONF | conformance green; adapter ≤ 4k lines |
| S-SPIKE throwaway prototype: one SIMD reference plugin in wasmi 2.0, and one large host-call reply through a parked guest (K3, K4) | kit (scratch) | S | - | decides one module or two, and whether reply placement changes at API 3 |
| S-WASMI `wasmi` backend and `backend_parity` suite (K4: resumable calls, fuel slices with a clock, 512 MiB cap, worker split, persistent web installs) | kit | L | S-HOST, S-SPIKE | probe plugin identical on both backends |
| S-AUDIO audio-rt profile, hot-path ABI | kit | L | S-WIRE | `a_block_never_allocates` (counting allocator), `overrun_outputs_silence_and_marks_failed` |
| S-FOREIGN helper scanning for native formats; later hosting | kit + Sound | M, then L | owner decision 3 | `a_crashing_binary_at_scan_is_listed_as_failed_and_the_app_lives` |
| S-NODE, S-BRUSH, S-VECTOR, S-WIDGET, S-FUNCTION profiles | kit | M each | S-WIRE; S-FUNCTION also S-WASMI, which it uses on every platform (K5) | proof plugin per profile in its first app |
| S-BRIDGE theme/locale/dialogs/menu traits; theme files into craft-theme-store; suite-folder cross-check | kit + adapters | S | S-ADAPT | `ext_store_location_matches_the_suite_folder` per adapter |
| A-FILM … A-VECTOR one adoption unit per app (§3) | app | L each | S-ADAPT, S-CONF + that app's profiles | conformance + proof plugin + windowed check |

Order (revised 2026-11-29, K1). This is the one order; ROADMAP Phase 1 and NEXT-WORK follow it:
1. EffectCraft Phase 0 on API 2 (F1 to F7). FilmCraft S0 to S3 alongside, in one lane.
2. S-SPIKE (SIMD in wasmi, a large reply through a parked guest).
3. The API 3 bundle: P1 + S-WIRE + S-HOST (with K2 and K3) + `Reads` + `AppCap`, carried through EffectCraft and the
   13 plugins in one landing. It ends by re-running F7's in-app check and benchmark (RULES 21). FilmCraft S4 to S6 and
   S9 start once F4 has landed in step 1, and move onto `RasterHost` here.
4. S-ADAPT, S-CONF, S-ECADAPT. Then FilmCraft S7, S8 and the S10 raster proof (A-FILM).
5. S-DOC, then S-DOCe (its check runs through S-CONF), then I1 and FilmCraft S13. D1e is never written.
6. S-WASMI before app 7. S-AUDIO with FilmCraft S12 or SoundCraft, whichever comes first. The other profiles land
   with the app that first needs them (RULES 23).
