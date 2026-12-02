# Workflows: how the plugin system is built, checked, released and run

As of 2026-11-28. Written from a read-only audit of:
- kit `craft-extensions` `plugins` 8420bd8
- EffectCraft `plugins` b4db6c323
- launcher `plugins` 4ab4b28
- catalogue `craft-plugins` `main` 462ce8a
- this repo

Nothing was run.

This file says how work is done. [RULES.md](../RULES.md) says what may not be done; [ROADMAP.md](ROADMAP.md) says
what to do next; [D-SUITE](reference/designs/D-SUITE.md) says how the system is shaped across apps. Every fix below
is Rust-only (RULES 11).

## 0. What is broken right now, ordered by risk

| # | Problem | Evidence | Smallest fix | Where |
|---|---|---|---|---|
| W1 | **The catalogue expires on 2026-12-28 at 05:34:59 UTC.** It has no expiry alert. One machine can sign, the re-sign tool lives on a separate branch, and the local catalogue clone has no GitHub remote. | `dist/index.json` has `expires = 1798436099`. See `wip/catalogue-tool` and `MAINTAINERS.md:28,33`. | Port keyless verification from `68091d8`. Add a daily `craft-ext catalogue verify --url <index> --min-days 25` workflow in `craft-plugins`. Re-signing and publication are deferred. | kit cli, craft-plugins |
| W2 | **The only listed package probably cannot install in kit apps** (old `schema = 2` manifest, all-zero commit, unpublished repo) | `craft-plugins/plugins/film-looks/releases/1.1.0.toml:3`; `ext-market/src/release.rs:49-51` parses `craft_plugin::Manifest` | One `craft-ext catalogue build` that opens each release with the kit's manifest check and refuses anything else. Kit it test: `new → build → release record → file:// catalogue → store install`. Delete `store index build` | kit cli |
| W3 | **No CI runs on `plugins`.** EffectCraft's `kit` job is permanently broken. Any pull request on the EffectCraft fork runs upstream's full suite (forbidden) | `kit.yml:5`, `pluginkit.yml:5` trigger on `kit`; `pluginkit.yml:174` greps `?branch=kit#` from a lock that now says `?rev=`; EC `ci.yml` calls `storytold/craft-common-actions/...@main` | Triggers become `plugins`, `wip/**`, `ci/**`. Replace the grep with `craft-ext pin --check`. Turn off upstream `ci.yml`, `ci-macos.yml` and sonarcloud for the fork in GitHub settings (no upstream file edits) | kit, ec, launcher CI |
| W4 | **Pins point at OLD repos, and three pin checkers disagree** | `pin.rs:6` `KIT_URL` = `craft-extensions-plugin-beta`; `new.rs:20` `branch = "kit"`; `xtask/src/kit_rev.rs:4-5,61-66`; `plugins/relock-checks.py` | `KIT_URL` → `plugins-craft-extensions`. `pin --check` covers EffectCraft, the launcher and `plugins/*`. `new` writes `rev = <CLI build rev>` embedded at compile time. Delete `kit_rev.rs` and `relock-checks.py` | kit cli, ec |
| W5 | **Revocations reach users only when the manager is open**, and there is one signing key with no backup | EC reads cached revocations only (`manage.rs:306,377,555`); manager polls ≥30 s only while open; one key in `TRUSTED_KEYS` (`ext-core/src/catalogue.rs:30`) | Refresh in kit `Lifecycle` at start and every 6 h. Use a fake-clock test and update `MAINTAINERS.md:51-52`. The second trusted key is deferred. | kit |
| W6 | **Two author toolchains**, and docs name commands that do not exist | `craft-ext` vs `cargo xtask plugin` (`xtask/src/plugin/mod.rs:12-17`); `SUBMITTING.md:22-25` names old-CLI commands; EC docs say the SDK comes from craft-libs | Move `xtask plugin dev/look/new/render/bench` into `craft-ext` (ROADMAP F6); xtask becomes a call into the kit CLI library. Kit test that parses every `craft-ext …` line in all docs with `Command::try_parse` | kit cli, docs |
| W7 | **Shell and Python on the CI path** | `plugins/e2e.sh`, `goldens.sh`, `new-plugin-check.sh`, `relock-checks.py`, `bench-*.sh/.py`; kit `docs/mutation_check.py` | Port into `craft-ext check` fixtures and `xtask` subcommands | ec, kit |
| W8 | **Plugin builds are not reproducible** | no `rust-toolchain.toml` anywhere; no path remapping | `craft-ext new` writes `rust-toolchain.toml`; `build` adds `--remap-path-prefix`; `craft-ext catalogue rebuild <id> <ver>` compares the sha256 | kit cli |
| W9 | **Merges that are clean in git but do not compile** (LESSONS) | - | `xtask land`: merge into a scratch worktree, `cargo check -p` the affected crates, run `craft-ext pin --check`, then push | ec, kit |
| W10 | **Known failing and flaky tests** | 5 lifecycle tests (`"api": 2` missing); sleep-based tests in BUGS.md | Fix T-1. GPU and helper tests go in nextest `test-groups` with `max-threads = 1`. Replace sleeps with the panel kit's simulated clock | kit, ec |
| W11 | **Wasm plugins that trap repeatedly are never quarantined** (native ones are, after 4 helper stops) | `runtime/helper.rs:23,85` | Same rule for wasm traps, in the kit lifecycle | kit |
| W12 | **`plugin.report` is implemented twice** | `plugin-host/src/lifecycle.rs:785`, EC `manage.rs:745` | Keep the kit's; delete EffectCraft's copy in F3 | ec |

