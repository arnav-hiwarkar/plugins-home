---
name: never-touch-storytold
description: "Plugin beta work goes only to arnav-hiwarkar GitHub repos and the user's Forgejo, never to storytold's official repos"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 328ae242-9e1b-41af-92a5-9a2bcd06905e
  modified: 2026-11-13T14:44:12.084Z
---

All plugin-beta code, branches, CI, artifacts, visibility changes and secrets go only to github.com/arnav-hiwarkar/* (*-plugin-beta, craft-plugins) and forgejo:ash/*. Never push, PR, dispatch or comment to storytold/*. Storytold remotes on Linux clones have push URL set to DISABLED-storytold-no-push (2026-11-13).

**Why:** user's explicit rule; the official repos must stay untouched.
**How to apply:** check `git remote -v` before pushing; pass `--repo arnav-hiwarkar/<name>` to every gh command. Related: [[ci-releases-last-with-permission]].
