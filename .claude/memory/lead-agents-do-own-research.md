---
name: lead-agents-do-own-research
description: "Lead agents in a multi-agent panel must research themselves, not just compile their subagents' output"
metadata:
  type: feedback
---

When a lead agent (e.g. an Opus lead) runs subagents (Sol, Gemini), its brief must require its own independent
research pass, written to its own file, with each merged item tagged by source, and its own share of the top findings.

**Why:** On 2026-12-01 (run-1129 retrospective) the owner said the Opus threads must "do their own research and
work and not just compile from the other 3 agents".

**How to apply:** In every lead brief, add an "own pass" deliverable such as `q-opus.md` or `a-opus.md`, source tags
like [opus], [solA], [solB] and [gemini], and a minimum share of findings from the lead. See [[models-and-effort]].