W1 is the only item with a calendar deadline. W1-W4 belong in ROADMAP Phase 0 (units F0-F2); W5-W12 run alongside
Phase 0 and Phase 1.

## 1. Repositories, branches and worktrees

Unchanged from RULES 5-10:
- `main` = upstream, fast-forward only.
- `plugins` = integrated work; `wip/<name>` = unfinished; `archive/<name>` = frozen.
- One writer per branch, one worktree per task under `~/Projects/artCraft/plugins/wt/<repo>-<unit>`, one `target/` per
  worktree.

Added:
- **Each app joins when its adoption starts.** Clone it as `plugins-<app>` with `origin` (Forgejo), `github` and
  `upstream` (push disabled), and create its `plugins` branch from `main` at that moment. The ten app clones made for
  the D-SUITE survey are shallow and read-only: re-clone in full before any work.
- **craft-plugins gets both remotes** (`origin` Forgejo, `github`), because apps read GitHub (W1).
- **Branch names for capability units**: `wip/<unit>` in every repo the unit touches, with the same `<unit>` name,
  so a unit's kit half and app half are found together.

## 2. The capability-unit workflow (the normal way work happens)

One capability = one kit half + one app half + one proof plugin, landed together (RULES 23-24).

1. **Brief.** A short written brief per unit: goal, design section, files, checks, proof plugin, out-of-scope
   (RULES 22). Briefs live in `docs/briefs/<unit>.md` in this repo.
2. **Kit half** in `wt/cx-<unit>` on `wip/<unit>`. Tests through the public surface (probe plugin, `FakeDoc`, the
   adapter conformance suite).
3. **App half** in `wt/ec-<unit>` on `wip/<unit>`. It builds against the kit branch with a `--config
   'patch."<kit url>".craft-plugin.path=…'` override. Never commit the override; `craft-ext pin --check` fails if
   one is committed.
4. **Proof plugin** in `ec/plugins/<name>`, with its own tests, plus a bench case if it is an effect.
5. **Land, in this order:**
   - kit `wip/<unit>` → kit `plugins` (merge, compile and targeted tests through `xtask land`);
   - `craft-ext pin <kit sha>` in the app branch (same commit as the last app change);
   - app `wip/<unit>` → app `plugins` (same checks);
   - the proof plugin is installed from a dev catalogue and run in the windowed app (RULES 21).
6. **Record.**
   - STATUS.md gets one line.
   - ROADMAP §10 marks the entries that turn to Can, with the commit.
   - BUGS.md closes what the unit fixed.

A kit unit that lands without its app half is not done. `xtask land` warns when the kit `plugins` head is ahead of
any app's pin by more than one unit.

## 3. The app-adoption workflow (D-SUITE §3)

For each new app, in order:
1. **Owner go-ahead** and the app's open decisions (D-SUITE §4) answered.
2. **Full clone**, `plugins` branch, CI triggers set to `plugins`/`wip/**` only, upstream CI off for the fork.
3. **Purge plan** written: every path from D-SUITE §1 F1 and §3, with what each lost capability maps to in the
   kit. Nothing is deleted until the kit side of every listed capability exists (RULES 2).
