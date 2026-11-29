id / size / lane type: ARND-K2 / S / quick    deps: ARND-K1
repo(s) and base: kit, origin/plugins
goal: a declared audio read changes the render cache key when the audio changes, in the test host
design: ../designs/N-ARND.md step K2
owns: crates/plugin-host/src/testing.rs (`read_key` for `Read::Audio`), its test file
reads: testing.rs `read_key`, `Render::audio`; plugin-host cache_key
tests: `a_declared_audio_read_changes_the_cache_key_when_the_audio_changes`
packages: craft-plugin-host    filter: test(cache_key)
done when: the test passes and an effect that declares no audio read keeps its key
not in scope: gate, SDK, EffectCraft
