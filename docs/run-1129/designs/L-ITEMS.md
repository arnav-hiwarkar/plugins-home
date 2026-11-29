# L-size items left after the 39 units (architect, run-1129)

| # | Item | Value | Design | Note |
|---|---|---|---|---|
| 1 | PROOF-APP: in-app proof harness, then every owed proof (F7, each landed unit's in-app step, the P1 proofs) | Top: no unit counts as done in the app without it (RULES 21); unblocks the Phase 0 and Phase 1 exits | [PROOF-APP](PROOF-APP.md) | Mac only (window + Metal); integrator or verifier lane |
| 2 | UI-SPLIT: split `effectcraft-ui-egui` (5.7 MB source, 1,714 tests) into leaf crates | Second: every ui-egui unit gates in 35 to 45 min; the split cuts local and CI builds for the whole team | [UI-SPLIT](UI-SPLIT.md) | Starts after S-ECADAPT 4c, I1e and REG 5c leave ui-egui |
| 3 | S-ECADAPT-REG steps 5, 5b, 5c, 6 | Last process statics; two sessions in one process | brief `S-ECADAPT-REG.md` (done) | Kit-2 |
| 4 | I1e rest (context menus, palette, shortcuts, listeners, timers) | Unblocks P1-RIG, P1-PALETTE and 13 of the 22 Phase 1 entries | brief `I1e.md` (done) | after S-ECADAPT |
| 5 | P1-RIG + P1-PALETTE | Phase 1 exit (rig in one undo step) | briefs (done) | M each, after I1e (and N-CATe for the palette) |
| 6 | N-ARND: effects read audio (`Read::Audio` while rendering) | Pulse-in-render, spectrum and Form-class plugins; QW-TESTAUDIO found it | next design: `designs/N-ARND.md` (ROADMAP §8.5 sketch: gate, `AudioAt`, cache key over `heard_layers`) | kit + ec `effects.rs`, after REG |
| 7 | RP-4: param history when a param has an expression | Ember v2 in-app proof; every sim plugin | next design: `designs/RP4-HISTORY.md` (what the history hash covers when an expression can read time or other layers) | ec `effects.rs`/render, after REG |
| 8 | PROOF-22 follow-up: proof plugins for the Phase 1 entries the six P1 plugins do not cover (Echospace, Newton, Joysticks, Ease and Wizz, camera rigs, TypeMonkey, Templater, data charts, Explode Shape, Rubberhose) | Phase 1 exit "the 22 entries have their proof" | one page after A4's PROOF-22 audit lands | many M plugin units, Render + quick lanes |
| 9 | `&'static EffectSpec` everywhere (`spec_of` leaks one spec per registration) | Memory and reload hygiene | later; no design this run | touches ~240 `find` sites again |

Not L (answered inline): the palette's copy of `docs::APPLY_PRESET` goes away by naming the prop in EffectCraft's schema (`effect` kind, read-only `apply_preset` action prop) so plugins find it by `Find`; kit test-host `PropSpec` limits and `FakeDoc` colours are quick wins; SAVEDID-K (`wip/SAVEDID` ff8e40d) is M and waits for an owner yes. Out of run scope: the adoption track (FilmCraft first), `wip/native`, `wip/map`, `wip/caps2`, `wip/ui-widgets`, catalogue signing.
