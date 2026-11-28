# FilmCraft adoption review

Date: 2026-11-28

Revisions read (read-only, no cargo run, no app launched):
- filmcraft `main` d409bd8a (`fc/`). It pins craft-libs a4db7995 and `craft-fcproj-format` 33fb95c7 (`fc/Cargo.toml:68,90`).
- kit `craft-extensions` `plugins` 8420bd8 (`cx/` = `craft-extensions/crates/`)
- effectcraft `plugins` b4db6c323 (`ec@plugins:`), kit pin df49f49 (`ec@plugins:Cargo.toml:64`)
- craft-libs `main` 4fbe743a6 (`cl/`), read only for `crates/fcproj-format`, `crates/time` and `crates/timeline`
- reference glow `ec@plugins:plugins/lumen-glow`

Clean room: only Craft code was read. FilmCraft's own sources name another editor's products in comments and
ids. This study does not carry those names into any recommendation.

**Short answer**
1. FilmCraft needs no purge and its pixels already match the kit's. Layers are premultiplied linear f32 RGBA on
   the CPU (`fc/crates/render/src/image.rs:1`) and `Rgba32Float` on the GPU (`fc/crates/gpu/src/fx.rs:21`), the
   kit's `FORMAT` (`cx/plugin-wgpu/src/prelude.rs:7-8`). Glow's display-encoded colour params match too.
2. Keep `&'static EffectDef`. Add plugin defs to a second leaked, deduplicated registry, as EffectCraft does
   (`ec@plugins:crates/effects/src/dynamic.rs:178-229`). This leaves about 190 call sites as they are.
3. The registry is not the hard part. At least nine closed id lists decide render, GPU, cost, caching and
   recursion (§2.1). A plugin effect needs one render seam in `filmcraft-render` that all of them ask.
4. The project needs a stable effect instance id, a plugin data bag and a schema bump to v20. The schema table lives
   in craft-libs (`fc/crates/format/src/lib.rs:61`), so this needs a craft-libs fork branch, as SoundCraft does.
5. Start now with FilmCraft host changes and a headless glow proof (load, apply, save, reopen, export from the
   CLI path). Wait for S-ADAPT before writing commands, panels and the manager, or the 1.7k-line `manage.rs` gets
   copied again.

## 1. Where D-SUITE is wrong or incomplete

| D-SUITE claim | What the code says | Evidence |
|---|---|---|
| F1: FilmCraft web build "no" | There is a wasm32 app. It never ran plugins, so desktop-only adoption loses nothing (RULES 2). The adapter must still compile for wasm32 | `fc/apps/filmcraft-web/Cargo.toml:3`; `cx/plugin-host/src/lib.rs:18-21` |
| §3 row 2: profiles core, raster, transition, audio-rt, io, DOC-CORE | FilmCraft already gives effects other frames, other tracks, the layer-to-output matrix and clip timing through `FxEnv`. Those are motion reads. Under R2 FilmCraft cannot offer `motion`, because it has no 3D scene, camera or lights | `fc/crates/render/src/vfx.rs:42-79` |
| §2.3 R2 all-or-nothing | So `motion` should split into time reads (source at time, params at time, layer at time) and a `scene` profile (camera, lights, placement in 3D). Otherwise FilmCraft must refuse every time-aware plugin | as above; `cx/plugin-host/src/host.rs:95-105` |
| §3 row 2: "`EffectDef` registry from `&'static` to dynamic" | Changing the type touches about 190 sites and every built-in constructor. Leak-on-register keeps the type and is already EffectCraft's design | §4.2 |
| §3 row 2 app changes list | It misses the instance id, the render seam with nine id lists, layer margins, the craft-libs schema bump and the missing-plugin row in Effect Controls | §2, §5 |
| §3 row 2 `export::Format::Plugin` | `Format` is `Copy`, `Hash` and serialised by name. Encoder factories are bare `fn` pointers keyed by `Format`, so they cannot capture a plugin | `fc/crates/export/src/format.rs:8-9`, `fc/crates/export/src/registry.rs:24,99` |
| §2.5 `PanelSlots`, "one variant `Plugin(SlotId)`" | `PanelKind` is `Copy` and is saved in `workspaces.json`. The slot must be a `Copy` index that serialises as the string id `plugin.<owner>.<id>` | `fc/crates/ui-egui/src/dock.rs:15-16,170-200` |
| §3 row 2 estimate 2.5-3k | EffectCraft's app-side plugin code is about 7.8k non-test lines, not 4.6k. The crate is 4,644 lines and about 3,200 more sit in its engine, effects, gpu, project and ui-egui crates. FilmCraft reaches 2.5-3k only if S-ADAPT takes the manager, gate and panels. It also needs about 1.1k lines of host changes in its own crates | `wc -l` over `ec@plugins:crates/plugin/src` and the files listed in §6.1 |
| F7: `audio-dsp/src/lib.rs:123` is stateful | Confirmed. FilmCraft audio is soft real time. A play-ahead thread mixes 1024-frame blocks 200 ms ahead. Clip effects update params every 256 samples and mixer inserts every 64. Chains are pull-based and restart with pre-roll on a seek | `fc/crates/ui-egui/src/play_ahead.rs:1-22`, `fc/crates/render/src/audio_fx.rs:330,357-389`, `fc/crates/render/src/mixer.rs:62` |
| §2.8: kit CI builds against egui `b977090` and `932a73b` | FilmCraft pins a third egui fork revision, `f5025284` | `fc/Cargo.toml:161-170` |
| NEXT-WORK: "an unchanged EffectCraft glow binary" | After S-WIRE, today's API 2 glow is refused (`an_api2_plugin_is_refused_with_rebuild_advice`, D-SUITE §5). "Unchanged" can only mean the same digest EffectCraft ships at the kit pin FilmCraft uses | D-SUITE §5 S-WIRE row |
| F1 "empty Plugins settings page" | Confirmed. It holds one real preference, `plugins.developerMode`, and a fixed note | `fc/crates/engine/src/settings/schema.rs:542-549`, `fc/crates/engine/src/settings/prefs.rs:427-429`, `fc/crates/ui-egui/src/menus.rs:186` |
| F1 "none (`engine/src/prfpset.rs:8`)" | Confirmed. The only dynamic loading is hardware codecs | `fc/crates/engine/src/prfpset.rs:8`, `fc/crates/platform/Cargo.toml` (libloading) |

## 2. Traces

### 2.1 Clip video effects

**Definitions.** `EffectDef` has `&'static str` id, name, category and param ids (`fc/crates/project/src/effect.rs:70-86`).
`ParamDef` and `ParamKind::Choice(&'static [&'static str])` are static too (`effect.rs:31-67`). The table is built
once into a `OnceLock<Vec<EffectDef>>` (`effect.rs:886-889`). Lookup is a linear scan (`effect.rs:891-893`).
`EffectInstance::def()` returns `Option<&'static EffectDef>` (`effect.rs:124-126`). The file header says the
Effects panel tree, the Effect Controls rows and the MCP schema are all generated from `EffectDef` (`effect.rs:1-5`).

