# P1-PROOFS: order of the six Phase 1 proof plugins

| Order | Brief | Lane | Plugin tests start | In-app proof needs |
|---|---|---|---|---|
| 1 | [P1-STROKE](briefs/P1-STROKE.md) | Render | now (after the break) | nothing more |
| 2 | [P1-PARTICLES](briefs/P1-PARTICLES.md) | Render | now | RP-4 host fix (`effects.rs`, after S-ECADAPT) |
| 3 | [P1-PRESETS](briefs/P1-PRESETS.md) | Kit-2 | now | S-DOCe |
| 4 | [P1-ORGANISER](briefs/P1-ORGANISER.md) | Kit-2 | now | S-DOCe, N-DOC2e |
| 5 | [P1-RIG](briefs/P1-RIG.md) | Kit-2 | after I1e | S-DOCe, I1e |
| 6 | [P1-PALETTE](briefs/P1-PALETTE.md) | Render | after I1e | N-CATe, I1e |

All tests run on the kit test host and `FakeDoc` of kit `run/api3-land` (motion-keys and testhost-scene merged in), with `doc_check::check_edit` against `motion::schema("effectcraft")`. Each plugin is one new folder under `ec/plugins/` (Ember is extended in place), so the lanes never share files.
