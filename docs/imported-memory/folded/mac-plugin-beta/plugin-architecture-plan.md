---
name: plugin-architecture-plan
description: "Suite-wide plugin architecture plan (2026-11-18) location, and the 9 extra app repos cloned into plugin-beta with private forks"
metadata:
  node_type: memory
  type: project
  originSessionId: e1ff60be-d392-4350-8c1f-a3227f97c217
  modified: 2026-11-18T05:27:38.470Z
---

The suite-wide plugin architecture (design, 35 owner decisions, roadmap P0–P6, 10 research reports, 6,193-command census, benchmarks) is in craft-extensions `docs/plugins/architecture-2026-11-18/` (commit 9d2e8dc). Core choice: canonical ops + registry bridge behind one gate, mandatory command `Meta` in a craft-libs `craft-command` crate, Wasmtime JIT only in an out-of-process worker, no webview.

On 2026-11-18 the owner asked to bring all creative apps in: anicraft, filmcraft, vectorcraft, lightcraft, designcraft, texturecraft, materialcraft, soundcraft and craft-libs were cloned at upstream main into /Users/ash/Projects/plugin-beta/<name>, with branch `plugin-beta`, remotes `forgejo` (forgejo:ash/<name>-plugin-beta.git, push-to-create works) and `github` (arnav-hiwarkar/<name>-plugin-beta, PUBLIC by owner decision (reconfirmed 2026-11-19 after a brief private switch), craft-plugins public too, egui-plugin-beta private; Forgejo copies private), and `upstream` storytold with push URL DISABLED.

**Why:** owner wants plugin work across every creative app; the ~/Projects/<app> checkouts are older and some dirty, so they were not touched.

**How to apply:** work on these `plugin-beta` branches only after the owner answers decisions.md "Before P3" #13 (authorization, public vs private). Implementation waits for the "Before P1" decisions. See [[plugin-beta-ci]] and [[never-touch-storytold]].
