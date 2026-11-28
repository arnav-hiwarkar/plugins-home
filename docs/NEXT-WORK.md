# Plugin system work queue

Updated 2026-11-29. The four reviews this queue asked for are written, and their decisions are folded into
[D-SUITE §2.11](reference/designs/D-SUITE.md#211-decisions-forced-by-the-2026-11-29-survey). Implementation is
still paused. [STATUS](../STATUS.md) tracks branches.

| Review | Study | What it decided |
|---|---|---|
| Existing app plugin systems | [apps-web](reference/studies/apps-web.md), [apps-native](reference/studies/apps-native.md) | What each old system can do, its good parts (adopt, adapt or reject), purge lists and the proof each purge needs |
| Shared kit design | [D-SUITE](reference/designs/D-SUITE.md) §2.11, §3, §4, §5 | K1 to K13: order, request-and-answer host calls, web backend, widget shape, DOC-CORE fixes, adapter-kit patterns |
| FilmCraft adoption | [filmcraft](reference/studies/filmcraft.md) | Registry, render seam, format v20, stages S0 to S14 with proofs |
| EffectCraft completion | [effectcraft-completion](reference/studies/effectcraft-completion.md) | Branch verdicts, deletion targets, gaps, a 19-unit sequence |

Signing and catalogue-key work stays deferred by the owner. The live catalogue install check stays open.

## 1. EffectCraft first: Phase 0 on API 2

Follow [effectcraft-completion §7](reference/studies/effectcraft-completion.md#7-proposed-sequence). Each unit lands
only when the merged tree compiles and its named checks pass.

| # | Unit | Repo | Ends in |
|---|---|---|---|
| 1 | F1: merge kit `wip/store-import` (clean); add `"api": 2` to `probe_bundle`; port the four `manage.rs` store tests | kit | `cargo nextest run -p craft-plugin-host lifecycle` green |
| 2 | F2: `KIT_URL` to `plugins-craft-extensions`; the old beta URL fails the pin check | kit | `the_old_beta_url_fails` |
| 3 | F5a: land `wip/correct`'s four finished commits (a45e7197c, 36d63e68b, 932c451cd, 078a74d56), not its WIP e199851c2 | ec | in app: autosave recovery names the missing plugin |
| 4 | E0: merge `upstream/main` 3137db1ed (4 conflicts); keep upstream's `helper-host/src/video/` | ec | targeted render and engine checks |
| 5 | F3a: pin all kit crates at the F1/F2 rev on the new URL, with `Cargo.lock`; drop `wip/integrate` | ec | `craft-ext pin --check effectcraft`; Lumen Glow renders |
| 6-9 | F3b lifecycle, F3c forward, F3d GPU (redo the GPU-decline memory here), F3e UI wiring | ec | the tests in the sequence; about 3,000 lines deleted |
| 10-12 | F4 13 reference plugins onto the kit SDK with `"api": 2`; F6 one toolchain; F5b small fixes | kit + ec | `craft-ext check` on all 13 |
| 13 | F7: package, install and render all 13 in the windowed app; plugin versus built-in benchmark | ec | RULES 21; bench table in STATUS |

Then follow [D-SUITE §5](reference/designs/D-SUITE.md#5-units-sizes-s--1-day-m-1-3-days-l-longer), the one order: C1/C1e,
M1e, S-SPIKE, the API 3 bundle (ending with F7 re-run in the app), S-ADAPT, S-CONF, S-ECADAPT, S-DOC, S-DOCe, I1. Do
not write D1e. The study's §7 lists units 16 to 19 in a different order; D-SUITE §5 wins.

Kit `wip/` verdicts and merge order ([effectcraft-completion §2](reference/studies/effectcraft-completion.md#2-the-wip-branches)):
1. `store-import` with the T-1 fix (F1).
2. `ae-cx` as it is, with C1e in EffectCraft.
3. `ae-choices`, finished, inside the API 3 bundle.
4. `ae-invoke`, reshaped onto node refs, after S-DOC (I1).
5. `map`, cherry-picked in Phase 2. Its WIP commit declares a test module with no file.
6. `native` in Phase 2, after review and the D-PERF bench, or dropped.
7. `caps2` and `ui-widgets`, finished in Phase 3 with their EffectCraft halves.
8. `catalogue-tool`: only the keyless `verify` half of 68091d8, into `cx/crates/cli`.

## 2. FilmCraft next

Follow [filmcraft §7](reference/studies/filmcraft.md#7-stages-with-proofs) and
[D-SUITE §3.1](reference/designs/D-SUITE.md#31-filmcraft-adoption-design-summary). One FilmCraft lane at most, and
only while EffectCraft runs two or fewer (RULES 22).
- **Now:** S0 fork (needs the craft-libs fork decision); S1 plugin def registry; S2 render seam with a fake effect;
  S3 format v20 (choices as indices behind a version field until API 3's `Choice`).
- **After EffectCraft F3a and F4:** S4 glow on a clip; S5 missing plugin; S6 cache keys; S9 GPU. Today's glow has no
  `"api"` field and builds on the old SDK, so it cannot load on kit head before F4. Owner approval is needed to run
  these on API 2 before S-WIRE.
- **After S-ADAPT:** S7 commands and access, S8 manager, panels and bridges, so EffectCraft's manager is not copied.
- **Before S10:** an `Arc<AtomicBool>` view of FilmCraft's thread-local cancel flag; conformance cases or refusals for
  NaN auto points, decimated preview scale and adjustment layers without `FxEnv`; the per-run memory total (K9).
- **Raster proof S10:** the glow digest EffectCraft ships at the shared pin, applied, keyed, saved, reopened, played
  and exported.
- **Later:** S11 transitions (T1, T1e), S12 audio (S-AUDIO), S13 document edits (S-DOC), S14 exporters (X1).

## 3. Before S-HOST

Run the S-SPIKE prototype (D-SUITE K3, K4). It settles two facts by running them:
- `craft-ext build` always emits SIMD, and the apps' wasmi 2.0 has no SIMD feature enabled. Does a SIMD plugin load in
  wasmi? The answer decides one module per plugin or two.
- The kit places large host-call replies by calling back into the guest. Does that work through a parked wasmi
  guest? The answer decides whether API 3 changes reply placement.

S-HOST also gives hooks their own instance, so a save never waits behind a command parked on a form (K3).

## 4. Owner decisions waiting

From [D-SUITE §4](reference/designs/D-SUITE.md#4-owner-decisions-in-the-order-they-block-work):
- 3, native audio formats behind the helper;
- 5, VectorCraft `.jsx` and its `runtime: "js"` plugin filters;
- 8, the EffectCraft scripting split and the scripts' TCP socket;
- 9, FilmCraft's craft-libs fork branch, choices by index until API 3, a separate export target for plugin exporters,
  and S4 to S6 on API 2 before S-WIRE;
- 10, FigCraft's team directory.

## 5. Open questions the studies could not settle by reading

- Whether `wip/correct`'s finished commits compile on `plugins` (nothing was built).
- Whether the kit's store migration keeps suite consent (two EffectCraft consent tests have no kit twin).
- Whether one plugin can take concurrent renders from FilmCraft's frame workers and an export at once. The kit pools
  render instances with no cap on live instances, each up to 3 GiB, so it can, but memory is unbounded until K9.
- Whether `plugin-ui` compiles against FilmCraft's egui revision `f5025284`.
- Whether SoundCraft's session bundle keeps entries it does not know.
- Whether the kit gate caps total request bytes per run.
