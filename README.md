# Craft plugin system: home

Start here. This repo holds the rules, the map of every repository, the status, the history and the plans for the
Craft plugin system. Code lives in the `plugins-*` repositories listed in [REPOS.md](REPOS.md); this folder is also
the workspace that holds their clones (ignored by git).

| Read | For |
|---|---|
| [RULES.md](RULES.md) | The rules every person and agent follows. Read first. |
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

## Workspace layout (same on the Mac and archbox: `~/Projects/plugins`)

```
~/Projects/plugins/            this repo (plugins-home)
  effectcraft/                 plugins-effectcraft      branch plugins
  craft-extensions/            plugins-craft-extensions branch plugins   (the kit)
  craft-launcher/              plugins-craft-launcher   branch plugins
  craft-libs/                  plugins-craft-libs       branch main
  craft-plugins/               craft-plugins            branch main      (signed catalogue)
  <app>/                       plugins-<app>            branch main      (photocraft, filmcraft, ... when needed)
  wt/                          git worktrees for work in progress, one per task
```

Clone a repo into the workspace:

```
git clone forgejo:ash/plugins-<name>.git <name>
cd <name>
git remote add github git@github.com:arnav-hiwarkar/plugins-<name>.git
git remote add upstream https://github.com/storytold/<name>.git
git remote set-url --push upstream DISABLED-storytold-is-read-only
```