**Selection and apply.**

| Step | Where | What a plugin def must pass |
|---|---|---|
| Effects panel lists defs | `fc/crates/ui-egui/src/panels/effects.rs:44` | `effect_defs()` must include plugin defs |
| Double-click or drop runs `effects.apply` | `effects.rs:171` | none |
| `effects.apply` resolves the name | `fc/crates/engine/src/commands.rs:434-450,3725-3727` | `find_effect`, alias table, `effect_defs()` |
| Kind decides target (video, audio, transition) | `commands.rs:3731-3745` | `EffectDef.kind` |
| Instance made from def and pushed at stack end, one undo step | `commands.rs:3758-3784` (`edit_sequence`, `def.instance()`, `i.effects.push`) | `EffectDef::instance` (`effect.rs:91-102`) |
| `effects.setParam` checks kind, range, animatable, then keys or sets | `commands.rs:3826-3925` | `e.def()` for every check; merge key makes a drag one step (`:3843-3851`) |

Effects are addressed by stack index or by effect id string (`commands.rs:3855-3860`). There is no instance id.

**Parameters and keyframes.** `EffectInstance.params: BTreeMap<String, Param>` (`effect.rs:105-108`). `Param` is a
value plus sorted `Keyframe`s (`fc/crates/project/src/keyframe.rs:168-175`). Keyframe times are clip-relative ticks
with per-key interpolation and influence (`keyframe.rs:143-155`). `ParamValue` has Float, Vec2 (NaN means auto),
Color, Bool, Choice(u32), Text, Curve and Path (`keyframe.rs:11-27`). Effects read values at the media tick
`item.effect_time_at(t)` (`fc/crates/project/src/track.rs:202-208`).

**CPU render.** `item_layer_ex` decodes the source at the decimation playback needs, builds `FxCtx`, then runs
every non-intrinsic effect in order through `mask::apply_effect` (`fc/crates/render/src/lib.rs:548-628`).
`mask::apply_effect` runs the effect and mixes by mask coverage (`fc/crates/render/src/mask.rs:188-200`).
`effects::apply` tries `vfx::apply`, then the GPU-mirrored `FxOp`, then a `match` on the id. Unknown ids are a
no-op (`fc/crates/render/src/effects.rs:115-130`). After effects the layer is placed by Motion and blended
(`lib.rs:629-632`).

| Render property | Value | Evidence |
|---|---|---|
| Pixel format | premultiplied linear-light RGBA f32, row-major, no offset | `image.rs:1-11` |
| Layer size | the decoded source picture, before Motion. Effects run in place and cannot grow it | `lib.rs:603-606`, `effects.rs:118` |
| Spatial params | authored in full-resolution clip pixels, scaled by `px_scale` (capped at 16) | `effects.rs:3-6,20-24`, `lib.rs:62,606` |
| Colour | sequence working space. HDR (PQ, HLG) and wide-gamut sequences render the whole frame on the CPU | `effects.rs:37-38`, `fc/crates/render/src/plan.rs:310-317` |
| Colour params | stored display-encoded, decoded to linear by the effect | `fc/crates/render/src/transitions.rs:125-131` |
| Bit depth | always f32 on CPU; GPU working textures `Rgba32Float` | `image.rs:1`, `gpu/src/fx.rs:8,21` |
| Tiling | none; whole layer. Only plain media may answer with a region | `lib.rs:540-547,586-601` |
| Threading | rayon inside effects; a frame-worker pool runs frames in parallel | `effects.rs:12`, `fc/crates/ui-egui/src/frames.rs:1-8,629` |
| Cancellation | thread-local flag from `craft-media-source`, polled per effect | `fc/crates/media/src/cancel.rs:1-26`, `lib.rs:623-625` |
| Other frames and tracks | `FxEnv::frame(dt, upto)`, `source_frame`, `track(index)`, `layer_to_output`, clip timing | `vfx.rs:42-79,104-131` |

**GPU render.** `plan_frame` puts a media clip on the GPU only when every enabled effect is unmasked and its id is
in `GPU_EFFECTS` (`plan.rs:254-275`, `fc/crates/render/src/gpufx.rs:225`). Anything else renders that layer on the
CPU and hands it over as an image, so the GPU path is always exact (`plan.rs:1-17`). The GPU stage runs `FxOp`
compute passes on pooled `Rgba32Float` textures (`gpu/src/fx.rs:1-21`). Export uses the same planner through a
registered `FrameRenderer` and falls back to the CPU per frame (`fc/crates/export/src/registry.rs:111-140`,
`fc/crates/export/src/pipeline.rs:280-330`).

**Preview playback.** Frames are cached by `(target, frame, scale, revision, draft)` (`frames.rs:59-70`). Any edit
bumps `Session.revision` (`fc/crates/engine/src/lib.rs:1259-1262`), so a param change invalidates every cached
frame. While playing, the monitor may show frames up to 64 revisions old (`frames.rs:497-504`). Render previews are
named by a content hash of the clip's serde JSON, made relative to the segment start
(`fc/crates/render/src/preview.rs:10-21,305-318`). Playback drops frames evenly when the render cost exceeds the
workers (`frames.rs:513-530`).

**Every place a plugin effect must flow through.** These take `&'static EffectDef` or match on an id:

| # | Place | Today | Needed |
|---|---|---|---|
| 1 | `effects::apply` (`effects.rs:118-130`) | id `match`, unknown no-op | ask the render seam first |
| 2 | `item_layer_ex` filter (`lib.rs:622`), adjustment layers (`lib.rs:363`), `FxEnv::frame` (`vfx.rs:126`) | skip effects with no def | none once the def exists |
| 3 | `gpu_chain`, `adjustment_ops` (`plan.rs:263-269,354-358`) | `GPU_EFFECTS.contains(id)` | seam says whether a GPU program exists |
| 4 | `is_temporal` (`vfx.rs:100-102`) | closed list guards recursion in `FxEnv::frame` | true for `reads_other_frames` |
| 5 | `prints_time` (`preview.rs:299-301`) | only `timecode` hashes absolute time | true for `time_dependent` plugins that read sequence time |
| 6 | `effect_cost_ms` (`preview.rs:391-435`) | id tiers, 20 ms default | plugin cost (measured or declared) |
| 7 | `hash_item` (`preview.rs:305-318`) | hashes JSON only | add the plugin's code revision |
| 8 | `FrameKey.revision` (`frames.rs:64`) | project revision only | bump on plugin register and unregister |
| 9 | Effect Controls rows (`fc/crates/ui-egui/src/panels/effect_controls.rs:293,1079`), automation lanes (`fc/crates/ui-egui/src/panels/timeline_automation.rs:40`) | skip def-less effects | a missing-plugin row |
| 10 | Preset files (`fc/crates/engine/src/presets.rs:560-562`) | refuse the whole file if one effect has no def | skip and report, as `.prfpset` import does (`prfpset.rs:17-19`) |
| 11 | Interchange names (`fc/crates/interchange/src/common.rs:756`, `fcpxml.rs:1215`) | def name or raw id | plugin display name |