4. **Scaffold.** `craft-ext adapter new <app>` writes the adapter crate and a test that calls
   `conformance::run::<Adapter>()`.
5. **The three app patches**: `plugin.run` command row, data bag on the document (and nodes if the schema needs
   it), `Plugin(SlotId)` variants on the panel and tool enums.
6. **Bridges** (~30 lines): theme, locale, dialogs, menu sink, using the app's own craft-libs.
7. **Profiles**: implement each profile the app offers; the schema table for DOC-CORE.
8. **Conformance green**, then one proof plugin. For FilmCraft, the proof is an EffectCraft binary, unmodified.
9. **Purge**: delete the old system in one commit after the proof passes. Migrate any saved plugin ids (AniCraft).
10. **Prove** in the windowed app; adapter size report (`craft-ext adapter size`); STATUS line.

## 4. Upstream merge workflow

Each app and the kit follow upstream's `main` (RULES 8). Weekly, per repo:
1. `git fetch upstream`. Fast-forward `main` from `upstream/main`, push to both remotes.
2. In a worktree: merge `main` into `plugins`. Our plugin code wins in plugin areas; upstream wins elsewhere.
3. `xtask land` (compile affected crates, `craft-ext pin --check`, targeted tests, the adapter conformance suite).
4. **Watch list:** upstream changes to any file the adapter's three patches touch (the command table, the document
   struct, panel and tool enums). The adapter kit keeps those patches small so these conflicts stay rare.
