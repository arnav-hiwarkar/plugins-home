---
name: kit-run-1128
description: 2026-11-28 owner-ordered autonomous plugin programme on the Mac; state lives in pluginkit/run-1128 (units.tsv, preferences.md, briefs, designs, reports)
metadata:
  type: project
---

On 2026-11-28 the owner restarted the plugin kit build as a parallel programme on the Mac (UI, performance, native helper, After Effects parity, study bug fixes; distribution deferred except the catalogue re-sign with the owner's key, which lives only on archbox).

**Why:** owner wants the app, plugins, SDK and adapter finished first, fast, with lean checks (cargo check + nextest, no CI), designs on Opus high and development on Opus 5.5 medium, reviews of designs and one mass review of implementations at the end.

**How to apply:** resume from `/Users/ash/Projects/plugin-beta/pluginkit/run-1128/`: `units.tsv` (state per unit), `preferences.md` (standing orders for every agent), `briefs/`, `designs/`, `reports/`, `decisions.tsv`. Workers get one worktree each under `wt/` via `bin/wt`, build only through `bin/cargo` (3 slots), and the coordinator lands with `bin/land <repo> <branch>`. Supersedes the pause in [[kit-build-paused]].
