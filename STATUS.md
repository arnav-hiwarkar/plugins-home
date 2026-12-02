# Status

## 2026-12-02: after the run-1129 retrospective

The retrospective (https://claude.ai/artifact/Bsou4wLjg68nNzZZvWqaTi) corrects the run's own account below:

- **Heads:** kit `plugins` 68bd8c3, EffectCraft `plugins` fd39adc29, launcher `plugins` 2be53f1; all pin kit 85982bb.
  Same on Forgejo and GitHub.
- **CI:** kit (760/760, run 46275252378) and launcher (1089/1089, run 46283804173) green. EffectCraft `plugins` Run
  gate has never been green (3 failed, 1 cancelled): the cryptomatte GPU pair fails on Linux and Metal; an EXR test
  races under CPU contention. The board's "integ/6 green on GitHub Tier 2" (home c6e1481) was wrong.
- **Board:** 39/39 rows, of which 7 landed only partly or by redefinition. **Proven in the app: 0.** No ROADMAP phase
  exit met.
- **Security:** confirmed by test: a plugin with only `document.write` can read any file through a File param, and
  hang the render on a FIFO (S1-S3). Fix is goals step 2.
- **Catalogue:** serial 3 expires 2026-12-28 05:34:59Z. Owner re-signs by 2026-12-21
  ([runbook](docs/runbooks/catalogue-resign.md)).
- **Next:** [docs/goals.md](docs/goals.md) steps 0-3 before any new capability. READY.md's start condition (a green
  final batch) cannot be met as written; retro P4 replaces it with a bootstrap (cryptomatte fix, EXR fix or
  quarantine, PROOF-APP step 1) under a waiver that ends at the first green EffectCraft Tier 2.

**Workspace moved** to `~/Projects/artCraft/plugins` on the Mac and archbox
([ADR 0001](docs/decisions/0001-workspace-layout.md)). Salvaged from the old Mac folder (`~/Projects/plugins`):
- EffectCraft local branches `wip/reg6-keep` (b41e34100, superseded step 6) and `palette-fix-work` (c6c54baee, its
  patch is already on `plugins`), both local only, never pushed; keep or delete on the owner's word.
- Uncommitted U5 work from the old `wt/M2` worktree (kit `ext-manager` UI and a new test, based on 8420bd8):
  [docs/salvage/run-U5-ext-manager-ui.patch](docs/salvage/run-U5-ext-manager-ui.patch).
- 118 `run/*` and 21 `wip/*` branches remain on the remotes; audit and delete merged ones only with the owner (RULES 9).

## 2026-11-29: run-1129 handoff (as written at the time)

**Run-1129 complete: 39 of 39 (as claimed).**

Run-1129 board: [docs/RUN-1129.md](docs/RUN-1129.md). This screen is the handoff; the board has every detail.

**Landed (39 of 39 units).** The final batch (ec `plugins` 1b50c8b93) landed S-ECADAPT-REG, completing unit 31. Handoff: [docs/run-1129/HANDOFF.md](docs/run-1129/HANDOFF.md). INTEG batch 5 (kit 85982bb, ec 5a7133c0e, launcher d6c1524) landed I1e with S-ECCONF. INTEG batch 4 (ec cf4c223e0) landed S-ECADAPT 1-4d and N-CATe, completing unit 38. INTEG batch 2 (kit 9698684, ec bbb590395, launcher b4bcfb2) landed N-DOC2e, completing unit 37.
- **API 3 break, ~13:50.** Kit `plugins` 60571ca, EffectCraft `plugins` a3c02a3b5 (landing log 30), on Forgejo and GitHub.
  - Kit: API 3 wire and hosts, H1 hooks, S-ADAPT 2, S-DOC 2 (DOC-CORE, motion keys), I1, the N-DOC2/N-CAT kit halves, N-FILEP, conformance suite, templates, test-host scene, QW-FETCH.
  - EffectCraft: API3-E with H1e, S-DOCe (document API), two I1e slices (`Invoke.keys`, selection events), the 13 plugins on API 3, DOC-P.
  - Gate: kit 669/669 plus the delta 476/476; EffectCraft 1191/1191 across 8 crates; xtask 68/68.
