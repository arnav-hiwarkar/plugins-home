# QW-MISPLACED (SDK-12): a misplaced builder modifier is a load error, not a panic in `export!`
REPO kit. BASE kit `plugins` after the break (else `run/api3-land`). Mac.
FILES `crates/plugin-sdk/src/plugin.rs:91` (`fn misplaced -> !`) and its 4 callers (`:205,213,223,270`): the builder keeps the first misuse in a `misuse: Option<String>` field and returns `self`; `Describe` answers it as the plugin's error, so the host shows a load error naming the modifier and the kinds it fits. `craft-ext check` reports it the same way (`crates/cli/src/check.rs`).
TEST `a_misplaced_modifier_is_a_load_error_naming_it` (plugin-host `testing::TestPlugin` with `.icon(..)` before any item: load fails, message names `icon` and `panel, command, tool`).
GATE plugin-sdk, plugin-host, cli: check, clippy, fmt, nextest `describe|check`.
