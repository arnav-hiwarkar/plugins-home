---
name: plugins-home
description: Since 2026-11-28 night all plugin-system work lives in the plugins-* repos and ~/Projects/plugins (Mac and archbox); start from plugins-home RULES/STATUS
metadata:
  type: project
---

On 2026-11-28 the owner moved all Craft plugin-system work to fresh repos: GitHub arnav-hiwarkar/plugins-* and Forgejo ash/plugins-* (home, effectcraft, craft-extensions = the kit, craft-launcher, craft-libs, and 10 app mirrors), plus craft-plugins (catalogue, unchanged name). Workspace on both machines: ~/Projects/plugins (the plugins-home repo with clones inside). Branches: main = upstream, plugins = current work, wip/* unfinished, archive/* old. All older plugin repos are labelled "OLD (superseded" and must not be used.

**Why:** the old forks, branches and run folders (effectcraft-pluginkit, *-plugin-beta, pluginkit/run-1128) had become too confusing; the owner wants one clearly labelled home, and decided our kit replaces every other plugin system (purge, no compatibility).

**How to apply:** read ~/Projects/plugins/RULES.md and STATUS.md first; work in plugins-* repos only; few agents (2-3); carry each feature through kit and EffectCraft together; Rust only. Supersedes [[kit-build-paused]], [[kit-run-1128]], [[pluginkit-current-system]], [[pluginkit-two-repos]], [[plugin-ui2-programme]].
