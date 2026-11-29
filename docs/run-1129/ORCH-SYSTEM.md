# Orchestration system: a Mac agent team plus a minimal GitHub CI

Owner instruction for the next run, or for this run's remainder from the point the owner says so. It replaces the run-1129 lines it contradicts:
- RULES 22's "no standing planners";
- "Not this run: CI, review passes";
- CODER.md's full local gate and its `[skip ci]` on code commits.

Everything else in RULES.md and CODER.md still holds.

---

## 1. Ground truth the numbers come from

- **The Mac** is an Apple M5 with 10 cores (4 performance, 6 efficiency), 24 GB of RAM and about 80 GB of disk free.
  - Agents cost almost nothing locally: the model runs remotely, and each agent process takes about 0.4 GB of RAM.
  - **Builds are the scarce resource.** One EffectCraft cargo build at `-j3` takes 3 to 5 GB of RAM.
- **GitHub** has 20 concurrent jobs per account, 5 of them macOS. The 3 repos are public, so minutes are free. Runners have 4 vCPU and 16 GB.
- **A gate is mostly compiling.** EffectCraft's nextest run is 3 to 4 min, and the rest of a 30-minute gate is the build. Cut compiling, not tests.
- **EffectCraft already has `cargo xtask ci --affected --base <rev>`.** It is Rust; it maps changed files to crates plus their reverse dependencies, and falls back to the full set on workspace-wide files.

## 2. The team on the Mac

| Role | Count | Model | Builds? | Job |
|---|---|---|---|---|
| Orchestrator (tech lead) | 1 | Opus 5.5 | none | Owns the queue, assigns, reads CI, lands `plugins`. Never codes. |
| Architect | 1 | Opus 5.5 | none | One-page designs for every L unit and every API or seam change, 1 to 2 units ahead of the coders. Answers design questions in ≤ 10 lines. |
| Planner | 1 | Sonnet 5.5 | none | Turns ROADMAP entries and designs into ≤ 1 h briefs (the brief format below). Keeps the dependency graph and the ready list, always ≥ 4 briefs ahead of free lanes. |
| Coders, feature | 3 | Opus 5.5 | `cslot check/clippy` + 1 targeted test | Critical-path units (L split into M steps). |
| Coders, normal | 2 | Opus 5.5 | same | Ready M units. |
| Coders, quick wins | 2 | Sonnet 5.5 | same | S units (≤ 30 min): fixes, papercuts, test gaps, small refactors the plan names. They fill idle time. |
| Reviewers | 2 | a model other than the unit's coder | none | Review each pushed unit's diff against its brief and CODER.md while its CI runs. |
| Integrator | 1 | Sonnet 5.5 | Mac GPU subset only | Batches green and reviewed units into `integ/<n>`, bisects in parallel, runs the Metal subset, and hands green batches to the orchestrator. |
| archbox verifier | 0–1 | Sonnet 5.5 | archbox only | Proofs and long-running checks nobody waits on. Never on the critical path. |

- **Totals:** 13 agents on the Mac, about 5.5 GB of RAM, and 7 coders on 3 build slots. That works only because CI runs the full gates.
- **Hard caps:**
  - at most 14 agent processes on the Mac;
  - at most 8 coders;
  - at most 3 cargo builds at once (cslot);
  - kept free at all times: 40 GB of disk and 6 GB of RAM.
- **Scaling:** at a cap, add a coder only if the ready list has ≥ 2 briefs per idle coder, and the CI queue has under 6 gates waiting.
- **Models:** a reviewer always runs a different model from the coder whose diff it reads (Opus code gets a Sonnet review and the reverse, or another provider via `delegate_task` when available). The owner can change the table; the orchestrator never switches models on its own.

## 3. Unit sizes and the brief format (the planner writes these)

- **Sizes:**
  - S: ≤ 30 min, one crate.
  - M: about 1 h, ≤ 2 crates.
  - L: never assigned whole. The architect designs it, and the planner splits it into M steps that each gate and land on their own.
