# run-1129: rules for every coder

Read `RULES.md` in the home repo first (`~/Projects/plugins/RULES.md`), including its last section. Work in poteto
mode: short replies, simple code, no filler. Where poteto mode asks for more verification than the gate below, the
gate wins. You are a coder: do the work yourself and start no subagents.

## Workspace
- Home repo `~/Projects/plugins` (same path on the Mac and archbox). Code repos are clones inside it: `craft-extensions`
  (the kit, `cx`), `effectcraft` (`ec`), `craft-launcher`. Remote `origin` is Forgejo, `github` is GitHub. Never push
  to `upstream` or anything under `storytold`.
- Before you start: `git -C ~/Projects/plugins pull --ff-only origin main`, then `git fetch origin` in each code repo
  you touch.
- Branch `run/<unit>` from `origin/plugins`, in its own worktree: `git -C ~/Projects/plugins/<repo> worktree add
  ~/Projects/plugins/wt/<unit>[-<repo>] -b run/<unit> origin/plugins`. Never commit on `plugins` or `main`. The
  orchestrator is the only writer there and does every merge.
- Target dir: `export CARGO_TARGET_DIR=~/Projects/plugins/wt/.target/<lane>-<repo>` (your brief names the lane). **One target
  dir per worktree** (owner rule). For the next unit of a lane, switch branches inside the same worktree (`git switch -c run/<next> <base>`) so the target stays warm and is rebuilt correctly. Never point two worktrees at one target dir: a gate there can report the other worktree's build (Kit-2, 14:30).
- **Every cargo command goes through `~/Projects/plugins/wt/bin/cslot`**, for example `cslot cargo check -p <crate>
  --all-targets`. It holds the machine's build cap and sets jobs and test threads. Never run bare `cargo`.
- A command that runs over 15 minutes is wrong: stop it. No sleep or pgrep loops. No whole-workspace commands, release
  builds, app launches, benches or CI.

## The gate (run on every crate you touched)
```
cslot cargo check -p <crate> --all-targets
cslot cargo clippy -p <crate> --all-targets -- -D warnings
cslot cargo fmt --all --check
cslot cargo nextest run -p <crate> <filter>     # the unit's named tests and the tests of the files you touched
```
If a targeted test still fails after two real attempts, stop: push what you have to `wip/<unit>` and say so in your
report. Never land or report a WIP state as done.

## Code
- Read the unit's doc section and the code it names before writing. Line numbers drift; find the code again by name.
- Model the data first: name the type or state machine the change turns on. Prefer enums to bools and nested Options.
  Make wrong states unrepresentable, and validate at the boundary only.
- Simplest thing that works; delete before adding. No speculative options, traits with one impl, builder layers or
  feature flags. No new crate unless the unit names one. No new dependency unless needed, and then at the version the
  workspace already uses.
- No comments except `// SAFETY:` and doc comments on public SDK items. No TODOs.
- Non-test code never panics: no unwrap, expect, fallible indexing, `todo!` or `unreachable!`. Use `?` with the crate's
  existing error type. `unsafe` only where needed, each block with `// SAFETY:`.
- Fix lints; never `#[allow]`. Run cargo fmt.
- If you change a signature, grep every call site in the kit, EffectCraft, `effectcraft/plugins` and the launcher, and
  fix them all in the same commit (or name the ones in another repo in your report).
- Don't invent APIs: read the trait or function before calling it. Follow the file's existing names and patterns.
  Don't reformat, rename or "improve" code outside the unit.
- Scale rule: anything not specific to EffectCraft goes in the kit. Core kit types carry no comp or motion ids. No
  process statics; adapter state lives in a value the app holds. The EffectCraft adapter holds only wiring.
- Tests: write the unit's named tests, through the public surface, checking relations, not timings or sleeps. A bug fix
  adds a test that fails without it. Never delete, ignore or weaken a test.
- To build EffectCraft against an unlanded kit branch, use a local `--config 'patch...'` override. Never commit it.
- Our own words for feature names (clean room: never read GPL code or another product's SDK). Plugins get no network.
- Rust only. No Python, shell or JavaScript added to any repo.
- Touch only the files your brief says you own. If you need a line in a file you do not own, say so in your report.

## Commits and report
- Small commits, one step each, plain-words message ending `[skip ci]`, with a truthful `Co-Authored-By:` line naming
  the model you run on.
- Push `run/<unit>` to `origin` (Forgejo) when the gate passes: `git push -u origin run/<unit>`.
- Report in 8 lines or fewer: branch and head sha, what changed, files, gate results (the commands and pass/fail),
  what is left, anything you guessed.

## Throughput (owner, ~13:30)
- Gates run with no fail-fast: `nextest --no-fail-fast`, or `wt/bin/gate`, which does it. `cslot` adds sccache and may hold your build while a landing gate runs. Keep writing code while it waits.
- After the API 3 break, branch new work from `run/integ` (kit or EffectCraft), not from another coder's branch.
- Units are about an hour each. Split a big unit into steps that each gate and push.
- Send one 2-line report per push (branch and head, then the gate result), and nothing in between.
- `cslot` builds with `CARGO_INCREMENTAL=0` (from ~16:45). Incremental caches filled the Mac disk twice. sccache caches the crates instead, so only a crate you changed recompiles.
