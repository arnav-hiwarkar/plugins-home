# D-AE: every After Effects plugin kind on the Craft plugin kit

Design only. Read: kit worktree `wt/cx-runtime` (branch `k/runtime`, base `kit` a094990), EffectCraft `seed/ec`
(`kit` 5b4ce23ce), unlanded `origin/kit-caps2`, the four 1128 studies, NEXT.md, STATUS.md. No cargo was run.
Paths: `cx/` = craft-extensions, `ec/` = EffectCraft. Line numbers are from those trees.
Clean room: the host plugin model below is described from general public knowledge, in our own words and names.

## 1. Findings

### 1.1 Two corrections to the studies

1. **Transitions in EffectCraft are not A/B clip transitions.** A layer transition in EC is an ordinary effect with a
   `completion` percent that is identity at 0 (`ec/crates/effects/src/transition.rs:1-22`), and the second picture
   comes from a layer param. The kit can already build that (Percent + Layer + `identity_when`). What is missing is a
   declared *transition role* so the app lists it with transitions, skips it at 0 %, and so a timeline app (FilmCraft)
   can bind both inputs itself. That is a small flag, not an L item.
2. **The app already has almost everything the kit leaves out.** EC's effect context carries an instance seed, the
   shutter, the layer source span, the working colour space, an adjustment-layer flag (`ec/crates/effects/src/lib.rs:680-723`)
   and the comp has a pixel aspect (`ec/crates/project/src/comp.rs:83`); masks carry Bézier tangents, feather,
   expansion, opacity and mode (`ec/crates/keyframe/src/value.rs:8-17`, `ec/crates/render/src/masks.rs:195-330`);
   params can be hidden, file pickers or paths (`ec/crates/project/src/props.rs:12-64`); `engine.batch` already folds
   many commands into one undo step (`ec/crates/engine/src/cmd/batch.rs:1-3`). The kit throws this away at the
   adapter: `render_cx` copies 11 fields (`ec/crates/plugin/src/effects.rs:335-349`), `masks()` sends polylines
   (`effects.rs:403-412`, flattened at `masks.rs:274-297`). Most gaps are wire fields, not app features.

### 1.2 Capability map

Legend: works / partial / missing. "Proof" = reference plugin in `ec/plugins` (or a new tiny one) that must use it.

| AE plugin behaviour | Kit status and evidence | Simplest addition | Proof |
|---|---|---|---|
| Number, angle, checkbox, point, 3D point, colour, text, layer, gradient, curve, button params | works: `ParamKind` `cx/crates/plugin-sdk/src/wire.rs:482-537` | none | all |
| Integer params | missing: counts are float sliders cast to `u32` (halo `spec.rs:53`, generate `field.rs:19`) | `Param::int` (unit P1) | generate, ember, halo |
| Popups by stable id | partial: saved as an index (`typed.rs:110,128`), EC clamps silently (`ec/.../effects.rs:210`); `Is::Equals(f64)` compares an index (`wire.rs:463-467`) | replace `Popup` with `Choice` saved by id (P1) | lumen-glow, plasma-beam, timewarp |
| Random seed | missing in kit; EC has `EffectCtx::seed` (`ec/crates/effects/src/lib.rs:719`) | `RenderCx::seed` + int param (P1, C1) | generate, ember |
| Arbitrary data param | partial: `Custom` text, hold-interpolated, always shown | `.hidden()` on any param (P1); interpolated custom data stays out (decision 1) | curves, tracker |
| Groups, conditional visibility | works: `EffectSpec::group`, `visible_when` (`wire.rs:356-362,456-480`) | `Is::Choice` for choices (P1) | lumen-glow |
| Layer params, mask/path params | layer works; mask param is an index into polylines (`wire.rs:1720-1725`) | mask detail (M1) | plasma-beam |
| Parameter supervision, dynamic UI, value text | partial: kit side on `kit-caps2` only (`Call::ParamChanged/FormatValue/ParseValue`), EC side not started; 4 bugs (capabilities study §4) | finish per study §5 (S1) | lumen-glow, halo |
| Custom controls in Effect Controls and viewer | works: `Effect::controls/overlay/drag` (`effect.rs:31-43`), tools (`viewer.rs:261`) | D-UI owns polish | curves, cookbook |
| Output growth (frame setup) | works with a cap: `Layout::padding`, `MAX_PADDING` 4096 (`wire.rs:869`) cuts huge glows | keep; D-PERF decides the cap | lumen-glow |
| Region of interest, smart render | works: `Effect::input`, `Layout`, bands, `drawn` (`effect.rs:18-28`, `wire.rs:796`); layer params come whole-frame | none now | halo |
| Other layers and other times | works: `cx.layer_at`, `source_at`, `ParamsAt` (`effect.rs:210-246`) | — | timewarp, ember |
| Other times on a stretched layer | **bug**: `Cx::at` adds `layer_time - time` to comp time (`effect.rs:241`), wrong at any stretch | host returns `comp_time` in `ParamsAt` (C1) | timewarp |
| 8/16/32-bit | works: all f32, host quantises (`Host::finish`, `ec/.../effects.rs`), `RenderCx.float` | — | all |
| Colour space | partial: `linear` bool only (`wire.rs:697`) | `RenderCx::working_space` (C1) | curves, lumen-glow |
| Pixel aspect, downsample | partial: uniform `scale` only (`wire.rs:688`) | `RenderCx::pixel_aspect` (C1) | retro, halo |
| Shutter / motion blur, layer span, comp duration | missing in kit, present in EC env | `RenderCx` fields (C1) | ember, timewarp |
| Time remap effects | works (`source_at`, `MAX_SOURCE_FRAMES` 4); Time Warp integrates speed wrongly (`timewarp/src/lib.rs:25`) | fix plugin (C1e) | timewarp |
| Transitions | partial: buildable by convention, no role | `EffectSpec::transition()` (T1) | new `plugins/wipe` |
| Matte or second output | missing: `Rendered` is one frame (`wire.rs:778-781`) | named outputs (O1) | new `plugins/keyer` |
| Masks with feather, expansion, mode, opacity, tangents | partial: `MaskPath{name,points,closed,inverted}` (`wire.rs:1720`) | full `MaskPath` + host coverage plane (M1) | plasma-beam, new keyer |
| 3D camera, lights, depth | works: `Scene`, aux `Depth`, draw passes (`wire.rs:1728-1790,279`) | — | forge-3d, halo |
| Audio effects | missing: EC applies audio effects by id prefix `ec.audio.` (`ec/crates/project/src/layer.rs:191`) | `AudioEffect` trait (A1) | new `plugins/echo` |
| Audio read | works: `host::audio` from tasks/panels (`host.rs:91`); request has no comp (`wire.rs:1474`) | add `comp` (D1 reads) | pulse |
| Instance (sequence) data saved in project | partial: `Custom` params (visible), layer/project data 4 MiB | `.hidden()` params (P1), bigger data (B1) | tracker, ember |
| Global setup, per-app registration | works: `export!` `OnceLock`, manifest `apps` ranges (`manifest.rs:31`) | — | all |
| GPU rendering | works: one plan for CPU/GPU (`wire.rs:907`); device-lost fallback missing (D-PERF) | D-PERF | retro, halo |
| Caching, compute cache | works: per-instance memo, 1 GiB plugin cache (`plugin-host/src/cache.rs:5`); no dedupe of one computation across threads | D-PERF | ember, forge-3d |
| Progress and abort in render | partial: tasks have progress; a guest render cannot ask "cancelled?" (no SDK call; `Host::cancel` exists host side, `plugin-host/src/host.rs:134`) | `cx.cancelled()` (C1) | ember, retro |
| Undo grouping | partial: each `host::command` is its own step; Pulse makes 3 (`pulse/src/analyse.rs:83-95`) | one step per `doc::edit` (D1) | pulse, curves, cookbook pin |
| Menu commands | partial: no arguments, no clicked target (`plugin.rs:52`, `wire.rs:23`) | `Invoke` context (I1) | glide, tracker |
| Panels | works (`PanelSpec`, `wire.rs:1363`); no state on open (study §6.1.9) | D-UI | tracker |
| Idle hooks, app events without a panel | missing: timers and topics exist only in panel/controls replies (`wire.rs:1896`) | `Plugin::on` and `Plugin::every` (I1) | new cookbook autosave-note, glide |
| Project/comp/layer/keyframe/mask/text/shape/marker access | partial: untyped `host::command` with EC ids and hand-written JSON (glide `selection.rs:45-90`, tracker reads its own params by display name `panel.rs:84`) | typed `doc` API with batching (D1) | glide, pulse, tracker, curves |
| Render queue access | partial: EC commands through `host::command` | `doc` read + raw command stays | — |
| Import and export modules | missing (STATUS item 11, owner says no deferral) | `Importer` / `Exporter` traits (X1) | new `plugins/flipbook` |
| Scripting hooks | partial: plugins call app commands; automation cannot pass arguments to a plugin command | `Invoke.args` through `plugin.run` (I1) | glide |
| Keyframers / assistants | partial: Glide works through untyped commands | D1 + I1 | glide, pulse |
| Hooks around save/export | works for 2 kinds (`wire.rs:38-41`); EC hooks get an empty host (`ec/crates/plugin/src/hooks.rs:6-8`) | more kinds + read-only doc in hooks (H1) | cookbook |

