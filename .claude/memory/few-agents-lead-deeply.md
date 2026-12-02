---
name: few-agents-lead-deeply
description: "Owner wants few agents, deep own study, foundations done right first, then small parallel tasks and one mass review; notes over chasing side issues"
metadata:
  type: feedback
---

Work like a senior engineer leading a small team: study deeply yourself with a written plan; do the foundational
implementation carefully first; then split the rest into small independent tasks for parallel workers; finish with
verification and review. Two or three coders at a time unless a versioned run spec says otherwise. When an unrelated
issue turns up, fix it if simple, otherwise write it down and move on. Don't stop unnecessarily.

**Why:** owner, 2026-11-27 ("don't use too many subagents ... study thoroughly and deeply myself"), and the
2026-11-28 run where twenty agents produced merge queues and conflicts, not a usable app (LESSONS). Run-1129's next-run
caps of 10 coders were flagged by the retro as contradicting RULES 22.

**How to apply:** default to 2-3 workers; anything more needs `/run-open` and owner approval. Keep an issues list in
the run folder. See [[models-and-effort]], [[smart-testing-close-apps]].