- **Brief** (≤ 25 lines, at `docs/<run>/briefs/<id>.md`):
  ```
  id / size / lane type (feature|normal|quick)    deps: <ids that must be in plugins or integ>
  repo(s) and base: origin/plugins | run/integ
  goal: one sentence, the user-visible or API-visible result
  design: link to the architect's page (L steps), or "none"
  owns: <files this unit may edit>      reads: <files it must read first>
  tests: <named tests to add, through the public surface; a bug fix names the test that fails first>
  packages: <crates>                     filter: <nextest expr, optional>
  done when: <checkable sentence>
  not in scope: <the tempting neighbours>
  ```
- **File ownership is the lock.** Two in-flight units never own the same file, and the planner checks this before marking a brief ready.

## 4. The orchestrator loop (event-driven, no polling)

The orchestrator acts only when an event arrives: a coder report, a reviewer report, a CI result the integrator relays, or an owner message. Never sleep, never poll loops. Use each delegate's `next`.

1. **On an event, update `ORCH-STATE.md`** (lanes, ready list, in CI, in review, batch, landed N/total). This is the only state; it must survive compaction.
2. **Assign free lanes, in this priority order:**
   1. fix units for red CI or blocking review findings on in-flight work (the same coder, the same branch);
   2. critical-path units (longest dependency chain to the run goal; the planner keeps it);
   3. unblockers (units others depend on);
   4. quick wins, to fill idle lanes.
   - **The mix rule:** ≥ 2 lanes are always on critical-path features, and quick-win lanes never take a feature unit.
3. **WIP per coder:** one unit coding plus at most one unit in CI or review. A third is never started; the coder picks up fixes first.
4. **Stall rules:**
   - two failed attempts on one test: the unit goes to `wip/<id>` with one line on the board, and the coder moves on;
   - a unit past 2× its size: the orchestrator asks the planner to split it;
   - a design question the coder can't settle in 10 minutes: it goes to the architect, and the coder takes the next unit meanwhile.
5. **Landing:** `plugins` moves only by fast-forward to a green integ batch. After each landing:
   1. push `plugins` to origin and github (github warms the CI cache);
   2. delete the lane worktrees and targets of units that are now landed **and** whose coders have reported done;
   3. update STATUS.
6. **Messages:** coders and reviewers send 2-line reports. The orchestrator tells the owner only about landings, decisions it needs, and blockers.

## 5. A unit's path

```
planner brief -> coder (Mac) -> push run/<id> to github+origin
                                 |-> CI unit gate (Tier 1)  --.
                                 '-> reviewer (diff vs brief) -+-> both green -> integrator queue
red CI or blocking review -> fix unit to the same coder (priority 1)
integrator: every ~60 min or 4 ready units -> integ/<n> -> CI Tier 2 + Mac Tier 3 -> orchestrator fast-forwards plugins
```

### Coder rules (they replace CODER.md "The gate" and "Commits")

- **Locally, through cslot only:**
  - `cargo check -p <crate> --all-targets` and `cargo clippy -p <crate> --all-targets -- -D warnings`;
  - `cargo fmt --all`;
  - the one or two nextest tests the coder is actively writing.
  - No full local nextest: CI runs it.
- **Commits:** plain words, a `Co-Authored-By:` line naming the model, and the trailers `packages:` and `filter:` copied from the brief. **No `[skip ci]` on code commits.** Board and doc commits in the home repo keep it.
- **Push** `run/<id>` to github and origin, then report: `run/<id> <sha> pushed, CI <url>` / `left: <none|what>`. Start the next unit; don't wait for CI.

### Reviewer rules

- **Input:** brief, diff (`git diff origin/plugins...run/<id>`), CODER.md. **No builds**, and nothing read beyond the diff's files and what they call.
- **Check:**
  1. the brief's `done when` and its named tests exist and test through the public surface;
  2. the house rules: no panics, no comments, no `#[allow]`, Rust only, files outside `owns`;
  3. obvious logic bugs;
  4. call sites in the other repos.
  - Style beyond the rules is out of scope.
