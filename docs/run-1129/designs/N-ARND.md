# N-ARND: an effect reads audio while it renders

**Problem.** QW-TESTAUDIO found that the kit refuses `TimeReadsHostCall::Audio` from `Origin::Render`
(`plugin-host/src/runtime/gate.rs`). Only commands and tasks hear audio, so an audio-reactive effect (spectrum,
Pulse-in-render, Form-class) cannot exist. ROADMAP §8.5 sketched this; this page fixes the shape for this run.

**Decisions.**
- **Source: a layer param, never "any layer".** `Read::Audio(ParamRef(p))` (already on the wire, `wire.rs:424`) must name a `ParamKind::Layer` param. `EffectSpec` validation refuses anything else at load: "`reads Audio(p)` needs `p` to be a layer param". The effect's own layer is reached by that param picking it (the layer param's own-layer value, as EffectCraft's Audio Spectrum does). There is no separate "own" read.
- **Request.** `AudioRequest` gains `param: Option<ParamRef>` (`#[serde(default)]`, additive). From a render, `param` must be `Some(p)` with `p` declared, and `layer` must be `None`. Commands keep using `layer`.
- **Bounds (gate):** `duration ≤ 2.0` s; `|start − frame comp time| ≤ 30` s; `rate` in `8_000..=96_000`. Otherwise the call is refused with the limit named. Times are comp seconds, like every motion time.
- **Form.** Samples only (the existing `Samples`). Bands and levels are computed by the plugin; `AudioForm` is a later, additive change.
- **SDK.** `Cx::audio(&self, param: &str, start: f64, duration: f64, rate: u32) -> Result<Samples>`.
- **Cache.** The memo key already hashes `RasterHost::read_key(&read)` for each declared read (API 3 step 4). EffectCraft answers `read_key(Read::Audio(p))` with a hash of the picked layer's audio identity:
  - the layer id, source item id, path and `has_audio`;
  - `start_time`, stretch and in/out;
  - `switches.audio`;
  - the Audio Levels and Time Remap props (keys and expression).

  Muting or retiming the source then changes the key. Frame-cache invalidation already follows, because a layer param's pick is in `Project::heard_layers` through `picked_layers`.

**Kit steps.**
1. **K1 (M)**, crates plugin-sdk, plugin-host:
   - add `AudioRequest.param`, the spec validation, the gate rule and bounds, and `Cx::audio`;
   - in the test host, `Render::audio(impl Fn(&AudioRequest) -> Result<Samples, String>)` beside QW-TESTAUDIO's `TestPlugin::audio`.
   - Tests:
     - `audio_at_is_refused_unless_declared`
     - `a_render_reads_audio_through_its_declared_layer_param`
     - `an_audio_window_past_its_bound_is_refused`
     - `reads_audio_on_a_non_layer_param_is_refused_at_load`
2. **K2 (S)**, plugin-host: the test host's `read_key(Read::Audio(p))` hashes what its audio closure answers for `(p, frame window)`.
   - Test: `a_declared_audio_read_changes_the_cache_key_when_the_audio_changes`.

**EffectCraft step (after REG step 6, which ends the `effects.rs` churn).**
1. **E1 (M)**, crates plugin, render, effects:
   - effects: an `EffectHost::audio_key(layer: u64) -> Option<u64>` trait method;
   - render: `fx_host.rs` implements `audio_key` beside its existing `audio`, which already reads footage audio at a comp time;
   - plugin (`effects.rs`): the render host's `TimeReadsHost::audio` maps `param` to the picked layer id from the effect's params and calls `EffectHost::audio`; `read_key` calls `audio_key`.
   - A probe fixture effect paints its RMS level.
   - Tests:
     - `an_effect_reads_audio_from_the_layer_its_param_picks`
     - `muting_the_source_redraws_an_audio_frame` (the frame and the memo key both change)
   - Gate: effectcraft-plugin, effectcraft-render.

**Not this run:** `AudioForm`, other layers' audio through expressions, and Pulse rendering in-effect (it keeps baking keys).