### 1.3 Root causes, grouped

1. **The wire describes a smaller app than the one it runs in.** `RenderCx` (`wire.rs:684-698`), `MaskPath`
   (`wire.rs:1720`), `ParamKind` (`wire.rs:482`), `ParamsAt` (`wire.rs:1620`) lack fields the adapter already has.
   Fix: widen the data types; no new calls except where a value is per pixel (mask coverage) or costly.
2. **There is no document model in the kit.** Everything document-shaped goes through
   `HostCall::Command { id, params: serde_json::Value }` (`wire.rs:1584`), so ids are EC strings, results are
   untyped, `$N` step references are undocumented, and every write is its own undo step unless the author knows
   `engine.batch`. Fix: one typed request type, executed by the app as one undo step.
3. **Entry points carry no context.** `CommandFn = Box<dyn Fn() -> Result<()>>` (`plugin.rs:52`); app events only
   reach panels. Fix: one `Invoke` value for every non-render entry point.
4. **Effects have one input role and one output.** `Call::Render` returns `Rendered { drawn }` (`wire.rs:778`); audio
   never reaches plugins (`layer.rs:191`); import/export do not exist. Fix: roles declared on `EffectSpec`
   (`transition`, `outputs`, `audio`) and two new contribution kinds (importer, exporter).
5. **Project data is copied on every edit.** `PluginData` holds `Vec<u8>` (`ec/crates/project/src/plugin_data.rs:6`)
   and `Session::edit_inner` deep-clones the project per edit (`ec/crates/engine/src/session/edit.rs:36-37`), which is
   why a 4 MiB cap was sane. Fix: `Arc<[u8]>` values, then raise the caps.

## 2. Target design

Rules: types first; one wire addition per capability; the kit owns validation and permission logic; the app adapter
only translates. Every new `Call`/`HostCall` variant lives with its types in its own new `wire/<name>.rs` module and
adds one line to the enum, so parallel units conflict on single enum lines only (the coordinator resolves them).

### 2.1 Params (P1)

Data type: `ParamKind`. Delete `Popup` and add `Choice` and `Int`; add `hidden` to `Param`. No compatibility shim:
only our reference plugins used `Popup`; EC migrates beta projects once in the adapter (index -> id by declared order).

```rust
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ChoiceItem { pub id: String, pub label: String }

pub enum ParamKind {
    // ...existing variants except Popup...
    Choice { options: Vec<ChoiceItem>, default: String },
    Int { default: i64, min: i64, max: i64 },
}

pub struct Param { /* existing */ #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub hidden: bool }

pub enum Is { Equals(f64), NotEquals(f64), On, Choice(String), NotChoice(String) }

impl Param {
    pub fn choice(id: &str, name: &str, options: &[(&str, &str)], default: &str) -> Param;
    pub fn int(id: &str, name: &str, default: i64, range: std::ops::RangeInclusive<i64>) -> Param;
    pub fn hidden(self) -> Param;
}
impl EffectSpec { pub fn defaults(&self, layer_size: [f64; 2]) -> BTreeMap<String, Value>; }

pub trait Options: Sized + Copy + 'static {
    const OPTIONS: &'static [(&'static str, &'static str, Self)];
}
#[macro_export] macro_rules! options { /* enum Name { Variant = ("id", "Label"), .. } */ }
```

Wire values: `Choice` -> `Value::Text(id)`; `Int` -> `Value::Number` with an integral value (`fit` rounds and
clamps). `check_bounded` refuses an unknown default id, duplicate option ids, `min > max`, a default outside the
range. Inside `params!`, `choice("Label", Enum::Variant)` takes its options and default from the `Options` enum, so ids are written once. `params!` gains `choice(..)` and `int(..)` kinds with `on_unimplemented` messages like the others.

```rust
use craft_plugin::{options, params, Cx, Effect, EffectSpec, Frame, Result};

options! { pub enum Blend { Add = ("add", "Add"), Screen = ("screen", "Screen"), Lighten = ("lighten", "Lighten") } }

params! {
    struct Glow {
        radius: f64 = slider("Radius", 20.0, 0.0..=400.0),
        blend: Blend = choice("Blend", Blend::Screen),
        rays: i64 = int("Rays", 6, 1..=64),
        seed: i64 = int("Seed", 0, 0..=99_999),
        cache_key: String = text("Cache key", "").hidden(),
    }
}

struct Lumen;
impl Effect for Lumen {
    fn spec(&self) -> EffectSpec { EffectSpec::new("lumen", "Lumen", "Light").params(Glow::params()) }
    fn render(&self, cx: &Cx, frame: &mut Frame) -> Result<()> {
        let glow = Glow::read(cx);
        let gain = match glow.blend { Blend::Add => 1.0, Blend::Screen => 0.8, Blend::Lighten => 0.6 };
        let lift = ((glow.seed as u32 ^ cx.seed) % 7) as f32 * 0.001 * glow.rays as f32;
        frame.map(|[r, g, b, a]| [r * gain + lift, g * gain + lift, b * gain + lift, a]);
        Ok(())
    }
}
```

EC (P1e): `declare` maps `Choice` to a new `ParamUi::Choice { options: Vec<(String, String)> }` storing
`Value::Str(id)` (hold keyframes), `Int` to `ParamUi::Slider { decimals: 0, .. }` with rounding in `Placed::from_wire`,
`hidden` to `ParamUi::Hidden`. Loading a beta project maps `Value::Enum(n)` to `options[n].id` in `wire_to_saved`.

### 2.2 Render context (C1)

Data type: `RenderCx`. Add fields; fix `Cx::at` by letting the host say the comp time.

```rust
pub struct RenderCx {
    // existing fields
    #[serde(default)] pub seed: u32,
    #[serde(default = "one")] pub pixel_aspect: f64,
    #[serde(default)] pub working_space: Option<String>,
    #[serde(default)] pub shutter: Option<Shutter>,
    #[serde(default)] pub span: Option<[f64; 2]>,
    #[serde(default)] pub comp_duration: f64,
    #[serde(default)] pub adjustment: bool,
}
pub struct Shutter { pub angle: f64, pub phase: f64, pub samples: u32 }
pub struct ParamsAt { pub params: BTreeMap<String, Value>, pub history: Option<u64>, #[serde(default)] pub comp_time: Option<f64> }

impl Cx { pub fn cancelled(&self) -> bool; }
```

