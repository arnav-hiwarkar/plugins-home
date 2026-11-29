# READY: run-1129, closed to new units (planner)

Updated ~19:45, 2026-11-29. Owner decision: no new units this run; it ends at 39/39 plus one green final batch. Briefs: `briefs/<id>.md`.
Paths: `cx/` = kit `crates/`, `ec/` = EffectCraft `crates/`, `pl/` = EffectCraft `plugins/`.

## Next run queue

Start only after this run's final batch is green; a dep on a unit below "In flight" is met only if that unit landed.

**Critical path:** DOC-TEXT, then PE-DATA and PE-TEXT. It followed S-ECADAPT and S-ECADAPT-REG, which finish in this run.
PROOF-APP (five M steps, [design](designs/PROOF-APP.md), not briefed) is a longer chain to the in-app exit proofs and the architect's top item: start step 1 beside it.

In order:
1. PROOF-APP step 1 (brief it first).
2. DOC-TEXT, then PE-DATA, PE-TEXT.
3. Phase 1 plugins: PE-CAMRIG, PE-EXPLODE, PE-TAO at once; P1-RIG, PE-MOTION, PE-ECHO, PE-PHYSICS once I1e is in.
4. Shape expressions: QW-FAKECOLOR, then DOC-SHAPEEXPR (brief it), then PE-LIMB, PE-CONTROLS.
5. S1 security: QW-QUARANTINE, then QW-SYMLINK; QW-SAMESERIAL.
6. RP4-1, then RP4-2.
7. UI-SPLIT ([design](designs/UI-SPLIT.md), not briefed), then the other quick wins.
8. ARND-K1, K2, E1: ROADMAP Phase 4 audio; owner to confirm first.

### Shape expressions: the architect's answer (option a), to brief next run

- **DOC-SHAPEEXPR** (M, kit, feature; after QW-FAKECOLOR, same locks on `doc_core/motion.rs` and `testing/doc.rs`, plus `doc_check.rs`):
  `shape-group`, `shape-path`, `shape-fill` and `shape-stroke` may parent an `expression`
  (`Create { kind: EXPRESSION, parent: <shape ref>, props: prop = <that kind's own prop> }`). `check_edit` refuses a prop the parent
  kind does not list as animatable. `FakeDoc` does the same and refuses a layer expression on a prop the layer's schema lacks.
  Tests: `an_expression_on_a_shape_fill_names_the_fill_not_a_path`, `an_expression_on_a_prop_the_parent_kind_lacks_is_refused`,
  `fakedoc_refuses_a_layer_expression_on_a_path_the_schema_lacks`.
- **DOC-SHAPEEXPR-E** (M, ec `engine/src/docs/edit.rs`, after DOC-TEXT): the `create` arm resolves a shape node with the lookup
  `Set` already uses, then runs the existing expression command. Test: `an_expression_on_a_shape_fill_is_one_undo_step_and_reads_back`.
- PE-LIMB and PE-CONTROLS need only the kit unit, with EffectCraft pinned to it. This replaces the "report the gap" lines in their briefs.

## In flight this run

