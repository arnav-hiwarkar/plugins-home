# D-API3: the API 3 freeze

Source: D-SUITE §2.2, §2.3, K2, K3, K13; ROADMAP §1.4, §1.5; S-SPIKE. Kit `plugins`, EffectCraft `plugins`, 2026-11-29.
S-SPIKE settles the ABI: one `+simd128` module per plugin, wasmi hosts add `simd`, `abi.rs` does not change.

## 1. Wire split
```rust
pub enum Call     { Core(CoreCall), Raster(RasterCall) }      // room: Audio Node Brush Vector Text Widget Function Io
pub enum HostCall { Core(CoreHostCall), Doc(DocHostCall), Raster(RasterHostCall),
                    TimeReads(TimeReadsHostCall), Scene(SceneHostCall) } // room: Audio Infer
pub enum CoreCall   { Describe, Panel{..}, Command{ command: String, invoke: Invoke }, Task{..}, Controls{..},
                      Tool{..}, Migrate{..}, Hook{..} }       // room: Event, Timer
pub enum RasterCall { Layout{ effect, cx: RasterCx }, Render{ effect, cx, frame }, Input{ effect, cx, out },
                      Pass{ effect, cx, kernel, f, u, src, aux, out, spread }, Overlay{ effect, cx },
                      Drag{ effect, cx, key, to, value }, Button{ effect, param, instance, layer } }
pub struct RasterCx { pub params: BTreeMap<String, Value>, pub scale: f64, pub layer_size: [f64; 2],
                      pub offset: [f64; 2], pub size: [u32; 2], pub instance: u64, pub float: bool,
                      pub space: WorkingSpace, pub time: Option<TimeCx> }  // Some iff the app has TimeReads
pub struct TimeCx   { pub time: f64, pub comp_time: f64, pub frame_rate: f64 } // room: shutter, span
```
`RenderCx` fields: `params scale layer_size offset size instance float` to `RasterCx`; `time comp_time frame_rate` to
`TimeCx`; `linear` becomes `RasterCx::space` (§5).

| today | API 3 |
|---|---|
| `Call::Describe Panel Task Controls Tool Migrate Hook` | `Call::Core(CoreCall::same)` |
| `Call::Command{command}` | `Call::Core(CoreCall::Command{command, invoke})` |
| `Call::Layout Render Input Pass Overlay Drag Button` | `Call::Raster(RasterCall::same)`, `cx: RasterCx` |
| `HostCall::Log Notify Command ReadFile WriteFile ListFiles CacheGet CachePut CacheRemove CacheHas Start Task Cancel Progress PickFile UploadImage RemoveImage ClipboardRead ClipboardWrite DataGet DataSet Form ShowPanel ClosePanel CommandState Locale` | `HostCall::Core(CoreHostCall::same)` |
| `HostCall::DocRead DocEdit` | `HostCall::Doc(DocHostCall::Read Edit)` |
| `HostCall::Layer{param, time: None}`, `Masks`, `MaskCoverage`, `Aux` | `HostCall::Raster(Layer{param} Masks MaskCoverage Aux)` |
| `HostCall::Layer{param, time: Some}`, `Source`, `ParamsAt`, `Frame`, `Audio` | `HostCall::TimeReads(LayerAt{param,time} Source ParamsAt Frame Audio)` |
| `HostCall::Scene SceneAt Placement` | `HostCall::Scene(Scene SceneAt Placement)` |