`HostCall::Cancelled` returns `bool` from `Host::cancel()`; free in every origin. `Cx::at` uses
`answer.comp_time.unwrap_or(old formula)`. `working_space` ids are a fixed kit list (`"srgb"`, `"srgb-linear"`,
`"rec709"`, `"rec2020"`, `"display-p3"`, `"acescg"`, `"aces2065"`), unknown spaces arrive as `None`.

```rust
fn render(&self, cx: &Cx, frame: &mut Frame) -> Result<()> {
    let p = Echo::read(cx);
    let mut acc = vec![[0.0f32; 4]; frame.pixels.len()];
    for i in 0..p.echoes {
        if cx.cancelled() { return Err("cancelled".into()); }
        let Some(past) = cx.at(cx.time - p.delay * i as f64) else { break };
        let Some(image) = cx.source_at(past.time) else { break };
        let weight = p.decay.powi(i as i32) as f32;
        acc.iter_mut().zip(image.pixels()).for_each(|(a, s)| for c in 0..4 { a[c] += s[c] * weight });
    }
    frame.pixels.copy_from_slice(&acc);
    Ok(())
}
```

### 2.3 Typed document API with batching (D1)

Data types: `DocRef`, `DocRead`/`DocInfo` (reads) and `DocOp`/`DocMade` (writes). State machine: an `Edit` buffer
that is either sent whole (one undo step, all or nothing) or dropped. Steps refer to earlier results by typed
handles that serialise as `{"made": n}`, not strings. App ids (effect ids, command ids) stay strings, because they
are the app's vocabulary; the shapes are the kit's.

```rust
pub struct CompId(pub u64);
pub struct LayerId(pub u64);
pub struct Made<T> { step: u32, kind: PhantomData<T> }

#[serde(untagged)] pub enum Ref<T> { Id(T), Made { made: u32 } }

pub struct PropRef { pub layer: Ref<LayerId>, pub path: PropPath }
pub struct PropPath(pub Vec<PropSeg>);
pub enum PropSeg { Id(String), Uid(u64), Nth(u32) }

pub enum LayerKind { Null, Solid { colour: [f32; 4], size: [u32; 2] }, Shape, Text, Adjustment, Camera, Light, Footage { item: u64 } }
pub enum Interp { Linear, Bezier, Hold }
pub struct Ease { pub speed: f64, pub influence: f64 }
pub struct Key {
    pub time: f64,
    pub value: DocValue,
    #[serde(default)] pub interp: [Interp; 2],
    #[serde(default)] pub ease: Vec<[Ease; 2]>,
    #[serde(default)] pub spatial: Option<[[f64; 3]; 2]>,
    #[serde(default)] pub continuous: bool,
    #[serde(default)] pub auto_bezier: bool,
    #[serde(default)] pub roving: bool,
}
pub enum DocValue { Number(f64), List(Vec<f64>), Bool(bool), Text(String), Path(BezierPath), Choice(String), Layer(Option<u64>) }
pub struct BezierPath { pub vertices: Vec<[f64; 2]>, pub ins: Vec<[f64; 2]>, pub outs: Vec<[f64; 2]>, pub closed: bool }

pub enum DocRead {
    Project,
    Comp { comp: Option<CompId> },
    Layers { comp: Option<CompId> },
    Props { layer: LayerId, under: Option<PropPath>, depth: u32, time: Option<f64> },
    Keys { props: Vec<PropRef> },
    Selection,
    Markers { comp: Option<CompId>, layer: Option<LayerId> },
}
pub enum DocInfo {
    Project { path: Option<String>, comps: Vec<CompInfo> },
    Comp(CompInfo),
    Layers(Vec<LayerInfo>),
    Props(Vec<PropInfo>),
    Keys(Vec<PropKeys>),
    Selection { comp: Option<CompId>, layers: Vec<LayerId>, props: Vec<PropRef>, keys: Vec<KeyRef>, time: f64 },
    Markers(Vec<Marker>),
}
pub struct CompInfo { pub id: CompId, pub name: String, pub size: [u32; 2], pub pixel_aspect: f64, pub frame_rate: f64, pub duration: f64, pub work_area: [f64; 2] }
pub struct LayerInfo { pub id: LayerId, pub name: String, pub index: u32, pub kind: String, pub span: [f64; 2], pub parent: Option<LayerId>, pub selected: bool, pub three_d: bool }
pub struct PropInfo { pub path: PropPath, pub uid: u64, pub name: String, pub value: Option<DocValue>, pub animated: bool, pub expression: Option<String>, pub group: bool }
pub struct PropKeys { pub prop: PropRef, pub keys: Vec<Key>, pub selected: Vec<u32> }
pub struct KeyRef { pub prop: PropRef, pub index: u32 }

pub enum DocOp {
    NewLayer { comp: Option<CompId>, kind: LayerKind, name: String },
    ApplyEffect { layer: Ref<LayerId>, effect: String },
    SetValue { prop: PropRef, value: DocValue },
    SetKeys { prop: PropRef, keys: Vec<Key>, replace: bool },
    RemoveKeys { prop: PropRef, times: Vec<f64> },
    SetExpression { prop: PropRef, text: Option<String> },
    SetMarker { comp: Option<CompId>, layer: Option<Ref<LayerId>>, marker: Marker },
    SetMask { layer: Ref<LayerId>, index: Option<u32>, mask: MaskPath },
    Rename { layer: Ref<LayerId>, name: String },
    Remove { layer: Ref<LayerId> },
    Parent { layer: Ref<LayerId>, parent: Option<Ref<LayerId>> },
    Command { id: String, params: serde_json::Value },
}
pub enum DocMade { Nothing, Layer(LayerId), Effect { layer: LayerId, path: PropPath }, Command(serde_json::Value) }

pub struct DocEdit { pub label: String, pub ops: Vec<DocOp> }
// HostCall::DocRead { reads: Vec<DocRead> } -> Vec<DocInfo>
// HostCall::DocEdit { edit: DocEdit }       -> Vec<DocMade>
```

SDK (`craft_plugin::doc`):

```rust
pub fn read(reads: Vec<DocRead>) -> Result<Vec<DocInfo>>;
pub fn layers(comp: Option<CompId>) -> Result<Vec<LayerInfo>>;
pub fn selection() -> Result<Selected>;
pub fn keys(props: &[PropRef]) -> Result<Vec<PropKeys>>;
pub fn own_effect(cx_instance: u64) -> Result<Option<PropRef>>;

pub struct Edit { ops: Vec<DocOp> }
impl Edit {
    pub fn new_layer(&mut self, comp: Option<CompId>, kind: LayerKind, name: &str) -> Made<LayerId>;
    pub fn apply_effect(&mut self, layer: impl Into<Ref<LayerId>>, effect: &str) -> Made<PropRef>;
    pub fn set(&mut self, prop: impl Into<PropRef>, value: impl Into<DocValue>);
    pub fn set_keys(&mut self, prop: impl Into<PropRef>, keys: Vec<Key>);
    pub fn add_keys(&mut self, prop: impl Into<PropRef>, keys: Vec<Key>);
    pub fn remove_keys(&mut self, prop: impl Into<PropRef>, times: Vec<f64>);
    pub fn command(&mut self, id: &str, params: impl Serialize) -> Made<serde_json::Value>;
}
pub fn edit<T>(label: &str, build: impl FnOnce(&mut Edit) -> Result<T>) -> Result<(T, Done)>;
pub struct Done(Vec<DocMade>);
impl Done { pub fn layer(&self, made: Made<LayerId>) -> Option<LayerId>; }
impl Made<PropRef> { pub fn at(self, path: &str) -> PropRef; }
```