- **Output:** `approve`, or `block` with ≤ 5 findings, each `file:line`, the defect and a failure scenario. Nits never block. Takes ≤ 15 minutes.

## 6. The GitHub CI (run only what is needed)

**First, one-time:**
- Disable the workflows nobody reads on the 3 github repos with `gh workflow disable`: FreeBSD, Release, Windows ARM64, SonarCloud, Nix, macOS.
- Set Dependabot to `open-pull-requests-limit: 0` and close its PRs. Today it starts a failing CI run about every 1 to 2 hours and takes runner slots from us.
- Never edit `nightly-sign.yml`, `release.yml` or anything holding signing material.
- No PRs on github during runs, and no `ci/**`, `kit` or `pluginkit` branches.

**One workflow per repo: `.github/workflows/run-gate.yml`.**
- Triggers on push to `plugins`, `run/**` and `integ/**`, with `paths-ignore: ['docs/**', '**.md']`, plus `workflow_dispatch`.
- `permissions: contents: read`, no secrets, `timeout-minutes: 40`.
- `concurrency: run-gate-${{ github.ref }}`, cancelling the older run except on `plugins`.
- Never triggers on `wip/**`.

### Tiers

| Tier | When | Where | What |
|---|---|---|---|
| 1, unit | every push to `run/**` | CI, 2 jobs | `lint`: fmt + clippy on the affected crates. `test`: nextest `--no-fail-fast` on the affected crates. |
| 2, batch | every push to `integ/**` and `plugins` | CI, 3 jobs | full workspace clippy; nextest split into `effectcraft-ui-egui` and everything else; the kit's wasm checks |
| 3, Mac-only | each batch, before landing | Mac via cslot, integrator | Metal and real-GPU tests (`effectcraft-gpu`), and any test the board marks `mac-only` |
| never in runs | — | — | release, packaging, nix, FreeBSD, Windows, Sonar, benches, the windowed app (proofs stay "owed") |

### Scope (which crates Tier 1 builds)

1. A `packages:` trailer, if present, wins.
2. Otherwise, in EffectCraft: `cargo xtask ci --affected --base origin/plugins --dry-run` prints the affected crates (Rust, already in the repo). It falls back to the full set on `Cargo.toml`, `Cargo.lock`, `xtask/` or the toolchain.
3. In the kit and the launcher: the trailer, else `--workspace`. Both are small. A later S unit can port `affected` to the kit's own tooling in Rust.
- The YAML only parses the trailer inline. No script files are added (the "Rust only" rule).

### Speed (all three repos, identical everywhere, or the cache misses)

- env: `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`, `CARGO_TERM_COLOR=always`.
- `rui314/setup-mold@v1` as the default linker. Most of a test build's link time goes away.
- `Swatinem/rust-cache@v2`:
  - `shared-key` set to `t1-lint`, `t1-test` or `t2-*`;
  - `cache-workspace-crates: true`;
  - **`save-if: github.ref == 'refs/heads/plugins'`**.
  - Every branch restores `plugins`' warm cache and never evicts it. Size it under 10 GB a repo with debuginfo off.
- `taiki-e/install-action` for `cargo-nextest`, pinned. EffectCraft's apt list stays: `mesa-vulkan-drivers` means wgpu tests run on lavapipe. Add `fonts-noto-cjk`. Cache apt with `awalsh128/cache-apt-pkgs-action`.
- Add a nextest profile `ci` in `.config/nextest.toml`:
  - `fail-fast = false`, `retries = 0` (flakes go on the flake list, never retried away);
  - `slow-timeout = { period = "60s", terminate-after = 3 }`;
  - JUnit output, so `ci_logs` failures are short to read.
- A change to `Cargo.lock` or the toolchain makes everything cold, so dependency bumps happen once at a run's start, never mid-run.