### 2.2 Transitions

| Step | Where | Notes |
|---|---|---|
| Defs | `fc/crates/project/src/vtransition.rs:110-160` | `EffectKind::VideoTransition` in the same registry |
| Lookup by name | `vtransition.rs:396-399` (`find_transition`) | scans `effect_defs()` |
| Apply | `commands.rs:3731-3734` routes to `apply_transition` (`commands.rs:5199-5208`) | one `edit_sequence` step |
| Edit span, params, reverse | `commands.rs:5150-5196`, `fc/crates/edit/src/transitions.rs:60-200` | merge key per transition |
| Model | `Transition { id, effect: EffectInstance, start, duration, from, to, align, reverse }` (`track.rs:265-279`) | one side may be `None` |
| Progress | `(t - start) / duration`, clamped (`track.rs:287-292`) | f64 from integer ticks |
| Handles | not checked; a transition covers at most the two clips it joins | `edit/src/transitions.rs:11-13` |
| Inputs | A and B are each clip's placed, output-sized layer with opacity, or transparent when absent | `lib.rs:247-272` |
| Reverse | swaps A and B and plays `1 - p` | `lib.rs:273-277` |
| Render | `transitions::apply_scaled` returns A at `p <= 0`, B at `p >= 1`, else dispatches by id; unknown ids cross-fade | `transitions.rs:49-72` |
| Params | read at `Tick::ZERO`; transitions are not keyframed | `transitions.rs:105-109` |
| GPU | only dissolves, dips and Push are composited; any other transition sends the whole frame to the CPU | `plan.rs:247-249,366-373` |
| Persistence | the `Transition` serialises with its `EffectInstance` | `track.rs:264-266` |

The D-AE transition role (D-AE §2.5) fits this directly. The adapter renders the plugin on A with `completion =
p * 100`, and answers `Host::layer("incoming")` with B. The 0 % skip already happens in `apply_scaled`.

### 2.3 Audio effects

| Piece | Where | Shape |
|---|---|---|
| DSP trait | `fc/crates/audio-dsp/src/lib.rs:118-158` | `AudioEffect: Send`, `&'static` id and param specs, `set_param`, `reset`, `process(&mut self, &mut [&mut [f32]])`, `latency`. No allocation after construction (`lib.rs:14-18`) |
| DSP registry | `fc/crates/audio-dsp/src/effects.rs:152,162` | `effects()`, `create_effect(id, rate, channels)` |
| Project to DSP map | `fc/crates/render/src/audio_fx.rs:17-31` | `Mapping { dsp: &'static str, preroll: fn, apply: fn }`, closed `match` |
| Clip chains | `audio_fx.rs:330-399` | pull-based; cached by next sample; fresh chain gets pre-roll; params on an absolute 256-sample grid; up to 4 chains per key, 256 keys |
| Mixer | `fc/crates/render/src/mixer.rs:1-40,62` | inserts pre or post fader, latency compensated, 64-sample param grid, 2 or 6 channels |
| Insert picker | `fc/crates/ui-egui/src/panels/mixer.rs:201-207` | `effect_defs()` filtered by `audio_fx::supported(id)` |
| Playback | `fc/crates/ui-egui/src/play_ahead.rs:1-24`, `fc/crates/ui-egui/src/audio.rs:31-60` | mixing thread 200 ms ahead in 1024-frame blocks; the device callback only copies. The web build mixes in the callback |
| Export | `fc/crates/export/src/audio_out.rs:1-14,231-240` | same mixer, offline, loudness passes re-pull the range |

So FilmCraft audio is one code path for playback, export and waveforms. A plugin audio effect must be stateful,
block-invariant, resettable, report latency and pre-roll, and tolerate many live instances.

### 2.4 Project edits and undo

| Piece | Where | Notes |
|---|---|---|
| Command table | `fc/crates/engine/src/commands.rs:22-41,91-104` | static `CommandSpec { id, label, menu, shortcut, params, enabled, run: fn, journal, named }` in a `OnceLock` |
| Size | `commands.rs:1613` and modules | about 270 rows found by grep (inferred count) |
| Dispatcher | `fc/crates/engine/src/lib.rs:851-900` | `Session::execute(id, params)`, enablement check, panic caught into an error |
| Undo | `lib.rs:1040-1058` (`edit`), `1061-1079` (`edit_merged`), `1082-1120` (`edit_group`) | snapshot of `Arc<Project>`; `edit_group(label, FnOnce(&mut Session))` makes one step and rolls back on error or panic |
| Sequence edits | `lib.rs:1152-1175` | `edit_sequence(_as)` with an `EditCtx` that owns `next_id` (`fc/crates/edit/src/lib.rs:56-57`) |
| Edits-document flag | none. `journal` means "record for replay"; undo comes from calling `edit*` inside `run` | `commands.rs:34-35` |
| Automation | MCP server over `Session::execute` (`fc/crates/automation/src/lib.rs:1-9`); JSON-lines control channel (`fc/crates/ui-egui/src/control.rs:1-22`) | both list and run the same ids |

A plugin command enters through one `plugin.run { plugin, command, invoke }` row (D-SUITE §2.5 `CommandBridge`). A
plugin batch is one `edit_group`. A handle drag is `effects.setParam` with `merge: true`. The gate needs a
FilmCraft `AccessTable`, because no flag says which commands edit the document.

### 2.5 Persistence

| Piece | Where | Notes |
|---|---|---|
| File | `fc/crates/format/src/lib.rs:1-17` | JSON envelope `{format, schema_version, generator, project}`; atomic save |
| Schema table | `fc/crates/format/src/lib.rs:61` re-exports `craft_fcproj_format`; `cl/crates/fcproj-format/src/lib.rs:22,134-139` | version 19 (`format/src/lib.rs:223`); newer files refused `TooNew` |
| Bump habit | `format/src/lib.rs:19-49` | new optional fields get a no-op version step so older builds refuse instead of dropping data |
| Unknown effect id | loads as is. Render skips it, Effect Controls hides it, save writes it back | `effects.rs:115-116`, `lib.rs:622`, `effect_controls.rs:293` |
| Def-less hidden state | Remix stores its state in an effect with no def on purpose | `fc/crates/render/src/remix.rs:26,197` |
| Id precedent | graphic layers got a `uid` repaired at load without a schema step | `format/src/lib.rs:122-124`, `fc/crates/project/src/graphic.rs:46-70` |
| Id allocator | `Project::alloc_id` from `next_id` | `fc/crates/project/src/lib.rs:159-163` |
| Project fields | optional maps with `skip_serializing_if` | `lib.rs:91-127` |

