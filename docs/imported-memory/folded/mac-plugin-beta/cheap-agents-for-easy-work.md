---
name: cheap-agents-for-easy-work
description: "Owner wants cheap models for easy subagent work, low token spend, and issues noted rather than chased"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 5b2ab796-37b7-4447-be76-3bb6052ac610
  modified: 2026-11-21T18:41:29.049Z
---

Do not spawn Opus-class or Fable agents for easy work such as code exploration, greps, inventories or mechanical edits. Match the model to the task: Haiku or Sonnet for lookups and mapping, stronger models only for hard design or implementation. Be conservative with tokens overall.

When an unrelated issue turns up mid-build, fix it if the fix is simple. Otherwise write it down and move on.

**Why:** the owner interrupted four inherited-model Explore agents on 2026-11-22 at the start of the pluginkit build and said "dont run opus and stuff agents for easy work ... be conservative about tokens ... note them and fix them if simple, otherwise just note down".

**Effort (2026-11-23):** the owner said "try to use opus 5.5 medium wherever you can as opposed to high, try to be a little better with the models and usage". Default implementation workers to Opus 5.5 at `effort: medium`; use high only for a unit I can name as genuinely hard (subtle concurrency, cross-cutting design), and say why in the brief log.

**How to apply:** pass an explicit `model` and effort on every Agent and delegate_task call (the default inherits the parent model). Keep an issues log in the work dir. My interpretation: this covers reviews too, so keep those few and targeted. See [[plugin-zero-compromise]] and [[zero-comments-code-as-proof]].

**Reviews (2026-11-24):** the owner said "also use 6.2 sol, medium, high, low and all that for reviews and other stuff agents as well". Use GPT-6.2 Sol (codex provider, `reasoningEffort`) for independent reviews and read-only studies, effort by risk: low for docs and small fixes, medium normally, high for render, cache, sandbox and safety changes. One review per wave end. On 2026-11-24 the owner repeated "use sol for reviews as well": every unit of M size or larger gets its own GPT-6.2 Sol review before merge (medium; high for render, cache, sandbox, safety), S units are covered by the wave-end Sol review.

**Team workflow (2026-11-27, plugin UI redesign):** the owner stopped four parallel Opus study agents and said: don't use too many subagents; study thoroughly and deeply myself with a proper plan; do the early, foundational implementation on Opus 5.5 high to get it right; then split the rest into small tasks for smaller models running in parallel where independent; finish with mass verification and review; only small tests on the Mac, big CI and builds on the GitHub forks; work like a senior engineer leading a team and don't stop unnecessarily.
Same day the owner added: use subagents wherever needed, choosing the model for the task; research and surveys can go to smaller models or GPT models.
