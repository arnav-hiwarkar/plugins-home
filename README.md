# Craft plugin system: home

Start here. This repo holds the rules, the map of every repository, the status, the history and the plans for the
Craft plugin system. Code lives in the `plugins-*` repositories listed in [REPOS.md](REPOS.md); this folder is also
the workspace that holds their clones (ignored by git).

| Read | For |
|---|---|
| [AGENTS.md](AGENTS.md) | The workspace brief for every agent: how work flows, machines, providers. Claude loads it through [CLAUDE.md](CLAUDE.md). |
| [RULES.md](RULES.md) | The rules every person and agent follows. Read first. |
| [docs/goals.md](docs/goals.md) | Where we stand, the current milestone (steps 0-9), non-goals, trade-off order. |
| [docs/architecture.md](docs/architecture.md) | The system layer by layer, one render call, known holes. |
| [docs/runbooks/catalogue-resign.md](docs/runbooks/catalogue-resign.md) | Owner runbook: re-sign the catalogue (due by 2026-12-21). |
| [REPOS.md](REPOS.md) | Every repository: new ones, old superseded ones, branches, remotes. |
| [STATUS.md](STATUS.md) | What is built, what state each branch is in, what is next. |
| [docs/NEXT-WORK.md](docs/NEXT-WORK.md) | The implementation queue: EffectCraft Phase 0, FilmCraft stages, owner decisions, open questions. |
| [docs/AE-PLUGINS.md](docs/AE-PLUGINS.md) | 100 major After Effects plugins: what they need, can we build them, what is missing. |
| [docs/ROADMAP.md](docs/ROADMAP.md) | The ordered plan, phase by phase, to make all 100 buildable and to bring every Craft app onto the kit. |
| [docs/WORKFLOWS.md](docs/WORKFLOWS.md) | How work is built, checked, landed, released and run; what is broken in those workflows now. |
| [docs/reference/designs/D-SUITE.md](docs/reference/designs/D-SUITE.md) | One plugin system for all eleven apps: core + profiles, document core, adapter kit, runtimes, per-app plans. |
| [docs/BUGS.md](docs/BUGS.md) | Every known bug and issue, with status. |
| [LESSONS.md](LESSONS.md) | What went wrong before and what prevents it now. |
| [HISTORY.md](HISTORY.md) | How we got here, in order. |
| [docs/reference/](docs/reference/) | Accepted designs (UI, performance, kit/app boundary, After Effects parity), the four system studies and the 2026-11-29 app studies (apps-web, apps-native, filmcraft, effectcraft-completion). |

## Workspace layout (same on the Mac and archbox: `~/Projects/artCraft/plugins`)

```
~/Projects/artCraft/plugins/   this repo (plugins-home): rules, status, plans, agent setup, memory, tools
  AGENTS.md, CLAUDE.md         the workspace brief for every agent (start sessions here)
  .claude/                     agents, skills, rules, hooks config, memory (committed)
  tools/ws/                    the workspace tool (Rust): repo map, task worktrees, status, hooks
  effectcraft/                 plugins-effectcraft      branch plugins
  craft-extensions/            plugins-craft-extensions branch plugins   (the kit)
  craft-launcher/              plugins-craft-launcher   branch plugins
  craft-libs/                  plugins-craft-libs       branch main
  craft-plugins/               craft-plugins            branch main      (signed catalogue)
  <app>/                       plugins-<app>            branch main      (photocraft, filmcraft, ... 10 apps)
  wt/                          task worktrees, one per task: wt/<repo>-<slug> on wip/<slug>
```

The product repos are ignored by this repo's git and push to their own remotes (`origin` = Forgejo `ash/<name>`,
`github` = `arnav-hiwarkar/<name>`, `upstream` = storytold, fetch only). [docs/repos.md](docs/repos.md) is the
generated map. [ADR 0001](docs/decisions/0001-workspace-layout.md) records why it is laid out this way.

## Set up a machine

```
git clone forgejo:ash/plugins-home.git ~/Projects/artCraft/plugins
cd ~/Projects/artCraft/plugins
git remote add github git@github.com:arnav-hiwarkar/plugins-home.git
for r in effectcraft craft-extensions craft-launcher craft-libs photocraft filmcraft vectorcraft anicraft \
         soundcraft figcraft designcraft lightcraft materialcraft texturecraft; do
  git clone forgejo:ash/plugins-$r.git $r
  git -C $r remote add github git@github.com:arnav-hiwarkar/plugins-$r.git
  git -C $r remote add upstream https://github.com/storytold/$r.git
done
git clone forgejo:ash/craft-plugins.git craft-plugins
git -C craft-plugins remote add github git@github.com:arnav-hiwarkar/craft-plugins.git
cargo install --path tools/ws --root .claude --locked -j 3
.claude/bin/ws sync
.claude/bin/ws doctor
```

`ws sync` disables every upstream push URL, writes the repo map, and writes `.claude/settings.local.json` (memory
path and the build caps from `.claude/ws.env` plus the machine's `.claude/ws.local.env`). Put `.claude/bin` on your
PATH or call it by path. Then run `claude` (or `codex`) from this folder.

## Daily use

```
ws status                          repos, task worktrees, memory, catalogue expiry, disk
ws task new effectcraft my-fix     worktree wt/effectcraft-my-fix on wip/my-fix from origin/plugins
ws task done effectcraft my-fix    remove it (and its target dir) once pushed and landed
```

In Claude: `/task <what>`, `/land <repo> <branch>`, `/retro <what went wrong>`, `/curate-memory`,
`/sync-upstream <repo>`, `/run-open <run>`.