- Before the break, on kit `plugins`: F1, F2, C1, B1, RT48, K9, F6K, F6K-2, U4-K, U7-K, U12-K, S-ADAPT 1, S-DOC 1, and the fixes QW-INPLACE, QW-PACK, QW-PINFIX, ST-20/ST-18/CLI-2/SDK-17.
- Before the break, on EffectCraft `plugins`: F5a, E0, F3a, F4, F3bc, PINUP, U1-EC, U4-EC, U6, U7-EC, U9, U12-EC, U14, F6-E, M1e, F5b 1, F3d, BENCH-RS.

**Left:** none of the 39. The next run's queue is `docs/run-1129/NEXT-RUN.md` and READY.md.

**Landed in INTEG batch 1 (log 31):** the 14 kit quick wins, PINUP-2, QW-CURVESPRUNE, the check crates, EG7-DEDUP/REST, QW-RP10, P1-STROKE, P1-PARTICLES, P1-PRESETS, P1-ORGANISER, LAUNCH-PIN-2 and QW-LAUNCHTZ. **Earlier list (now landed or in batch 2):**
- Kit quick wins: HELPERENV, ENABLE, STORECORRUPT, PINCHECK, MISPLACED, TIMELIMIT, STAGING, WGPUSTOP, FAKEDOC, PRELUDE, NEWCLEAN, ST18IDS, LANESBUSY.
- EffectCraft: PINUP-2, QW-CURVESPRUNE, check crates, EG7-DEDUP/REST, QW-RP10, and the Phase 1 proof plugins P1-STROKE, P1-PARTICLES, P1-PRESETS, P1-ORGANISER.
- Launcher: LAUNCH-PIN-2, QW-LAUNCHTZ.
- P1-RIG and P1-PALETTE wait for I1e.

**Proofs owed (in-app, RULES 21).**
- [ ] F7: install and render all 13 packaged plugins in the windowed app; the plugin versus built-in benchmark.
- [ ] The in-app step of each landed EffectCraft unit: the lifecycle and store window, panels and forms by keyboard, overlays at half preview, theme sizes, masks on a curved mask, Time Warp on a 200 % layer, export and save hooks, and the glide panel following the selection.
- [ ] The P1 proofs: a stroke along an animated mask, rig in one undo step, a deep comp duplicate in one undo step, particles with expressions (needs RP-4).

**Decisions to confirm.** See the board's "Decisions made for the owner" section.

**Pins.** EffectCraft, its plugins and the launcher pin kit 85982bb. Kit `plugins` head is 68bd8c3 (85982bb plus CI files only). EffectCraft `plugins` fd39adc29 (1b50c8b93 + the CI apt fix), launcher 2be53f1.

---

## What the system does today (on `plugins`, used by EffectCraft)

Effects on CPU and GPU from one plan with 21 built-in fast kernels and fusion; banded, region-limited rendering;
reading other layers, other frames, 3D/depth channels, the comp camera and lights; GPU draw passes with
instancing. Plugin panels (docked, floating, status bar, tool bar), commands (menus, context menus, toolbar,
shortcuts, palette), viewer tools with pen input and handles, background tasks, hooks before save and export,
presets, settings and help pages, missing-plugin placeholders. Wasm plugins in Wasmtime; native plugins only in a
sandboxed helper process. Signed catalogue, one store for all apps, per-app consent, updates, rollback, a manager
in EffectCraft and the launcher. Author tool `craft-ext` (`new`, `build`, `pack`, `check`, `pin`).

## Size

Kit: about 37,000 lines of Rust, 7,300 lines of tests, 1,200 lines of WGSL, 10 crates. EffectCraft fork vs
upstream: 575 files changed, +76,900 / -12,000 (adapter crate +10,300; reference plugins about 11,600 lines of
Rust). Upstream's own plugin system: about 2,600 lines.