There is no plugin data field and no instance id today.

### 2.6 UI registration

| Surface | Where | Shape | Plugin entry |
|---|---|---|---|
| Panels | `fc/crates/ui-egui/src/dock.rs:15-46`, draw `fc/crates/ui-egui/src/panels.rs:140-175` | closed `Copy` enum, `ALL: [_; 29]`, saved in `workspaces.json` | `PanelKind::Plugin(SlotId)` |
| Tools | `fc/crates/ui-egui/src/state.rs:9-50` | closed `Copy` enum, `ALL: [_; 17]`, `label() -> &'static str` | `Tool::Plugin(SlotId)` |
| Menus | `fc/crates/ui-egui/src/menus.rs:1171-1200` | built at run time as `Vec<MenuItem>` from engine and UI tables | append plugin rows |
| Keymap | `fc/crates/engine/src/shortcuts.rs:397-412`, `menus.rs:1372-1380` | `CommandInfo` holds owned `String`s | append plugin rows |
| Palette | none found | - | Effects panel search is the nearest |
| Settings | `fc/crates/engine/src/settings/schema.rs:542-549` | static `Category` rows | replace the note with the kit manager |
| Theme | `fc/crates/ui-egui/src/theme.rs:1-30` | `Tokens`; `craft-theme` is a dependency (`fc/Cargo.toml:102`) | `ThemeSource` bridge |
| Effect Controls | `effect_controls.rs:285-300` | rows from `def.params` by `ParamKind` | free for supported kinds |
| On-monitor handles | `fc/crates/ui-egui/src/panels/transform_handles.rs:198,215` | `&'static EffectDef` | viewer overlays later |

### 2.7 Time

FilmCraft time is integer `Tick`s at 254,016,000,000 per second (`fc/crates/time/src/lib.rs:4-6`,
`cl/crates/time/src/lib.rs:24`).

| Kit field or read | FilmCraft source | Mapping |
|---|---|---|
| `RenderCx.time` (layer seconds) | `FxCtx.t`, the media tick (`effects.rs:18-19`) | `mt.seconds()`; keys are evaluated there |
| `RenderCx.comp_time` | `ItemEnv.t`, sequence tick (`vfx.rs:82-95`) | `t.seconds()`; reading it makes the effect `prints_time` |
| `RenderCx.frame_rate` | `FxCtx.frame_rate` (`effects.rs:35-36`) | direct |
| `RenderCx.scale` | `FxCtx.px_scale` | direct |
| `Host::source(layer_time)` | `FxEnv::frame(dt, upto)` | `dt = layer_time - now`; yes |
| `Host::params_at(layer_time)` | `Param::value_at(tick)` (`keyframe.rs:251`) | yes |
| `Host::layer(param, comp_time)` | `FxEnv::track(index)` | current time only; other times are a gap |
| `Host::scene`, `scene_at`, `placement` | none | refuse; no camera in an editor |
| `Host::masks`, `mask_coverage` | `EffectInstance.masks`, `mask::effect_coverage` | yes, but see gap G8 |
| `Host::frame` (tasks) | `render_sequence(t)` (`lib.rs:116`) | yes |
| `Host::audio` (tasks) | `mix_sequence` (`fc/crates/render/src/audio.rs:35`) | yes |

Seconds to ticks is a rounding step. Ticks to seconds is exact enough at this scale (about 9.8 hours of ticks fit
in 53 bits, **inferred** from the tick rate). DOC-CORE keys must use `TimeBase::Ticks { per_second: 254016000000 }`.

## 3. Capabilities

FilmCraft has no plugin system, so no proof gates a deletion. The proof column is the check that the new capability
works before it is called done (RULES 21).

| Capability | Code path | Author gets | Kit contract | Adapter work | Proof |
|---|---|---|---|---|---|
| Clip video effect (CPU) | `effects.rs:118`, `lib.rs:622` | effect on any video clip, adjustment layer, nested sequence | `cx/plugin-host/src/app.rs:13-40` `EffectRegistry`; raster | registry, `ParamValues`, render host | `glow_on_a_clip_matches_the_stored_frame` |
| Keyframed params | `keyframe.rs:168-360` | every FilmCraft interpolation | `ParamValues` | value mapping | `a_keyed_plugin_param_renders_the_value_at_the_frame` |
| Masked effect | `mask.rs:188-200` | host-side mask limiting for free | none needed | none | `a_masked_plugin_effect_changes_only_inside_the_mask` |
| GPU effect | `plan.rs:254-275`, `gpu/src/fx.rs` | plugin GPU plan in the GPU stage | `cx/plugin-wgpu/src/lib.rs:41-63` `Recorder` | `FxOp` seam, `Recorder` over the fx pool | `plugin_gpu_layer_matches_the_cpu_oracle` |
| Other frames, other tracks | `vfx.rs:42-79` | time-aware effects | D-SUITE `motion`, split (§1) | `FxEnv` bridge | `a_plugin_reading_the_previous_frame_sees_it` |
| Transition | `lib.rs:247-277` | A/B + progress, reverse | missing (ROADMAP T1, T1e) | role mapping | unchanged wipe, `a_plugin_wipe_at_half_shows_both_clips` |
| Clip audio effect | `audio_fx.rs:357` | effect on audio clips | missing (S-AUDIO) | `AudioEffect` bridge | `a_plugin_gain_is_block_invariant` |
| Mixer insert | `mixer.rs:1-40`, `panels/mixer.rs:202` | insert slot | missing (S-AUDIO) | same bridge | `a_plugin_insert_is_latency_compensated` |
| Commands | `commands.rs:22-41`, `lib.rs:851` | menus, keys, MCP | `cx/plugin-host/src/host.rs:65-71`; D-SUITE `CommandBridge`, `AccessTable` | `plugin.run` row, access table, census | `a_plugin_batch_is_one_undo_step`, `refused_commands_are_refused_for_plugins` |
| Plugin data | none | data on project and clips | `cx/plugin-host/src/data.rs:1-67`, `host.rs:158-165` | `Project.plugin_data`, clip data | `plugin_data_survives_save_load_duplicate_undo` |
| Panels, tools | `dock.rs:15`, `state.rs:10` | docked panels, timeline or monitor tools | D-SUITE `PanelSlots`, `ToolSlots` | two enum variants | windowed check |
| Exporter | `export/src/format.rs:9` | output format | D-AE X1; `io` | export target | `a_plugin_exporter_writes_the_range` |
| Timeline document edits | `commands.rs` | read and edit clips, tracks, transitions | D-SUITE DOC-CORE `timeline` | schema table | `a_doc_edit_is_one_undo_step` (conformance) |
| Settings page | `settings/schema.rs:542` | install, approve, update | kit manager | wire the page | windowed check |

