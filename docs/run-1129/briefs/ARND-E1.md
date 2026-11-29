id / size / lane type: ARND-E1 / M / normal    deps: ARND-K2, S-ECADAPT-REG, RP4-1
repo(s) and base: ec, origin/plugins
goal: a plugin effect in EffectCraft reads the audio of the layer its param picks, and muting it redraws the frame
design: ../designs/N-ARND.md step E1
owns: crates/effects/src/lib.rs (`EffectHost::audio_key`), crates/render/src/fx_host.rs (`audio_key`),
  crates/plugin/src/effects.rs (render host audio and `read_key`), a probe fixture effect and its tests
reads: fx_host.rs `audio`; effects.rs `TimeReadsHost`; project `heard_layers`, `picked_layers`
tests: `an_effect_reads_audio_from_the_layer_its_param_picks`, `muting_the_source_redraws_an_audio_frame`
packages: effectcraft-plugin effectcraft-render effectcraft-effects    filter: test(audio)
done when: both tests pass; the key hashes layer id, source, timing, audio switch, levels and time remap
not in scope: Pulse rendering in-effect, other layers' audio through expressions, kit code
