---
name: models-and-effort
description: "Which model and effort for which agent work; cheap models for easy work; Sol for independent reviews; explicit model on every delegation"
metadata:
  type: feedback
---

Match the model to the task and be conservative with tokens. No Opus-class agents for greps, inventories, lookups or
mechanical edits (Haiku or Sonnet). Coders default to Opus 5.5 at medium effort; high only for a unit that is
genuinely hard (concurrency, cross-cutting design, sandbox), and say why. Designs, plans and reviews on Opus 5.5
high. GPT-6.2 Sol (codex provider, `reasoningEffort`) for independent reviews and read-only studies: low for docs,
medium normally, high for render, cache, sandbox and safety changes. Gemini Hydrogen (antigravity) as an extra
independent voice when the owner asks for a panel.

**Why:** owner corrections on 2026-11-21 ("dont run opus agents for easy work ... be conservative about tokens"),
2026-11-23 ("use opus 5.5 medium wherever you can"), 2026-11-24 ("use 6.2 sol ... for reviews"). Run-1129 then lost
3 h 42 min when one Claude account hit its weekly limit and every agent stopped.

**How to apply:** pass an explicit model and effort on every Agent and delegate_task call. For long runs put coders on
a second provider so one quota cannot stop everything (retro P3). Sol stops on review briefs worded as attacks on a
sandbox: phrase them as correctness reviews. When a provider is at its limit, say so and use the remaining one; never
switch silently. See [[lead-agents-do-own-research]], [[few-agents-lead-deeply]].
