---
name: zero-comments-code-as-proof
description: "User wants zero code comments in work produced; code, names, types and deterministic checks carry the meaning; lessons encoded as repo rules"
metadata:
  node_type: memory
  type: feedback
  originSessionId: e1ff60be-d392-4350-8c1f-a3227f97c217
  modified: 2026-11-17T18:12:32.139Z
---

Write no code comments in plugin-beta work (target 0). Let names, types, small functions and tests carry the meaning. Prefer APIs that remove nuanced decisions from callers (one function that does the right thing, illegal states unrepresentable). Back rules with deterministic checks (scripts/lints that fail), and record learned best practices in the repo's AGENTS.md so future agents follow them.

**Why:** user said (2026-11-17) "dont use comments, try to use the code as the proof… get it to 0", plus deterministic checks and encoding lessons in the codebase architecture for agents.

**How to apply:** strip `//` comments from new/edited code; rustdoc only where a crate enforces `missing_docs` for a public author SDK (craft-guest) — mention that exception; add/maintain a comment-ratchet check in craft-extensions; update AGENTS.md engineering rules when a lesson recurs. Related: [[plugin-beta-ci]].