Kit host: `Host::doc_read(&mut self, reads: &[DocRead]) -> Result<Vec<DocInfo>, String>` and
`Host::doc_edit(&mut self, edit: &DocEdit) -> Result<Vec<DocMade>, String>`, both defaulting to
`Err("this app has no document API")`. Kit gate (`plugin-host/src/runtime/gate.rs:6`): reads need `DocumentRead`,
edits `DocumentWrite`, a nested `DocOp::Command` adds `host.access(id, params)`; refused in `Origin::Render`; the
kit validates `Ref::Made { made }` points to an earlier step of the right kind before the app sees it.
The test harness (`plugin-host/src/testing.rs`) gets `FakeDoc`, an in-memory document with layers, props and keys,
so plugin authors test assistants without the app.

EC (D1e): new `ec/crates/plugin/src/doc.rs` translates a `DocEdit` into one `engine.batch` call (steps `$N.layer`
from `Ref::Made`), so undo, rollback and journalling are the engine's; reads use `comp.info`, `layer.tree`,
`keys.info`, `markers.list` and parse once into the kit types (this parse moves out of glide/tracker/curves).
`AudioRequest` gains `comp: Option<CompId>` in the same unit so Pulse reads one comp.

Pulse rewritten (one undo step, no orphan null on failure):

```rust
use craft_plugin::doc::{self, Interp, Key, LayerKind};

fn write_keys(values: &[f64], fps: f64, request: &Request) -> craft_plugin::Result<u64> {
    let name = label(request);
    let (null, done) = doc::edit(&format!("{name}: Keyframes"), |e| {
        let null = e.new_layer(None, LayerKind::Null, &name);
        let slider = e.apply_effect(null, "ec.control.slider").at("slider");
        let keys = values
            .iter()
            .enumerate()
            .map(|(frame, v)| Key { time: frame as f64 / fps, value: (*v).into(), interp: [Interp::Linear; 2], ..Key::default() })
            .collect();
        e.set_keys(slider, keys);
        Ok(null)
    })?;
    done.layer(null).map(|layer| layer.0).ok_or_else(|| "the app made no layer".into())
}
```

Glide (keyframe assistant): `doc::selection()` gives `keys: Vec<KeyRef>`, `doc::keys(..)` gives typed `Key`s, the
command builds one `Edit` with `set_keys(.., replace)` per property. Tracker: `doc::own_effect(instance)` replaces the
display-name path `effects/Track and Stabilise/min`.

### 2.4 Entry-point context, events and idle (I1)

Data type: `Invoke`. Every command, hook and event handler gets one.

```rust
pub struct Invoke {
    pub from: From,
    pub comp: Option<CompId>,
    pub layers: Vec<LayerId>,
    pub keys: Vec<KeyRef>,
    pub time: f64,
    pub args: serde_json::Value,
}
pub enum From { Menu, Context(Context), Shortcut, Toolbar, Automation, Event(AppEvent), Timer(String) }

type CommandFn = Box<dyn Fn(&Invoke) -> Result<serde_json::Value> + Send + Sync>;
// Call::Command { command: String, invoke: Invoke }

impl Plugin {
    pub fn command(self, id: &str, title: &str, run: impl Fn(&Invoke) -> Result<serde_json::Value> + Send + Sync + 'static) -> Self;
    pub fn on(self, topics: &[Topic], run: impl Fn(&Invoke) -> Result<()> + Send + Sync + 'static) -> Self;
    pub fn every(self, name: &str, ms: u32, run: impl Fn(&Invoke) -> Result<()> + Send + Sync + 'static) -> Self;
}
// Contributions gains: listens: Vec<Topic>, timers: Vec<Timer>
```

`every` uses `MIN_TIMER_MS` (`wire.rs:1893`); the host never runs two calls of one timer at once and drops ticks
while busy (no queue growth). Commands return a value so automation (`plugin.run {command, args}`) gets a result;
EC passes `args` and fills `layers/keys/comp/time` from the editor state at invocation; `plugin.run` may open forms.

```rust
Plugin::new()
    .command("ease-selected", "Ease Selected Keys", |invoke| {
        let strength = invoke.args.get("strength").and_then(|v| v.as_f64()).unwrap_or(33.0);
        let keys = doc::keys(&invoke.keys.iter().map(|k| k.prop.clone()).collect::<Vec<_>>())?;
        let (_, _) = doc::edit("Ease", |e| {
            for prop in keys {
                let eased = prop.keys.into_iter().map(|k| k.eased(strength)).collect();
                e.set_keys(prop.prop, eased);
            }
            Ok(())
        })?;
        Ok(serde_json::json!({ "eased": invoke.keys.len() }))
    })
    .menu("Animation/Keyframe Assistant")
    .context(Context::Timeline)
    .on(&[Topic::Selection], |invoke| { host::command_state("ease-selected", !invoke.keys.is_empty(), None) })
```

### 2.5 Transitions (T1)

Data type: `EffectSpec::role`. One flag; the host owns the two params so every transition reads the same way.

```rust
pub enum Role { #[default] Effect, Transition }
pub const COMPLETION: &str = "completion";
pub const INCOMING: &str = "incoming";
impl EffectSpec { pub fn transition(self) -> Self; }
```

`transition()` sets `role`, prepends `Param::percent(COMPLETION, "Completion", 0.0)` and
`Param::layer(INCOMING, "Incoming")`, and adds `identity_when([(COMPLETION, 0.0)])`. `check` refuses a transition
whose params reuse those ids. EC lists `Role::Transition` under the Transition category and the "Transition" effect
browser group, and skips it at 0 % by the existing identity path (`ec/.../effects.rs` `passes_through`). With no
incoming layer the plugin reveals what is below (alpha), as EC's built-in transitions do. A timeline app later binds
`INCOMING` to the next clip and animates `COMPLETION` itself; the plugin code does not change.

```rust
struct Wipe;
impl Effect for Wipe {
    fn spec(&self) -> EffectSpec {
        EffectSpec::new("linear-wipe", "Soft Wipe", "Transition").transition()
            .param(Param::angle("angle", "Angle", 90.0)).param(Param::slider("feather", "Feather", 20.0, 0.0..=500.0))
    }
    fn layout(&self, _cx: &Cx) -> Layout { Layout::pointwise() }
    fn render(&self, cx: &Cx, frame: &mut Frame) -> Result<()> {
        let done = cx.f(COMPLETION) / 100.0;
        let incoming = cx.layer(INCOMING);
        let (dx, dy) = (cx.f("angle").to_radians().sin(), -cx.f("angle").to_radians().cos());
        let feather = cx.f("feather").max(1e-3) * cx.scale;
        let span = (frame.width as f64).abs() * dx.abs() + (frame.height as f64) * dy.abs();
        let edge = -span / 2.0 - feather + done * (span + 2.0 * feather);
        frame.map_xy(|x, y, pixel| {
            let along = (x as f64 - frame.width as f64 / 2.0) * dx + (y as f64 - frame.height as f64 / 2.0) * dy;
            let t = (((edge - along) / feather) + 0.5).clamp(0.0, 1.0) as f32;
            let other = incoming.as_ref().map_or([0.0; 4], |image| image.at(x as isize, y as isize));
            std::array::from_fn(|c| pixel[c] * (1.0 - t) + other[c] * t)
        });
        Ok(())
    }
}
```

(`Image::at` exists, `effect.rs:374`; `Frame::map_xy(|x, y, pixel| ..)` in frame coordinates is new in T1, about 10 lines beside `Frame::map`, `effect.rs:344`.)

### 2.6 Two outputs (O1)

Data type: `EffectSpec::outputs: Vec<Output>` and `RenderCx::output: Option<String>`. The host renders once per
output it needs; the effect is a pure function of (params, time, output), so caching keys add the output name and
a keyer shares expensive work across its outputs with `cx.remember`. One frame per call keeps the band, plan and
GPU paths unchanged (the rejected alternative, one call writing N frames, changes every executor).

```rust
pub struct Output { pub id: String, pub name: String }
impl EffectSpec { pub fn outputs(self, outputs: &[(&str, &str)]) -> Self; }
impl Cx { pub fn output(&self) -> Option<&str>; }
// LayerRequest from cx.layer: the reading side may name an output: HostCall::Layer { param, time, output: Option<String> }
```

