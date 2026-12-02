---
name: smart-testing-close-apps
description: "Pick the cheapest check that can fail the claim; launch the app only for what only it can show, then close it; carry lessons between agents"
metadata:
  type: feedback
---

Choose tests deliberately: unit test, then probe plugin, then CLI, then the real app. Launch the windowed app only
for what only it can show, with the steps decided first, and close it after (confirm with `pgrep`). Never stop the
owner's own running app. Code concise; every agent's brief carries the relevant LESSONS rows.

**Why:** owner, 2026-11-22: tests and processes should be "well thought out", app testing scoped and closed after,
and the work should learn from its own testing. Run-1129 then proved nothing in the app at all (0 proofs), which the
retro ranked as a top failure.

**How to apply:** the guard asks before `osascript`, `screencapture` or `open -a`; a run gives one Mac proof lane
explicit permission (retro P2). Record each proof with app SHA, kit pin and bundle digests, or "proof owed".
See [[few-agents-lead-deeply]].