5. **Collision watch:** upstream plugin hosts proposed in storytold PRs (EffectCraft #4225, #3138; craft-libs
   `craft-plugin-host` #431-#615) collide with our crate names. If one merges upstream, the merge commit renames or
   purges it, recorded in STATUS.

## 5. CI workflow (target)

**Principles:**
- Targeted jobs only (RULES 18).
- No whole-workspace suites on EffectCraft or any app.
- Job selection is done by a Rust command, not by sed over commit messages.

| Repo | On push to `plugins`, `wip/**`, `ci/**` | Scheduled |
|---|---|---|
| kit | fmt; clippy on changed crates; wasm32 checks (SDK, ext-core, **plugin-host with the wasmi backend** once S-WASMI lands); nextest on Linux, macOS and Windows for changed crates; author end-to-end (`new → build → check → pack → catalogue → install`); bench counters; backend parity | weekly: full kit suite on all three OSes |
| each app | `xtask ci --affected` (EffectCraft already has `affected.rs`): clippy and tests of the adapter plus the crates the diff touches; adapter conformance suite; `craft-ext pin --check` | weekly: proof plugins installed from a dev catalogue in a headless app run |
| launcher | clippy and tests of the plugins tab; `craft-ext pin --check` | - |
| craft-plugins | `craft-ext catalogue check-submission` on pull requests (no key) | daily: `craft-ext catalogue verify --url <published index> --min-days 25` |

Other rules:
- GPU tests run on software Vulkan in CI. Real-GPU checks (Metal, a discrete Vulkan GPU) stay in a hand-run proof,
  recorded in STATUS with date and machine.
- `[skip ci]` is allowed only on `wip/**` while iterating. Commits that land on `plugins` run CI.
- Commit-message `jobs:` and `packages:` lines are replaced by `xtask ci --affected` plus a `ci/<name>` branch for
  manual widening.

## 6. Author workflow (target, one toolchain)

```
craft-ext new <name> --kind effect|gpu-effect|panel|command|tool|task|data|node|brush|audio|importer|exporter
craft-ext dev --app <app>          live reload into a running app over its control port
craft-ext test                     the plugin's own tests with the kit harness (render, panels, doc fakes)
craft-ext check [--bless]          manifest, profiles, permissions, fixtures (time, scale, masks, layers), smoke
craft-ext render / bench           one frame / counters against a baseline
craft-ext build                    simd128, remapped paths, pinned toolchain
craft-ext pack                     deterministic archive
craft-ext publish --tag v1.2.0     writes the release record for the catalogue pull request
```

- **Templates per kind**, each with a test and a fixture. The kind decides the profiles written into the manifest.
- **One set of author guides**, in the kit (`docs/kit/`), moved from EffectCraft's `docs/plugin-*.md`. App-specific
  pages document only that app's schema and profiles, generated from its adapter (`craft-ext adapter doc`).
- **The SDK carries rustdoc on public items** (RULES 14 allows doc comments on public SDK items). `cargo doc` of
  `craft-plugin` is the reference.
- **Profiles on every catalogue page**: an author sees which apps a plugin will run in before publishing, from the
  profiles in its manifest against each app's published capability set.

## 7. Catalogue and release workflow (target)

The signing and key steps describe the target workflow. The owner deferred them in the current [work queue](NEXT-WORK.md#catalogue-signing-is-deferred).

1. The author tags a GitHub release and runs `craft-ext publish`, which writes `plugins/<id>/releases/<ver>.toml`.
2. Pull request to `craft-plugins`. CI runs `catalogue check-submission`: schema, manifest via the kit's check,
   profiles, permissions with reasons, size, sha256, and `catalogue rebuild` reproducing the archive from the
   tagged source with the pinned toolchain.
3. A maintainer reviews: permissions, network domains if ever allowed, licence. MAINTAINERS.md is corrected to match
   what CI does.
4. **Sign on archbox only** (RULES 26):
   - `craft-ext catalogue build && craft-ext catalogue sign` (serial +1, 30-day expiry);
   - commit and push to both remotes;
   - verify the GitHub raw URL with `craft-ext catalogue verify --url`.
5. **Re-sign at least every 21 days**, whether or not anything changed. The daily check in §5 turns red at 25 days
   left.
6. **Revoke**: add to `revocations.toml`, sign, push. Apps pick it up within 6 hours (W5).
7. **Key rotation**: two trusted keys compiled into apps (active and offline backup). Rotation = sign with the
   backup, ship apps with a new pair, retire the old.

## 8. Testing workflow (layers)

| Layer | Tool | Proves |
|---|---|---|
| SDK unit | `cargo nextest -p craft-plugin` | types, validation, builders |
| Runtime | kit probe plugin + `plugin-host` it tests, on every backend (`backend_parity`) | wire, gate, deadlines, memory, cache keys |
| Author | `craft_plugin_host::testing` (render, panels with a simulated clock, `FakeDoc`, audio blocks) | a plugin's behaviour without an app |
| Adapter | `craft_plugin_adapter::conformance::run::<A>()` | an app honours the kit's contracts |
| Plugin goldens | `craft-ext check` fixtures, rendered **through the app** for reference plugins (today they render through the kit harness: RP-9) | pixels match across kit changes |
| Bench | kit counters (`bench/baseline.json`), EffectCraft `gpu_bench` | no speed regressions |
| App | headless app run installing proof plugins from a dev catalogue | install, render, save, reopen |
| Windowed | hand check list per proof plugin, recorded in STATUS | what users see (RULES 20-21) |

Rules: relations, not timings (RULES 17). A bug fix adds a failing test first. GPU and helper tests run in
single-thread test groups.

## 9. Operations

- **Failure handling.** Crash markers (`<suite>/apps/<app>/.runs/`), safe mode, and quarantine after repeated
  failures (native: 4 helper stops; wasm: the same, W11). The manager shows why a plugin is off and offers report
  and disable.
- **Reporting.** `plugin.report` opens the plugin's issues page, or the catalogue's issue form. No telemetry
  (RULES 16).
- **Catalogue health.** The daily verify job (§5). The manager shows the index age and expiry.
- **Revocation response.** Measured from the signed push to the last app seeing it: at most 6 hours with W5.
- **Keys.** Archbox only, two trusted keys, a rotation drill once a quarter on a dev catalogue.

## 10. Agent and process workflow

From RULES 22 and LESSONS:
- **Size.** Two or three agents at most; one unit each; a written brief; strongest model for designs and reviews,
  a medium model for routine edits.
- **Order.** The coordinator lands kit halves first and app halves second, each with `xtask land`. Agents never
  push `plugins`.
- **Machine limits.** At most 3 builds at once, `-j 3`, 3 test threads, 4 worker threads per build. Over 15 minutes
  means wrong: stop it. No polling loops.
- **Proof before breadth.** No new capability unit starts while the previous phase's in-app proof is missing.
- **Owner decisions.** Product calls (what users or authors see, data caps, compatibility breaks, exceptions to
  RULES) go to the owner and are recorded in RULES or the design, with the date.
