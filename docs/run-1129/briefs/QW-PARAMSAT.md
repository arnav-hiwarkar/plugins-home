# QW-PARAMSAT (test host gap): animated params and param history in `Render`
REPO kit. BASE kit `run/integ` 18457da (has `qw-stack`; `plugins` once INTEG lands). Mac. Run before 2 to 5 (same file).
FILES `crates/plugin-host/src/testing.rs:464-466` (`host_params_at` returns the same params at every time with `history: Some(0)`) and `Render` (`:955-1100`): add `Render::params_at(impl Fn(f64) -> Value + Send + Sync)` (layer time to params JSON, like `source_at`) and `Render::history(Option<u64>)`; the defaults stay as today.
TEST  `an_effect_reading_params_at_another_time_sees_the_keyed_value` (a probe effect writes `cx.at(t).f("x")` into a pixel; two times, two values), `a_render_with_no_param_history_reaches_the_plugin_as_none` (lets Ember's RP-4 case be tested on the kit host).
GATE  plugin-host: check, clippy, fmt, nextest `testing`.
