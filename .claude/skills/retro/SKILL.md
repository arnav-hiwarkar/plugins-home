---
name: retro
description: Turn a mistake into the lightest fix that stops it recurring - memory, a LESSONS row plus a rule line, a guard check with a test, or a process edit. Use after a CI failure, a revert, a reviewer catch, an owner correction, or a wasted hour.
argument-hint: <what went wrong>
---

What went wrong: $ARGUMENTS

1. **Facts.** What happened, when, the evidence (commit, run id, command, file:line), and the cost (time, lost work,
   wrong claim). No blame, no guesses: mark anything unverified.
2. **Root cause.** Ask why until you reach something a rule, check or tool could have stopped.
3. **Seen before?** Search `.claude/memory/`, `.claude/agent-memory/`, LESSONS.md, `.claude/rules/` and
   `docs/imported-memory/` for the same cause. A repeat raises the fix one level.
4. **Pick the lightest fix that will hold:**
   - one-off, or an owner preference: a memory file in `.claude/memory/` (Why / How to apply), indexed in MEMORY.md;
   - second time, or costly: a LESSONS.md row (what happened -> what prevents it -> the check) plus a line in the
     matching `.claude/rules/*.md`;
   - must never happen and is detectable from a command or a file path: a guard check in
     `tools/ws/src/guard.rs` with a test in `tools/ws/tests/guard.rs` that fails without it; rebuild with
     `cargo install --path tools/ws --root .claude --locked -j 3`. Propose it to the owner before committing;
   - a process gap: a proposed edit to AGENTS.md, a skill or an agent; RULES.md changes only with the owner's word.
5. **Commit** the home repo: `retro: <title> [skip ci]`, push both remotes.

Report: the cause, the fix level and why, and the files changed. A LESSONS row without a check is not finished:
name the check, or say why none is possible.
