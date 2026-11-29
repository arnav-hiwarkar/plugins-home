# QW-PLACEMENT (test host gap): layer placement in `Render`
REPO kit. BASE `run/integ`, after QW-TESTAUDIO (same file). Mac.
FILES `crates/plugin-host/src/testing.rs:671-673` (`SceneHost::placement` always `None`): `Render::placement(param, LayerPlacement)` (several allowed, keyed by param); answered at any comp time.
TEST  `an_effect_reads_the_placement_the_test_gives_its_layer_param` (probe effect returns the placement's position in a pixel), `a_layer_param_with_no_placement_still_reads_none`.
GATE  plugin-host: check, clippy, fmt, nextest `testing`.
