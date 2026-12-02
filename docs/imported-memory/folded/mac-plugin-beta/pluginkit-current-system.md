---
name: pluginkit-current-system
description: The simple plugin system the owner asked for on 2026-11-22 replaces all earlier plugin work; where it lives and how to check it
metadata:
  node_type: memory
  type: project
  originSessionId: 5b2ab796-37b7-4447-be76-3bb6052ac610
  modified: 2026-11-21T21:48:24.743Z
---

On 2026-11-22 the owner asked to disregard all earlier plugin work and designs (craft-extensions, the platform build, the v3 architecture) as too complicated, and to build a small system from fresh upstream forks. That system is the Craft Plugin Kit.

- Checkout: `/Users/ash/Projects/plugin-beta/pluginkit/effectcraft`, branch `pluginkit` (also the default branch of the fork).
- Remotes: `github` = arnav-hiwarkar/effectcraft-pluginkit (public), `forgejo` = ash/effectcraft-pluginkit, `upstream` = storytold with push disabled. No craft-libs fork was needed.
- Pull request for the owner to read: https://github.com/arnav-hiwarkar/effectcraft-pluginkit/pull/3
- Crates: `crates/plugin-sdk` (craft-plugin), `crates/plugin-host` (craft-plugin-host), `crates/plugin` (effectcraft-plugin). Reference plugins in `plugins/` (lumen-glow, plasma-beam, glide).
- Start with `docs/plugin-system.md`. Checks: `cargo test -p craft-plugin -p craft-plugin-host -p effectcraft-plugin`, `plugins/e2e.sh`, and the manual GitHub workflow "Plugin kit".
- Work log and unfixed issues: `/Users/ash/Projects/plugin-beta/pluginkit/decisions.tsv` and `issues.md` (also committed under `docs/plugin-build/` if that folder exists).

Second build on 2026-11-22 (head 9af60417): added the plugin cache, `cx.at`, presets, tasks, `host::frame`/`audio`/`pick_file`, GPU draw passes with camera and lights, CPU passes on all cores, custom Effect Controls rows, panel images, the `.craftplugin` package, `cargo xtask plugin new|dev`, and six more plugins (halo, ember, forge-3d, curves, pulse, retro). `docs/plugin-capabilities.md` maps plugin kinds to calls. Agent worktrees live in `pluginkit/wt/` on branches `pk/*` (made by `pluginkit/bin/wt`), agent rules in `pluginkit/AGENT-RULES.md`, agent reports in `pluginkit/reports/`. Twelve compile-heavy agents at once put the ten-core Mac at load 60 to 110 and made every timing useless; keep it to four or five, and take benchmarks only when the agents are done. The Linux runner's clippy is newer than the Mac's, so dispatch the "Plugin kit" workflow before the last minute.

Third build on 2026-11-22 to 23 (head ed0735c2, pushed to github and Forgejo, PR 3 updated, Linux run 45065503142): native banding and in-place frames, region of interest, host kernels in a `Plan` (SDK types renamed from `Gpu*` to `Plan`, `PlanPass`, `PlanImage`, `PlanData`), `craft_plugin::math` and `math::fast`, retained panels on one worker thread per plugin, on-viewer handles and tools, `params!`, the test kit, `cargo xtask plugin new|render|bench|check|dev`, quickstart and cookbook. In the repo: `docs/plugin-build/roadmap.md` (what was built, what the owner deferred, one open decision), `speed.md` (before and after), `known-issues.md`, `decisions.tsv`. Deferred by the owner: the helper process (designed in `docs/plugin-helper.md`), 3D scene, model inference, importers and exporters, C header, audio effects, plugin services, localisation. Working files outside the repo: `pluginkit/PROGRAM-3.md`, `units.tsv`, `briefs/`, `reports/`, `LESSONS.md`, `AGENT-RULES.md`.

Lessons that change how to run such a build: every worktree keeps its own `target` and the disk filled once (delete a worktree's `target` when its branch merges); agents must not launch the windowed app or run rustup; take speed numbers only as alternating before and after runs on a quiet machine (numbers at load above 10 misled three decisions); `cargo xtask assets` and `layers` belong in the local gate; parallel units that share a seam (panels and viewer) cost a redesign afterwards.

**Why:** the owner found the earlier systems would take weeks and wanted one that is simple, fast and finished in one session.

**How to apply:** treat [[platform-build-program]], [[plugin-architecture-plan]] and the older lean plans as superseded for plugin work unless the owner says otherwise. [[never-touch-storytold]], [[zero-comments-code-as-proof]] and [[cheap-agents-for-easy-work]] still apply. GPT-6.2 Sol stops on review briefs worded as attacks on a sandbox; phrase them as correctness reviews, and fall back to Opus 5.5 high when it still stops.

**Linux CI, 2026-11-23:** run 45103678421 on `2fa32e27` is green (third attempt); head is `3fbb0c245` (log rows only). Before any CI run: the runner's clippy is newer than the Mac's (1.100 vs 1.97.1), and scripts behave differently under `CI=true` (the test kit will not store a missing frame), so run workflow scripts locally with `CI=true` first. The PR watch did not wake me on failed hand-started runs; check `gh run view` directly. See [[plugin-beta-ci]].
