# QW-CHECKTYPED (PluginError cleanup): `craft-ext check` reads a typed load error, not its text
REPO kit. BASE `run/integ` (has QW-MISPLACED, which edits the same lines). Mac.
FILES `crates/cli/src/check.rs:29` (`error.strip_prefix("the plugin could not be loaded: ")`); `crates/plugin-host/src/testing.rs:735` (`TestPlugin::load` returns `String`): add `TestPlugin::try_load(&Bundle) -> Result<TestPlugin, PluginError>` (`load` stays, as a wrapper, so no plugin test changes); `check.rs` matches `PluginError::Load(detail)`.
TEST  `check_names_the_contribution_a_load_error_comes_from` (existing behaviour kept, now through the typed path) and `a_load_error_whose_text_changes_is_still_reported_as_a_load_error` (wrap a `Load` with a different message: still classed as load).
GATE  cli, plugin-host: check, clippy, fmt, nextest `check`.
