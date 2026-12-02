# 0001: One workspace folder for the plugin system, run by `ws`

- Date: 2026-12-02
- Status: accepted (owner, 2026-12-02)
- Repos: home

## Context

Plugin work spans 15 repos (kit, EffectCraft, launcher, craft-libs, the catalogue and ten app mirrors). Until now the
workspace was `~/Projects/plugins`: this home repo with clones inside, but no shared agent setup, memory kept
outside the repo per machine, and run tooling written as shell (`wt/bin/*`, `land.sh`), against RULES 11. The
run-1129 retrospective found that lessons written down were repeated because nothing enforced them (P8), and that
run state lived in chat and monitors (P9, P10).

The owner asked for a proper project at `~/Projects/artCraft/plugins` on the Mac and archbox, using the claude-ws
design (https://claude.ai/artifact/NCdGV6suVmd2RW3qN1W16E) as the reference.

## Decision

The workspace folder is the `plugins-home` repo. Product repos are cloned inside it, ignored by git, and push to
their existing remotes. The folder carries the agent setup:

- `AGENTS.md` (all providers) and `CLAUDE.md` (imports AGENTS.md, goals, architecture, repo map).
- `.claude/agents`, `.claude/skills`, `.claude/rules`, `.claude/settings.json` (hooks and deny rules).
- Committed memory: `.claude/memory/` (auto memory, via `autoMemoryDirectory`) and `.claude/agent-memory/`.
- `tools/ws`, a Rust CLI, instead of the reference design's Python kit (RULES 11). It owns the repo map, task
  worktrees, status, doctor, and the four hooks (session-start, guard, fmt, check).

## Interfaces

- `ws status | doctor | sync [--quick] | task new <repo> <slug> [--base <ref>] | task list | task done <repo> <slug> [--force] | hook <name>`.
- Task worktrees: `wt/<repo>-<slug>` on `wip/<slug>`, from `origin/plugins`, else `origin/main`.
- Env: `.claude/ws.env` (committed defaults) and `.claude/ws.local.env` (per machine, ignored), merged into
  `.claude/settings.local.json` by `ws sync`.
- The guard's rules live in `tools/ws/src/guard.rs`; each has a test in `tools/ws/tests/guard.rs`.

## Tasks

Done in the setup commit: the tool, hooks, agents, skills, rules, memory import, docs. Next, owner-approved:
port the landing receipt validator (retro T5) and the build slot and gate tools (T6) into Rust, then have `/land`
call them.

## Proof

`cargo test` in `tools/ws` (guard, sync, task, crate detection); `ws doctor` passes on both machines; a session
started here gets the brief, and a denied command is refused with its rule.

## Rejected options

- Python hooks as in the reference kit: RULES 11.
- Git submodules (as in `~/Projects/artCraft/common`): pins would need a root commit for every child push, and the
  plugins branches move many times a day.
- Keeping memory in `~/.claude/projects/...`: per machine, invisible to reviews, lost between the Mac and archbox.