## 4. Host changes in FilmCraft

### 4.1 Summary

| Change | Where | Lines (estimate) |
|---|---|---|
| Plugin def registry beside the built-ins | `fc/crates/project/src/effect.rs:886-899` and 17 `effect_defs()` call sites | 150 |
| Render seam `filmcraft_render::extern_fx` (CPU, GPU program, temporal, prints time, cost, revision) | new module; hooks at the 11 places in §2.1 | 250 |
| Transition seam | `transitions.rs:62-71`, `plan.rs:247-249,366-373`, `preview.rs:515-518` | 60 |
| Audio seam | `audio_fx.rs:31`, `mixer.rs:57` | 120 |
| Layer margin (effects may grow the layer) | `lib.rs:603-628`, `image.rs` | 120 |
| `EffectInstance.uid`, `state` version | `effect.rs:105-121`; mint in `commands.rs:3758-3773`; repair on load and paste as `graphic.rs:46` | 80 |
| `Project.plugin_data`, `Project.plugins` (uses), `TrackItem.plugin_data` | `fc/crates/project/src/lib.rs:91-127`, `track.rs:64` | 60 |
| Schema v20 no-op step | craft-libs fork `crates/fcproj-format`, `fc/crates/format/src/lib.rs:19-49` | 30 |
| Missing-plugin row, preset skip | `effect_controls.rs:293,1079`, `presets.rs:560` | 100 |
| `PanelKind::Plugin`, `Tool::Plugin` | `dock.rs:15`, `panels.rs:140`, `state.rs:10-50`, tools panel | 120 |
| Export target for plugin exporters | `export/src/registry.rs`, `format.rs` | 80 (later) |
| **Total** | | **about 1.1k** |

### 4.2 Turning the `EffectDef` registry dynamic

Non-test call sites found by grep are 109 calls of `find_effect`, `find_effect_by_name` or `find_transition`; 78 of
`.def()`; 17 of `effect_defs()`; 8 signatures naming `&'static EffectDef` (`commands.rs:434`,
`vtransition.rs:396`, `effect.rs:124,891,896`, `transform_handles.rs:198,215`, `panels/mixer.rs:202`). Built-in
constructors use `&'static str` helpers throughout (`effect.rs:174-236`).

| Option | What changes | Cost | Risk |
|---|---|---|---|
| A. Leak on register, keep `&'static EffectDef` | plugin defs leaked once per distinct spec into `RwLock<Vec<&'static EffectDef>>`; `find_effect` scans built-ins then plugins; `effect_defs()` returns `Vec<&'static EffectDef>` | ~150 lines, 17 call sites | leaked bytes per spec version (KB); a removed plugin's def stays in memory but leaves lookup |
| B. `Arc<EffectDef>` with owned strings | every `def()` caller, every `d.name` borrow used as `&'static str` (`commands.rs:5170,5206`, `clips.rs:356`, ...), every built-in helper | all ~190 sites plus ~400 built-in rows | large diff on the most edited upstream file; every upstream merge conflicts (RULES 8) |
| C. Id-indexed table (`EffectDefId(u32)` in the instance) | serde of `EffectInstance` or a side cache | instance format changes; still needs a lifetime story | worst of both |

**Pick A.** It is EffectCraft's design (`ec@plugins:crates/effects/src/dynamic.rs:178-229`), with the dedupe
(`declares`, `:184-194`) so reloading an unchanged plugin leaks nothing. A `&'static` def that a frame worker holds
stays valid after unregister, so no render can outlive its def. Add EffectCraft's `GENERATION` counter
(`dynamic.rs:168-172`) and fold it into `FrameKey.revision` and the preview hash.

Plugin effect ids use the kit's unversioned saved form `plugin/item`
(`cx/plugin-sdk/src/saved.rs:47-79`), for example `org.craftkit.lumen-glow/glow`. Built-in ids never contain `/`,
so a plugin reference is never confused with a built-in or with Remix's hidden state. Leaving the version out
keeps `effects.setParam {"effect": id}` stable across plugin updates. The version goes in `Project.plugins`, as
EffectCraft's `PluginUse` does (`ec@plugins:crates/engine/src/plugin_refs.rs:22-41`).

### 4.3 The render seam

`filmcraft-render` must not depend on the adapter. So it owns a small registry of trait objects that the adapter
fills:

```rust
pub trait ExternEffect: Send + Sync {
    fn apply(&self, img: &mut Image, e: &EffectInstance, cx: &FxCtx) -> Grown;
    fn gpu(&self, e: &EffectInstance, cx: &FxCtx, size: (u32, u32)) -> Option<Arc<dyn ExternGpu>>;
    fn reads_other_frames(&self) -> bool;
    fn prints_time(&self) -> bool;
    fn cost_ms(&self) -> f64;
    fn revision(&self) -> u64;
}
```

Each closed list in §2.1 rows 3 to 8 asks this first. `Grown` carries a margin so glow's halo is not clipped (gap
G1). `FxOp` derives `PartialEq` and `Debug` for plan caching (`plan.rs:55-66`), so the GPU variant holds an `Arc`
compared by pointer plus revision. That is a choice to confirm against the plan cache (`frames.rs:396-433`).

## 5. Format behaviour

**What a plugin instance saves.**

```json
{ "effect": "org.craftkit.lumen-glow/glow", "enabled": true, "uid": 4211, "state": 1,
  "params": { "Glow/radius": { "value": { "Float": 120.0 }, "keyframes": [ ... ] },
              "Output/blend": { "value": { "Choice": 0 } } },
  "masks": [ ... ] }
```

- Param ids keep the SDK's group prefix (`cx/plugin-sdk/src/wire.rs:403-408`). The adapter splits it into
  `ParamDef.group`.
- `uid` comes from `Project::alloc_id` through `EditCtx.next_id`. Load and paste repair duplicates with the
  graphic-layer pattern (`graphic.rs:46-70`). It feeds `RenderCx.instance` (`cx/plugin-sdk/src/wire.rs:735`) and
  `Place::Layer`-style data keys.
- `state` is `EffectSpec::version`. On open with an older one the adapter sends `Call::Migrate`. A newer one is
  kept and reported (`cx/plugin-host/ADAPTING.md`, "Optional by kind of plugin").
- `Project.plugins: [{id, version, name}]` names what the file used, so a missing plugin can be named.
- `Project.plugin_data` and `TrackItem.plugin_data` hold kit `Data` per plugin id, base64 in JSON as EffectCraft
  does (`ec@plugins:crates/project/src/plugin_data.rs:1-26`), with the kit limits (`cx/plugin-sdk/src/wire.rs:1614-1617`).

