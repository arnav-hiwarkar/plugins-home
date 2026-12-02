# artCraft/plugins: workspace brief

This folder is the workspace for the Craft plugin system. It is the `plugins-home` repo (rules, status, plans,
memory, agents, tools) with every product repo cloned inside it and ignored by git. Each product repo keeps its own
history and pushes to its own remotes. Claude, Codex and Gemini agents all read this file. Claude also loads
[CLAUDE.md](CLAUDE.md), which imports this file.

## Read first

| File | For |
|---|---|
| [RULES.md](RULES.md) | The rules. A rule changes only when the owner says so; the change goes there with its date. |
| [STATUS.md](STATUS.md) | What is built, branch heads, what is next. Updated when a branch lands or a decision is made. |
| [docs/goals.md](docs/goals.md) | The product, the current milestone, non-goals, the trade-off order. |
| [docs/architecture.md](docs/architecture.md) | The system layer by layer, and the known holes. |
| [docs/repos.md](docs/repos.md) | Generated map of the clones (branch, stack, remotes). [REPOS.md](REPOS.md) has roles and history. |
| [LESSONS.md](LESSONS.md) | Past mistakes and the check that now stops each one. Read the rows for your area before starting. |
| [docs/WORKFLOWS.md](docs/WORKFLOWS.md) | How work is built, checked, landed, released and run. |
| [docs/decisions/](docs/decisions/) | ADRs: one decision each, with interfaces and a task list. |

## Hard rules (summary; RULES.md is authoritative)

- Only GitHub `arnav-hiwarkar/*` and Forgejo `ash/*`. Never push, open PRs or issues, or comment on `storytold/*`.
  Every `upstream` remote is fetch-only. Always pass `--repo` to `gh`.
- Never force-push. Never delete branches without the owner. Never touch signing keys or tokens. Never edit
  `nightly-sign.yml`, `release.yml` or anything holding signing material. Only the owner signs the catalogue, on
  archbox, with `catalogue resign`. Never publish with `store index build`.
- Rust only (no Python, shell or JS tools in any repo). No comments except `// SAFETY:` and rustdoc on public SDK
  items. Non-test code does not panic. Fix lints, never silence them.
- Tests go through the public surface and use relations, not timings. A bug fix adds a test that fails without it.
  Never weaken, ignore or delete a test to pass.
- Plugins get no network. Clean room: our own names, never another product's SDK or GPL code.
- Prove on the real artifact: "it compiles" is not done. In-app proof is recorded as proof, or as "proof owed".
- Product calls (what users or authors see, data caps, compatibility breaks, exceptions to RULES) go to the owner.

`.claude/hooks` enforce the mechanical parts of these for Claude sessions (`tools/ws`, `ws hook guard`). Codex and
Gemini agents must follow them by hand.

## How work flows

1. **Scope.** Small, single-area changes go straight to a worker. Anything crossing crates or repos, changing a
   kit interface, or touching security goes to the architect first, who writes `docs/decisions/NNNN-<slug>.md`
   (decision, exact interfaces, a task list where no two tasks edit the same files). The owner approves it.
2. **Worktree.** `ws task new <repo> <slug>` creates `wt/<repo>-<slug>` on `wip/<slug>` from `origin/plugins`.
   One writer per branch, one worktree per task, one `target/` per worktree. Never work in the default checkouts.
3. **Build.** Carry a feature through the kit and EffectCraft together (RULES 23-24). Lean local checks only:
   `cargo check -p <crate> --all-targets`, `cargo clippy -p <crate> --all-targets -- -D warnings`,
   `cargo nextest run -p <crate> <filter>`, `cargo fmt --all --check`. Push to `origin` and `github`.
4. **Verify.** CI (`run-gate.yml`, Tier 1-3) runs the full gates on the pushed head. A failure loops back to the
   same worktree. "Green" means a successful run at the exact SHA, never a hand assertion.
5. **Review.** An independent review of the exact tree that will land (base, head, reviewer model named).
6. **Land.** `/land`: merge into a scratch worktree, gate the merged tree, `craft-ext pin --check`, push both
   remotes, one line in STATUS.md. Then `ws task done <repo> <slug>` removes the worktree and its target.
7. **Learn.** Anything that went wrong runs through `/retro`.

## Machines and resources

| | Mac (`~/Projects/artCraft/plugins`) | archbox (`~/Projects/artCraft/plugins`) |
|---|---|---|
| Role | Main machine: coders, gates, Metal, macOS sandbox | Linux checks, verification, studies; the catalogue key lives only here |
| Builds | At most 3 at once, `-j 3`, 3 test threads, 4 worker threads per build | One build at a time; 8 cores and 7 GB RAM, so no full app builds |
| Limits | A command over 15 minutes is wrong: stop it. No `while pgrep`/sleep loops. Keep 60 GB free. | Same |

The caps are set as env vars by `.claude/ws.env` (and `.claude/ws.local.env` per machine), which `ws sync` copies
into `.claude/settings.local.json`. Full suites, other OSes and release builds run on GitHub CI, targeted jobs
only. Sync between machines through the remotes (push, then pull), never rsync of repos.

## Agents and providers

- The lead session plans, delegates, merges and talks to the owner. It does its own research pass on any study,
  writes it to its own file and supplies its share of findings, rather than only merging subagents' output.
- Claude subagents in `.claude/agents/`: `architect` (Opus, high), `worker` (Opus, medium), `reviewer` (Opus,
  high, read-only), `ci-triage` (Haiku, read-only + `gh`).
- Other providers run through T3 `delegate_task`: GPT-6.2 Sol (`codex`) for independent reviews and studies, and
  for coders when Claude's quota is at risk; Gemini Hydrogen (`antigravity`) for a third opinion. Phrase security
  reviews as correctness reviews. Pass an explicit model and effort on every delegation.
- Few agents: two or three coders unless a versioned run spec says otherwise. Match the model to the task; no
  Opus-class agents for greps, inventories or mechanical edits.
- State lives in files in this repo (STATUS.md, run boards, receipts), never only in chat or a monitor.

## Commits

Small, one verifiable step each, plain words, a truthful `Co-Authored-By` line. Home-repo board and doc commits
carry `[skip ci]`. Code commits run CI.
