# UI-SPLIT: `effectcraft-ui-egui` into leaf crates

**Goal.** Editing a panel recompiles less than today, and CI tests ui-egui in parallel jobs. ORCH-SYSTEM §5 puts a ui-egui unit's gate at 35 to 45 min. Behaviour does not change: only files move.

**Facts (ec `plugins` 7b7776ea4).** `crates/ui-egui/src` has 163 files, 5.7 MB of source and 1,714 tests. The largest parts:
- `i18n.rs` 625 KB, `i18n/ui.rs` 640 KB and `i18n/effects.rs` 161 KB: string tables, edited rarely;
- `frames.rs` 118 KB plus `frames/tests.rs` 191 KB. They have no `crate::` imports, only engine, gpu and rayon;
- `panels/timeline*` about 350 KB; `panels/viewer*` about 280 KB.

Almost everything else reaches `EffectcraftApp` (`crate::`), which is why panels cannot move first.

**Target crates (this design).**

| Crate | Takes | Why first |
|---|---|---|
| `effectcraft-ui-i18n` | `i18n/ui.rs`, `i18n/effects.rs` and the lookup in `i18n.rs` | 1.4 MB of tables compile once and are cached. The `i18n.rs` tests that read menus or panels stay in ui-egui as integration tests. |
| `effectcraft-ui-frames` | `frames.rs`, `frames/tests.rs` | Already a leaf. Its 190 KB of tests leave the ui-egui test binary. |
| `effectcraft-ui-kit` | `theme`, `icons`, `widgets`, `num_math`, `pointer_wrap`, `framework`, `a11y`, the automation id registry | The widget layer panels use. `widgets.rs` reaches only these modules (`crate::{num_math, a11y, i18n, pointer_wrap, framework, automation}`). |

ui-egui keeps the app, dock, menus, header and panels. It re-exports the moved modules (`pub use effectcraft_ui_kit::{theme, widgets, icons};`), so every `crate::widgets::…` path keeps compiling. Removing those shims is a later quick win.

**Later, a second design, not this run.** Panels move into `ui-panels-*` crates behind a `PanelCx` trait that stands in for `EffectcraftApp`. That is an L seam change; do it only if the first three crates are not enough.

**Steps (M each, `git mv` first so history follows).**
1. ui-i18n. Check that nothing in the moved tables names `crate::`. Gate: ui-i18n plus check, clippy and nextest `i18n` on ui-egui.
2. ui-frames, after REG 5c (which edits `frames.rs:615,1516`). Gate: ui-frames, with check on ui-egui.
3. ui-kit, after S-ECADAPT 4c (`dock.rs` uses `widgets`/`theme`). If `framework` or `automation` reach the app state, they stay in ui-egui, and the split is recorded in this page. Gate: ui-kit, ui-egui.
4. Measure and wire CI:
   - Record before and after: `cslot cargo build -p effectcraft-ui-egui --tests` after touching `panels/timeline.rs`, then after touching `widgets.rs`. The numbers go in this page.
   - The U-CI owner adds one nextest job per new crate.

**Rules.** No code edits beyond paths, `pub(crate)` → `pub` where a moved item is used across the new boundary, and `Cargo.toml` lines. New crates use the workspace's dependency versions. Each step runs `xtask ci --affected` locally on the moved crates only.

**Ownership.** Every in-flight ui-egui unit conflicts with a move, so each step owns only the files it moves plus `ui-egui/src/lib.rs` `mod` lines and `Cargo.toml`. The planner schedules a step only when no in-flight unit owns those files.
