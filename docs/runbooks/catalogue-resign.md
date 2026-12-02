# Runbook: re-sign the catalogue (owner only, on archbox)

The signed index (`craft-plugins/dist/index.json`) expires 30 days after signing. When it expires, browsing and
installing plugins fail in every app. Re-sign at least every 21 days. Current: serial 3, expires
2026-12-28 05:34:59Z, so re-sign by **2026-12-21**. `ws status` and the session brief count the days.

Agents never run these steps: the key (`~/.config/craft/catalogue.key`) is the owner's, and the guard hook denies
`catalogue resign`, `catalogue sign` and `store index build`. Never publish with `store index build`: it writes the
unix time as the serial and permanently raises the serial floor every app accepts.

This corrects three errors in `MAINTAINERS.md`: the branch is `wip/catalogue-tool`, the Forgejo remote is `origin`,
and apps hold one key slot, not two.

1. `git -C craft-extensions fetch origin && git -C craft-extensions worktree add --detach ../wt/catalogue-tool origin/wip/catalogue-tool`
2. In `wt/catalogue-tool`: `cargo build --release --locked -p craft-ext-cli -j 3`
3. In `craft-plugins`, on a clean `main` equal to `github/main`:
   `craft-ext catalogue resign --repo . --key ~/.config/craft/catalogue.key --offline`
   It builds, signs and verifies. On any failure it restores `dist`, exits non-zero, and nothing is committed.
4. `craft-ext catalogue verify --repo . --after-serial 3` prints the next serial and about 30.0 days.
5. `git add dist && git commit -m "Publish catalogue serial 4"`, then push to `origin` and `github`. Check
   `git remote -v` first. GitHub `main` is what apps read.
6. In EffectCraft and the launcher on `plugins`, refresh the catalogue and check the new serial shows.

Closing gate: the new serial; `expires` = signing time + 30 days; `verify --after-serial <old>` passes; a refresh
succeeds in EffectCraft and the launcher. Then remove the `wt/catalogue-tool` worktree and update STATUS.md.

## After the re-sign (agent work, owner-approved)

- Port `catalogue verify` (keyless) and `resign` into the kit's `crates/cli`; make `store index build` refuse an
  output inside a `craft-plugins` checkout.
- A scheduled daily job in `craft-plugins` that verifies the signature keylessly and fails under 10 days left.
- Make the expiry a reviewed `--days` parameter (at most 90) before promising a longer window.
- Fix `MAINTAINERS.md`; decide on a second trusted key; delist or replace `film-looks` (schema 2 manifest, all-zero
  commits, unresolvable `requires`).