| id | size | lane | deps | owns | status |
|---|---|---|---|---|---|
| S-ECADAPT (+ controls fix, 4c fix) | L step | feature | - | ec/plugin/**, engine plugin files, project plugin data, ec/ui-egui dock, state, control, plugin panels | in flight (UI coder, P1) |
| S-ECADAPT-REG 5-6b | M steps | feature | S-ECADAPT | ec/effects, render/{lib,pipeline}.rs, gpu/src, aep, engine registry sites and docs.rs lines, plugin/{effects,manage,data_only}.rs, script, lottie, automation, ui-egui find sites | in flight (Kit-2) |
| I1e (review fix) | M | feature | S-ECADAPT | ec/plugin/panels.rs, engine cmd/plugin.rs and shortcuts.rs, ui-egui plugin commands, timeline, viewer, frame; render fx_host.rs, reads.rs | in flight (P1) |
| N-CATe | M | normal | S-ECADAPT | ec/engine docs.rs `catalogue`, tests/docs.rs | in flight (batch 4) |
| P1-PALETTE + QW-PRESETVALUES (review fix) | M | normal | I1e, N-CATe | pl/palette, ec/engine docs/edit.rs | in flight (UI coder) |
| U-CI | M | normal | - | `.github/workflows/run-gate.yml` x3, `.config/nextest.toml` x3, ec rust action | in flight |
| QW-CONFKIT | S | quick | - | cx/plugin-adapter conformance | in flight (kit integ 85982bb) |
| QW-SCHEMAPRESET | S | quick | - | cx doc_core.rs, motion_reads.rs; its ec half | in flight (kit integ 85982bb) |

## Next run, in queue order

| id | size | lane | deps | owns | status |
|---|---|---|---|---|---|
| DOC-TEXT | M | feature | N-CATe, QW-PRESETVALUES, S-ECADAPT-REG | ec/engine docs.rs, docs/edit.rs, tests/docs.rs | next-run |
| PE-DATA | M | feature | DOC-TEXT | pl/data | next-run |
| PE-TEXT | M | normal | DOC-TEXT | pl/type-beats | next-run |
| PE-CAMRIG | M | normal | - | pl/camera-rig | next-run |
| PE-EXPLODE | M | normal | - | pl/explode | next-run |
| PE-TAO | M | normal | - | pl/stroke | next-run |
| P1-RIG (old brief) | M | feature | I1e | pl/rig | next-run |
| PE-MOTION | M | normal | I1e | pl/motion-tools | next-run |
| PE-ECHO | M | normal | I1e | pl/echo | next-run |
| PE-PHYSICS | M | normal | I1e | pl/physics | next-run |
| QW-FAKECOLOR | S | quick | - | cx/plugin-sdk doc.rs, doc_core/motion.rs; plugin-host testing/doc.rs | next-run |
| PE-LIMB | M | normal | DOC-SHAPEEXPR (to brief) | pl/limb | next-run |
| PE-CONTROLS | M | normal | DOC-SHAPEEXPR (to brief) | pl/controls | next-run |
| QW-QUARANTINE (S1) | S | quick | - | cx/ext-store registry.rs, registry/tests.rs | next-run |
| QW-SYMLINK (S1) | S | quick | QW-QUARANTINE | cx/ext-store registry.rs | next-run |
| QW-SAMESERIAL (S1) | S | quick | - | cx/ext-market lib.rs, tests.rs | next-run |
| RP4-1 | M | feature | S-ECADAPT-REG, I1e | ec/render fx_host.rs, lib.rs memo; cx effect.rs doc comment | next-run |
| RP4-2 | M | feature | RP4-1, S-ECADAPT-REG | ec/plugin tests/it/history.rs, effects.rs gate | next-run |
| QW-HELPERSTART | S | quick | - | cx/plugin-helper launch.rs, tests; plugin-host runtime/helper.rs | next-run |
| QW-EMBERFLAKE | S | quick | - | pl/ember/tests/host.rs, examples/harness | next-run |
| QW-CHECKAUX | M | normal | - | cx/cli fixture.rs, check.rs, tests | next-run |
| QW-ECDOCS | S | quick | - | ec docs/plugin-{system,reference,gpu,helper}.md, plugins/README.md intro | next-run |
| QW-TRACKLONG | S | quick | - | pl/tracker/src | next-run |
| QW-BUGSSYNC | S | quick | - | home docs/BUGS.md | next-run |
| QW-PROPRANGE | S | quick | QW-FAKECOLOR, DOC-SHAPEEXPR | cx doc_core.rs, doc_core/motion.rs, doc_check.rs | next-run |
| QW-FAKEPRESET | S | quick | QW-FAKECOLOR, DOC-SHAPEEXPR | cx/plugin-host testing/doc.rs | next-run |
| QW-CONTROLSFLAKE | S | quick | S-ECADAPT | ec/plugin tests/it/controls.rs | next-run |
| QW-PROBEBUILD | S | quick | S-ECADAPT, S-ECADAPT-REG | ec/plugin tests/support/build_plugin.rs | next-run |
| QW-TASKWAIT | S | quick | S-ECADAPT, S-ECADAPT-REG | ec/plugin manage.rs | next-run |
| QW-LANESEC | S | quick | S-ECADAPT, I1e, S-ECADAPT-REG | ec/plugin panels.rs | next-run |
| QW-CRYPTO (Mac GPU) | S | quick | S-ECADAPT-REG | ec/gpu fx_depth tests and upload counter | next-run |
| QW-PALETTEPROP | S | quick | QW-SCHEMAPRESET, P1-PALETTE, S-ECADAPT-REG, DOC-TEXT | ec/engine docs.rs, pl/palette | next-run |
| P1-README | S | quick | QW-ECDOCS, P1-RIG, P1-PALETTE, PE-* | plugins/README.md | next-run |
| ARND-K1 | M | normal | owner confirm, RP4-1 | cx/plugin-sdk wire.rs, effect.rs; plugin-host gate.rs, testing.rs | next-run |
| ARND-K2 | S | quick | ARND-K1 | cx/plugin-host testing.rs | next-run |
| ARND-E1 | M | normal | ARND-K2, S-ECADAPT-REG, RP4-1 | ec/effects lib.rs, render fx_host.rs, plugin effects.rs | next-run |

## Planner notes

- RP4-1 (architect agrees): it edits `fx_host.rs` after I1e lands and the `Renderer` field in `render/src/lib.rs` after REG releases it.
- RP4-1 and ARND-K1 both edit `effect.rs`: RP4-1 goes first. This replaces the ARND-K1 dep in the RP4-1 brief.
- The PE briefs do not edit `plugins/README.md`; each writes its own folder README, and P1-README adds the table rows.
- New plugins pin the kit rev their neighbours use.
- Not queued: SAVEDID-K (owner decision), signing, catalogue and other Phase 2-6 BUGS rows.