**Schema.** Bump to v20 with a no-op step, as v3 to v17 did (`format/src/lib.rs:19-49`). A v19 build then refuses
the file instead of silently dropping `uid`, `state` and data on save. The step lives in `craft-fcproj-format`
(`cl/crates/fcproj-format/src/lib.rs:22`), so it needs our craft-libs fork branch and a FilmCraft pin to it.

**Choices.** ROADMAP P1 makes API 3 save choices by id. FilmCraft stores `Choice(u32)`
(`keyframe.rs:21`). Add a `ParamValue` variant that holds the option id in the same v20 step. Built-ins keep
`Choice(u32)`. Decide this before stage S4, or glow's two popups get migrated twice.

**Round trip.** Load, save, load must give an equal `Project`. Unknown fields inside a plugin instance are not
possible, because the instance is FilmCraft's own type.

**Missing plugin.**
- **Keep** the whole `EffectInstance` (params with every keyframe, masks, enabled, uid, state), its `plugin_data`,
  and its `Project.plugins` entry.
- **Render** passes through. This already happens (`lib.rs:622` skips def-less effects).
- **Show** one Effect Controls row "Missing plugin: <name> <version>" with Remove and Enable, and no param rows.
  Today the effect is invisible (`effect_controls.rs:293`). This matches the kit's `MissingPolicy::PassThrough`
  (`cx/plugin-sdk/src/saved.rs:26-41`).
- **Edit**. Refuse `effects.setParam` on a missing effect with a message naming the plugin. Allow remove, toggle and
  reorder.
- **Return**. When the plugin is installed again the same instance renders with the same values.
- **Presets**. A preset file with a missing plugin effect loads its other presets and reports the missing one
  (fix `presets.rs:560-562`).

## 6. Adapter design

### 6.1 What EffectCraft's adapter does today

| EffectCraft file | Lines | Does |
|---|---|---|
| `ec@plugins:crates/plugin/src/manage.rs` | 1,692 | install, approve, reload, menus, task pump |
| `crates/plugin/src/panels.rs` | 1,117 | worker queues, request identity, panel `Host` |
| `crates/plugin/src/effects.rs` | 742 | `EffectRegistry`, `ParamValues`, render host, margins, migrate (`:37-90,152-183,336-351,539-600`) |
| `crates/plugin/src/gate.rs` + `census.tsv` | 529 + 463 | command gate and its census |
| `crates/plugin/src/{viewer,data_only,presets,forms,locale,hooks,lib}.rs` | 564 | overlays, data, presets, forms |
| `crates/ui-egui/src/panels/plugin_view.rs` | 1,041 | UI `Host`, theme |
| `crates/gpu/src/{fx_plugin,plugin_draw}.rs` | 739 | GPU program execution |
| `crates/effects/src/dynamic.rs` | 265 | the leaked registry |
| `crates/engine/src/{cmd/plugin,plugin_hooks,plugin_refs,plugin_presets}.rs` | 409 | script refusal, hooks, saved uses |
| `crates/ui-egui/src/{panels/plugin_tools,panels/plugin_store,menus/plugin_commands,panels/effect_controls/plugin_overlay}.rs` | 725 | tools, store, menus, overlays |
| `crates/project/src/plugin_data.rs` | 26 | data bag serde |

### 6.2 The FilmCraft adapter crate `filmcraft-plugin`

| Module | Bridges | Kit traits | From the adapter kit (S-ADAPT) | FilmCraft-only lines |
|---|---|---|---|---|
| `lib.rs`, `start.rs` | startup in app and CLI (`fc/apps/filmcraft/src/main.rs:783`, `fc/apps/filmcraft-cli/src/main.rs:294`), safe mode, recover | lifecycle | install, approve, recover, safe mode | 120 |
| `defs.rs` | kit `EffectSpec` to leaked `EffectDef`; `supports` refuses Point3, Layer, Mask, Gradient, Curve, Custom, Button at first | `EffectRegistry` (`cx/plugin-host/src/app.rs:13`) | - | 250 |
| `values.rs` | `ParamValue` to wire and back; points NaN = auto; percent; colour unchanged | `ParamValues` (`app.rs:5`) | - | 180 |
| `render.rs` | `ExternEffect` over `Plugin::render` and `run_passes`; `FxCtx` to `RenderCx`; margins | raster host | - | 350 |
| `env.rs` | `FxEnv` to `source`, `params_at`, `layer`, `masks`, `mask_coverage`; cancel bridge | raster, motion-time | - | 200 |
| `gpu.rs` | `Recorder` over FilmCraft's fx texture pool | `cx/plugin-wgpu` `Recorder` | - | 250 |
| `transition.rs` | role to `EffectKind::VideoTransition`; A, B, completion | transition role (T1) | - | 150 |
| `audio.rs` | `AudioEffect` over audio-rt | audio-rt (S-AUDIO) | - | 250 |
| `commands.rs` | `plugin.run` row, menu and keymap rows, MCP listing | `CoreHost` | `CommandBridge`, `UndoGroup` | 150 |
| `access.rs` + census | FilmCraft command families to access classes | `Host::access` | `AccessTable` | 200 + data |
| `data.rs` | project and clip data, uses list | `Host::data`, `set_data` | `DataBag` | 80 |
| `slots.rs` | `PanelKind::Plugin`, `Tool::Plugin`, workspace serde | panels, tools | `PanelSlots`, `ToolSlots`, `Retained` driving | 200 |
| `hooks.rs` | save, open, export, close points | hooks | `HookPoints` | 60 |
| `bridges.rs` | theme tokens, locale, dialogs | - | `ThemeSource`, `LocaleSource`, `FileDialogs`, `MenuSink` | 60 |
| `doc.rs` | `timeline` schema table | DOC-CORE (S-DOC) | `SchemaTable` | 300 (later) |
| **Total** | | | | **about 2.8k**, of which 0.9k waits for T1, S-AUDIO, S-DOC |

Without S-ADAPT, add about 3k lines copied from EffectCraft's `manage.rs`, `gate.rs` and `panels.rs`. That is the
reason to wait for S-ADAPT before stage S7 (§7).

## 7. Stages with proofs

In the "Kit first" column, **now** means the current kit 8420bd8. Otherwise it names the D-SUITE or ROADMAP unit that must land
first. Headless tests run in FilmCraft's own crates with `cargo nextest -p <crate>`. Windowed checks only where
stated.