## 2. Host split
No default methods in `CoreHost` or any profile trait. The kit ships `Headless: CoreHost` (refuses windows, clipboard).
```rust
pub trait CoreHost {
    fn access(&self, command: &str, params: &Value) -> Access;
    fn command(&mut self, id: &str, params: Value) -> Answer<Value>;
    fn notify(&mut self, message: &str);
    fn pick_file(&mut self, request: &PickFile) -> Answer<Option<PathBuf>>;
    fn form(&mut self, form: &Form) -> Answer<Option<BTreeMap<String, Value>>>;
    fn command_state(&mut self, command: &str, enabled: bool, checked: Option<bool>) -> Result<(), String>;
    fn panel(&mut self, panel: &str, instance: Option<&str>, open: bool) -> Result<(), String>;
    fn project_closed(&self) -> Option<Arc<AtomicBool>>;  fn cancel(&self) -> Option<Arc<AtomicBool>>;
    fn clipboard(&mut self) -> Result<String, String>;    fn set_clipboard(&mut self, text: &str) -> Result<(), String>;
    fn data(&mut self, plugin: &str, place: Place, key: &str) -> Result<Option<Vec<u8>>, String>;
    fn set_data(&mut self, plugin: &str, place: Place, key: &str, value: Option<Vec<u8>>) -> Result<(), String>;
}
pub trait DocHost { fn read(&mut self, reads: &[DocRead]) -> Result<Vec<DocInfo>, String>;
                    fn edit(&mut self, edit: &DocEdit) -> Result<Vec<DocMade>, String>; }
pub trait RasterHost {
    fn effect(&self) -> &EffectSpec;
    fn layer(&mut self, param: &str) -> Option<Pixels>;                       // current time only
    fn masks(&mut self) -> Vec<MaskPath>;
    fn mask_coverage(&mut self, mask: Option<u32>, rows: Option<[u32; 2]>, size: Option<[u32; 2]>) -> Result<Option<Coverage>, String>;
    fn aux(&mut self, channels: &[Channel], rows: Option<[u32; 2]>, size: Option<[u32; 2]>) -> Result<Option<AuxPlanes>, String>;
    fn read_key(&mut self, read: &Read) -> u64;                               // §4
    fn finish(&mut self, written: &mut [Pixel]);  fn finish_writes(&self) -> bool;
}
pub trait TimeReadsHost {
    fn layer_at(&mut self, param: &str, comp_time: f64) -> Option<Pixels>;
    fn source(&mut self, layer_time: f64) -> Option<Pixels>;
    fn params_at(&mut self, layer_time: f64) -> Option<ParamsAt>;
    fn frame(&mut self, request: &FrameRequest) -> Result<Pixels, String>;
    fn audio(&mut self, request: &AudioRequest) -> Result<Samples, String>;
}
pub trait SceneHost {
    fn scene(&mut self) -> Option<Scene>;  fn scene_at(&mut self, comp_time: f64) -> Option<Scene>;
    fn placement(&mut self, param: &str, comp_time: Option<f64>) -> Option<LayerPlacement>;
}
// Per-call hosts: what the gate is handed. Core calls get CoreCallHost, raster calls get RasterCallHost.
pub trait CoreCallHost: CoreHost { fn doc(&mut self) -> Option<&mut dyn DocHost>; }
pub trait RasterCallHost: CoreHost + RasterHost {
    fn time(&mut self) -> Option<&mut dyn TimeReadsHost>;  fn scene(&mut self) -> Option<&mut dyn SceneHost>; }
// Long-lived adapter. Profiles are accessors; no profile state in statics (the NodeRef table, §7, lives here).
pub trait Offer: Send + Sync { fn offers(&self, read: &Read) -> bool; }
pub trait RasterRegistry: Offer {   // today's EffectRegistry, `type Loaded` dropped
    fn supports(&self, kind: &ParamKind) -> bool; fn register(&self, loaded: &Arc<Loaded>); fn unregister(&self, plugin: &str); }
pub trait AppAdapter: Send + Sync + 'static {
    fn app(&self) -> AppId;
    fn runs_native(&self) -> bool;                                    // unchanged, as are the three data methods
    fn raster(&self) -> Option<&dyn RasterRegistry>;
    fn time_reads(&self) -> Option<&dyn Offer>;
    fn scene(&self) -> Option<&dyn Offer>;  fn doc(&self) -> Option<&dyn Offer>;
}
pub enum AppCap { Raster, TimeReads, Scene, Doc, MaskDetail, /* ROADMAP §1.5 rest, each added with its accessor */ }
pub fn caps(app: &dyn AppAdapter) -> BTreeSet<AppCap>;   // kit fn, not a trait method, so it cannot disagree
```
- `caps`: one cap per `Some` accessor; `MaskDetail` iff `raster()?.offers(&Read::Masks)`.
- Install: `needs(contributions) -> BTreeSet<AppCap>` from effects (Raster), each `Read::profile()`, `document.*`
  permissions (Doc). Missing cap: `plugin needs {cap}, which {app} does not offer; it cannot be installed here`.
  A declared read the profile does not `offers` is refused the same way.