## Landed in the kit on 2026-11-28 but not yet used by EffectCraft

Atomic CPU render and per-row cancel; SDK API version report; load-time validation; store compatibility and
serial floor; typed `GpuProgram`; `craft-plugin-wgpu` crate; author panel test kit; SIMD builds; `craft-ext pin`;
load-robust tests; typed document API (`craft_plugin::doc`); full masks and coverage. EffectCraft is pinned to kit
`df49f49`, 48 commits behind `plugins`.

Lifecycle (`plugin-host/src/lifecycle`), panel forwarding, translation of plugin text, the reply rule and row keys
are already inside df49f49. What is missing for those is EffectCraft's wiring, not the pin
([effectcraft-completion §1.3](docs/reference/studies/effectcraft-completion.md#13-kit-features-after-df49f49-that-effectcraft-does-not-use)).

## Work in progress (`wip/` branches)

| Branch | Repo | State |
|---|---|---|
| wip/ae-choices | kit | Done: choices saved by id, ints, hidden params. Needs merge with plugins. |
| wip/ae-invoke | kit | Done: command context, events, timers. Needs merge; duplicates id types now in `doc.rs`. |
| wip/ae-cx | kit | Done: seed, pixel aspect, working space, shutter, cancel, stretched-time fix. Needs merge. |
| wip/store-import | kit | Done-ish: safe migration, app version required by type. Needs merge and check. |
| wip/ui-widgets | kit | Partway: new widgets, opt-in canvas hover. |
| wip/map | kit | Map kernel: CPU done; GPU lowering unfinished (last commit is WIP). |
| wip/caps2 | kit | Parameter supervision and value-to-text: fixes partway. |
| wip/native | kit | Native helper with shared memory and lanes: partway. |
| wip/catalogue-tool | kit (old CLI) | Rust `craft-ext catalogue verify/resign`; to fold into the kit CLI. |
| wip/correct | effectcraft | Export hooks on every path, autosave identity, no phantom undo, GPU decline memory: partway (last commit WIP). |
| wip/integrate | effectcraft | EffectCraft onto the current kit: just started (WIP commit). |

Known break on kit `plugins`: five lifecycle tests fail (a test manifest lacks `"api": 2`).

## Next, in order

The full ordered plan, with units, designs and the phase each of the 100 plugins becomes buildable in, is
[docs/ROADMAP.md](docs/ROADMAP.md). Steps 1-5 below are its Phase 0. Cross-app design: [D-SUITE](docs/reference/designs/D-SUITE.md);
workflow fixes, with the urgent ones first: [docs/WORKFLOWS.md](docs/WORKFLOWS.md) §0. The catalogue expiry is
tracked below. Signing is deferred.

1. Remove duplicate EffectCraft tooling as the kit takes over. Upstream's Wasm loader, Plug-in Library, and
   helper-host are already gone on `plugins` (`267b56c92`). Review the remaining scripting paths under F8.
2. EffectCraft onto the current kit on one branch, feature by feature, each usable when it lands.
3. Merge the finished `wip/` kit branches as part of step 2.
4. Reference plugins onto the kit SDK (they still build against craft-libs-plugin-beta `9b93c99`).
5. Install and render the 13 packaged plugins in the app and run the plugin versus built-in benchmark. Track
   live catalogue installation as an open release check while signing is deferred.
6. The gaps in [docs/AE-PLUGINS.md](docs/AE-PLUGINS.md) and fixes in [docs/BUGS.md](docs/BUGS.md), ranked.
7. Plugin UI on the new UI framework (design not done).
8. Adopt the kit in FilmCraft next. Bring the other apps onto the kit one at a time, with a replacement proof
   before each purge.

## Catalogue

`craft-plugins` serial 3 expires on 2026-12-28 at 05:34:59 UTC. The owner deferred re-signing and signing-key
work. Keyless validation and package checks remain open. See [W1 and W2](docs/WORKFLOWS.md#0-what-is-broken-right-now-ordered-by-risk).