EC (O1e): an effect with outputs gets a host "Show" choice (first output by default) that picks what the layer itself
displays; a layer param's existing source choice (`EffectCtx::layer_param(.., masks_and_effects)`) gains
"Output: <name>" entries for outputs of effects on the chosen layer, rendering that layer with
`RenderCx::output = Some(id)`; track mattes can use the same choice. Frame requests get `output` too.

```rust
struct Keyer;
impl Effect for Keyer {
    fn spec(&self) -> EffectSpec {
        EffectSpec::new("keyer", "Clean Key", "Keying").outputs(&[("image", "Keyed image"), ("matte", "Matte")])
            .param(Param::color("key", "Key colour", [0.0, 1.0, 0.0, 1.0])).param(Param::slider("soft", "Softness", 0.1, 0.0..=1.0))
    }
    fn layout(&self, _cx: &Cx) -> Layout { Layout::pointwise() }
    fn render(&self, cx: &Cx, frame: &mut Frame) -> Result<()> {
        let key = cx.color("key");
        let soft = cx.f("soft").max(1e-4) as f32;
        let matte_only = cx.output() == Some("matte");
        frame.map(|[r, g, b, a]| {
            let d = ((r - key[0]).powi(2) + (g - key[1]).powi(2) + (b - key[2]).powi(2)).sqrt();
            let m = (d / soft).clamp(0.0, 1.0) * a;
            if matte_only { [m, m, m, 1.0] } else { let k = if a > 0.0 { m / a } else { 0.0 }; [r * k, (g * k).min(r.max(b) * k), b * k, m] }
        });
        Ok(())
    }
}
```

### 2.7 Mask detail (M1)

Data type: `MaskPath`. Geometry for path-following effects; coverage from the host for mask-shaped effects, so
plugin masks match the app pixel for pixel without reimplementing feather falloff.

```rust
pub enum MaskMode { None, Add, Subtract, Intersect, Lighten, Darken, Difference }
pub struct MaskPath {
    pub name: String,
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
    pub inverted: bool,
    #[serde(default)] pub ins: Vec<[f64; 2]>,
    #[serde(default)] pub outs: Vec<[f64; 2]>,
    #[serde(default)] pub vertices: Vec<[f64; 2]>,
    #[serde(default)] pub mode: MaskMode,
    #[serde(default)] pub feather: [f64; 2],
    #[serde(default)] pub expansion: f64,
    #[serde(default = "one")] pub opacity: f64,
}
// HostCall::MaskCoverage { mask: Option<u32>, rows: Option<[u32; 2]>, size: Option<[u32; 2]> } -> one f32 plane in bulk
pub struct Plane { pub width: usize, pub height: usize, values: Vec<f32> }
impl Plane { pub fn values(&self) -> &[f32]; }
impl Cx {
    pub fn mask_coverage(&self, mask: Option<u32>) -> Result<Option<Plane>>;
}
impl MaskPath { pub fn bezier(&self) -> Option<crate::doc::BezierPath>; }
```

`points` stays the flattened polyline (in frame pixels); `vertices/ins/outs` are the Bézier form on the same grid;
`mask: None` means "all masks combined by their modes", the same coverage the app uses to cut the layer. Coverage
follows the band (`rows`, `size`) exactly like `Aux` (`effect.rs:226`). EC: `MaskShape` gains the fields from the
`Value::Path` it already reads (`masks.rs:278`), and `EffectHost::mask_coverage` wraps `masks::coverage`/`apply`.

```rust
fn render(&self, cx: &Cx, frame: &mut Frame) -> Result<()> {
    let chosen = cx.index("path") as u32;
    let Some(cover) = cx.mask_coverage((chosen > 0).then(|| chosen - 1))? else { return Ok(()) };
    let glow = cx.color("colour");
    for (pixel, c) in frame.pixels.iter_mut().zip(cover.values()) {
        for k in 0..4 { pixel[k] += glow[k] * c * glow[3]; }
    }
    Ok(())
}
```

### 2.8 Audio effects (A1)

Data types: `AudioCx` and the `AudioEffect` trait. This follows EC's own model exactly
(`ec/crates/effects/src/audio_fx.rs:195-249`, `ec/crates/render/src/audio.rs:293-330`): a block of interleaved stereo
samples processed from a cleared state after a pre-roll, params evaluated at the block start, stateless effects
stepped every millisecond when animated.

```rust
pub enum AudioRole { Filter, Generator }
pub struct AudioSpec { pub role: AudioRole, pub stateless: bool, pub max_preroll: f64 }
impl EffectSpec { pub fn audio(self, spec: AudioSpec) -> Self; }

pub struct AudioCx { pub params: BTreeMap<String, Value>, pub rate: u32, pub start: f64, pub time: f64, pub instance: u64 }
pub trait AudioEffect: Send + Sync + 'static {
    fn spec(&self) -> EffectSpec;
    fn preroll(&self, _cx: &AudioCx) -> f64 { 0.0 }
    fn process(&self, cx: &AudioCx, samples: &mut [[f32; 2]]) -> Result<()>;
}
impl Plugin { pub fn audio_effect(self, effect: impl AudioEffect) -> Self; }
// Call::Audio { effect, cx: AudioCx } with samples in bulk; reply: samples in bulk; Call::Preroll { effect, cx } -> f64
```

