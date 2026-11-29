# P1-STROKE: stroke along masks (Saber class). Starts now. Lane Render (archbox), after the check crates.
PATH  new crate `ec/plugins/stroke` (`craft-ext new --template effect`, api 3, pinned like the other plugins). BASE ec `plugins` after the break.
KIT   `EffectSpec.reads(Read::Masks)`, `Cx::masks()` (Bézier `MaskPath` with tangents, feather, mode: M1/M1e), `Cx::mask_coverage(Some(i))`, `TimeCx` for animated params, `RasterCx` scale. Params: mask (`ParamKind::Mask`), width, colour (sRGB on the wire, `from_srgb`), start/end/offset (trim), glow, taper.
DO    Sample each mask's Béziers by arc length; draw a capped, tapered line between start and end; glow as a separable blur of the stroke only. Scale widths by `cx.scale`.
TEST  test host (`TestPlugin::render("stroke").mask_path(..)`): `a_stroke_follows_a_bezier_mask_and_end_trims_it` (pixels on the curve lit, off it dark; `end = 0.5` lights only the first half by arc length), `a_stroke_at_half_preview_scale_matches_full_scale_downsampled` (tolerance 2 levels).
PROOF in app: a Saber-style stroke follows an animated Bézier mask in the windowed app (RULES 21 screenshot).
DEPS  none beyond the break (M1e landed). Touches only `plugins/stroke/**` and `plugins/README.md` (one section).
