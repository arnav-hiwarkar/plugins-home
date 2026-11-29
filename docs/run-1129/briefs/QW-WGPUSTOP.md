# QW-WGPUSTOP (RT-20): the loop-cap stop list lives in `PluginGpu`, not a static
REPO kit. BASE kit `plugins` after the break (else `run/api3-land`). Mac (Metal).
FILES `crates/plugin-wgpu/src/guard.rs:19,63` (`static STOPPED`, `fn stopped`): a `Mutex<BTreeSet<u64>>` field on `PluginGpu` (`lib.rs`), passed to `ShaderGuard`/`cap_loops` callers in `shaders.rs` and `run.rs`. Public API unchanged, so EffectCraft's `gpu` crate needs no edit (confirm with check on `effectcraft-gpu` through a local patch).
TEST `two_plugin_gpus_keep_their_own_stopped_shaders` (shader stopped on one `PluginGpu` still runs on a second); skip cleanly with a message when no adapter, as the crate's GPU tests do.
GATE plugin-wgpu: check, clippy, fmt, nextest; check on ec `effectcraft-gpu` with the patch (not committed).
