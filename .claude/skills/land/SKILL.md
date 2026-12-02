---
name: land
description: Land a pushed, reviewed branch onto a plugins-* repo's plugins branch - merge in a scratch worktree, gate the merged tree, check pins, push both remotes, record. Use only from the lead session.
argument-hint: <repo> <branch>
disable-model-invocation: true
---

Land `$ARGUMENTS` (repo, then branch). Only the lead lands; workers never push `plugins`.

Preconditions (stop and report if any fails):
- The branch head is pushed to `origin` and `github`, and CI at that exact SHA concluded success for every
  required job (ci-triage report with run id). A failure not in QUARANTINE.md blocks; a waiver needs the owner and
  is recorded as waived, never green.
- A reviewer approval names this base and head. Changes since need a delta review.
- For a kit change EffectCraft depends on: the EffectCraft half is ready to land right after, pinned to the new kit SHA.

Steps:
1. `git -C <repo> fetch origin`. `ws task new <repo> land-<slug> --base origin/plugins`.
2. In that worktree: `git merge --no-ff origin/<branch>`. Resolve conflicts: our plugin code wins in plugin areas,
   upstream elsewhere. Any resolution needs a delta review of the merged tree.
3. Gate the merged tree on every crate the branch touched: `cargo check -p <c> --all-targets`,
   `cargo clippy -p <c> --all-targets -- -D warnings`, `cargo nextest run -p <c>`, `cargo fmt --all --check`.
   In EffectCraft and the launcher also `craft-ext pin --check`.
4. Push the merge to `origin` and `github` as `plugins`, by fast-forward only (`git push origin HEAD:plugins` then `git push github HEAD:plugins`). Never force. If `plugins`
   moved, start again from step 1.
5. Record: one line in STATUS.md (repo, unit, merged SHA, CI run id, reviewer, proof status), commit the home repo
   with `[skip ci]`, push both remotes.
6. Watch the post-merge CI run on `plugins` through ci-triage; a red result is reported to the owner at once.
7. `ws task done <repo> land-<slug>` and `ws task done <repo> <slug>`.