- A per-call host whose `time()`/`scene()` is `None` while the adapter offers it: the call answers `Refused("app error")`.
- No craft-libs in the kit: `WorkingSpace`, `NodeRef`, `Read` are kit types; apps map them.

## 3. Host-call answers (K3)
```rust
pub enum Answer<T> { Now(T), Later(Ticket), Refused(String) }
pub struct Ticket(u64);                                    // per Lifecycle, never static
impl<A: AppAdapter> Lifecycle<A> { pub fn answer(&mut self, ticket: Ticket, reply: Result<serde_json::Value, String>); }
pub(crate) enum Dispatch { Lane, Blocking, Headless }      // how the call entered the gate
pub(crate) enum Instance { Main, Tool, Pooled, Hook }
```
- Only `command`, `pick_file`, `form` return `Answer`. `Later` is honoured only under `Dispatch::Lane` (panel callbacks,
  commands through `Lanes`). Under `Blocking` (`run_blocking`) or `Headless` the gate turns `Later` into
  `Refused("{call} needs a window, and this run has none")`.
- Wasmtime: the lane thread blocks on the ticket. Wasmi: `call_resumable` parks; `answer` places the reply through
  `craft_plugin_alloc` (S-SPIKE Q2) and resumes on a later frame. Plugin stop or project close answers every open
  ticket `Err("cancelled")`.
- `origin()`: `Call::Core(CoreCall::Hook{..}) => (Origin::Interactive, Instance::Hook)`. `Instance::Hook` is its own
  slot, instantiated fresh for each hook call, and never locks `Instance::Main`'s slot.

## 4. Reads
```rust
pub enum Read { OtherFrames, Scene, Aux(Channel), Masks, ParamHistory, Audio(ParamRef),
                Geometry(ParamRef, GeometryKind), File(ParamRef), Persistent, Model(String) }
impl Read { pub fn profile(&self) -> AppCap; }   // OtherFrames ParamHistory Audio: TimeReads; Scene: Scene; Aux Masks: Raster
pub struct EffectSpec { pub reads: BTreeSet<Read>, /* reads_other_frames, reads_scene, reads_param_history, reads_aux removed */ }
pub fn cache_key(spec: &EffectSpec, cx: &RasterCx, host: &mut dyn RasterHost) -> u64;
```
- Builders `.reads_scene()` etc. stay as sugar inserting into `reads`; `.reads_masks()` is new.
- Masks: with `Read::Masks` the plugin gets `masks()`/`mask_coverage()` and the host skips its own masking of that
  effect. Without it `masks()` answers empty, `mask_coverage()` answers `None`, and the host masks after the effect.
- The gate refuses every render-time host call whose `Read` is not declared.
- `cache_key` hashes effect id, version, `cx`, then `host.read_key(r)` for each `r` in `reads` (ordered set). The app
  answers `read_key` from what it already tracks (layer revision, `heard_layers`, mask revision, file digest).

## 5. Colour (K13)
```rust
pub struct WorkingSpace { pub primaries: Primaries, pub transfer: Transfer, pub hdr_white_nits: Option<f32> }
pub enum Primaries { Rec709, P3, Rec2020, AcesCg }
pub enum Transfer  { Linear, Srgb, Pq, Hlg }       // Pq/Hlg: 1.0 = hdr_white_nits
```
- `linear: true` maps to `{Rec709, Linear, None}`, `false` to `{Rec709, Srgb, None}`.
- Colour param values on the wire are always sRGB-encoded Rec.709, straight alpha. The SDK gives
  `cx.space.from_srgb(rgba) -> [f32; 4]`; the host never converts them.

## 6. Params
```rust
pub struct ChoiceItem { pub id: String, pub label: String }
ParamKind::Choice { options: Vec<ChoiceItem>, default: String }   // replaces Popup; saved as Value::Text(id)
ParamKind::Int    { default: i64, min: i64, max: i64 }            // saved as an integral Number, clamped
pub struct Param  { .., pub hidden: bool }                        // saved and rendered, never drawn
```
P1e rule for saved popup indices: a saved `Number(i)` on a `Choice` param loads as `options[i].id` in the plugin's
current order (out of range: `default`, with a warning) and saves by id from then on. A saved id no longer in
`options` loads as `default` with a warning. An author who reorders in the first API 3 build bumps the effect
`version` and remaps in `Migrate`.

