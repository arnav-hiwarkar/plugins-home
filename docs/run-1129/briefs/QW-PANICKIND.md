# QW-PANICKIND (PluginError cleanup): a guest panic is found by its log kind, not its text
REPO kit. BASE `run/integ` (has QW-TIMELIMIT in `plugin.rs`). Mac. Last in the batch.
FILES `crates/plugin-sdk/src/abi.rs:210-228` (the panic hook logs `LogLevel::Error` with text "the plugin panicked …"); `crates/plugin-host/src/plugin.rs:974-985` (`logged` finds the line by `starts_with("the plugin panicked")`). Add `LogLevel::Panic` (wire: serialised `"panic"`; the host reads an unknown level as `Error`, so older hosts keep working); the hook logs at `Panic`, `logged` finds `level == Panic`. Text unchanged.
TEST  `a_guest_panic_becomes_the_traps_message` (existing behaviour, through the level), `a_log_line_that_starts_with_the_panic_words_is_not_taken_for_a_panic` (a plugin logging "the plugin panicked" at `Error` then failing keeps its own error).
GATE  plugin-sdk, plugin-host: check, clippy, fmt, nextest `panic|trap|log`.
