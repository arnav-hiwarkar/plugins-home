# P1-PALETTE: command palette (FX Console / KBar class). Waits for I1e and N-CATe. Lane Render (archbox).
PATH  new crate `ec/plugins/palette` (`--template panel`, api 3, `document.write`). BASE ec `plugins` after N-CATe lands.
KIT   `DocRead::Catalogue { kinds: Effect | Command | Preset }` (needs no permission), `command_on("open", ..)` bound to a default shortcut (`Trigger::Shortcut`), panel text field and list from `craft_plugin_ui` with keyboard (U9), `motion::apply_effect` on `Invoke.selected` as one edit, `host::command(id, {})` for a command item (the app's `AccessTable` decides; a refusal is shown, never retried).
DO    Fuzzy match on name and category, owner shown for plugin items, Enter runs the top item, recent items first (plugin data).
TEST  kit test host + `FakeDoc` with `catalogue` filled: `the_palette_finds_an_effect_by_a_fuzzy_name_and_applies_it_in_one_undo_step`, `a_refused_command_shows_the_apps_reason`, `recent_items_come_first`.
PROOF in app: the palette lists built-in and plugin effects once each and applies one to the selected layers from its shortcut.
DEPS  N-CATe (plugin items and presets in the catalogue), I1e (shortcut and selection `Invoke`).
