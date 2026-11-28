# Craft plugin system: home

Start here. This repo holds the rules, the map of every repository, the status, the history and the plans for the
Craft plugin system. Code lives in the `plugins-*` repositories listed in [REPOS.md](REPOS.md); this folder is also
the workspace that holds their clones (ignored by git).

| Read | For |
|---|---|
| [RULES.md](RULES.md) | The rules every person and agent follows. Read first. |
| [REPOS.md](REPOS.md) | Every repository: new ones, old superseded ones, branches, remotes. |
| [STATUS.md](STATUS.md) | What is built, what state each branch is in, what is next. |
| [docs/AE-PLUGINS.md](docs/AE-PLUGINS.md) | Major After Effects plugins: what they need, can we build them, what is missing. |
| [docs/BUGS.md](docs/BUGS.md) | Every known bug and issue, with status. |
| [LESSONS.md](LESSONS.md) | What went wrong before and what prevents it now. |
| [HISTORY.md](HISTORY.md) | How we got here, in order. |
| [docs/reference/](docs/reference/) | Accepted designs (UI, performance, kit/app boundary, After Effects parity) and the four system studies. |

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
