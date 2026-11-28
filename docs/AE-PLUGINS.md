# After Effects plugin landscape against the Craft plugin kit

As of 2026-11-28. Kit `craft-extensions` branch `plugins` at `8420bd85060d5149c5706c2ddc694860d6f226f6`
(same tree as STATUS's `kit` head `6201ea9f` plus the status note). EffectCraft `effectcraft` branch `plugins` at
`b4db6c323f08df2ff0a3efb6cdcff7e9b8e7d6a6`, which pins the kit at `df49f495` (`effectcraft/Cargo.toml:64-69`,
48 kit commits behind). Unlanded kit branches read with `git show`: `wip/ae-choices` 8719611, `wip/ae-cx` 990a9ae,
`wip/ae-invoke` c2b4dcd, `wip/caps2` b72d5f0, `wip/map` 784d03c, `wip/native` 402795d, `wip/ui-widgets` 82a27d9,
`wip/store-import` 0a69879. Designs: `docs/reference/designs/D-AE.md`, `D-PERF.md`, `D-UI.md`, `D-ARCH.md`; study
`docs/reference/studies/capabilities.md`. No cargo, build or app run.

Paths: `cx/` = `craft-extensions/crates/`, `ec/` = `effectcraft/`. Line numbers are from the trees above.

Clean room: every product below is described in our own words from public product pages and general knowledge.
No SDK code, GPL source or installed product was read. Product names are references for planning only; nothing
we ship is named after them.

## 0. Summary

- 100 entries. **Can build today: 34. Partly: 58. Cannot: 8.** Entries 1-62: 19 / 39 / 4; entries 63-100
  (section 2.10, added later on 2026-11-28): 15 / 19 / 4. The ordered plan to make all 100 buildable is
  [ROADMAP.md](ROADMAP.md).
- "Today" means: an author can ship it against the kit as EffectCraft runs it now. EffectCraft's pin predates two
  landed kit features, the typed document API (D1, `cx/plugin-sdk/src/doc.rs`) and full masks with host coverage
  (M1, `cx/plugin-sdk/src/mask.rs:32`, `Cx::mask_coverage` `cx/plugin-sdk/src/effect.rs:226`):
  `git show df49f49:crates/plugin-sdk/src/wire.rs` has neither `DocRead` nor `MaskCoverage`, and
  `ec/crates/plugin/src` implements neither. So both count as missing in the app today.
- The 13 reference plugins still build against craft-libs `9b93c99`, not the kit (`ec/plugins/*/Cargo.toml`).
- The biggest single unlock is the app half of the document API (D1e, 18 entries) plus invocation context
  (I1/I1e, 9 entries): together they cover every rigging, preset and assistant entry.
- Effects (pixels, neighbourhoods, other layers, other times, 3D scene, GPU draw and instancing) are already
  strong. Effect gaps are narrow: render context fields, typed params, Bézier masks in the app, second outputs,
  transitions, and things a rendering effect may not read (audio, the document, other layers' geometry).

## 1. Capability vocabulary and where the kit stands

State: **works** (kit and EffectCraft today), **kit only** (landed in the kit, not reachable in EC), **wip**
(finished or partway on a `wip/*` branch), **designed** (unit in a design, no code), **missing**.

| Code | Host capability | State | Evidence |
|---|---|---|---|
| PX | pixels in place | works | `Effect::render`, `Frame::map` `cx/plugin-sdk/src/effect.rs:22,350` |
| NB | neighbourhood reads, output growth | works, capped | `Image::sample` `effect.rs:384`; padding capped at `MAX_PADDING` 4096 `cx/plugin-sdk/src/wire.rs:911` |
| LI | multi-layer input | works | `cx.layer`, `cx.layer_at` `effect.rs:210-216`; `ParamKind::Layer` `wire.rs:568` |
| OT | other-time frames | works, limits | `cx.source_at`, `cx.at` `effect.rs:218,245`; GPU plans read at most 4 source frames `wire.rs:946`; CPU path unbounded (`runtime/serve.rs:316`); `Cx::at` wrong on stretched layers, fixed only on `wip/ae-cx` |
| SC | 3D camera and lights | works | `Scene`, `Camera`, `Focus` `wire.rs:1772-1797`; `cx.scene_at` `effect.rs:262` |
| GD | GPU draw passes | works | `PlanPass.draw` `wire.rs:989-1007`; executor in `cx/plugin-wgpu` |
| GI | GPU instancing | works | `Draw.instances` `wire.rs:1005`, `PlanPass::instances` `wire.rs:1358` |
| SIM | deterministic simulation cache | partial | per-instance memo `cx.remember/recall` `effect.rs:237-241`, `param_history` `effect.rs:254`, 1 GiB host cache `cx/plugin-host/src/cache.rs:5`; nothing persists across sessions; GPU buffers are guest-written, read-only inputs (`PlanData` `wire.rs:965-969`) |
| PD | per-instance data in project | partial | `Custom` text param is always shown; layer/project data 64 keys, 256 KiB per value, 4 MiB per plugin `wire.rs:1614-1617`; hidden params on `wip/ae-choices` (`wire.rs:454` there) |
| PRM | typed params (choice by id, int, hidden) | wip | popups saved as an index `ParamKind::Popup` `wire.rs:549-552`; `Choice`/`Int`/`hidden` on `wip/ae-choices` |
| ECU | custom Effect Controls UI | works | `Effect::controls` `effect.rs:31`; proof `ec/plugins/curves` |
| OV | viewer overlay and gizmos | works | `Effect::overlay/drag` `effect.rs:41-43`; EC draws overlays at scale 1 (D-UI F15, unit U6) |
| PNL | docked panel | works | `PanelSpec`, ~35 widgets; panels open with no app state (D-UI F5, U4); new widgets on `wip/ui-widgets` (U3) |
| INV | invocation context, selection, events and timers without a panel | wip | today `Call::Command { command }` has no args or target `wire.rs:25`; `Invoke`, `Plugin::on/every` on `wip/ae-invoke` (`plugin.rs:144,178,186` there) |
| DOC | project, layer, property, keyframe read and edit | kit only | `DocRead`/`DocOp` `cx/plugin-sdk/src/doc.rs:234,336`; gate `cx/plugin-host/src/runtime/doc.rs:6-22`; EC today: untyped `host::command` `cx/plugin-sdk/src/host.rs:38` with EC command ids |
| UNDO | undo grouping | kit only | one `DocEdit` = one step; today every `host::command` is its own step unless the author hand-builds `engine.batch` (`ec/crates/engine/src/cmd/batch.rs:1-3`) |
| EXP | expressions | kit only, partial | `DocOp::SetExpression` `doc.rs:342`; EC has an expression engine (`ec/crates/expr`); plugins cannot add expression functions |
| TXT | text layer access | partial | source text as `DocValue::Text` through `DocRead::Props` (kit only); no glyph, line or character geometry anywhere |
| SHP | shape and mask access | partial | EC sends own-layer masks as polylines only (`ec/crates/plugin/src/effects.rs:403-411`); Bézier, mode, feather, expansion, opacity and coverage are kit only; no render-time read of other layers' paths (`runtime/doc.rs:7` refuses the document in render) |
| AUD | audio read | partial | `host::audio` `host.rs:100` from tasks and panels; refused while rendering `cx/plugin-host/src/runtime/gate.rs:12-14` |
| AFX | audio effects (change what plays) | designed | EC applies audio effects only by id prefix `ec.audio.` (`ec/crates/project/src/layer.rs:191-193`); D-AE A1 |
| HDR | high bit depth, colour management | partial | f32 pipeline, `RenderCx.float/linear` `wire.rs:736-739`; colour-space id, pixel aspect, shutter, seed, span on `wip/ae-cx` (`RenderCx` `wire.rs:702-715` there) |
| OUT | second output (matte, depth, AOV) | designed | `Rendered { drawn }` is one frame `wire.rs:820-822`; D-AE O1 |
| TRN | transition role | designed | buildable by convention (percent + layer + identity), no role; D-AE T1 |
| FILE | file import (models, textures, LUTs) | works, limits | `files.read`, `pick_file` `gate.rs:27,36-60`; data-only LUT and preset packs `cx/plugin-sdk/src/manifest.rs:54-58`, `ec/crates/plugin/src/data_only.rs:8` (256 MiB LUT cap); textures are 8-bit RGBA up to 8192 px a side `host.rs:134-138`; no file param, and a picked-file grant lives only in memory (`runtime/serve.rs:86-99`), so a reopened project needs `files.read` |
| IO | importer and exporter modules | designed | none in the kit; D-AE X1 |
| ML | ML model runtime | missing | nothing in the kit; EC's own Roto Brush runs SAM 2.1 on candle, native only (`ec/crates/sam2/Cargo.toml`) |
| NAT | native code | partial | `Entry.native` `manifest.rs:78-83`, `RunMode::Unsandboxed` `manifest.rs:281-287`; helper process, Linux net namespace plus seccomp `cx/plugin-helper/src/sandbox/linux.rs:15,50`; macOS runs the helper under `sandbox-exec` with a deny-by-default profile (`plugin-host/src/runtime/helper.rs:210-233`; `sandbox/macos.rs` adds descriptor closing); Windows shows native as unavailable (`craft-extensions/docs/kit/IMPROVE.md:8`); speed work on `wip/native` (D-PERF K3) |
| PERF | plugin speed near built-ins | wip | Map host kernel CPU and WGSL on `wip/map` (D-PERF P1/P2); SIMD, bands, memory budget D-PERF P4-P9 |
| NET | network | missing by decision | `Permission` has no network entry `manifest.rs:92-103` |
| LIC | licensing | out of scope | catalogue takes no paid or licence-key plugins |

Gap codes used only in the "Blocked by" column (each is a capability nobody has designed):

| Code | Missing capability |
|---|---|
| GEO | read another layer's masks, shape paths or text outlines while rendering |
| GLY | text glyph and character geometry, and a text-animator contribution (per-character transforms) |
| ARND | audio samples or spectrum while rendering |
| GPUC | GPU compute with storage buffers that passes write and later frames read |
| TEXF | float or HDR textures, and images larger than 8192 px a side |
| FILEP | file or asset param: a path saved in the project, relinked on open, readable at render without `files.read` |
| CAT | read the app's command and effect catalogue (ids, names, categories) |
| SHOP | plugin-defined shape operator inside a shape layer's contents |
| EXPF | plugin-provided expression functions |
| PROC | start an external process (background render, CLI tools) |
| SRC4 | more than 4 other-time source frames in a GPU plan (CPU path has no cap) |
| PAD | output growth beyond 4096 px per side |
| DOC-EC | D1e: EC answers `DocRead`/`DocEdit` (one `engine.batch`) and moves to the current kit |
| MSK-EC | M1e: EC sends Bézier masks with mode, feather, expansion, opacity and its own coverage |

## 2. Entries

Columns: **Needs** uses the codes in section 1. **Today**: Can / Partly / Cannot. **Blocked by**: the exact
missing pieces (codes, or a short phrase). **Covered by**: the designed unit (D-AE `P1 C1 D1 I1 M1 T1 O1 A1 B1 X1 H1
S1`, D-PERF `PERF-*`, `K3`, D-UI `U*`) or wip branch, or NOT PLANNED. **EC change**: the app half needed.
**Effort**: to build the plugin once its blockers are closed (S under a week, M weeks, L a month or two, XL a quarter
or more).

### 2.1 Particles and 3D

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | EC change | Effort |
|---|---|---|---|---|---|---|---|---|
| 1 | Trapcode Particular | 3D particle emitters (point, box, layer, light) with physics, sprites from layers, sub-emitters, shading from comp lights | PX LI OT SC GD GI SIM PD PRM ECU OV PNL HDR | Partly | HDR (comp shutter for motion blur, seed); PRM (counts, modes); SIM (sim cache keyed on `param_history` is lost when expressions exist, Ember bug); PERF | C1 `wip/ae-cx`, P1 `wip/ae-choices`, PERF-P1/P2; persisted sim cache NOT PLANNED | C1e, P1e | XL |
| 2 | Trapcode Form | a grid or OBJ of particles displaced by layer maps, fractal fields and audio | PX LI SC GD GI AUD FILE PRM | Partly | ARND (live audio react); PRM | ARND NOT PLANNED (bake audio to keys with a task instead, needs DOC-EC) | D1e for baking | L |
| 3 | Trapcode Mir | fractal terrain and surfaces as lit 3D meshes, textured from layers | PX LI SC GD GI HDR | Can | none essential; PRM for modes | P1 | none | M |
| 4 | Trapcode Tao | 3D geometry (ribbons, beads, tubes) along mask paths or light motion | SC GD GI SHP OT | Partly | MSK-EC (Bézier tangents to follow curves without polyline facets) | M1 landed; M1e | M1e | L |
| 5 | Trapcode Shine | volumetric light rays from a source point | PX NB OV HDR | Can | none | n/a | none | S |
| 6 | Trapcode Starglow | star-shaped directional glints on highlights | PX NB HDR | Can | none | n/a | none | S |
| 7 | Trapcode 3D Stroke | strokes masks as 3D tubes seen by the comp camera, with taper and repeaters | SHP SC GD OV | Partly | MSK-EC | M1e | M1e | M |
| 8 | Trapcode Lux | visible volumetric cones for comp point and spot lights | SC PX HDR | Can | none | n/a | none | S |
| 9 | Trapcode Echospace | clones a layer into 3D arrangements with offset time, linked by expressions | DOC UNDO EXP INV LI | Partly | DOC-EC; INV (selected layer); works only through untyped commands today | D1e, I1/I1e `wip/ae-invoke` | D1e, I1e | M |
| 10 | Trapcode Horizon | infinite environment backdrop from an image, following the comp camera | SC LI HDR | Can | none (TEXF only if the image comes from a file on the GPU path) | TEXF NOT PLANNED | none | S |
| 11 | Video Copilot Element 3D | GPU model renderer: OBJ import, PBR materials, replicators, extruded text and masks, AO, depth | GD GI SC FILE HDR PNL OV PD | Partly | GLY and GEO (extrude text or another layer's masks); MSK-EC (own masks); TEXF (HDR environment maps); FILEP; OUT (depth for other effects) | MSK-EC M1e, OUT O1; GLY, GEO, TEXF, FILEP NOT PLANNED | M1e, O1e | XL |
| 12 | Stardust | node-graph particle and 3D system with a graph editor | PX LI SC GD GI SIM PNL FILE PRM | Partly | HDR (shutter, seed); PRM; SIM; PERF; the graph editor fits a panel canvas | C1, P1, PERF; U3 | C1e, P1e | XL |
| 13 | Plexus | points and connecting lines from layers, masks, text and OBJ vertices | SC GD GI SHP FILE | Partly | GEO (vertices of other layers' masks and text); MSK-EC (own masks) | M1e; GEO NOT PLANNED | M1e | L |
| 14 | Newton | 2D rigid-body physics on shape and solid layers, baked to keyframes | DOC UNDO SHP PNL INV | Partly | DOC-EC (read layer outlines, write keys in one undo); INV | D1e, I1e | D1e, I1e | L |
| 15 | Cineware-style 3D scene import | brings a 3D app's scene (camera, lights, objects) into the comp and renders it | IO DOC FILE SC GD | Cannot | IO (scene as footage); DOC-EC (create camera and light layers with keys); third-party scene formats and renderers | X1/X1e, D1e; proprietary formats out of scope (glTF-class import only) | X1e, D1e | XL |

### 2.2 Light, glow and stylise

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | EC change | Effort |
|---|---|---|---|---|---|---|---|---|
| 16 | Video Copilot Optical Flares | lens flares from a light position or comp light, with occlusion and a flare designer | PX LI SC OV PNL ECU | Can | none; designer UI gains from U3/U4 | proof `ec/plugins/halo` | none | M |
| 17 | Saber | energy glow along masks, text outlines or a two-point core, with flicker | SHP NB OV PRM HDR | Partly | MSK-EC (curves, feather); GLY (text outlines) | M1e; GLY NOT PLANNED; proof `ec/plugins/plasma-beam` | M1e | M |
| 18 | Deep Glow | physically scaled large-radius glow in float | PX NB HDR | Can | PAD cuts glows wider than 4096 px a side | proof `ec/plugins/lumen-glow`; PAD NOT PLANNED (D-AE leaves the cap to D-PERF) | none | S |
| 19 | Red Giant Universe | large pack of stylise, glitch, generator and transition effects | PX NB OT LI PRM TRN HDR | Partly | TRN for its transitions; PRM; HDR seed/shutter | T1/T1e, P1, C1 | T1e | XL (pack) |
| 20 | Boris FX Sapphire | very large finishing suite: glows, lens, distort, transitions, built-in planar tracking for masks | PX NB OT LI SC OUT TRN SHP PRM HDR PERF | Partly | TRN; OUT; MSK-EC; HDR; PERF | T1, O1, M1e, C1, PERF-* | T1e, O1e, M1e, C1e | XL |
| 21 | Boris FX Continuum | finishing suite: repair, beauty, keying, particles, transitions, tracking | PX NB OT LI SC OUT TRN SHP PRM HDR PERF SIM | Partly | TRN; OUT; MSK-EC; HDR; PERF | T1, O1, M1e, C1, PERF-* | T1e, O1e, M1e, C1e | XL |
| 22 | Heat Distortion | animated refraction shimmer over an area | PX NB OT | Can | none | n/a | none | S |
| 23 | Twitch | random per-frame glitches of time, colour, scale and blur | PX NB OT PRM | Can | none essential (seed via `RenderCx.instance` until C1's seed) | C1, P1 | none | S |

### 2.3 Colour and finishing

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | EC change | Effort |
|---|---|---|---|---|---|---|---|---|
| 24 | Magic Bullet Looks | full-window look designer: a chain of lens, camera, film and post tools with its own viewer | PX NB HDR PNL ECU OV PD | Partly | HDR (working colour space id, not only `linear`); supervision for a tool chain UI | C1 `wip/ae-cx`, S1 `wip/caps2` + U10, U3 `wip/ui-widgets` | C1e, U10 | L |
| 25 | Magic Bullet Colorista | primary and secondary grading with colour wheels, curves, HSL keys and power windows | PX HDR ECU OV | Can | none essential; C1 working space improves accuracy | proof `ec/plugins/curves` | none | M |
| 26 | Magic Bullet Mojo | one-dial teal-and-orange style looks that protect skin | PX HDR | Can | none | n/a | none | S |
| 27 | FilmConvert-style film emulation and grain | camera-to-stock colour profiles, halation and animated scanned-look grain | PX NB HDR FILE | Can | none (profiles as bundle files; grain seeded from time and instance) | C1 seed improves | none | M |
| 28 | Neat Video | temporal denoise from a noise profile measured on a flat region | OT NB PNL PERF NAT | Partly | PERF (wasm speed for 5+ frame windows); SRC4 on the GPU path; NAT has no Windows | PERF-P1/P2/P4, K3 `wip/native`; SRC4 NOT PLANNED | none | L |
| 29 | LUT tools | apply 1D/3D LUTs, LUT packs, LUT browsers | PX HDR FILE | Can | none (FILEP for a per-instance LUT file) | data-only LUT packs `ec/crates/plugin/src/data_only.rs` | none | S |

### 2.4 Time and motion

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | EC change | Effort |
|---|---|---|---|---|---|---|---|---|
| 30 | Twixtor | optical-flow retiming with speed or frame remap, tracking-guided motion | OT OV PERF HDR | Partly | HDR/OT: `Cx::at` wrong on stretched layers; PERF | C1 `wip/ae-cx` (comp time from host), PERF-P1/P2 | C1e | L |
| 31 | ReelSmart Motion Blur | motion blur from flow between neighbouring frames | OT NB | Can | none essential (own shutter param); C1 shutter to follow comp settings | C1 | none | M |
| 32 | RE:Flex | morphs and warps driven by paired shape correspondences, and flow warps | OT LI SHP PERF | Partly | MSK-EC (paired Bézier masks); PERF | M1e, PERF-* | M1e | L |
| 33 | Frame interpolation (flow or ML) | creates in-between frames for slow motion or rate change | OT PERF ML | Partly | PERF for flow; ML for learned models | PERF-*; ML NOT PLANNED | none | L |
| 34 | Optical-flow retiming (built-in-style time warp) | speed ramps with frame blending or flow | OT HDR | Partly | HDR/OT: C1 stretched time; the reference plugin integrates speed wrongly | C1, C1e (fix `ec/plugins/timewarp/src/lib.rs:25`) | C1e | M |

### 2.5 Tracking, roto and keying

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | EC change | Effort |
|---|---|---|---|---|---|---|---|---|
| 35 | Mocha Pro | planar tracking with a full roto/track editor; writes corner pins, masks, stabilisation; insert and remove modules | PNL OV OT DOC UNDO SHP PD OUT PERF | Partly | DOC-EC (write corner-pin keys and masks as one undo); MSK-EC; PD and BIG (long tracks over 4 MiB); OUT (matte) | D1e, M1e, B1/B1e, O1/O1e; proof `ec/plugins/tracker` | D1e, M1e, B1e, O1e | XL |
| 36 | Silhouette | roto, paint and keying compositor with spline tools and pressure brushes | PNL OV SHP OUT PD DOC PERF | Partly | OUT; PD and BIG; DOC-EC; MSK-EC | O1, B1, D1e, M1e | O1e, B1e, D1e, M1e | XL |
| 37 | Keylight | colour-difference screen keyer with spill suppression and view modes | PX NB LI HDR PRM | Can | none (view modes as a popup); OUT to feed the matte elsewhere | O1 (D-AE `plugins/keyer`) | none | M |
| 38 | Primatte | 3D colour-space keyer with sample-driven matte cleanup | PX NB OV HDR | Can | none | O1 improves | none | M |
| 39 | IBK-style keyers | image-based keying against a clean plate, stacked in layers | PX NB LI | Can | none | O1 improves | none | S |
| 40 | Roto with AI masks | click a subject, propagate a segmentation mask through the shot | ML NAT OT PNL DOC SHP PD | Partly | ML (no host runtime; native plugin with its own model only, not on Windows); DOC-EC (write masks); PD/BIG | D1e, B1e; ML NOT PLANNED | D1e, B1e | XL |

### 2.6 Text, shapes and motion-graphics tools

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | EC change | Effort |
|---|---|---|---|---|---|---|---|---|
| 41 | Animation preset packs | stacks of effects, keyframes and expressions applied to selected layers | DOC UNDO EXP INV FILE | Partly | DOC-EC (apply effects, set keys and expressions, one undo); INV; data-only presets carry one effect's values only (`manifest.rs:54-58`) | D1e, I1e | D1e, I1e | M |
| 42 | Text animators (per character) | animates each character's position, scale, colour, blur from range rules | TXT GLY | Cannot | GLY | NOT PLANNED | text engine hook in `ec/crates/text` | L |
| 43 | Shape plugins | generate or modify shape-layer content (repeaters, tapers, procedural shapes) | SHP DOC | Partly | DOC-EC (write shape paths); SHOP (a live operator in the shape stack) | D1e; SHOP NOT PLANNED | D1e | M |

### 2.7 Animation and rigging scripts and panels

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | EC change | Effort |
|---|---|---|---|---|---|---|---|---|
| 44 | Duik | rigging toolkit: bones, IK, controllers, auto-rig, walk cycles, linked by expressions | DOC UNDO EXP INV PNL SHP | Partly | DOC-EC (layers, parenting, effects, expressions in one undo); INV (selection) | D1e, I1e | D1e, I1e | XL |
| 45 | Rubberhose | bendy limbs drawn as shape paths driven by two controllers | DOC EXP SHP PNL | Partly | DOC-EC | D1e | D1e | L |
| 46 | Joysticks 'n Sliders | pose interpolation from a joystick or slider over many properties | DOC EXP PNL INV | Partly | DOC-EC; INV | D1e, I1e | D1e, I1e | L |
| 47 | Motion (Mt. Mograph) | toolbar of layer tools: align, anchor, nulls, trails, overshoot, rename | DOC UNDO INV PNL EXP | Partly | DOC-EC; INV | D1e, I1e | D1e, I1e | M |
| 48 | Ease and Wizz | applies easing expressions to the selected keyframes | DOC EXP INV PNL | Partly | INV (selected keys); DOC-EC (expressions) | I1e, D1e | I1e, D1e | S |
| 49 | Flow | cubic-bezier ease editor applied to selected keyframes | DOC UNDO PNL | Can | works through untyped commands in one `engine.batch`; Glide clears flags on skipped keys | proof `ec/plugins/glide`; D1e, I1e make it typed | none | S |
| 50 | Overlord | live transfer of shapes between a vector app and the comp | NET DOC SHP | Cannot | NET (link to another running app) | out of scope by decision; file-based SVG import is the substitute (X1 or D1e) | none | M |
| 51 | Animation Composer | browsable library of presets and transitions with previews, one-click apply | DOC UNDO EXP INV PNL TRN | Partly | DOC-EC; INV; online library needs NET and LIC | D1e, I1e, T1; NET/LIC out of scope | D1e, I1e | L |
| 52 | Lockdown | tracks a deforming surface with a mesh and pins artwork to it | OT PNL PD OV PERF DOC | Partly | PD and BIG (mesh track per frame over 4 MiB); DOC-EC; PERF | B1/B1e, D1e, PERF-* | B1e, D1e | XL |
| 53 | Bodymovin / Lottie exporter | exports comps as Lottie JSON for web and apps | DOC IO FILE | Partly | IO (an exporter module) or DOC-EC (full reads); EC already exports Lottie (`ec/crates/lottie`) | X1/X1e or D1e | X1e | L |
| 54 | BG Renderer | renders the queue in a background process while you keep working | PROC DOC | Partly | PROC; render-queue commands work through `host::command` | PROC NOT PLANNED | background render is an app feature | M |
| 55 | Script launchers | searchable palette and toolbars that run commands, scripts, effects and presets | INV CAT DOC PNL | Partly | CAT (list app commands and effects); INV; DOC-EC (apply effect); commands, toolbars and shortcuts work (`CommandSpec`) | I1e, D1e; CAT NOT PLANNED | I1e, D1e | M |

### 2.8 AI and analysis

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | EC change | Effort |
|---|---|---|---|---|---|---|---|---|
| 56 | Topaz-style upscale | learned super-resolution and enhancement | ML NAT PERF HDR | Partly | ML (wasm CPU inference far too slow; native only on macOS/Linux); weights must come from a user file (no NET) | ML NOT PLANNED; K3 `wip/native` | none | L |
| 57 | Depth from video | estimates a depth map per frame for fog, DOF and relighting | ML NAT OUT OT | Partly | ML; OUT (depth as a second output other effects read) | O1; ML NOT PLANNED | O1e | L |
| 58 | Speech-to-text captions | transcribes audio and lays out timed caption text layers | AUD ML DOC UNDO TXT | Partly | ML; DOC-EC (create text layers, markers, source text) | D1e; ML NOT PLANNED | D1e | L |
| 59 | Object removal / inpainting | removes an object along a mask using other frames or a model | OT SHP ML PD PERF | Partly | ML or PERF; MSK-EC; PD/BIG | M1e, B1e, PERF-*; ML NOT PLANNED | M1e, B1e | XL |

### 2.9 Audio-driven

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | EC change | Effort |
|---|---|---|---|---|---|---|---|---|
| 60 | Trapcode Sound Keys | analyses frequency bands and writes keyframes | AUD DOC UNDO PNL | Can | works; three undo steps and the active comp only until D1e | proof `ec/plugins/pulse`; D1e (comp in `AudioRequest`) | D1e | S |
| 61 | Audio spectrum and waveform effects | draw bars, rings or lines that react to a layer's audio at render time | AUD PX ARND | Partly | ARND (audio refused in render, `gate.rs:12`) | NOT PLANNED (bake with a task as Pulse does) | audio read in render origin | M |
| 62 | Audio effect plugins | echo, EQ, reverb, de-noise on a layer's sound | AFX | Cannot | AFX | A1/A1e (D-AE `plugins/echo`) | A1e | M |

### 2.10 More effects, 3D, tools and out-of-scope products (entries 63-100, added 2026-11-28)

Same columns as above, without **EC change**. The units that close each blocker, and the phase each entry becomes buildable in, are in [ROADMAP.md](ROADMAP.md) §10. New capability names (N-DOC2, N-CAT, N-FILEP, N-SIMP, N-GPUC and others) are designed in ROADMAP §8. The section 3 counts cover entries 1-62; ROADMAP §10 ranks units over all 100.

| # | Entry | What it does | Needs | Today | Blocked by | Covered by | Effort |
|---|---|---|---|---|---|---|---|
| 63 | Video Copilot Orb | 3D planets and spheres, lit by comp lights | SC GD HDR | Can | - | - | S |
| 64 | VC Reflect | floor/surface reflections of a layer | PX NB LI | Can | - | - | S |
| 65 | VC Color Vibrance | tint highlights, vibrance | PX | Can | - | - | S |
| 66 | Knoll Light Factory | lens flares with occlusion and a designer | PX LI SC OV PNL | Can | - | proof halo | M |
| 67 | Data Glitch / Glitchify | data-corruption glitches | PX NB OT | Can | - | - | S |
| 68 | Pixel Sorter | sort pixel runs by luma/hue | PX NB | Can | very wide runs hit PAD only if the frame grows | - | S |
| 69 | Datamosh | carry motion between frames, smear I-frames | OT NB SIM PERF | Partly | each frame depends on the previous ones: needs a simulation cache that survives random access, and speed | PERF; N-SIMP | M |
| 70 | Damage / VHS stylisers | tape, film damage, scanlines | PX NB OT | Can | - | - | S |
| 71 | Mettle FreeForm Pro | displace and extrude layers as 3D meshes | LI SC GD | Can | - | proof forge-3d | M |
| 72 | 360/VR toolkits (SkyBox-class) | equirect transforms, VR blur, converters | PX NB SC | Can | - | - | M |
| 73 | Lenscare-class depth of field | lens blur driven by a depth layer | LI NB HDR | Can | - | - | M |
| 74 | Lens distortion matchers (RE:Lens-class) | add or remove lens distortion | PX NB | Can | - | - | S |
| 75 | Supercomp-class compositing | light wrap, edge blend, atmosphere | LI NB HDR | Can | - | - | M |
| 76 | Cast-shadow effects | shadows from a layer and comp lights | LI SC | Can | - | - | M |
| 77 | Magic Bullet Cosmo | skin smoothing that keeps detail | PX NB | Can | - | - | M |
| 78 | Magic Bullet Denoiser / DE:Noise | temporal denoise | OT NB PERF | Partly | as Neat (#28): speed, SRC4 on the GPU path | PERF-*, K3 | L |
| 79 | Magic Bullet Film / Renoiser | film stock emulation, grain | PX NB HDR | Can | - | - | M |
| 80 | Particle Illusion | library-driven particle emitters | PX SC GD GI SIM PRM | Partly | render context (seed, shutter), typed params, speed | C1, P1, PERF | XL |
| 81 | 3D Invigorator / ProAnimator | extruded 3D text and logos | GD SC TXT GLY FILE | Partly | GLY for live text; logos from SVG need FILEP | N-GLY, N-FILEP | L |
| 82 | GPU fluid / smoke simulation | 2D/3D fluid and smoke | SIM GPUC GD | Partly | no writable GPU buffers kept between frames (GPUC); CPU wasm only | N-GPUC | XL |
| 83 | Camera rigs / Sure Target-class | target, orbit and dolly rigs from nulls and expressions | DOC UNDO EXP INV | Partly | DOC-EC, INV | D1e, I1e | S |
| 84 | TypeMonkey / Text Evo | kinetic type: text layers per word, plus a camera | DOC UNDO TXT INV PNL | Partly | DOC-EC, INV | D1e, I1e | M |
| 85 | AutoFill-class | fills that grow along shapes and boundaries over time | LI SHP SIM | Partly | growth across frames needs a stable simulation cache; MSK-EC | M1e; N-SIMP | M |
| 86 | Explode Shape Layers-class | split and merge shape-layer contents | DOC SHP UNDO | Partly | DOC-EC; writing shape contents beyond masks needs a `SetValue` path on shape props | D1e | S |
| 87 | Ray Dynamic Color / Texture | palette controller linked to many layers by expressions | DOC EXP PNL INV | Partly | DOC-EC, INV | D1e, I1e | M |
| 88 | Expressionist-class editor | expression code editor panel | PNL DOC EXP | Partly | DOC-EC; no syntax-highlighted code editor widget | D1e; N-CODE | M |
| 89 | iExpressions-class packs | parametrised expressions applied to properties | DOC EXP INV | Partly | DOC-EC, INV | D1e, I1e | S |
| 90 | True Comp Duplicator-class | deep-duplicate comps and replace footage | N-DOC2 | Partly | typed project-item ops (only untyped `DocOp::Command` today) | N-DOC2 | M |
| 91 | Project organisers / batch rename / collect files | tidy, rename and collect projects | DOC N-DOC2 FILE | Partly | DOC-EC; N-DOC2 (folders, items); collecting needs `files.write` | D1e; N-DOC2 | S |
| 92 | FX Console-class | search and apply effects, frame snapshots | CAT DOC INV PNL | Partly | CAT, INV, DOC-EC | I1e, D1e; N-CAT | S |
| 93 | Templater-class data versioning | data file to many comps and renders | DOC N-DOC2 FILE | Partly | DOC-EC, N-DOC2 (duplicate comp, queue renders), FILEP | D1e; N-DOC2 | L |
| 94 | GifGun-class exporters | GIF, WebP, APNG output | IO | Partly | exporter modules (IO) | X1/X1e | M |
| 95 | Render farm managers (Deadline/RenderGarden-class) | split renders across processes and machines | PROC NET | Cannot | PROC, NET | N-NET, N-PROC (owner-gated) | - |
| 96 | GEOlayers-class maps | animated maps from online tile and geo data | NET | Cannot | NET | N-NET, N-PROC (owner-gated) | - |
| 97 | In-app stock browsers | browse, licence and import stock | NET LIC | Cannot | NET, LIC | N-NET, N-PROC (owner-gated) | - |
| 98 | Data-driven charts | bar, line and pie charts from CSV/JSON | PX FILE DOC | Partly | per-instance data file lost on reopen (FILEP); or DOC-EC for shape-based charts | N-FILEP, D1e | M |
| 99 | Cloud generative AI in the comp | text-to-image or video inside the app | NET ML | Cannot | NET | N-NET, N-PROC (owner-gated) | - |
| 100 | AI colour match | match shots with a learned model | ML PX | Partly | ML (native only, no Windows) | N-ML | L |

## 3. Ranked capability gaps

Count = entries in section 2 that are Partly or Cannot and whose **Blocked by** names the gap (an entry can count
for several; Can entries that would merely improve are not counted). "Designed" names the unit; "kit / app" says
where the work is; effort is the gap's own size from the designs (S < 1 day, M 1-3 days, L > 3 days).

| Rank | Gap | Unblocks | Designed | Kit / app | Effort |
|---|---|---|---|---|---|
| 1 | DOC-EC: EC answers the typed document API, one undo per edit, on the current kit | 18 (#9, 14, 15, 35, 36, 40, 41, 43, 44, 45, 46, 47, 48, 51, 52, 53, 55, 58) | yes: D1 landed; D1e + `k/integrate` (STATUS step 2) | app | L |
| 2 | MSK-EC: Bézier masks, mode, feather, expansion, opacity, host coverage in EC | 11 (#4, 7, 11, 13, 17, 20, 21, 32, 35, 36, 59) | yes: M1 landed; M1e | app | M |
| 3 | PERF: Map kernel CPU+GPU, SIMD, bands, memory, native helper speed | 10 (#1, 12, 20, 21, 28, 30, 32, 33, 52, 59) | yes: D-PERF P1/P2 `wip/map` (GPU lowering partway), P4-P9, K3 `wip/native` | kit | M-L |
| 4 | INV: commands with args, clicked target and selection; listeners and timers without a panel | 9 (#9, 14, 41, 44, 46, 47, 48, 51, 55) | yes: I1 `wip/ae-invoke` (done, needs merge); I1e | kit merge + app | M + M |
| 5 | Render context (HDR row): seed, shutter, working space, pixel aspect, span, cancel, stretched-time `Cx::at` | 8 (#1, 12, 19, 20, 21, 24, 30, 34) | yes: C1 `wip/ae-cx` (done, merge half done); C1e | kit merge + app | S + S |
| 6 | ML: host model runtime (GPU inference, model files, memory budget) | 6 (#33, 40, 56, 57, 58, 59) | NOT PLANNED | kit + app | XL |
| 7 | OUT: named second outputs (matte, depth) readable by other layers | 6 (#11, 20, 21, 35, 36, 57) | yes: O1/O1e | kit + app | M + L |
| 8 | BIG/PD: project data beyond 256 KiB per value and 4 MiB per plugin | 5 (#35, 36, 40, 52, 59) | yes: B1/B1e | kit + app | S + S |
| 9 | PRM: choice by id, int, hidden params | 4 (#1, 2, 12, 19) | yes: P1 `wip/ae-choices` (done, merge half done); P1e | kit merge + app | M + M |
| 10 | GLY: glyph and character geometry, text-animator contribution | 3 (#11, 17, 42) | NOT PLANNED | kit + app (`ec/crates/text`) | L |
| 11 | TRN: transition role | 3 (#19, 20, 21) | yes: T1/T1e | kit + app | S + S |
| 12 | NAT on Windows (helper over named pipes, sandbox) | 3 (#28, 40, 56) | FOLLOWUPS "later" (`craft-extensions/docs/kit/FOLLOWUPS.md:11`) | kit | L |
| 13 | GEO: other layers' masks, shapes, text outlines at render time | 2 (#11, 13) | NOT PLANNED | kit + app | M |
| 14 | ARND: audio while rendering | 2 (#2, 61) | NOT PLANNED | kit gate + app | M |
| 15 | IO: importer and exporter modules | 2 (#15, 53) | yes: X1/X1e | kit + app | L + L |
| 16 | NET, LIC | 2 (#50, 51's online library) | out of scope by decision | n/a | n/a |
| 17 | SUP: param supervision and value text in EC | 1 (#24), and any multi-mode effect UI | yes: `wip/caps2` kit side (bugs fixed); D-UI U10 EC side | app | L |
| 18 | AFX: audio effects | 1 (#62) | yes: A1/A1e | kit + app | M + M |
| 19 | TEXF: float textures and > 8192 px images | 1 (#11) | NOT PLANNED | kit + `plugin-wgpu` | M |
| 20 | FILEP: file or asset param saved in the project | 1 (#11) | NOT PLANNED | kit + app (EC has file pickers in `ec/crates/project/src/props.rs`) | S |
| 21 | SRC4, CAT, SHOP, PROC | 1 each (#28, 55, 43, 54) | NOT PLANNED | kit | S-M each |
| 22 | PAD, EXPF, GPUC, persisted sim cache | 0 blocking (they limit #18, #1, #12 and expression-heavy rigs) | NOT PLANNED | kit | S-L |

Reading the table: ranks 1-5 are already designed or written. C1 and I1 are merge work; D1e and M1e are the app
halves of features the kit already has; PERF is in progress. Those five touch 35 of the 43 entries that are not
Can today, and on their own would turn 16 of them into Can (#4, 7, 9, 14, 30, 32, 33, 34, 41, 44, 45, 46, 47, 48,
51 without its online library, 53). The first gap with no design is ML (rank 6); the render-time walls (GLY, GEO,
ARND) follow.

## 3a. What the kit and EffectCraft must add, gap by gap

Designed gaps point at their unit; the shape is in the design and is not repeated. Gaps marked **proposal** have no
design; the shape given is the smallest one that fits the kit's existing rules (types first, one wire addition per
capability, the kit owns validation and permission, the app only translates; D-AE §2) and needs an owner decision
before it becomes a unit.

### Designed or written

- **DOC-EC (D1e, L, app).** Move EC to the current kit (`k/integrate`, STATUS step 2), then a new
  `ec/crates/plugin/src/doc.rs` turns one `DocEdit` into one `engine.batch` and answers `DocRead` from `comp.info`,
  `layer.tree`, `keys.info`, `markers.list`. Port Pulse, Glide, Curves presets, Cookbook Pin and Tracker onto it
  (D-AE §2.3, unit D1e). Proof tests named there: `a_doc_edit_is_one_undo_step`,
  `a_failing_step_rolls_back_and_leaves_no_layer`.
- **MSK-EC (M1e, M, app).** `MaskShape` gains tangents, mode, feather, expansion and opacity from the `Value::Path`
  EC already reads (`ec/crates/render/src/masks.rs`); `EffectHost::mask_coverage` wraps the app's own coverage; the
  adapter's `masks()` (`ec/crates/plugin/src/effects.rs:403-411`) stops flattening. Proof:
  `plugin_mask_coverage_equals_the_layer_mask_cut`.
- **PERF (D-PERF P1-P12, K3, kit).** Finish the Map GPU lowering on `wip/map` (three files were uncommitted when
  the run stopped, STATUS), then P4 SIMD builds, P5/P7/P8 bands and deadline, P9 memory budget; K3 native lanes on
  `wip/native`. Heavy entries (#28 denoise, #30 flow, #52 mesh track) need these to be usable at 1080p and above.
- **INV (I1 + I1e, kit merge + app).** Merge `wip/ae-invoke` (it duplicates id types from `doc.rs`; dedupe on
  merge, STATUS). EC fills `Invoke` from menus, context menus, shortcuts, toolbar and `plugin.run`, delivers topics
  and timers to plugins with no panel, and lets `plugin.run` open forms (`ec/crates/plugin/src/panels.rs`).
- **Render context (C1 + C1e, kit merge + app).** Merge `wip/ae-cx`; EC fills the new `RenderCx` fields from
  `EffectEnv` in `render_cx` (`ec/crates/plugin/src/effects.rs:336-351`, which copies 11 fields today) and answers
  `ParamsAt.comp_time`; fix Time Warp's speed integral (`ec/plugins/timewarp/src/lib.rs:25`).
- **OUT (O1 + O1e).** `EffectSpec::outputs`, `RenderCx.output`, cache key includes the output; EC adds a "Show"
  choice and "Output: name" in layer-param sources and track mattes (D-AE §2.6).
- **BIG (B1 + B1e).** `PluginData` values become `Arc<[u8]>` (`ec/crates/project/src/plugin_data.rs`) so edits stop
  copying them; then caps rise to 16 MiB per value, 1024 keys, 256 MiB per plugin (`wire.rs:1614-1617`).
- **PRM (P1 + P1e).** Merge `wip/ae-choices`; EC maps `Choice` to a choice row stored by id, `Int` to a zero-decimal
  slider, `hidden` to a hidden row, and migrates saved popup indices once.
- **TRN (T1 + T1e), IO (X1 + X1e), AFX (A1 + A1e), SUP (`wip/caps2` + D-UI U10), hooks (H1 + H1e).** As designed in
  D-AE §2.5, §2.10, §2.8 and D-UI §2.7. H1e matters for exporters and pre-flight checks: hooks get an empty host in
  EC today (`ec/crates/plugin/src/hooks.rs:6-8`).
- **NAT on Windows (FOLLOWUPS "later").** Helper over a named pipe instead of a Unix socket
  (`cx/plugin-helper/src/native.rs:136`), and a Windows sandbox (job object and restricted token class). Same
  ticket should check the macOS `sandbox-exec` profile covers GPU and model-file access a native ML plugin needs.

### Not planned (proposals)

- **ML: host inference service (kit + app, XL).** Two shapes. (a) Native plugins bring their own runtime: works on
  macOS and Linux today, no new kit code, but no Windows, and each plugin ships its own GPU
  stack. (b) The kit defines `HostCall::Infer { model: ModelRef, inputs: Vec<Tensor> } -> Vec<Tensor>` with models
  from the bundle or a picked file (no network), a per-plugin memory budget beside D-PERF P9, refused while
  rendering unless the effect declares `.infers(model)`; EC answers it with the candle stack it already ships in
  `ec/crates/sam2` and `ec/crates/segment`. (b) keeps AI plugins sandboxed and on every OS. Recommendation: (b),
  after DOC-EC and PERF.
- **GLY: glyphs and text animators (kit + app, L).** `HostCall::Glyphs { param, time } -> Vec<Glyph { outline:
  BezierPath, advance, line, index }>` for a text layer named by a layer param, plus a `TextAnimator` contribution
  called with the character index and range selection and returning a per-character transform, colour and opacity.
  EC hooks it where `ec/crates/text/src/selectors.rs` applies its own animators.
- **GEO: other layers' geometry at render time (kit + app, M).** `EffectSpec::reads_geometry(param)` and
  `HostCall::Geometry { param, time } -> Vec<MaskPath>` (masks, shape paths, and text outlines once GLY exists). The
  declaration lets the cache key on that layer's geometry, as `.reads_scene()` does for the scene
  (`runtime/gate.rs` `undeclared`). EC answers from `masks.rs` shapes and shape-layer contents.
- **ARND: audio at render time (kit gate + app, M).** `EffectSpec::reads_audio(param)` and
  `HostCall::AudioAt { param, time, window, bands: Option<u32> }` returning samples or band energies; allowed in
  `Origin::Render` only when declared, cache keyed on the audio source. EC renders the window with
  `ec/crates/render/src/audio.rs`.
- **TEXF (kit + `plugin-wgpu`, M).** `upload_image` variants for RGBA16F and RGBA32F, `GpuTexture.format`, and
  `MAX_IMAGE_SIDE` 16384 under the D-PERF memory budget (`host.rs:134`).
- **FILEP (kit + app, S).** `ParamKind::File { extensions }` saved as a path plus content digest; the app relinks a
  moved file on open and keeps the read grant with the project, so a rendering effect reads its own file with no
  `files.read`. EC already has a file param kind in `ec/crates/project/src/props.rs:53`.
- **GPUC (kit + `plugin-wgpu`, L).** `PlanData::Storage { size, keep: Option<String> }`: a storage buffer that
  passes read and write, optionally kept per instance between frames like `remember`. Lets particle, fluid and
  cloth simulations stay on the GPU; needs a CPU fallback rule (D-PERF device-lost work).
- **Persisted simulation cache (kit, M).** `cx.remember_persistent(name, bytes)` stored in the plugin cache folder,
  keyed by instance, effect version and `param_history`; lets long simulations survive reopening a project.
- **CAT (kit + app, S).** `DocRead::Catalogue -> Vec<CatalogueItem { id, name, category, kind }>` for app commands,
  effects and presets, so launchers (#55) can list and search what they run.
- **SHOP (kit + app, L).** A `ShapeOp` contribution (paths in, paths out, per frame) that EC's shape contents stack
  calls like its own operators.
- **EXPF (kit + app, M).** Plugin-registered pure expression functions, called by `ec/crates/expr` under the
  interactive deadline. Not blocking any entry; rigs work with text expressions.
- **SRC4 and PAD (kit, S each).** Raise `MAX_SOURCE_FRAMES` (`wire.rs:946`, tied to `MAX_TEXTURES` 16) and
  `MAX_PADDING` (`wire.rs:911`) once D-PERF P9's memory budget exists.
- **PROC (none).** Background rendering belongs to the app (a second EC process driven by the render queue,
  `ec/crates/engine/src/render_queue.rs`), not to a plugin capability.

## 4. Ten reference plugins to build first

Each proves a capability set no current reference plugin proves, and is a product people use. Our names; the
"class" column is only a planning reference.

| # | Our proof plugin | Class | Proves | Why first |
|---|---|---|---|---|
| 1 | Rig assistant (bones, IK nulls, controllers with expressions) | Duik-class (#44) | DOC-EC, UNDO, EXP, INV end to end in EC | The largest group (12 scripts) waits on exactly this; proves a multi-step edit is one undo with no orphans |
| 2 | Particle system v2 (extend Ember) | Particular-class (#1) | C1 shutter and seed, P1 int and choice, GI, SIM with expressions present | Highest-demand effect class; fixes Ember's checkpoint bug under expressions |
| 3 | Clean Key (matte + image outputs) | Keylight-class (#37) with O1 | O1/O1e, track mattes from a plugin output | D-AE already names `plugins/keyer`; outputs unblock keying, depth and AOV tools |
| 4 | Surface tracker with corner pin and mask export | Mocha-class lite (#35) | B1/B1e long tracks, D1e `SetKeys` and `SetMask` in one undo, tasks reading frames | Extends Tracker; tracking is the most-cited gap after rigging |
| 5 | Stroke and saber along masks | 3D Stroke / Saber-class (#7, #17) | M1e Bézier masks and coverage, scene camera | Closes MSK-EC with a visible test (curved strokes without polyline facets) |
| 6 | Flow retime and motion blur | Twixtor / RSMB-class (#30, #31) | C1 comp time on stretched layers, shutter, many other-time frames, PERF Map | Fixes Time Warp's speed integral and proves time effects are correct |
| 7 | Temporal denoise | Neat-class (#28) | PERF (Map, SIMD, bands), CPU multi-frame windows, analysis panel, K3 native | The hardest speed case; tells us whether wasm is enough or native is needed |
| 8 | Look designer | Looks-class (#24) | C1 working space, U3 widgets, U4 state on open, U10 supervision | Proves a full editor UI and colour-managed grading in one plugin |
| 9 | Transition pack (wipes, glitch, light leak) | Universe-class transitions (#19) | T1/T1e | Cheapest unit (S + S) with a large product surface; D-AE names `plugins/wipe` |
| 10 | Preset pack applier with thumbnails | Animation Composer-class (#41, #51) | D1e apply effect + keys + expressions, I1e selection, panel thumbnails | Turns data-only presets into full animation presets; proves preset packs in the catalogue |

Next after these: model renderer (#11, needs TEXF, GEO, GLY decisions), audio echo (#62, A1), flipbook
importer/exporter (X1, D-AE), audio-to-keys v2 (Pulse on D1e).

## 5. Impossible or out of scope, plainly

- **No paid or licence-key plugins in the catalogue.** Anything whose value is a licence server, activation or
  a paid content library (#51's online library, commercial preset stores) is out. Free equivalents are in scope.
- **No network today.** `Permission` has no network entry (`manifest.rs:92-103`); the Linux helper removes network
  by namespace and seccomp (`plugin-helper/src/sandbox/linux.rs:15,50`). So: no live links to other apps (#50),
  no cloud AI, no model downloads (weights come from a user-picked file), no update checks inside plugins, no
  online preset or stock browsers.
- **Native plugins: no Windows.** Windows shows native plugins as unavailable
  (`docs/kit/IMPROVE.md:8`; helper uses Unix sockets, `plugin-helper/src/native.rs:136`). On macOS the helper only
  closes inherited descriptors (`sandbox/macos.rs:6-16`), so a native plugin runs with the user's rights. Every
  entry that needs native speed or an ML runtime (#28 at full speed, #40, #56, #57, #59) is macOS/Linux only until
  that lands.
- **AE binaries and AE scripts do not load.** We build behaviour-equivalent plugins in our own words; the kit does
  not load third-party plugin binaries. EffectCraft has its own AE-style scripting engine with ScriptUI
  (`ec/crates/script`, `script.run` command), but it is an app feature, not part of the kit, and running
  third-party scripts through it is an owner decision, not something this map assumes.
- **Proprietary scene formats and renderers** (#15) are out; open formats through X1 importers are the substitute.
- **Not planned by any design** (need an owner decision before they become units): ML runtime, GEO, GLY, ARND,
  TEXF, FILEP, CAT, SHOP, EXPF, PROC, SRC4, PAD, persisted simulation cache, GPU compute with writable buffers
  (GPUC: today a GPU simulation must run on the CPU and upload instance buffers each frame).

## 6. Things worth knowing

1. EffectCraft cannot use two kit features that landed today: the document API and full masks. Its pin
   (`df49f495`) predates both. `k/integrate` (STATUS step 2) is the one change that unblocks the most entries.
2. EffectCraft already has, as built-ins, much of what this list sells as plugins: a Keylight-style keyer
   (`ec/crates/effects/src/keylight.rs`), point, planar-style and 3D camera tracking and Roto Brush
   (`ec/crates/track`), SAM 2.1 segmentation on candle (`ec/crates/sam2`), Lottie import and export
   (`ec/crates/lottie`), `.aep` import and export (`ec/crates/aep`), AE-style expressions (`ec/crates/expr`) and
   scripting with ScriptUI (`ec/crates/script`). For several entries (#37, #40, #53) the product question is
   whether a plugin adds anything over the built-in.
3. A rendering effect is deliberately walled off from the document, audio and other layers' geometry
   (`runtime/doc.rs:7`, `gate.rs:12`), so cached frames stay valid. That one rule is why Form, Plexus, Saber-on-text
   and audio spectrum are Partly. Lifting it needs dependency tracking: the effect must declare what it reads,
   as it already does for scene and aux (`gate.rs` `undeclared`).
4. GPU plans take buffers only from the guest (`PlanData` `wire.rs:965-969`); there is no GPU-resident state
   between passes or frames. Particle and fluid systems simulate on the CPU in wasm.
5. Textures uploaded by plugins are 8-bit (`host::upload_image(.., rgba8)`, `host.rs:136`), which limits HDR
   environment maps and float LUT textures on the GPU path; the CPU path reads float layer pixels.
6. A file the user picks for an effect stays readable only for the running session (`serve.rs:86-99`); after
   reopening a project the plugin needs the broad `files.read` permission to read its own LUT or model.
