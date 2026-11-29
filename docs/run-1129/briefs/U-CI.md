id: U-CI / size M / lane type: normal    deps: none
repo(s) and base: kit, EffectCraft and the launcher, each from `origin/plugins` (kit c96d3b9, ec 7b7776ea4, launcher aed9396)
goal: one `.github/workflows/run-gate.yml` per repo runs the unit gate (Tier 1) on `run/**` and the batch gate (Tier 2) on `integ/**` and `plugins`, quickly, from a warm cache
design: docs/run-1129/CI-GATE-PLAN.md section 1 and ORCH-SYSTEM.md section 6 (ORCH-SYSTEM wins)
owns: .github/workflows/run-gate.yml (new, ×3); .config/nextest.toml (`ci` profile, ×3); ec .github/actions/rust/action.yml (a `save-if` input plus `fonts-noto-cjk` in apt). Never touch nightly-sign.yml, release.yml or anything holding signing material.
reads: the existing workflows in each repo (ci.yml, kit.yml, pluginkit.yml) for trailers and the apt list; ec `xtask` `ci --affected`
triggers: push to plugins, run/**, integ/** (paths-ignore docs/**, **.md), plus workflow_dispatch. Never on wip/**. permissions contents: read. No secrets, no pull_request*. timeout-minutes 40. concurrency run-gate-${{ github.ref }}, cancel-in-progress except on plugins.
tier 1 (run/**): job `lint` runs fmt --check and clippy --all-targets --locked --keep-going -D warnings on the scope; job `test` runs nextest --locked --no-fail-fast on the scope [-E filter].
tier 2 (integ/**, plugins): full-workspace clippy; nextest split into `-p effectcraft-ui-egui` and the rest (ec); the kit's wasm checks (`craft-ext-core` and the SDK, wasm32).
scope: a `packages:` trailer on the head commit wins (and `filter:`); else in ec `cargo xtask ci --affected --base origin/plugins --dry-run`; else --workspace. Parse the trailer inline in YAML. No new script files.
speed (identical in every job): env CARGO_INCREMENTAL=0, CARGO_PROFILE_DEV_DEBUG=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_TERM_COLOR=always; rui314/setup-mold@v1; Swatinem/rust-cache@v2 with shared-key per job (t1-lint, t1-test, t2-*), cache-workspace-crates: true, save-if: github.ref == 'refs/heads/plugins'; cargo-nextest pinned via taiki-e/install-action; ec apt list kept plus fonts-noto-cjk (cache with awalsh128/cache-apt-pkgs-action).
nextest profile `ci`: fail-fast = false, retries = 0, slow-timeout = { period = "60s", terminate-after = 3 }, JUnit output.
tests: the gate itself, green on `run/ci-gate` in all 3 repos (push there to origin and github).
done when: green on run/ci-gate ×3; the orchestrator lands it on plugins as its own commit (rule 17) and pushes it to github; then a one-line probe push to `run/ci-probe` reports cold and warm wall times, recorded on the board.
not in scope: changing ci.yml, kit.yml or pluginkit.yml; Cargo.lock or toolchain changes; macOS legs; any PR on github.
