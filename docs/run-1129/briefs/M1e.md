# M1e: full masks for plugins
GOAL   Plugins read EffectCraft masks with curves, mode, feather, expansion and opacity, and can ask for coverage.
LANE   Render, Mac. REPO ec. Branch `run/M1e` from `origin/plugins` after F3d lands; worktree `wt/M1e`; target `wt/.target/render-ec`.
READ   effectcraft-completion §7 row 15 and §6 row "Masks"; kit `crates/plugin-sdk/src/mask.rs` (`MaskPath` fields), `crates/plugin-host/src/host.rs` `masks`, `mask_coverage`; ec `render/src/masks.rs` `shapes`, `apply`; `crates/plugin/src/effects.rs` `masks()` (it flattens today).
DATA   EffectCraft's mask shape mapped one-to-one onto the kit `MaskPath` (vertices, ins, outs, mode, feather, expansion, opacity).
STEPS  1. `masks()` maps the layer's masks without flattening. 2. `mask_coverage(mask, rows, size)` answers from `render/src/masks.rs` so it equals the layer's own mask cut.
OWNS   `crates/plugin/src/effects.rs`, `crates/render/src/masks.rs` (add a public coverage fn only if missing). NOT `gpu/**` beyond F3d.
DONE   new `plugin_mask_coverage_equals_the_layer_mask_cut`; gate on `effectcraft-plugin`, `effectcraft-render`.
