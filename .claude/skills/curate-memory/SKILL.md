---
name: curate-memory
description: Keep the workspace memory useful - fold imported memory in, merge duplicates, retire stale entries, promote repeats into rules, and surface contradictions with CLAUDE.md or RULES.md. Run weekly or when the session brief warns the index is near 200 lines.
disable-model-invocation: true
---

1. Read `.claude/memory/MEMORY.md` and every file it links, each `.claude/agent-memory/*/MEMORY.md`, and
   `docs/imported-memory/`.
2. For each imported file: fold what is still true into `.claude/memory/` (update an existing file rather than add a
   duplicate), then move the import to `docs/imported-memory/folded/` with a one-line note of where it went. Keep
   superseded history there; never delete it.
3. Merge duplicates. Mark stale entries as superseded in place, naming what replaced them. Verify any file, branch,
   flag or command a memory names still exists before keeping it as current.
4. Anything recorded in two or more places (main memory and an agent's, or two agents) becomes a line in the
   matching `.claude/rules/*.md` or a LESSONS.md row, and the memories link to it.
5. If a memory contradicts AGENTS.md, CLAUDE.md or RULES.md, do not resolve it yourself: list it for the owner.
6. Keep MEMORY.md under 150 lines: one line per memory, `- [Title](file.md) — hook`.
7. Commit `memory: curate <date> [skip ci]` and push both remotes. Report what was folded, merged, retired, promoted
   and what needs the owner.