The kit clamps pre-roll to `max_preroll` (at most 10 s, EC's `MAX_PREROLL_SECONDS`), checks the returned length,
refuses NaN/inf samples (replaced by silence, counted as a failure), and uses the interactive deadline per block.
EC (A1e): `effectcraft_project::is_audio_effect` asks the effect registry (`DynamicEffect.audio`) instead of the
`ec.audio.` prefix; `audio_fx::process/preroll/per_sample/generates_audio` dispatch to the dynamic effect.

```rust
struct Echo;
impl AudioEffect for Echo {
    fn spec(&self) -> EffectSpec {
        EffectSpec::new("echo", "Echo", "Audio").audio(AudioSpec { role: AudioRole::Filter, stateless: false, max_preroll: 4.0 })
            .param(Param::slider("delay", "Delay (ms)", 300.0, 1.0..=2000.0)).param(Param::percent("feedback", "Feedback", 40.0))
    }
    fn preroll(&self, cx: &AudioCx) -> f64 {
        let fb = (num(cx, "feedback") / 100.0).clamp(0.0, 0.95);
        num(cx, "delay") / 1000.0 * ((1e-3f64.ln() / fb.max(1e-3).ln()).ceil() + 1.0)
    }
    fn process(&self, cx: &AudioCx, samples: &mut [[f32; 2]]) -> Result<()> {
        let delay = ((num(cx, "delay") / 1000.0) * f64::from(cx.rate)) as usize;
        let fb = (num(cx, "feedback") / 100.0) as f32;
        for i in delay..samples.len() {
            let past = samples[i - delay];
            samples[i] = [samples[i][0] + past[0] * fb, samples[i][1] + past[1] * fb];
        }
        Ok(())
    }
}
fn num(cx: &AudioCx, id: &str) -> f64 { match cx.params.get(id) { Some(Value::Number(n)) => *n, _ => 0.0 } }
```

### 2.9 Larger project data (B1)

Data type: `PluginData = BTreeMap<String, BTreeMap<String, Arc<[u8]>>>`. Shared bytes make the per-edit project clone
cheap; then the caps rise to what a long track or roto needs: `MAX_DATA_VALUE` 16 MiB, `MAX_DATA_KEYS` 1024,
`MAX_DATA_PER_PLUGIN` 256 MiB (`wire.rs:1566-1569`, `plugin-host/src/data.rs`). The project file format stays base64 in
JSON (one format, no sidecar files). Writing an equal value makes no undo step (EC `same_content` already does this).

### 2.10 Import and export (X1)

Data types: `ImporterSpec`/`Footage` and `ExporterSpec`/`ExportJob`. The app owns the file dialog, the cache and the
render; the plugin only decodes or encodes. Paths are app-picked, so no file permission is needed.

```rust
pub struct ImporterSpec { pub id: String, pub name: String, pub extensions: Vec<String> }
pub struct Footage { pub size: [u32; 2], pub frame_rate: f64, pub frames: u64, pub pixel_aspect: f64, pub audio: Option<AudioDesc>, pub alpha: Alpha }
pub enum Alpha { Straight, Premultiplied, Ignore }
pub trait Importer: Send + Sync + 'static {
    fn probe(&self, file: &Source) -> Result<Footage>;
    fn frame(&self, file: &Source, index: u64, frame: &mut Frame) -> Result<()>;
    fn audio(&self, _file: &Source, _start: f64, _samples: &mut [[f32; 2]]) -> Result<()> { Ok(()) }
}
pub struct ExporterSpec { pub id: String, pub name: String, pub extension: String, pub options: Vec<Param> }
pub trait Exporter: Send + Sync + 'static {
    fn begin(&self, job: &ExportJob) -> Result<()>;
    fn frame(&self, job: &ExportJob, index: u64, frame: &Rows) -> Result<()>;
    fn audio(&self, _job: &ExportJob, _samples: &[[f32; 2]]) -> Result<()> { Ok(()) }
    fn end(&self, job: &ExportJob) -> Result<()>;
}
pub struct ExportJob { pub id: u64, pub path: String, pub size: [u32; 2], pub frame_rate: f64, pub frames: u64, pub options: BTreeMap<String, Value> }
pub struct Source { pub path: String }
impl Source { pub fn read(&self, at: u64, len: usize) -> Result<Vec<u8>>; pub fn len(&self) -> Result<u64>; }
impl Plugin {
    pub fn importer(self, id: &str, name: &str, extensions: &[&str], importer: impl Importer) -> Self;
    pub fn exporter(self, id: &str, name: &str, extension: &str, exporter: impl Exporter) -> Self;
}
// Call::Probe/ImportFrame/ImportAudio { importer, path, .. }; Call::ExportBegin/ExportFrame/ExportAudio/ExportEnd { exporter, job, .. }
// HostCall::SourceRead { at, len } is free only for the path of the current call.
```

EC (X1e): footage gets `FootageSource::Plugin { importer, path }` decoded through the media cache like any footage;
the render queue gets plugin output modules beside the built-in formats; both go through the existing export hook
choke point (NEXT §1 item 3).

### 2.11 Hooks with a document (H1)

`HookKind` gains `AfterOpen`, `BeforeClose`, `AfterRender`; the hook closure gets `&Invoke` (path in `args`) and may
use `doc::read` (EC `hooks.rs:6-8` stops passing an empty host). Veto stays export-only.

### 2.12 What is deliberately not added

- Interpolated custom data params (the host would call the plugin per key pair per frame). `Curve`, `Gradient`,
  `Point*`, `Color` already interpolate natively and hidden data holds; owner decision 1.
- A second compute cache: the plugin cache plus memo already shares across instances; in-flight dedupe belongs to
  D-PERF with the memory budget.
- Typed render-queue editing: `DocOp::Command` and `host::command` cover it with permission checks.

## 3. Units

Size: S under a day, M one to three days, L longer. `cx` units run in `craft-extensions` worktrees off `kit`;
`ec` units off EC `kit`, built against the matching cx branch with the `--config patch` line from standing order 18.
Every `ec` unit that changes a reference plugin also needs the reference plugins on the current SDK (D-ARCH's pin
unit); if that has not landed, the unit patches the plugin's `Cargo.toml` locally only, never committed.

**Highest value first (do these five first): P1, D1, C1, I1, M1** (and their `ec` halves).
Plugin kinds unblocked, counted over the scope list: D1 9 (keyframers, assistants, rigs, project tools, marker tools,
mask/shape/text generators, render-queue helpers, scripting bridges, analysers like Pulse); P1 7 (every effect with a
mode switch, counts, seeds, hidden state); I1 6 (context menus, scripting, idle, auto-updaters, selection-driven
tools, automation); C1 6 (motion-blur-aware, time effects, colour-managed, pixel-aspect, long-render abort, random);
M1 4 (stroke, saber, feathered glows, mask-driven distort); O1 3; A1 3; T1 2; X1 2; B1 3; H1 2.

### P1 — choice, int and hidden params (cx, M)
- Goal: popups saved by stable id, integer params and hidden instance data in the SDK and host.
- Writes: `crates/plugin-sdk/src/wire.rs` (`ParamKind`, `Param`, `Is`, `When::holds`), `crates/plugin-sdk/src/typed.rs`,
  new `crates/plugin-sdk/src/options.rs`, `crates/plugin-sdk/src/lib.rs` (re-export), `crates/plugin-host/tests/probe/src/lib.rs`,
  `crates/plugin-host/tests/it/main.rs`, `crates/cli/src/fixture.rs` if it names `Popup`.
- Depends on: nothing.
- Checks: `plugin-sdk` tests `a_choice_is_read_by_id_after_its_options_are_reordered`,
  `an_unknown_choice_default_or_duplicate_option_id_is_refused`, `an_int_is_rounded_and_clamped_into_its_range`,
  `is_choice_holds_only_for_that_id`; host it test `probe_reads_a_choice_and_an_int_through_the_wasm_boundary`;
  compile-fail doc test: a `choice` field typed `f64`.
- Follow: §2.1.

### P1e — choice, int and hidden in EffectCraft (ec, M)
- Goal: EC shows and saves the new kinds and migrates beta projects' popup indices to ids.
- Writes: `crates/plugin/src/effects.rs` (`declare`, `Placed`, `saved_to_wire`, `wire_to_saved`), `crates/project/src/props.rs`
  (`ParamUi::Choice`), `crates/ui-egui/src/panels/effect_controls*` choice row (only the popup row it already has),
  `plugins/lumen-glow`, `plugins/plasma-beam`, `plugins/timewarp`, `plugins/halo`, `plugins/generate`, `plugins/ember`
  (switch to `choice`/`int`, delete the copied default builders for `EffectSpec::defaults`).
- Depends on: P1.
- Checks: `effectcraft-plugin` test `a_saved_popup_index_loads_as_the_option_id`, `a_reordered_choice_keeps_saved_projects`,
  `a_hidden_param_is_saved_duplicated_and_undone_but_not_shown`; each changed plugin's own tests.
- Conflicts: `effects.rs` with C1e, M1e, O1e, T1e (different functions; coordinator merges).

### D1 — typed document API with batching (cx, L)
- Goal: `craft_plugin::doc` reads and one-undo-step edits with typed step references, gated and testable.
- Writes: new `crates/plugin-sdk/src/doc.rs` (types + `Edit`), `crates/plugin-sdk/src/wire.rs` (two `HostCall` lines,
  `AudioRequest.comp`), `crates/plugin-sdk/src/lib.rs`, `crates/plugin-host/src/host.rs` (`doc_read`, `doc_edit`),
  `crates/plugin-host/src/runtime/gate.rs`, `crates/plugin-host/src/runtime/serve.rs` (dispatch lines),
  `crates/plugin-host/src/testing.rs` (`FakeDoc`), probe + it tests.
- Depends on: nothing (I1 uses `CompId`/`LayerId`/`KeyRef` from `doc.rs`; I1 may copy them if run first and the
  coordinator dedupes).
- Checks: it tests `an_edit_reaches_the_host_as_one_request_in_step_order`,
  `a_made_reference_to_a_later_or_wrong_kind_step_is_refused_before_the_host`, `doc_calls_are_refused_while_rendering`,
  `an_edit_needs_document_write_and_a_nested_command_adds_its_own_access`; `FakeDoc` test
  `a_failed_step_leaves_the_fake_document_unchanged`.
- Follow: §2.3.

### D1e — document API in EffectCraft and the reference plugins (ec, L)
- Goal: EC executes `DocEdit` as one `engine.batch` and answers `DocRead`; Pulse, Glide, Curves presets, Cookbook Pin
  and Tracker use it.
- Writes: new `crates/plugin/src/doc.rs`, `crates/plugin/src/gate.rs` (impl the two `Host` methods; audio comp),
  `crates/plugin/src/lib.rs`, `plugins/pulse/src/analyse.rs`, `plugins/glide/src/{selection,apply}.rs`,
  `plugins/curves/src/presets.rs`, `plugins/cookbook/src/pin.rs`, `plugins/tracker/src/panel.rs`.
- Depends on: D1.
- Checks: `effectcraft-plugin` tests `a_doc_edit_is_one_undo_step`, `a_failing_step_rolls_back_and_leaves_no_layer`,
  `doc_read_layers_matches_comp_info`, `tracker_finds_its_instance_after_a_rename`; plugin tests:
  pulse `analysis_of_another_comp_reads_that_comp`, glide `skipped_keys_keep_their_flags`.
- Conflicts: `gate.rs` with B1e, I1e (different functions).

### C1 — render context and cancel (cx, S)
- Goal: effects get seed, pixel aspect, working space, shutter, span, comp duration, adjustment, cancel, and `Cx::at`
  is right on stretched layers.
- Writes: `crates/plugin-sdk/src/wire.rs` (`RenderCx`, `ParamsAt`, `Shutter`, one `HostCall` line),
  `crates/plugin-sdk/src/effect.rs` (`Cx::at`, `Cx::cancelled`), `crates/plugin-host/src/runtime/serve.rs`,
  `crates/plugin-host/src/runtime/gate.rs` (one arm), `crates/plugin-host/src/testing.rs` (setters), probe + it tests.
- Depends on: nothing.
- Checks: it tests `cx_at_uses_the_hosts_comp_time_when_given`, `cancelled_turns_true_after_the_host_cancels`,
  `an_old_host_without_the_new_fields_reads_defaults` (deserialise a `RenderCx` missing them).
- Follow: §2.2.

### C1e — render context in EffectCraft, Time Warp fix (ec, S)
- Goal: EC fills the new fields from `EffectEnv`, answers `ParamsAt.comp_time` and cancel; Time Warp integrates speed.
- Writes: `crates/plugin/src/effects.rs` (`render_cx`, `params_at`), `crates/effects/src/lib.rs` only if
  `EffectHost` lacks a comp-time mapping, `plugins/timewarp/src/lib.rs`.
- Depends on: C1.
- Checks: `effectcraft-plugin` tests `a_plugin_sees_the_instance_seed_and_comp_pixel_aspect`,
  `cx_at_on_a_200_percent_layer_reads_twice_the_comp_time`; timewarp `a_speed_ramp_moves_the_source_continuously`
  (source time strictly increasing and no jump larger than one frame of the highest speed).

### I1 — invocation context, app events and timers for any plugin (cx, M)
- Goal: commands get `&Invoke` and return a value; plugins listen to topics and run timers without a panel.
- Writes: `crates/plugin-sdk/src/plugin.rs`, `crates/plugin-sdk/src/wire.rs` (`Call::Command`, `Call::Event`,
  `Call::Timer` lines, `Contributions.listens/timers`), new `crates/plugin-sdk/src/invoke.rs`,
  `crates/plugin-host/src/plugin.rs` (`run_command` signature), `crates/plugin-host/src/runtime/serve.rs`,
  `crates/plugin-host/src/testing.rs`, `crates/cli` command runner, probe + it tests.
- Depends on: nothing (see D1 note on ids).
- Checks: it tests `a_command_receives_the_clicked_layers_and_args_and_returns_its_value`,
  `a_slow_timer_never_runs_twice_at_once_and_drops_ticks`, `a_listener_gets_only_its_topics`;
  `plugin-sdk` test `a_timer_below_the_minimum_is_refused`.
- Conflicts: `plugin.rs` with A1, X1, H1 (builder methods appended; coordinator merges).
- Follow: §2.4.

### I1e — invocation context in EffectCraft (ec, M)
- Goal: menu, context menu, shortcut, toolbar and `plugin.run` fill `Invoke`; EC delivers topics and timers to plugins
  off the UI thread; `plugin.run` can open forms.
- Writes: `crates/plugin/src/panels.rs` (job queue paths for commands/events/timers), `crates/plugin/src/manage.rs`
  (registration), `crates/ui-egui/src/menus/invoke.rs`, `crates/engine/src/cmd/*plugin*` (`plugin.run` args),
  `plugins/glide`, `plugins/tracker` (use the context).
- Depends on: I1.
- Checks: `effectcraft-plugin` tests `a_context_menu_command_gets_the_right_clicked_layer`,
  `plugin_run_passes_args_and_returns_the_result`, `a_selection_event_reaches_a_plugin_with_no_panel`.

### M1 — mask detail and host coverage (cx, S)
- Goal: `MaskPath` carries Bézier form, mode, feather, expansion, opacity; `cx.mask_coverage` returns the app's plane.
- Writes: `crates/plugin-sdk/src/wire.rs` (`MaskPath`, `MaskMode`, one `HostCall` line), `crates/plugin-sdk/src/effect.rs`,
  `crates/plugin-host/src/host.rs` (`mask_coverage`), `crates/plugin-host/src/runtime/serve.rs`, `testing.rs`
  (masks with coverage), probe + it tests.
- Depends on: nothing.
- Checks: it tests `mask_coverage_follows_the_band_rows_like_aux`, `an_old_mask_without_tangents_reads_as_a_polyline`.
- Follow: §2.7.

### M1e — mask detail in EffectCraft (ec, M)
- Goal: EC sends full masks and its own coverage so a plugin's mask matches the layer cut.
- Writes: `crates/effects/src/lib.rs` (`MaskShape` fields, `EffectHost::mask_coverage`), `crates/render/src/masks.rs`
  (`shapes` fills them, coverage entry), `crates/render/src/fx_host.rs`, `crates/plugin/src/effects.rs` (`masks`,
  `mask_coverage`), `plugins/plasma-beam` (follow Bézier).
- Depends on: M1.
- Checks: `effectcraft-plugin` test `plugin_mask_coverage_equals_the_layer_mask_cut` (same plane as `masks::apply`
  within 1e-6); `effectcraft-render` test `shapes_keep_tangents_feather_and_mode`.

### S1e — supervision and value text in EffectCraft (ec, L)
- Goal: the EC half of `kit-caps2` (study capabilities §5 step 6): supervisor runs inside the edit, one undo step,
  skipped on playback, undo and interpolation; state persisted; value text shown and parsed.
- Writes: `crates/plugin/src/effects.rs` (`param_changed` hookup), `crates/engine/src/session/edit.rs` or the property
  set command path only, `crates/ui-egui/src/panels/effect_controls*`.
- Depends on: the kit side of caps2 landed with its four fixes (D-ARCH owns that landing). Overlaps D-UI's dynamic-UI
  scope: run once, under whichever design the coordinator assigns.
- Checks: tests listed in the capabilities study §5 step 7.

### T1 — transition role (cx, S)
- Goal: `EffectSpec::transition()` declares the role and the two host-owned params.
- Writes: `crates/plugin-sdk/src/wire.rs` (`Role`, `role` field, consts, `check`), `crates/plugin-sdk/src/effect.rs`
  (`Frame::map_xy`), `crates/plugin-sdk/src/lib.rs`, probe + it test.
- Depends on: nothing.
- Checks: `plugin-sdk` tests `a_transition_has_completion_and_incoming_and_is_identity_at_zero`,
  `a_transition_that_declares_completion_itself_is_refused`.
- Follow: §2.5.

### T1e — transitions in EffectCraft and a wipe plugin (ec, S)
- Goal: EC lists plugin transitions with its own and skips them at 0 %; a new `plugins/wipe` proves it.
- Writes: `crates/plugin/src/effects.rs` (category and role), new `plugins/wipe/**`, `plugins/README.md` (one section).
- Depends on: T1.
- Checks: wipe test `completion_0_is_the_input_100_is_the_incoming_and_50_lies_between` (per-pixel values between the
  two images); `effectcraft-plugin` test `a_plugin_transition_at_zero_is_skipped`.

### O1 — named outputs (cx, M)
- Goal: an effect declares outputs; the host asks for one output per render; layer reads may name an output.
- Writes: `crates/plugin-sdk/src/wire.rs` (`Output`, `outputs`, `RenderCx.output`, `HostCall::Layer.output`),
  `crates/plugin-sdk/src/effect.rs` (`Cx::output`, `layer_output`), `crates/plugin-host/src/plugin.rs` (cache key
  includes output), `testing.rs`, probe + it tests.
- Depends on: nothing.
- Checks: it tests `each_output_renders_from_the_same_params_and_differs`, `the_cache_does_not_mix_outputs`.
- Follow: §2.6.

### O1e — outputs in EffectCraft and a keyer plugin (ec, L)
- Goal: "Show" choice per instance, "Output: <name>" in layer-param sources and track mattes; new `plugins/keyer`.
- Writes: `crates/plugin/src/effects.rs`, `crates/effects/src/lib.rs` (`layer_param` source choice),
  `crates/render/src/layers.rs` (render a layer with an output), new `plugins/keyer/**`.
- Depends on: O1.
- Checks: `effectcraft-plugin` tests `a_layer_param_can_read_a_keyers_matte`, `show_matte_displays_the_second_output`;
  keyer test `matte_is_opaque_away_from_the_key_and_clear_on_it`.

### A1 — audio effects (cx, M)
- Goal: `AudioEffect` trait, `Call::Audio`/`Preroll`, length and finiteness checks, harness support.
- Writes: new `crates/plugin-sdk/src/audio.rs`, `crates/plugin-sdk/src/plugin.rs` (`audio_effect`),
  `crates/plugin-sdk/src/wire.rs` (two `Call` lines, `EffectSpec.audio`), `crates/plugin-host/src/plugin.rs`
  (`process_audio`, `preroll`), `testing.rs`, probe + it tests.
- Depends on: nothing.
- Checks: it tests `a_block_after_preroll_equals_the_same_span_processed_continuously`,
  `wrong_length_or_nan_samples_are_refused`, `preroll_is_clamped_to_the_declared_maximum`.
- Follow: §2.8.

### A1e — audio effects in EffectCraft and an echo plugin (ec, M)
- Goal: the mixer applies plugin audio effects through the registry; new `plugins/echo`.
- Writes: `crates/project/src/layer.rs` (`is_audio_effect` by registry), `crates/effects/src/audio_fx.rs` (dispatch),
  `crates/effects/src/dynamic*` (`audio` field), `crates/plugin/src/effects.rs` (register), new `plugins/echo/**`.
- Depends on: A1.
- Checks: `effectcraft-render` test `a_plugin_echo_delays_an_impulse_by_its_delay` (peak index relation);
  `audio_fx` test `a_plugin_audio_effect_is_skipped_by_the_compositor`.

### B1 — larger project data (cx, S)
- Goal: raise the data caps and keep the API.
- Writes: `crates/plugin-sdk/src/wire.rs` (three consts), `crates/plugin-host/src/data.rs` (take `Arc<[u8]>`).
- Depends on: nothing.
- Checks: `plugin-host` it test `a_16_mib_value_is_stored_and_a_larger_one_is_refused_with_its_size`.

### B1e — shared project data bytes (ec, S)
- Goal: `PluginData` values as `Arc<[u8]>` so edits stop copying them; Tracker stores a 10,000-frame track.
- Writes: `crates/project/src/plugin_data.rs`, `crates/project/src/layer.rs` (field type), `crates/plugin/src/gate.rs`
  (`data`, `set_data`), `plugins/tracker` (one key per track instead of chunking, if it chunks).
- Depends on: B1.
- Checks: `effectcraft-project` test `cloning_a_project_shares_plugin_data_bytes` (`Arc::ptr_eq`);
  `effectcraft-plugin` test `a_large_track_round_trips_through_save_and_load`.

### H1 — more hooks with context (cx, S)
- Goal: `AfterOpen`, `BeforeClose`, `AfterRender` hooks taking `&Invoke`.
- Writes: `crates/plugin-sdk/src/wire.rs` (`HookKind`), `crates/plugin-sdk/src/plugin.rs` (`HookFn`), host dispatch, tests.
- Depends on: I1.
- Checks: it test `a_hook_receives_its_kind_and_path`.

### H1e — hooks in EffectCraft with a read-only document (ec, S)
- Goal: EC calls the new hooks and gives every hook a read-only document host.
- Writes: `crates/plugin/src/hooks.rs`, `crates/engine/src/plugin_hooks.rs`.
- Depends on: H1, D1e.
- Checks: `effectcraft-plugin` test `a_before_export_hook_can_read_the_comp`.

### X1 — importers and exporters (cx, L)
- Goal: `Importer`/`Exporter` traits, calls, source reads limited to the call's path, harness.
- Writes: new `crates/plugin-sdk/src/io.rs`, `crates/plugin-sdk/src/plugin.rs`, `crates/plugin-sdk/src/wire.rs`
  (`Contributions.importers/exporters`, call lines), `crates/plugin-host/src/plugin.rs`, `runtime/gate.rs`, `testing.rs`.
- Depends on: nothing.
- Checks: it tests `an_importer_can_read_only_the_file_it_was_given`, `an_exporter_gets_begin_frames_in_order_and_end`,
  `a_probe_with_zero_size_is_refused`.
- Follow: §2.10.

### X1e — plugin footage and output modules in EffectCraft (ec, L)
- Goal: plugin importers in Import and the media cache; plugin exporters in the render queue; a `plugins/flipbook`
  (a numbered-raw-frame format) proves both.
- Writes: `crates/media/src/*` (plugin footage source), `crates/engine/src/render_queue.rs`, `crates/export/src/*`
  (output module entry), `crates/plugin/src/manage.rs` (register), new `plugins/flipbook/**`.
- Depends on: X1; NEXT §1 item 3 (one export choke point) should land first.
- Checks: `effectcraft-plugin` test `a_flipbook_round_trips_export_then_import_with_equal_pixels`.

### Order and conflicts

1. Parallel now: P1, D1, C1, I1, M1, T1, O1, A1, B1, X1 (all cx). They meet only on single enum lines in `wire.rs`
   (`Call`, `HostCall`, `ParamKind`, `EffectSpec`, `RenderCx`, `Contributions`), on `serve.rs` dispatch arms, and on
   `plugin.rs` builder methods (I1, A1, X1, H1). Land order to keep merges trivial: C1, B1, T1, P1, M1, O1, D1, I1, A1, X1.
2. Then the `ec` halves in the same order; `effects.rs` is shared by P1e, C1e, M1e, O1e, T1e, A1e (separate
   functions); `gate.rs` by D1e, B1e. Run at most two `effects.rs` units at once.
3. Then H1/H1e, S1e (after D-ARCH lands caps2's kit side).

## 4. Open product decisions

1. Interpolated custom data params (plugin-defined in-between values): leave out (proposed) or add a call per key pair.
2. `Choice` replaces `Popup` with no shim: beta projects migrate once in the EC adapter; any outside plugin built on
   the beta SDK must rebuild. Proposed yes.
3. Data caps of 16 MiB per value and 256 MiB per plugin per project in a JSON project file; larger roto or caches
   would want a project folder format, which is an app-wide decision.
4. Whether plugin import/export may be offered for formats EC already handles (a plugin overriding a built-in
   format), or only for new extensions. Proposed: new extensions only, built-in wins.
