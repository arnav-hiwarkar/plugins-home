# QW-HELPERENV (HLP-1, S1): apps ignore `CRAFT_PLUGIN_HELPER`
REPO kit. BASE kit `plugins` once the API 3 break lands (until then `run/api3-land` d5f729f). Mac.
FILES `crates/plugin-host/src/runtime/helper.rs:196-202` (`executable`): split out `fn helper_path(over: Option<OsString>, allowed: bool, exe: &Path) -> PathBuf`; the env var counts only with a new `plugin-host` feature `helper-override`, enabled by `crates/cli/Cargo.toml` and the `[dev-dependencies]` of plugin-host and plugin-helper tests. No app enables it.
TEST `an_app_build_ignores_the_helper_override` (unit test on `helper_path`: `allowed = false` returns the path beside `exe` even when `over` is set); the existing helper tests stay green.
GATE plugin-host, plugin-helper, cli: check, clippy, fmt, nextest `helper`.