| Stage | Work | Kit first | Ends with |
|---|---|---|---|
| S0 | FilmCraft fork, `plugins` branch, CI on `plugins` and `wip/**` only (WORKFLOWS §3 step 2); craft-libs fork branch for `fcproj-format` | none | a push runs FilmCraft's targeted jobs |
| S1 | Leaked plugin def registry (§4.2), `GENERATION` | now | `a_registered_def_is_listed_found_and_unregistered`; `unique_ids_and_defaults` (`effect.rs:940`) still passes |
| S2 | Render seam with a fake in-repo effect (no kit) through CPU, plan fallback, export | now | `an_extern_effect_renders_on_cpu_and_its_layer_falls_back_in_the_plan`; `an_extern_effect_reaches_export` |
| S3 | `uid`, `state`, `plugin_data`, `plugins`, schema v20, choice-by-id value | now (craft-libs fork) | `a_plugin_instance_round_trips_with_uid_state_and_data`; `a_v20_file_is_refused_by_v19` (TooNew); `duplicate_uids_are_repaired_on_load_and_paste` |
| S4 | Adapter skeleton: load glow, `defs`, `values`, CPU `render` | now; moves into `RasterHost` mechanically after S-HOST | `glow_on_a_clip_matches_the_stored_frame`, with the frame stored from EffectCraft rendering the same input and params; `glow_keyframes_render_the_value_at_each_frame` |
| S5 | Missing plugin: placeholder, refuse edits, preset skip | now | `a_project_saved_without_the_plugin_keeps_its_values_and_renders_again_when_it_returns` (ADAPTING.md step 5) |
| S6 | Cache keys: generation in `FrameKey.revision`, revision in `hash_item`, `prints_time`, cost | now | `reinstalling_a_changed_plugin_invalidates_frames_and_render_previews`; `moving_a_clip_with_a_time_reading_plugin_rehashes_its_segment` |
| S7 | `plugin.run`, `AccessTable`, census, batch in `edit_group` | S-ADAPT | `a_plugin_batch_is_one_undo_step`; `a_failed_batch_leaves_the_project_unchanged`; `refused_commands_are_refused_for_plugins`; census test |
| S8 | Manager on Settings ▸ Plugins, panel and tool slots, theme and locale bridges | S-ADAPT, S-BRIDGE | `conformance::run::<FilmCraft>()` green (S-CONF); kittest of a plugin panel; **windowed** check of install and approve |
| S9 | GPU: `ExternGpu` with `craft-plugin-wgpu`; decline falls back to the CPU layer | now (`cx/plugin-wgpu` exists) | `plugin_gpu_layer_matches_the_cpu_oracle` (pattern of `fc/crates/gpu/src/fx_tests.rs`); `a_declined_gpu_plan_renders_on_the_cpu` |
| S10 | **Raster proof** | S-WIRE, S-HOST for the final pin | headless: apply glow by `effects.apply`, key two params, save, reopen, render, export 2 s through `filmcraft_export` (CLI path); same digest as EffectCraft's glow at that pin. **Windowed**: same steps plus real-time preview playback |
| S11 | Transitions | T1, T1e (Phase 3) | `a_plugin_wipe_is_a_at_zero_b_at_one_and_both_at_half`; `a_reversed_plugin_wipe_swaps_its_inputs`; **windowed** unchanged wipe proof |
| S12 | Audio | S-AUDIO | `a_plugin_gain_is_block_invariant` (256 vs 1024 requests); `a_seek_restarts_with_preroll`; `export_and_playback_mix_match` |
| S13 | Timeline document edits | S-DOC | DOC-CORE conformance cases |
| S14 | Exporters | X1, `io` | `a_plugin_exporter_writes_the_range` |

NEXT-WORK says to start the adapter when the shared contracts and EffectCraft conformance are ready. S0 to S3 are
FilmCraft host changes and do not conflict with that. S4 to S6 and S9 can run on the current kit. Their render
and value code maps one to one onto `RasterHost` after S-HOST. Running them early tests the kit's raster
assumptions (margins, working space, instance id) before S-WIRE fixes `RasterCx`. **Recommendation:** owner
approves S4 to S6 now as the input to S-WIRE, and holds S7 and S8 for S-ADAPT (RULES 23).

## 8. Gaps

### 8.1 Kit features FilmCraft needs that the kit lacks

| Id | Gap | Evidence | Unit |
|---|---|---|---|
| G1 | Transition role | no `Role` or `COMPLETION` in `cx/plugin-sdk/src` | T1, T1e |
| G2 | audio-rt contract that fits a pull, seek and pre-roll mixer with 256 and 64-sample param grids, up to 6 channels and many instances (4 chains × 256 keys, `audio_fx.rs:390-397`) | §2.3 | S-AUDIO; add pre-roll and instance budget to D-SUITE §2.10 |
| G3 | Tick time base. `RenderCx` is f64 seconds (`cx/plugin-sdk/src/wire.rs:726-740`) | §2.7 | S-DOC `TimeBase::Ticks` |
| G4 | `timeline` DOC-CORE family with an effect node kind, which needs the instance id | §2.4, §5 | S-DOC |
| G5 | Motion split into time reads and scene | §1 | S-WIRE |
| G6 | Other track at another time. `FxEnv::track` has no time | `vfx.rs:49-50` | host change or refuse |
| G7 | Working space descriptor. FilmCraft grades HDR in PQ or HLG normalised to HDR white (`effects.rs:37-38`); the kit has only `linear` | `wire.rs:738-739` | D-SUITE §2.10 raster additions |
| G8 | Mask policy. FilmCraft masks every effect itself (`mask.rs:188-200`). A plugin that also reads `Host::masks` masks twice. Pick one: answer `masks` empty, or skip host masking when the plugin declares it reads masks | `host.rs:83-89` | S-WIRE `Reads` |
| G9 | Colour param space is not stated in the kit. Glow decodes sRGB (`ec@plugins:plugins/lumen-glow/src/settings.rs:57-58`); FilmCraft stores display-encoded. They agree by accident | `transitions.rs:125-131` | SDK doc |
| G10 | Cancel flag. Kit wants `Arc<AtomicBool>` (`host.rs:139-141`); FilmCraft's flag is thread-local in craft-media-source | `media/src/cancel.rs:26,86-100` | adapter, or a craft-libs accessor |
| G11 | Exporter factories that capture a plugin | `export/src/registry.rs:24` | X1 plus a host change |

### 8.2 What FilmCraft has that EffectCraft plugins might trip on

