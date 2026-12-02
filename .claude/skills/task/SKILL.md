---
name: task
description: Carry one change in the plugin workspace from scope to landed and proven - design if needed, a task worktree, build with tests, CI at the exact SHA, independent review, land, record, retro. Use when the owner asks for a feature, fix or unit.
argument-hint: <what to build or fix>
---

Task: $ARGUMENTS

1. **Scope.** Read STATUS.md, docs/goals.md and the LESSONS.md rows for the area. Is this the current milestone's
   work (goals step order)? If not, say so to the owner before starting. Name the repos and crates it touches.
2. **Design.** If it crosses crates or repos, changes a kit interface or the wire, touches security, the store or
   the catalogue, or deletes behaviour: run the `architect` subagent to write an ADR, show the owner, and wait for
   approval. Small single-area changes skip this; write a 5-line brief instead (goal, files, test, proof, out of scope).
3. **Build.** One `worker` per task (two or three at most in parallel, never two on the same files or branch). Each
   uses `ws task new <repo> <slug>`. A kit change and its EffectCraft half go in the same task.
4. **Verify.** After the push, `ci-triage` reads the run at the exact head SHA. A failure goes back to the same
   worker and worktree. Flakes are not retried into green: a known flake needs a QUARANTINE.md row with an expiry.
5. **Review.** `reviewer` on the exact tree that will land (base..head). Risky changes (render, cache, sandbox,
   security, store) also get an independent GPT-6.2 Sol review through T3 delegate_task. "Changes needed" goes
   back to the worker; any change to the head needs a delta review.
6. **Land.** Run `/land <repo> <branch>`.
7. **Prove.** If the change is visible in the app, record the in-app proof (or "proof owed" with the steps) in STATUS.md.
8. **Clean up.** `ws task done <repo> <slug>` once landed. Run `/retro` for anything that went wrong.

Report to the owner: what landed (repo, SHA), what CI run proves it, what review approved it, what is proven in the
app, and what is still owed. Never say "green" without the run id at that SHA.
