# QW-TIMELIMIT (board "Later"): a typed time-limit error
REPO kit. BASE kit `plugins` after the break (else `run/api3-land`). Mac.
FILES `crates/plugin-host/src/plugin.rs:150-165` (`PluginError`): add `TimeLimit`; `:1009` returns it; `:511` matches it instead of `why.contains("time limit")`; grep `plugin-host/src/runtime` for every other place a fuel or epoch stop becomes `Trap` and return `TimeLimit` there. Text stays "the plugin passed its time limit". EffectCraft matches only `Cancelled` (checked), so no app change.
TEST `a_render_past_its_time_limit_is_a_time_limit_error` (probe plugin's slow effect, small limit, `Err(PluginError::TimeLimit)`); the K9 memo test (a time-limit stop is not remembered as a failure) stays green.
GATE plugin-host, plugin-helper: check, clippy, fmt, nextest `budget|memo|failed|time_limit`.
