# QW-TESTAUDIO (test host gap): plugins can read audio in kit tests
REPO kit. BASE `run/integ`, after QW-PARAMSAT (same file). Mac.
FILES `crates/plugin-host/src/testing.rs:657-659` (`TimeReadsHost::audio` always `Err("audio is not available here")`): add `TestPlugin::audio(impl Fn(&AudioRequest) -> Result<Samples, String> + Send + Sync + 'static)`, kept and answered like `frames` (`:783`); without it the error stays.
TEST  `a_command_reads_the_audio_the_test_supplies` (probe command asks for 1 s at 48 kHz; the request it got is recorded and the sample count matches), `a_render_reads_audio_through_a_declared_audio_param` (`Read::Audio`).
GATE  plugin-host: check, clippy, fmt, nextest `testing`. Report whether Pulse's tests can drop their own stub (do not change `ec/plugins`).