### Budget

- 20 jobs means at most 8 Tier-1 gates (16 jobs) plus 1 Tier-2 batch (3 jobs) in flight. Beyond that GitHub queues them; the orchestrator never cancels a queued gate to make room.

### Expected wall times (estimates; the first day measures them and records them on the board)

| Gate | Cold | Warm |
|---|---|---|
| kit unit | 10–15 min | 4–7 min |
| EffectCraft unit, non-UI crates | 25–35 min | 7–10 min |
| EffectCraft unit touching ui-egui | 35–45 min | 14–20 min |
| launcher unit | 15–20 min | 5–8 min |
| Tier 2 batch, EffectCraft | 40 min | 18–25 min |

- **Getting under 10 min everywhere** needs paid larger runners, or splitting `effectcraft-ui-egui` into smaller crates. The split is an architect item for a later run, and it speeds up local builds too.

## 7. Mac build slots and disk

- **cslot stays at 3 slots, `-j3`, with sccache.** Slot priority comes from the hold file: the integrator's Tier 3 and landing hold all others. Everything else is first come.
- **Coders build only `check`, `clippy` and single tests.** Check-only targets are small, so 7 lanes fit.
- **Disk:**
  - `wt/.target` capped at 50 GB, sccache at 30 GB.
  - A lane's target and worktree are deleted when its unit is landed or parked **and** the coder has reported done.
  - `cargo` git checkouts that no pin uses are deleted after each landing.
  - Below 40 GB free, the orchestrator stops assigning until disk is freed.
- **archbox:** at most the one verifier. Nothing on the critical path.

## 8. Bring-up order (the first 90 minutes of a run)

1. The orchestrator disables the waste workflows and Dependabot (5 min).
2. One normal coder does **U-CI**: `run-gate.yml` × 3, the nextest `ci` profile, and the `save-if` input on EffectCraft's `.github/actions/rust`. It lands as its own unit (rule 17).
3. Meanwhile, the architect and planner fill the ready list to ≥ 8 briefs. The other coders start feature units with the old local gate.
4. U-CI green and landed means `plugins` gets pushed to github and the cache warms (about 30 min, once). Then every lane switches to section 5's coder rules.
5. The orchestrator records the first measured warm times and adjusts the 8-gate budget if they differ a lot from the estimates.

---

## The orchestrator prompt (paste this to start the run)

> You are the tech lead for this run. Read RULES.md, docs/<run>/ORCH-SYSTEM.md (this system), CODER.md, ROADMAP and STATUS. ORCH-SYSTEM.md wins where they disagree.
>
> **Goal:** <the run goal, and units to land N/total>. Never stop until the queue is drained; never ask the owner except for decisions marked owner-only.
>
> **Team (section 2):** start the architect, the planner, 2 reviewers and the integrator now, and coders up to the caps as ready briefs allow (3 feature, 2 normal, 2 quick-win). Use the models in the table. A reviewer never runs the model of the coder it reviews.
>
> **Order (section 8):** waste-workflow shutdown, then U-CI first. Keep ≥ 8 ready briefs. Assign by section 4's priority order and the mix rule.
>
> **Gates (section 6):** Tier 1 on CI for every unit, a review on every unit, Tier 2 on CI plus Tier 3 on the Mac for every batch. `plugins` moves only by fast-forward to a green batch, pushed to origin and github.
>
> **You never code.** Keep ORCH-STATE.md current after every event. Event-driven: no polling, sleep or watch loops.
>
> **Report to the owner only:** landings (N/total), decisions you need, blockers. Each in ≤ 3 lines.
>
> **Hard rules:**
> - Rust only, no comments, no panics, tests through the public surface.
> - Never push to storytold, never force-push.
> - Never read, print, copy or move signing keys or tokens. Never edit signing or release workflows.
> - Plugins get no network. Clean room.
> - One writer per branch, one target dir per worktree, the Mac caps in section 2.
> - Free disk as section 7 says.
