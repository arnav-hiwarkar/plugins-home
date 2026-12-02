@AGENTS.md
@docs/goals.md
@docs/architecture.md
@docs/repos.md

# Claude in this workspace

Start `claude` from this folder, not from inside a repo, or the workspace agents, skills and hooks will not load.
Each repo's own `CLAUDE.md`/`AGENTS.md` loads when you work in that repo; follow it there.

## Tools

- `ws` (built from `tools/ws`, installed at `.claude/bin/ws`): `ws status`, `ws doctor`, `ws sync`,
  `ws task new|list|done`. Rebuild after changing `tools/ws`:
  `cargo install --path tools/ws --root .claude --locked -j 3`.
- Skills: `/task` (one change end to end), `/land` (land a pushed branch on `plugins`), `/retro` (turn a mistake
  into a check), `/curate-memory` (weekly), `/sync-upstream` (weekly upstream merge), `/run-open` (versioned
  opening spec for a multi-agent run).
- Subagents: `architect`, `worker`, `reviewer`, `ci-triage`. Do not give `worker` `isolation: worktree`: from this
  root it would copy the workspace repo. Workers use `ws task new`.

## Hooks (always on)

| When | Hook | Effect |
|---|---|---|
| Session start | `ws hook session-start` | Refreshes `docs/repos.md`; briefs you on checkouts off their branch, open worktrees, catalogue expiry, memory size |
| Before Bash, Edit, Write | `ws hook guard` | Denies force-push, storytold, branch deletion, key reads, signing-workflow edits, `store index build`, worktrees outside `wt/`, shared target dirs, whole-workspace tests on the Mac, polling loops, new scripts, deleting memory/lessons/ADRs; asks before launching windowed apps |
| After Edit or Write of `.rs` | `ws hook fmt` | rustfmt with the crate's edition; never blocks |
| Before you stop | `ws hook check` | `cargo check` on crates you changed this session (warm targets only); errors come back to you, up to 3 times |

`WS_CHECK=0` in `.claude/ws.local.env` turns the stop check off while exploring; `WS_CHECK_CMD=clippy` makes it
stricter. Run `ws sync` after changing either env file. A guard denial names its rule: fix the command, do not work
around the hook. If a rule is wrong, say so to the owner.

## Memory and learning

- Auto memory lives in `.claude/memory/` (committed; `autoMemoryDirectory` is set by `ws sync`). Save owner
  corrections and confirmed approaches there, with **Why** and **How to apply**, and link related memories.
- Subagent memory lives in `.claude/agent-memory/<agent>/` (committed).
- Learning moves up: a one-off goes to memory; a repeat or a costly miss becomes a LESSONS.md row plus a line in
  the matching `.claude/rules/` file; anything detectable that must never happen becomes a guard check in
  `tools/ws/src/guard.rs` with a test. `/retro` does this.
- Never delete memory, lessons or ADRs; supersede them in place and say what replaced them.
