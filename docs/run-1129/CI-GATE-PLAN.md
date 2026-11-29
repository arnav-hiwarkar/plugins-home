# CI gate plan: move unit gates to GitHub Actions (owner-approved, lifts "Not this run: CI")

## What the repos show today (2026-11-29)

- All three repos (plugins-craft-extensions, plugins-effectcraft, plugins-craft-launcher) are public, Actions on, default branch `plugins`.
- **The runners are already busy with work nobody reads:**
  - Dependabot opens a cargo PR about every 1 to 2 h in EffectCraft and the launcher. Each one starts CI, SonarCloud and Nix, and CI fails every time. It calls `storytold/craft-common-actions` gate.yml, which needs `craft-i18n.rev` and other upstream setup.
  - FreeBSD (1 h+), Release (nightly, fails), and windows-arm64 run on schedules.
  - The account has 20 concurrent jobs, 5 of them macOS. That waste takes from the same pool, and a dependabot CI run waited 6 min in the queue before it started.
- **The existing workflows don't fit run branches:**
  - `ci.yml` runs on main and PRs, and depends on storytold. `pluginkit.yml` and the kit's `kit.yml` run on `kit`, `pluginkit` and `ci/**`, and still point at the old `craft-extensions-plugin-beta` URL.
  - None of them triggers on `run/**`.
  - Board and app commits carry `[skip ci]`.
- **Local numbers:** nextest itself is 3 to 4 min (int2: 921 tests in 215 s; plugin crate: 207 tests in 85 s). The other 25+ min of a 30-minute gate is compiling.
  - A CI gate is fast only if it doesn't recompile dependencies: a warm cache, no debuginfo, the mold linker, and only the crates the unit touched.

## Changes

### 0. Stop the waste (orchestrator, 5 min, reversible)

- On all three github repos, run `gh workflow disable` for: FreeBSD, Release, Windows ARM64, SonarCloud, Nix, macOS (launcher). Leave `nightly-sign.yml` and `release.yml` unedited (signing rule). Disabling the Release workflow only stops its schedule.
- On `plugins` in each repo, set dependabot to `open-pull-requests-limit: 0` for both ecosystems. Then close the open dependabot PRs.
- Never name a branch `ci/**`, `kit` or `pluginkit` (they trigger the old workflows). Open no PRs on the github repos during the run, because `ci.yml` and SonarCloud run on `pull_request`.

### 1. Unit U-CI: one `run-gate.yml` per repo (one Mac coder, about 1 h, YAML and bash only, no build slot)

- **Triggers:** push to `plugins`, `run/**`, `integ/**`, plus `workflow_dispatch`.
- **Permissions and safety:** `permissions: contents: read`. No secrets, no `pull_request*` triggers.
- **Concurrency:** group `run-gate-${{ github.ref }}`. Cancel in progress except on `plugins`.
- **Two jobs per gate**, each on ubuntu-24.04 with `timeout-minutes: 40`:
  - `lint`: `cargo fmt --all --check`, then `cargo clippy $PKGS --all-targets --locked --keep-going -- -D warnings`
  - `test`: `cargo nextest run $PKGS --locked --no-fail-fast [-E "$FILTER"]`
- **Scope:** read from the head commit message with the trailers kit.yml already uses: `packages: a b c` and `filter: <nextest expr>`.
  - With no `packages:` trailer, or on `integ/**` and `plugins`, the gate runs on `--workspace`.
  - The trailer is parsed inline in the YAML. No script files are added ("Rust only"). In EffectCraft, with no trailer, run `cargo xtask ci --affected --base origin/plugins --dry-run` for the crate list. ORCH-SYSTEM.md section 6 supersedes this plan.
- **Speed settings (env):** `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`, plus `rui314/setup-mold@v1` with make-default. Keep these identical in every job and branch, or the cache misses.
- **Cache:** `Swatinem/rust-cache@v2` with `shared-key: gate-lint` or `gate-test`, `cache-workspace-crates: true`, and `save-if: ${{ github.ref == 'refs/heads/plugins' }}`.
  - Only `plugins` saves. Every `run/*` and `integ/*` restores `plugins`' cache, which GitHub allows from the default branch, and never evicts it.
  - EffectCraft's `.github/actions/rust` needs a `save-if` input added. Its apt list stays (mesa-vulkan-drivers gives lavapipe, so wgpu tests run on software Vulkan). Add `fonts-noto-cjk` for the UI text tests.
- **The kit's version:** the same file with its own apt list (none needed beyond the defaults) and a wasm target check in `lint`. No macOS leg.
- **The launcher:** the same as EffectCraft.
- **Done when:**
  1. Each repo's gate is green on `run/ci-gate`.
  2. U-CI lands on `plugins` and is pushed to github, so the first warm-cache run starts.
  3. A second push to a scratch `run/ci-probe` with a one-line change reports its wall time. Record the cold and warm times on the board.
- **Lands as its own unit and commit** (rule 17).

### 2. The new coder protocol (CODER.md and RULES, after U-CI is green)

1. **While coding:** keep the fast local loop, `cslot cargo check -p <crate>` and clippy on that crate. sccache keeps it warm.
2. **When done:** commit with trailers `packages: <crates>` (and `filter:` when narrow). Push `run/<unit>` to **github** and origin. No `[skip ci]` on `run/**` or `integ/**` commits in the three app repos; board commits keep it.
3. Report in 2 lines: `pushed <sha>, gate <run url>`. Then take the next unit. **Don't wait on CI and don't run the full local gate.**
4. **Red gate:** the orchestrator or integrator reads it with `ci_logs` and sends the failures back to that coder as a small fix unit. Fixes push to the same branch, and the new run cancels the old one.
5. **The Mac build slots are now only for:**
   - Metal and real-GPU tests (`effectcraft-gpu`, gpu_bench counters);
   - in-app proofs;
   - the hourly integ batch's Mac-only subset.

### 3. Landing with CI

- The integrator pushes `integ/<batch>`, and CI runs the full workspace in each repo.
- **Bisect in parallel:** push `integ/<batch>-a`, `-b`, … at once instead of one after another.
- **Land when:** the integ gate is green plus the Mac GPU subset is green. Push `plugins` to github; the warm-cache rebuild starts on its own and takes about 30 min once per landing.
- Kit pins still must be on github before EffectCraft's gate can resolve them (an existing rule).

## What to expect (estimates; U-CI measures the real ones)

| Gate | Cold (cache rebuild) | Warm |
|---|---|---|
| kit, scoped | 10–15 min | **4–7 min** |
| EffectCraft, plugin crate only | 25–35 min | **7–10 min** |
| EffectCraft touching ui-egui, or full | 35–45 min | **14–20 min** |
| launcher | 15–20 min | **5–8 min** |

- **A single gate on CI is not faster than an idle Mac** (4 vCPU vs the Mac's cores). The win is about **10 gates at once** (20 jobs / 2 per gate), no slot queue on the Mac, and the Mac's disk and slots freed.
- Only a `Cargo.lock` or toolchain change makes a run cold, so keep dependency bumps out of the run.
- **To get EffectCraft full gates under 10 min:**
  - paid larger runners (8 or 16 core, billed per minute even on public repos), or
  - splitting `effectcraft-ui-egui` (a code change, a later run).
  - Not archbox as a self-hosted runner: it's slow, and self-hosted runners on public repos are a security risk.
