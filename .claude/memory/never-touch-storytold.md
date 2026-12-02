---
name: never-touch-storytold
description: "Hard rule: nothing ever goes to storytold/*; only arnav-hiwarkar/* on GitHub and ash/* on Forgejo"
metadata:
  type: feedback
---

Never push, open PRs or issues, comment, dispatch CI, change visibility or add secrets on `storytold/*`. All work
goes to GitHub `arnav-hiwarkar/*` and Forgejo `ash/*` only.

**Why:** the owner's hard rule since 2026-11-13, restated in RULES 5.

**How to apply:** every `upstream` remote has push URL `DISABLED-storytold-is-read-only` (`ws sync` enforces it);
always pass `--repo arnav-hiwarkar/<name>` to `gh`; the guard hook denies storytold pushes and gh calls. Cargo
fetching public storytold git dependencies read-only is not touching it. See [[workspace-layout]].