## 7. K2: no comp or motion ids in core
```rust
#[serde(transparent)] pub struct NodeRef(pub u64);   // opaque; the adapter maps it, per session, to its own ids
pub struct Invoke       { pub scope: Option<NodeRef>, pub selected: Vec<NodeRef> }       // was { comp, layers, keys }
pub struct AudioRequest { pub layer: Option<String>, pub start: f64, pub duration: f64, pub rate: u32,
                          pub scope: Option<NodeRef> }                                    // was comp: Option<CompId>
pub struct FrameRequest { pub scope: Option<NodeRef>, /* layer time scale ids unchanged */ } // was comp: Option<String>
```
DOC-CORE later replaces `NodeRef` with its own type of the same wire form.

## 8. Version
`manifest::API = 3`. `Manifest::validate` refuses `effective_api() < 3` with `ManifestError::Old(api)`:
`plugin.json asks for api {api}, but this app runs api 3 plugins only; rebuild the plugin with the current kit (craft-ext build) and install it again`

## 9. EffectCraft migration
| old | new |
|---|---|
| `Call::Panel Command Controls Tool Migrate` (panels.rs, viewer.rs, effects.rs; 20 sites) | `Call::Core(CoreCall::..)`; `Command` adds `invoke` |
| `Call::Layout Overlay Drag Button` (effects.rs, viewer.rs; 13 sites) | `Call::Raster(RasterCall::..)` |
| `RenderCx {..}` (effects.rs:107, effects.rs:338 `render_cx`, viewer.rs:28/72, tests/it/trust.rs) | `RasterCx {.., space: working_linear.into(), time: Some(TimeCx{..})}` |
| `impl Host for RenderHost` (effects.rs) | `CoreHost + RasterHost + TimeReadsHost + SceneHost + RasterCallHost` |
| `impl Host for SessionHost` (gate.rs) | `CoreHost + DocHost + CoreCallHost` |
| `impl Host for Remote` (panels.rs) | `CoreHost`; `form`/`pick_file`/`command` answer `Later` on lanes |
| `impl Host for Quiet` (effects.rs), `Asked` (hooks.rs), `NoHost` (tests/it/trust.rs) | kit `Headless` |
| `impl EffectRegistry for Engine` (effects.rs:31) | `RasterRegistry + Offer`, plus `AppAdapter` accessors |
| `spec.reads_scene` / `reads_other_frames` / `reads_param_history` / `reads_aux` | `spec.reads.contains(&Read::..)` |
| saved popup index | Choice id (§6) |
Unchanged: `EffectHost`, `ExprHost`, `StorageHost`, `craft_plugin_ui::Host for AppHost`.

## 10. Tests
- `an_api2_plugin_is_refused_with_rebuild_advice`: api 2 manifest, error text equals §8.
- `a_plugin_needing_a_missing_profile_is_refused_at_install`: `Read::Scene` plugin on an adapter with `scene() = None`.
- `a_declared_read_changes_the_cache_key`: same spec and cx, `read_key(&Read::Masks)` changes, key changes; undeclared read changes nothing.
- `a_reordered_choice_keeps_saved_projects`: save `"hard"`, reorder options, reopen, value is `"hard"`; old index 1 loads as `options[1].id`.
- `a_save_while_a_command_waits_on_a_form_does_not_block`: command parked on `form` `Later`; a `Hook` call finishes before `answer`.
- `a_form_answered_on_a_later_frame_resumes_the_plugin`: `Later(t)`, frames advance, `answer(t, ..)`, command returns the values (wasmtime here, wasmi in `backend_parity`).

## 11. Owner to confirm
1. Data-only bundles at api 2 are refused too (simplest; one rule).
2. `Instance::Hook` instantiates fresh per hook call (no state between saves).
3. Colour params stay sRGB-encoded on the wire; plugins convert with `from_srgb`.
4. `RasterCx::time` is `Some` only for apps with the TimeReads profile.
5. `NodeRef(u64)` until DOC-CORE, valid for one session only.
