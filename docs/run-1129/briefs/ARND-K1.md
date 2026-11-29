id / size / lane type: ARND-K1 / M / normal    deps: none    (ROADMAP Phase 4, audio: orchestrator took it; owner to confirm)
repo(s) and base: kit, origin/plugins
goal: a rendering effect reads audio through a declared layer param, within named bounds
design: ../designs/N-ARND.md step K1
owns: crates/plugin-sdk/src/{wire.rs,effect.rs}, crates/plugin-host/src/runtime/gate.rs,
  crates/plugin-host/src/testing.rs (`Render::audio`), a new crates/plugin-host/tests/it/render_audio.rs and its `mod` line
reads: wire.rs `Read::Audio`, `AudioRequest`; gate.rs render refusals; testing.rs `TestPlugin::audio`
tests: `audio_at_is_refused_unless_declared`, `a_render_reads_audio_through_its_declared_layer_param`,
  `an_audio_window_past_its_bound_is_refused`, `reads_audio_on_a_non_layer_param_is_refused_at_load`
packages: craft-plugin craft-plugin-host    filter: test(audio)
done when: the four tests pass; duration <= 2 s, |start - frame time| <= 30 s, rate 8000..=96000; `AudioRequest.param`
  is `#[serde(default)]`; every `AudioRequest` literal in the kit, effectcraft and its plugins is fixed or listed
not in scope: cache key (ARND-K2), EffectCraft (ARND-E1), `AudioForm`, tests/it/motion_reads.rs
