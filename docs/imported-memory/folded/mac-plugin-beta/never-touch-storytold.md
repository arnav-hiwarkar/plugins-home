---
name: never-touch-storytold
description: "Hard rule — no pushes, PRs, CI, secrets, visibility changes or artifacts on storytold repos; only arnav-hiwarkar/* and the user's Forgejo"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 3a70fa94-4745-473a-8ca0-fb4523dd10cf
  modified: 2026-11-13T14:54:10.334Z
---

Nothing ever goes to storytold's official repos. All code, branches, CI runs, workflow files, artifacts, visibility changes and secrets happen only on github.com/arnav-hiwarkar/* (the *-plugin-beta repos and craft-plugins) and the user's Forgejo.

**Why:** the user's explicit hard rule (2026-11-13), applied on Linux and Mac clones.

**How to apply:** any remote pointing at storytold gets `git remote set-url --push <name> DISABLED-storytold-no-push`; always pass `--repo arnav-hiwarkar/<name>` (or `-R`) to every `gh` call, never rely on default repo resolution; CI never pushes/comments/dispatches to storytold; never open PRs to parent repos. Read-only fetching of public storytold/craft-libs git dependencies by Cargo is not "touching" it. See [[plugin-beta-ci]].