| Difference | Effect on a plugin | Evidence |
|---|---|---|
| Effects cannot grow the layer | Glow pads its layout (`ec@plugins:plugins/lumen-glow/src/lib.rs:21-29`). FilmCraft clips the halo at the clip's frame | `lib.rs:603-628`, `effects.rs:118` |
| Layer is the decoded source size before Motion, at reduced decimation in playback | `scale` below 1 at half and quarter resolution; radii must use `cx.scale` | `lib.rs:571-606` |
| Adjustment layers have no `FxEnv` | `reads_other_frames` plugins see nothing there | `vfx.rs:9-12`, `effects.rs:31-34`, `lib.rs:346-372` |
| Frame hold with Hold Filters freezes effect time | `time` stops while the picture holds | `track.rs:200-208` |
| HDR sequence values exceed 1 | thresholds tuned for 0..1 look different | `plan.rs:310-317` |
| Transition inputs are placed, output-sized layers | the incoming layer is in sequence space, not layer space | `lib.rs:253-272` |
| Transition params are not keyframed | a plugin transition param is static | `transitions.rs:105-109` |
| Points use NaN for "auto, centre" | adapter must resolve before the wire | `keyframe.rs:14-18`, `effects.rs:66-73` |
| Built-in effects use rayon inside a frame-worker pool | plugin band threads compete with it (**inferred**) | `effects.rs:12`, `frames.rs:629` |

## 9. Performance

**Where the plugin sits.** On the CPU, inside `item_layer_ex`'s effect loop on a frame-worker thread
(`lib.rs:622-627`). A clip with any plugin effect leaves the GPU fast path (`plan.rs:266-268`). Its whole layer is
then decoded to f32, rendered, transformed and uploaded as an image. The render-bar model charges 10 ms for the
CPU layer path and 20 ms for an unknown effect at 1080p (`preview.rs:26-31,434`).

**Budget.** Playback is real time while `render_cost × fps × 1.15 ≤ workers` (`frames.rs:523-530`). The render bar
turns red above 1.5 frame durations (`preview.rs:60,197`). At 30 fps on 8 workers one frame may take about 200 ms
of CPU across the pool (**inferred** from the formula). Glow in wasm on the CPU must stay well under that at
1080p. D-PERF has no glow timing. **Open question.**

**GPU.** FilmCraft's GPU stage can run kit programs. Both use wgpu 30 (`fc/crates/gpu/Cargo.toml:19`,
`craft-extensions/Cargo.toml:28`). Both use `Rgba32Float` premultiplied storage textures (`gpu/src/fx.rs:8,21,455`,
`cx/plugin-wgpu/src/prelude.rs:7-8`). The adapter implements `Recorder` (`cx/plugin-wgpu/src/lib.rs:41-63`)
over FilmCraft's pooled working textures and its encoder. The plan step needs the plugin's `Layout` call on the
planning thread, which already runs in a frame-worker job (`frames.rs:1349`). A GPU failure falls back to the CPU
for export frames today (`pipeline.rs:306-330`). The monitor needs the same per-layer fallback (S9).
Plugin transitions force the whole frame onto the CPU (`plan.rs:366-373`) until a GPU transition step exists.

**Audio.** At 48 kHz a 256-sample grid is about 190 JSON exchanges a second per clip effect. That is the case
D-SUITE §2.7's fixed-layout ABI is for. The web build mixes in the device callback (`play_ahead.rs:12`), but the
web build has no plugins.

## 10. Good parts and bad parts

FilmCraft has no plugin system. These are its extension seams worth carrying into the kit or the adapter kit.

| Decision | Where | Verdict | Why |
|---|---|---|---|
| UI, MCP schema and Effects panel generated from one def table | `effect.rs:1-5` | **adopt** | a plugin def gets panel, rows and automation with no UI code |
| Unknown effect ids round-trip and render as no-op | `effects.rs:115-116` | **adopt** | the base of missing-plugin safety |
| Schema bump for every new optional field, newer refused | `format/src/lib.rs:9-12,19-49` | **adopt** | old builds cannot silently drop plugin data |
| Identity repaired at load, not migrated | `format/src/lib.rs:122-124`, `graphic.rs:46-70` | **adopt** | the pattern for instance uids |
| `edit_group` with rollback on error and panic | `lib.rs:1082-1120` | **adopt** | exactly `UndoGroup` |
| Merge key so a drag is one step | `commands.rs:3843-3851`, `lib.rs:1061` | **adopt** | plugin handles and sliders behave like built-ins |
| Panic in a command becomes an error | `lib.rs:883-886` | **adopt** | contains a host bug behind a plugin call |
| CPU reference as oracle for the GPU, exact fallback | `plan.rs:1-17` | **adopt** | lets plugin GPU parity be a test |
| Absolute param grid so output is block-invariant | `audio_fx.rs:338-342`, `mixer.rs:13-15` | **adopt** | the audio-rt test for every plugin |
| `AudioEffect` no allocation after construction | `audio-dsp/src/lib.rs:14-18,118-122` | **adopt** | matches D-SUITE §2.10 |
| Stable interchange names apart from display labels | `effect.rs:913-922` | **adapt** | plugins need a stable export name too |
| `.prfpset` import skips what it cannot map and reports | `prfpset.rs:17-19` | **adopt** | the model for presets with missing plugins |
| Runtime registries for encoders and frame renderers | `export/src/registry.rs:99,164` | **adapt** | right seam; `fn` pointers must become closures |
| Content hash names render previews | `preview.rs:10-21` | **adapt** | must include plugin code revision |

What it does badly, so the kit does not copy it:
- `&'static` everywhere in defs and DSP specs (`effect.rs:58-86`, `audio-dsp/src/lib.rs:125-127`). Kit types must
  be owned; the app can leak at its boundary.
- Behaviour decided by closed id lists in many files (§2.1 rows 1, 3 to 6). The kit's spec flags must reach one
  seam, not eleven.
- Effects addressed by stack index or id string, with no instance identity (`commands.rs:3855-3860`).
- Def-less effects used as hidden state (`remix.rs:197`), which makes "unknown" ambiguous.
- Missing effects are invisible to the user (`effect_controls.rs:293`).
- One unknown effect fails a whole preset file (`presets.rs:560-562`).
- Frame cache invalidation by whole-project revision (`frames.rs:64`, `lib.rs:1259`). It is correct but coarse;
  a plugin param drag re-renders every cached frame.

## 11. Open questions

1. Can one kit `Plugin` take concurrent render calls from the frame-worker pool and several export renderers at
   once? Not traced in `cx/plugin-host/src/plugin.rs`.
2. Does `craft-plugin-ui` compile against FilmCraft's egui fork `f5025284`? Not checked (no cargo).
3. Does a transition render the outgoing clip past its end from its source handle? `edit/src/transitions.rs:11-13`
   says handles are not checked. What `item_layer` returns at `t` past a clip's end was not traced.
4. Which mask policy (G8) does the owner want?
5. Should the craft-libs `fcproj-format` change go to our fork only, carried by FilmCraft's pin, given RULES 5?
6. For the choice-by-id variant (§5), accept a new `ParamValue` variant in v20, or keep indices and rely on `Call::Migrate`?
7. Is a separate export target better than `Format::Plugin`, given `Format` is `Copy` and serialised by name?
8. Glow's CPU cost at 1080p inside FilmCraft. No measurement exists.
9. Owner decision on starting S4 to S6 before S-WIRE (§7).
