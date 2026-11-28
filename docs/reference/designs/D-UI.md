# D-UI: plugin UI that any author can build, fast and correct in EffectCraft

Designer: D-UI, 2026-11-28. Read-only study of cx `kit` (worktree `wt/cx-runtime`, `a094990`), ec `kit`
(`seed/ec`, `5b4ce23ce`), cx `origin/kit-caps2`, and the stopped ui2 branches in `pluginkit/craft-libs`
(`pk/libs-ui2-reply` `50154f682`, `pk/libs-ui2-surfaces` `454ecc1f4`). Nothing was built or run. Line numbers
are on those revisions. Each claim below was read in code unless it is marked "unverified".

Scope split with D-ARCH: D-ARCH owns moving the panel job queue, lanes and lifecycle out of EffectCraft
(`panels.rs`, `manage.rs`). This design does not repeat that move. It states the UI contract the move must
keep (section 2.9) and designs everything else in the plugin UI.

## 0. The short answer

The kit's widget set is already broad: about 35 widget kinds, virtual lists, trees, tables, canvases,
menus, drag and drop, frame previews, pen tools and overlays. Idle cost is already 0 calls. What stops
authors from building any UI they want, and what makes some UI wrong, is a short list of root causes:

1. Each value widget guesses whether a reply is stale. That causes three known bugs. The host knows the
   answer exactly. The fix exists, finished, on the craft-libs ui2-reply branch. Port it.
2. Plugin text inside panels, forms and overlays is never localised. Contributions are.
3. A panel learns app state only when it changes, so it opens blank.
4. Widgets have no common "disabled" scope, no stable id when their label changes, no semantic tone, and
   no forward compatibility. A newer plugin fails to load in an older app.
5. A canvas sends every hover move as a plugin call, even when the plugin ignores hover.
6. The manager shows the five defects listed in NEXT.md section 4. Each one has a one-place cause.
7. The overlay context is built at scale 1, so overlay handles drift at reduced preview resolution.
8. Author panel tests bypass the host's scheduling (`Retained`). Authors test a different machine from the
   one users run.

Direction: **keep the pull model and the wire. Delete the per-widget guesses. Add a few small,
additive wire fields. Put localisation and initial state in the host so plugins write no code for them.
Fix the manager in place. Drop the framework painter for now.**

## 1. Findings

### F1. Stale-reply guessing in every value widget (root of three bugs)
- Text field: `plugin-ui/src/controls.rs:133-150` keeps `(sent_over, local)` in egui temp data. It shows
  the local text only while the plugin's value equals the value it was typed over.
- List sort: `plugin-ui/src/list.rs:29-30,201-209` keeps `told/sent`.
- Curve and gradient: `controls.rs:308-332` keep a `pending` copy.
- Effects: the sort arrow sticks after the plugin refuses a sort; a slow reply overwrites newer typing; a
  slider jumps back during a slow call. (These are the PROGRAM-UI2 bugs; the code paths are unchanged in cx.)
- The host already knows the truth. `Retained` (`plugin-host/src/panel.rs:20-43`) holds every queued
  event and starts each call (`start`, `:296-345`). It does not expose "is this id still unanswered".
- **The fix is finished and unlanded.** craft-libs `pk/libs-ui2-reply` has 5 commits, +503/-132, on the
  same crate paths (`plugin-host/src/panel.rs`, `plugin-sdk/src/wire.rs`, `plugin-ui/src/*`):
  `a48605485` reply rule, `1059abe2c` row keys, `8fde3e8d0` list views, `75141d577` forward compatibility,
  `50154f682` docs and probe. The cx crates are that code moved, so the commits port almost as they are.

Candidates:
- (a) Keep the per-widget guesses and fix each bug. That means three heuristics, and the next widget adds
  a fourth.
- (b) **One rule. `Retained::unanswered(id)` is true while an event of `id` is queued or rides the call
  in flight. The painter shows its own last-sent value exactly then.** That is one helper for every
  value widget.
- (c) Version every widget value on the wire (CRDT-like). That is a wire change and heavy.

Pick (b). It needs no wire change, it deletes code, and it is already written and tested.

### F2. Row identity is positional
- `wire.rs:2303` `Item` has no key. `panel.rs:112-119` `moved_row` re-targets a queued row action by
  value equality. Two equal rows drop the action.
- `pk/libs-ui2-reply` `1059abe2c` adds `Item.key: Option<String>` and matches by key first. Port it.

### F3. A newer plugin fails to load in an older app
- `wire.rs:2061` `Widget` and the spec enums (`PanelPlace :1382`, `PanelSize :1393`, `Context :1417`,
  `TextStyle`, `Gap`, `Axis`, `ColumnWidth`) have no `#[serde(other)]`. One new widget kind makes the whole
  reply, or `Describe`, fail to parse.
- `75141d577` adds `Widget::Unknown`, which draws "This part needs a newer version of the app", and a
  default for each spec enum. Port it. Every later wire addition in this design depends on it.

### F4. Plugin text in panels, forms and overlays is never localised
- Only contributions are localised: `Contributions::localise` (`wire.rs:138-162`), called once at load
  (`plugin-host/src/locale.rs:22-44`, `plugin.rs:276`). The string tables are read there and then thrown
  away.
- The painter's `Host::tr` (`plugin-ui/src/lib.rs:62`) is the app's dictionary. It serves host chrome
  ("Rename", "Drop target"), not plugin text.
- Forms draw `param.name` raw (`plugin-ui/src/form.rs:22`), so `"@glow.amount"` shows literally
  (capabilities study, bug 5).
- No plugin can read the locale. `host.rs` has no `locale()`.

Candidates:
- (a) The guest translates: ship tables to the guest, add `tr()` in the SDK. That needs a host call or
  bundle reads per plugin, and duplicates the host's fallback chain.
- (b) **The host translates any `"@key"` string field in a reply (widget tree, menu, form, overlay text,
  notice, veto reason) with the plugin's tables, at the one place a reply is decoded.** Arguments ride
  after `\u{1f}`.
- (c) Translate in each painter. Every painter would need the plugin's tables.

Pick (b). Plugins write `"@key"` as they already do for contributions. There is one walk per reply, in
one place, and widget ids stay stable because the id is hashed from the untranslated `"@key"`. Data-safety
rule: a string is replaced only when the whole string is `@key[\u{1f}args]` **and** the key exists in a
table. A user's text such as `"@ash"` in a list cell is never changed.

### F5. A panel opens without the app state it asked for
- `Retained::notify` (`panel.rs:262-265`) drops an app event unless the panel is already subscribed.
  The subscription is known only after the first reply (`finish`, `:391`). So the first draw never sees
  the current selection, comp or time.
- Effect: Tracker says "select a layer" while one is selected. Cookbook Follow shows 0 layers
  (capabilities study 6.1 item 9).

Candidates:
- (a) Send the full app state in every `UiInput`. Simple to read, but it costs bytes on every call and is
  a wire change.
- (b) **When a reply subscribes to a topic it was not subscribed to, the host queues the current state
  of that topic as an event. That makes one extra call, at most once per topic per panel open.**
- (c) The plugin asks with a host command. That is boilerplate in every plugin.

Pick (b). It needs no wire change, and old plugins get the fix too.

### F6. Widget gaps that block common panels
- **No disable for most widgets.** Only `button_enabled` and `icon_button_enabled` exist (`ui.rs:151,442`).
  Sliders, checkboxes, popups, text and lists cannot be greyed out. The variant-per-flag style does not
  scale.
- **Ids come from label text.** `id(text)` (`ui.rs:86-91`, used by every widget, e.g. `:152`). `keyed`
  (`:246`) changes only the scope, so the text is still hashed. A label that changes in the same call
  that carries its click loses the click. Example: "Render frame 12" when a Time event and the click are
  coalesced. Translated labels with arguments have the same problem.
- **No semantic tone.** There is no notice, no primary or danger button, no link. Authors fake them with
  `Paint::Rgba`, which ignores the theme.
- **Missing: a busy spinner, end-aligned rows (a right-aligned "OK"), and canvas descriptions for screen
  readers** (the canvas is announced as "Plug-in drawing", `panel.rs:388`). There is also no way to
  announce "Analysis done" to a screen reader.
- **Present and adequate:** lists, trees, tables, sort, rename, reorder, canvases with pointer, keys,
  context and double click, images, tabs, scroll, split, menus, context menus, tooltips (attached to the
  previous widget, `panel.rs:233-236`), progress, drag and drop (files, items, data), curve, gradient,
  colour, frame preview, forms, panel menu, timers and the five app topics. These are not redesigned.

### F7. Canvas hover drives a plugin call per mouse move
- The painter always uses `Sense::click_and_drag()` and emits a `Hover` pointer on every
  `PointerMoved` over the canvas (`plugin-ui/src/panel.rs:385-397,507`). Each hover then triggers a full
  call: tree rebuild, JSON both ways, and a repaint.
- `Retained::push` coalesces hover during a call (`panel.rs:46-60`), but an idle panel still gets one
  call per frame while the mouse moves.
- For a 5,000-shape node graph that is roughly 300 KB of JSON per frame. (This is an estimate from the
  shape size and is unmeasured.)

Candidates:
- (a) Throttle hover in the host. That still sends calls, and the plugin gets lag.
- (b) **Hover is opt-in per canvas (`canvas.hover()` inside the draw closure). The wire field defaults to
  `true`, so old plugins behave as today.** Down, drag, up, context, keys and scroll are always sent.
- (c) Diff the shapes. This is a bigger change (see F9).

Pick (b). It is one bool and removes the calls at the source.

### F8. Frame cost: what is retained, called and redrawn
Read from code. The bench numbers are in `reports/ui2-baseline.md` and were taken at load 30, so they are
not trusted.
- **Idle: 0 calls.** Test `a_drawn_panel_is_not_called_again_until_something_happens` (`panel.rs`) covers
  it. Keep that test as a gate.
- **Retained per surface:** the last tree, queued events with their gesture ids, views, timers, topics and
  menu ids. The painter redraws the retained tree every egui frame (immediate mode). That is O(widgets),
  with lists windowed to at most 1,024 items (`wire.rs` `MAX_LIST_ITEMS`).
- **`Retained::push` walks the whole tree** for menu ids on every push that carries events
  (`panel.rs:241-246`) and clones `menus` (`:247`). For a big tree with hover events that is a tree walk
  per frame. The fix is to compute menu ids once in `finish`, when the tree changes.
- **EffectCraft `Panels::show` blocks the frame** for at most `WAIT` = 4 ms in total
  (`ec crates/plugin/src/panels.rs:20,700-740`). That lets a fast reply draw in the same frame. The
  budget is shared across surfaces (`spent`, `:821`). This is right; keep it.
- **`Panels::frame` builds `Seen` every frame** (`panels.rs:637-643`, `916-933`). It allocates the
  selection vectors even when no slot exists. That is small. Skip it when there are no slots.
- **Custom Effect Controls rows** (`rows.rs:742-765`) go through the same `show` path per row. Their
  height is cached per uid (`:763`). The `plugin_param` global lock per row per frame belongs to D-ARCH
  and NEXT 1.12.

### F9. Subtree diffing: not yet justified
The pull model rebuilds the whole tree per call. Wire diffing or memo subtrees would cut bytes for huge,
mostly static panels. Owner rule: optimise only what the bench shows. A bench case comes first (unit U0).
A memo unit (U13) is designed and runs only if the bench relation fails.

### F10. Keyboard focus and accessibility
- Docked panels get typed text only when `app.ui.focused == kind` (`ec plugin_view.rs:312`). Chords come
  from `menus/shortcuts.rs:353-380` through `key_target` (`plugin_view.rs:322-336`).
- Floating panels: `DockArea` reports `pressed`, `picked` and `focused` for floating windows too
  (`dock_ui.rs:429,443-448`), and `plugin_panel_keys` runs for native windows (`:766-768`). So keys
  **probably** work. This is unverified: no test covers a floating plugin panel, Tab into or out of a
  panel, or Escape from a plugin form.
- The manager's consent window has no Escape and no initial focus (`ext-manager/src/ui.rs:321`, adapter
  study 3.7).
- Plugin widgets get automation ids through `Host::register` (`plugin-ui/src/panel.rs:101-104` ->
  `plugin_view.rs:750`). Roles and labels exist for controls and lists.

### F11. Theming
- `Theme` (`plugin-ui/src/lib.rs:20-34`) maps 11 colour tokens. EffectCraft fills it from `Tokens`
  (`plugin_view.rs:613-629`). Good.
- Font sizes and spacing are literals in the painter (`panel.rs:128-139`: 12, 15, 10.5, 13). They ignore
  the app's type scale, so a plugin panel looks unlike the native panels at other UI scales.
- Fix: add `Theme.text: [f32; 4]` sizes (body, small, heading, title), filled from `Tokens`. No spacing
  tokens until a mismatch is shown.

### F12. Error display
- A failed call keeps the last tree and sets `error` (`panel.rs:384-389`). EffectCraft draws "The plug-in
  panel failed: …" above it (`plugin_view.rs:366-369`). The next event calls again. This is adequate. No
  unit; the semantic `Notice` (U3) is reused for the banner.

### F13. The ui2 programme: keep or drop
| ui2 unit | Verdict | Why |
|---|---|---|
| ui2-reply | **Keep, port to cx** (U1) | Finished, small, fixes three bugs, adds row keys and forward compatibility. |
| ui2-surfaces | **Keep the goal, hand it to D-ARCH** | D-ARCH owns the scheduler move. The WIP (`454ecc1f4` / ec `2ba7c0245`) is a reference only. It sits on old craft-libs and old EC, so it is rebuilt on cx, not rebased. Section 2.9 gives the UI contract it must keep. |
| ui2-framework | **Drop for now** | No framework app hosts plugins. EffectCraft is egui. The branch never compiled at `upstream/next` and tracks a crate set with 1,000+ commits in 10 days. Reopen when a framework app is scheduled to host plugins. |
| ui2-host-trees (forms and manager as widget trees) | **Drop** | Its value was "the framework painter gets forms free". Without that painter, the in-place fixes (U2, U5) are cheaper. |
| ui2-places | **Keep, small** (U11) | A pure function that a second app needs. It is also where the "From plug-in X" marking rule lives once. |
| ui2-semantic | **Keep, merged into U3** | Notice, button style and tone. |

### F14. Manager defects (NEXT.md section 4), each with one cause
| Defect | Cause (cx `crates/ext-manager/src/ui.rs`) | Fix |
|---|---|---|
| Installed details have no Turn on | `Scope::App { .. } => {}` draws nothing (`:276`). EffectCraft always opens with `Scope::App` (`ec plugin_store.rs:36`). | Draw one Turn on/off toggle for the single app. |
| "document.read:" with an empty reason | `format!("{}: {}", p.id, p.reason)` (`:267`, `:330`) | Fall back to `Permission::summary()`, which already exists (`plugin-sdk/src/manifest.rs:119`). |
| "Permissions shown before install" on every card | `permissions_known == false` for every catalogue row (`:262`). The index has no permissions. | Hide the line. Show permissions once they are known (at download or consent). |
| Uneven Discover cards | `ui.group` sizes to its content (`card()`, `:187`) | Fixed-width grid columns: `set_min_width(column_width)`. |
| Tier and version as plain coloured text | `badge()` (`:81-84`) | Icon plus text, never colour alone. |
| (extra) Catalogue age not shown | none | One weak line: "Catalogue from {date}". |

### F15. Overlay context at scale 1
- `ec crates/plugin/src/viewer.rs:70-84` builds `RenderCx` with `scale: 1.0, offset: [0;2]` and a
  `Grid` at scale 1. The render uses the real preview scale. At reduced preview resolution the handles
  drift away from what is drawn.

### F16. Param supervision and value-to-text: EffectCraft side
The kit side is on cx `kit-caps2`, with 5 blockers listed in NEXT.md. Its API:
- calls `Call::ParamChanged`, `FormatValue`, `ParseValue`;
- `ParamChange { Set, Show, Hide, Enable, Disable, Range }`;
- host methods `Plugin::param_changed`, `format_value` and `parse_value` (`kit-caps2 plugin-host/src/plugin.rs:363-412`).

These are synchronous with an interactive deadline. EffectCraft calls none of them. The two risks:
- calling `format_value` on the UI thread per row per frame blocks frames;
- applying `Set` outside the user's undo step splits undo.

Design in section 2.7.

### F17. Headless panel tests for authors
- `TestPlugin::panel` -> `PanelTest` (`plugin-host/src/testing.rs:620-632,942-1040`) offers click by label,
  `send`, `app_event`, `timer`, `press`, and panel menus.
- Each helper calls the plugin directly (`call`, `:951-956`). There is no `Retained`, so coalescing,
  gestures, timers by time, and the initial-state rule (F5) are untested from an author's side.
- Missing helpers: type into a text field by key or hint, select or activate list rows, drive a canvas
  pointer, pick from a widget menu, drop files.
- There is no way to paint a plugin's tree headless with the real painter. It exists only inside the
  kit's own tests (`plugin-ui` `conformance` feature, kittest).

### F18. What should move from EffectCraft into the kit for UI (beyond D-ARCH's scheduler move)
| EffectCraft code | Lines | To | Why |
|---|---|---|---|
| `plugin_view.rs` `Images` (texture cache by plugin/key/generation, `:59-145`) | ~90 | `craft-plugin-ui::Images` | It is pure egui plus the kit's image store, so every egui app needs it. |
| `plugin_view.rs` `typed()` and the "keys only to the focused panel" rule (`:511-516`, `:312`) | ~20 | `craft-plugin-ui::typed_text(ctx)` | Every app needs the same rule. |
| `float_size`, `row_width` (`:393-399`, `:605-611`) | ~20 | `craft-plugin-ui::sizes(PanelSize)` | One table of panel sizes. |
| `plugin_store.rs` `Manager::{start, advance, spawn}` (job thread, generation poll) | ~120 | `craft_ext_manager::egui::Runner` | The launcher has the same loop. |
| Menu placement rules (`menus/invoke.rs` plugin section) | — | `craft_plugin_host::ui::places` (U11) | It is pure, and a second app needs it. |
| Supervision and format cache (new, U10) | — | `craft_plugin_host::params::Supervisor` | It is generic. EffectCraft keeps only "apply Set inside my edit". |
What stays in EffectCraft: `AppHost` (automation registry, app curve, gradient and colour editors, frame
preview jobs), `theme(&Tokens)`, dock wiring, the effect-controls row placement, and `Target::set`.

## 2. Target design

### 2.1 Shape (unchanged where it works)
```
plugin  ── craft-plugin (SDK + wire)       pull model: Panel::ui(&mut Ui) per call; additive fields only
host    ── craft-plugin-host
             Retained       per surface: tree, queued events, unanswered ids, new topics, timers, views
             localise       one walk over every decoded reply, using the plugin's tables
             testing        PanelTest drives a real Retained
painter ── craft-plugin-ui (egui)
             shown()        one value helper per widget: local value while unanswered
             Theme          colours + text sizes from app tokens
             Images, typed_text, sizes
app     ── EffectCraft adapter: Host impl (automation, app editors), dock, rows, Target::set
```

### 2.2 The reply rule (U1, port)
State machine per widget id inside `Retained`:
`Answered -(push event)-> Queued -(start)-> InFlight -(finish, no newer event)-> Answered`.
A newer event during `InFlight` moves it back to `Queued`. `finish(Err)` and `abandon` answer it too.
```rust
impl Retained {
    pub fn unanswered(&self, id: u64) -> bool;
}
pub trait Host {
    fn unanswered(&self, _id: u64) -> bool { false }
}
```
EffectCraft's `AppHost` answers `unanswered` from `Panels::unanswered(&Owner, id)`, one line through the
slot. The painter keeps the last value it sent per id and shows it while `host.unanswered(id)`.

### 2.3 Localisation (U2)
Data: `Words` is the plugin's tables in fallback order (locale, then language, then `en`). It is kept in
`Plugin` instead of being dropped after load.
```rust
pub struct Words { tables: Vec<BTreeMap<String, String>> }
impl Words {
    pub fn get(&self, key: &str) -> Option<&str>;
    pub fn text(&self, marked: &str) -> Option<String>;
}
impl PanelReply { pub fn localise(&mut self, words: &Words); }
impl ControlsReply { pub fn localise(&mut self, words: &Words); }
impl Form { pub fn localise(&mut self, words: &Words); }
impl Overlay { pub fn localise(&mut self, words: &Words); }
pub fn tr(key: &str, args: &[&dyn std::fmt::Display]) -> String;
pub mod host { pub fn locale() -> String; }
```
- `Words::text` resolves `@key[\u{1f}a\u{1f}b]`. It replaces `{0}`, `{1}` in the table text. It returns
  `None` for anything that is not a known key, and then the field stays as it is.
- `Words` lives in `craft-plugin` (wire). That keeps the walk next to the types it walks, and the test
  harness and every host share it.
- The fields walked are every user-facing string field: label text, spans, button and checkbox text,
  slider text, options, hints, group and collapsing titles, tab names, column titles, menu items,
  tooltips, progress text, `Name`, notice text, item cells, form param names and options, the form
  title, overlay mark text, and the hook veto reason.
- Not walked: `TextEdit` and `TextArea` values, which are user data.
- Applied in `Plugin::call` right after decoding `Panel`, `Controls`, `Overlay` and `Tool` replies. It
  is also applied to `Form` in `serve.rs` before `Host::form`.
- Widget ids are hashed by the SDK from the marked string, so they do not change when the language does.
- Locale change: the app calls `set_locale` and reloads plugins, as today. Keeping panel state across a
  language switch is not worth a second contributions cache. See section 4, decision 1.

### 2.4 Initial state (U4)
```rust
impl Retained {
    pub fn take_new_topics(&mut self) -> Vec<Topic>;
}
```
`finish` records `topics - previous topics`. The surface owner (EffectCraft `Panels`, later D-ARCH's
`Surfaces`) calls `take_new_topics()` after each `finish`. For each topic it calls
`retained.notify(&state.event(topic))` from the current `Seen`, and `Edit` is skipped. `Seen` gets:
```rust
impl Seen { fn event(&self, topic: Topic) -> Option<AppEvent> }
```

### 2.5 Widget additions (U3), all `serde(default)` and additive behind `Widget::Unknown`
```rust
pub enum Widget {
    // existing variants unchanged except the fields marked new
    Button { id: u64, text: String, enabled: bool, #[serde(default)] style: ButtonStyle },
    Row { children: Vec<Widget>, #[serde(default)] align: Align },
    Canvas { id: u64, size: [f32; 2], shapes: Vec<Shape>,
             #[serde(default = "yes")] hover: bool, #[serde(default)] name: Option<String> },
    Enabled { enabled: bool, children: Vec<Widget> },
    Notice { tone: Tone, text: String },
    Link { id: u64, text: String, url: String },
    Spinner { text: String },
    #[serde(other)] Unknown,
}
#[derive(Default)] pub enum ButtonStyle { #[default] Normal, Primary, Danger }
#[derive(Default)] pub enum Align { #[default] Start, End }
pub enum Tone { Neutral, Good, Warn, Bad }
pub struct PanelReply { /* ... */ #[serde(default, skip_serializing_if = "Option::is_none")] pub announce: Option<String> }

impl<'a> Ui<'a> {
    pub fn enabled(&mut self, enabled: bool, build: impl FnOnce(&mut Ui<'a>));
    pub fn next_id(&mut self, key: &str);
    pub fn button_styled(&mut self, text: &str, style: ButtonStyle) -> bool;
    pub fn notice(&mut self, tone: Tone, text: &str);
    pub fn link(&mut self, text: &str, url: &str);
    pub fn spinner(&mut self, text: &str);
    pub fn row_end(&mut self, build: impl FnOnce(&mut Ui<'a>));
    pub fn announce(&mut self, text: &str);
}
impl Canvas {
    pub fn hover(&mut self);
    pub fn describe(&mut self, text: &str);
}
```
Rules:
- An event from a widget inside `Enabled { enabled: false }` is dropped by the SDK. The painter greys
  the widget, but a stale event must still not act. This mirrors `button_enabled` (`ui.rs:154`).
- `next_id(key)` sets the id of the next widget only. `Ui` gets `next: Option<u64>`, and `id()` takes it.
- `Link` opens only `https://` URLs. The SDK refuses anything else at build time and turns it into a
  label. The painter asks the host to open it (`Host::open_url`, default no-op). EffectCraft maps it to
  `Event::OpenUrl`.
- `announce` reaches the app as `Retained::take_announcement()`. EffectCraft writes it to the status line
  and an AccessKit live region (`egui::output` `WidgetInfo`, unverified API, take the closest).
- The painter maps `Tone` to `Theme { good, warn, error, weak }` and `ButtonStyle::Primary` to an accent
  fill. Colour is never the only signal: a notice gets an icon glyph, and danger gets the theme's danger
  text.
- `Retained` computes menu ids once in `finish` (F8) as part of this unit, because it touches the same
  walk.

Author example: a settings panel using the new parts.
```rust
use craft_plugin::{ButtonStyle, Panel, Tone, Ui, tr};

#[derive(Default)]
struct Export { name: String, scale: f64, busy: bool, done: Option<String> }

impl Panel for Export {
    fn ui(&mut self, ui: &mut Ui) {
        ui.heading("@export.title");
        ui.enabled(!self.busy, |ui| {
            ui.text_edit("name", &mut self.name, "@export.name_hint");
            ui.slider("@export.scale", &mut self.scale, 0.25..=4.0);
        });
        if self.name.is_empty() {
            ui.notice(Tone::Warn, "@export.need_name");
        }
        if let Some(path) = &self.done {
            ui.notice(Tone::Good, &tr("export.saved", &[path]));
        }
        if self.busy {
            ui.spinner("@export.working");
        }
        ui.row_end(|ui| {
            ui.next_id("export");
            if ui.button_styled(&tr("export.go", &[&self.scale]), ButtonStyle::Primary) && !self.name.is_empty() {
                self.busy = true;
                ui.announce("@export.started");
            }
        });
        ui.link("@export.help", "https://example.org/export-help");
    }
}
```

### 2.6 Theme sizes and kit-side egui helpers (U7)
```rust
pub struct Theme { /* existing colours */ pub sizes: TextSizes }
pub struct TextSizes { pub body: f32, pub small: f32, pub heading: f32, pub title: f32 }
impl Default for TextSizes { fn default() -> Self { TextSizes { body: 12.0, small: 10.5, heading: 15.0, title: 13.0 } } }
pub struct Images { /* moved from ec plugin_view.rs:59-145 */ }
impl Images {
    pub fn texture(&mut self, ctx: &egui::Context, plugin: &str, key: &str, image: impl FnOnce() -> Option<PluginImage>) -> Option<egui::TextureId>;
    pub fn prune(&mut self);
}
pub fn typed_text(ctx: &egui::Context) -> String;
pub fn float_size(size: PanelSize) -> egui::Vec2;
pub fn row_width(size: PanelSize) -> f32;
```
`Renderer::text` (`panel.rs:128-139`) reads `theme.sizes`. EffectCraft's `theme(&Tokens)` fills the
sizes from `Tokens::ui(..)`.

### 2.7 Supervision and value-to-text in EffectCraft (U10)
Data: `Supervisor` in the kit holds per-instance view state and the format cache. It never blocks the
UI thread.
```rust
pub struct ParamView { pub hidden: bool, pub disabled: bool, pub range: Option<[f64; 2]> }
pub struct Supervisor { /* per (effect instance uid): BTreeMap<param, ParamView>, values hash it was computed for; format cache keyed (effect, param, value bits) */ }
pub enum Wanted { ParamChanged { instance: u64, param: String, values: BTreeMap<String, Value> }, Format { effect: String, param: String, value: Value } }
impl Supervisor {
    pub fn view(&mut self, instance: u64, values_hash: u64) -> Option<&BTreeMap<String, ParamView>>;
    pub fn text(&mut self, effect: &str, param: &str, value: &Value) -> Option<&str>;
    pub fn wanted(&mut self) -> Vec<Wanted>;
    pub fn answered(&mut self, wanted: Wanted, reply: Result<Vec<ParamChange>, String>) -> Vec<(String, Value)>;
    pub fn formatted(&mut self, effect: &str, param: &str, value: &Value, text: Option<String>);
}
```
Rules:
- **View state is derived, never saved.** Show, Hide, Enable, Disable and Range are a pure function of
  the instance's values (the supervisor gets all of them). They are recomputed when the values hash
  changes, including after undo, load and keyframes. Nothing goes into the project, and nothing can go
  stale.
- **Set is an edit.** Only a user edit of a supervising param asks for `Set` changes. They run on the
  `Ui` lane under the edit's `Gesture`, and `Target::set` merges them into that gesture's undo step (the
  same fold `Gesture::fold` already does, `panels.rs:210-232`). An undo of the edit undoes both. Edits
  that come from dependent writes, undo, playback or interpolation never ask.
- **Format** runs async on the `Ui` lane. A row shows the built-in number text until the plugin's text
  arrives. Failures are not cached, so the next frame asks again (caps2 bug 3).
- **Parse** runs on commit (Enter or focus loss): typed text goes to `ParseValue` on the `Ui` lane, then
  `Target::set` writes the fitted value. Fitting needs caps2 bug 1 fixed.
- **Automation** `property.set` on a supervisor goes through the same `ParamChanged` path.

### 2.8 Author tests that run the real machine (U8)
```rust
impl<'a> PanelTest<'a> {
    pub fn type_text(&mut self, key_or_hint: &str, text: &str) -> Result<(), String>;
    pub fn select(&mut self, list: &str, rows: &[usize]) -> Result<(), String>;
    pub fn activate(&mut self, list: &str, row: usize) -> Result<(), String>;
    pub fn pointer(&mut self, canvas: &str, at: [f32; 2], phase: PointerPhase) -> Result<(), String>;
    pub fn pick(&mut self, menu: &str, item: &str) -> Result<(), String>;
    pub fn drop_files(&mut self, target: &str, paths: &[&str]) -> Result<(), String>;
    pub fn advance(&mut self, ms: u64) -> Result<(), String>;
    pub fn with_state(self, state: &[AppEvent]) -> Self;
    pub fn find(&self, label: &str) -> Option<&Widget>;
    pub fn calls(&self) -> u64;
}
```
- `PanelTest` owns a `Retained` and a simulated clock. Each helper pushes events and runs
  `start`/`finish` until idle, so coalescing, timers, gestures and initial state (U4) behave as in the
  app.
- Widgets are found by their untranslated `@key` or their text.
- Painting headless: `craft-plugin-ui` gets a public `testing` feature with
  `pub fn painted(widgets: &[Widget], size: [f32; 2]) -> egui_kittest::Harness<'static>`.
  Authors who want accessibility or pixel snapshots opt in.

Author example:
```rust
#[test]
fn the_export_button_needs_a_name_and_says_it_started() {
    let plugin = TestPlugin::of(plugin);
    let mut panel = plugin.panel("export").unwrap();
    assert!(panel.texts().contains(&"Give the file a name".to_string()));
    panel.click("Export at 1x").unwrap();
    assert_eq!(panel.calls(), 2, "a click on a nameless export does nothing but redraw");
    panel.type_text("name", "shot-12").unwrap();
    panel.click("Export at 1x").unwrap();
    assert!(panel.find("Working…").is_some());
}

#[test]
fn a_panel_that_follows_selection_sees_it_when_opened() {
    let plugin = TestPlugin::of(plugin);
    let selected = AppEvent::Selection { layers: vec![7], properties: vec![], keyframes: 0 };
    let panel = plugin.panel("follow").unwrap().with_state(&[selected]);
    assert!(panel.texts().contains(&"1 layer".to_string()));
}
```

### 2.9 The UI contract for D-ARCH's scheduler move (no unit here)
Whatever D-ARCH calls the moved scheduler (`Surfaces`), it must keep, with each test unchanged:
1. 0 calls while idle. One call in flight per surface. The 4 ms shared frame budget.
2. `unanswered(owner, id)` passes through to the painter's `Host` (U1).
3. `take_new_topics` is answered from the app's `Seen` after every `finish` (U4).
4. `take_announcement` and `Host::open_url` reach the app (U3).
5. Gestures fold into one undo step, including supervision `Set` (U10).
6. Lanes: `Ui` (panels, controls, buttons, format, parse, supervision), `Viewer` (overlay, drag, tool,
   merged moves), `Command`.
7. Locale change invalidates every surface.

If D-ARCH's move lands first, U1-EC, U4-EC and U10 write into the moved module instead of
`ec panels.rs`. The signatures above do not change.

## 3. Units

Rules for all units: standing orders in `preferences.md`. Kit units run in a cx worktree and EffectCraft
units in an ec worktree. An EffectCraft unit that needs unlanded kit work builds with the
`--config patch...path` override (rule 18). Checks are lean: `check`, `clippy` and filtered `nextest`
on the changed crates.

**First five, by value: U1, U2, U4, U5, U6.** U1 removes three bugs and unblocks every wire addition.
U2 is the largest missing capability. U4 fixes blank panels at open. U5 and U6 are user-visible defects
with one-place causes.

### U0 bench-cases (cx, S)
- Goal: measure the UI costs this design reasons about before anything optimises them.
- Files: `crates/plugin-ui/tests/bench.rs`, `docs/kit/measure.md`.
- Depends on: nothing.
- Add these cases:
  - (a) a 5,000-shape canvas panel: build, encode, decode and `Retained` per hover call;
  - (b) a 300-widget tree with 10 menus: `push` of one hover event;
  - (c) 20 custom-control rows idle;
  - (d) the existing idle and 100,000-row cases.
- Record the minimum of 7 runs on a quiet machine.
- Acceptance: the bench runs (`bin/cargo nextest run -p craft-plugin-ui bench -- --ignored`, or as the
  file sets it up). `measure.md` has the table. Relation recorded: case (c) makes 0 calls over 100 idle
  frames.

### U1 reply-port (cx, M) — first five
- Goal: land craft-libs `pk/libs-ui2-reply` (reply rule, row keys, list views, forward compatibility) on
  cx `kit`.
- Files:
  - `crates/plugin-host/src/panel.rs`
  - `crates/plugin-sdk/src/wire.rs`
  - `crates/plugin-sdk/src/ui.rs` (`Item::key` only)
  - `crates/plugin-ui/src/{controls,list,panel,lib,marks,conformance,tests}.rs`
  - `crates/plugin-ui/tests/bench.rs` (one line)
  - `crates/plugin-host/tests/probe/src/lib.rs`
  - `crates/plugin-host/tests/it/testing.rs`
  - `crates/plugin-host/ADAPTING.md`
- Depends on: nothing.
- Method:
  - `git cherry-pick` `a48605485 1059abe2c 8fde3e8d0 75141d577 50154f682` from the craft-libs Forgejo
    remote. Resolve the path differences by hand.
  - Read each diff. Do not re-derive the design.
- Acceptance (names from the source commits; keep them):
  - `a_widget_is_unanswered_while_its_event_waits_or_rides_the_call_in_flight_and_answered_once_a_call_carried_its_latest`
  - the conformance cases "typed text survives a stale reply", "refused sort" and "slider during a slow
    call"
  - the row-key follow test
  - the literal future-JSON test, which loads a reply with an unknown widget and an unknown `PanelPlace`
  - all existing `plugin-ui` and `plugin-host` panel tests unchanged and green
- Signature: section 2.2.

### U1-EC reply-wire (ec, S)
- Goal: EffectCraft answers `Host::unanswered` from the slot, so the reply rule works in the app.
- Files:
  - `crates/plugin/src/panels.rs` (`pub fn unanswered(&self, key: &Owner, id: u64) -> bool`)
  - `crates/ui-egui/src/panels/plugin_view.rs` (`AppHost` gets `unanswered: &dyn Fn(u64) -> bool`)
  - `crates/ui-egui/src/panels/effect_controls/rows.rs` (passes it for control rows)
  - `crates/ui-egui/src/panels/plugin_view/input_tests.rs`
- Depends on: U1.
- Acceptance: a new kittest, `typed_text_in_a_plugin_panel_survives_a_slow_reply_that_echoes_older_text`,
  with a probe panel whose call is held. Existing `plugin_view` kittests are green.

### U2 localise-replies (cx, M) — first five
- Goal: every user-facing `@key` string a plugin sends is translated from the plugin's own tables, and
  plugins can read the locale.
- Files:
  - `crates/plugin-sdk/src/wire.rs` (`Words`, the `localise` fns, `tr`)
  - `crates/plugin-sdk/src/host.rs` (`locale()`)
  - `crates/plugin-sdk/src/viewer.rs` (`Overlay::localise`)
  - `crates/plugin-host/src/locale.rs` (return `Words`)
  - `crates/plugin-host/src/plugin.rs` (keep `Words`; localise after decode)
  - `crates/plugin-host/src/runtime/serve.rs` (`HostCall::Locale`; localise the `Form` before
    `Host::form`, and the veto reason)
  - `crates/plugin-host/tests/probe/src/lib.rs`
  - `crates/plugin-host/tests/it/main.rs`
  - `docs/kit/capabilities.md`
- Depends on: U1 (it walks `Widget::Unknown`). If U3 lands first, add U3's string fields to the walk.
- Acceptance:
  - SDK table test `a_marked_string_is_replaced_only_when_its_key_exists_and_args_fill_in_order`:
    `"@a\u{1f}3\u{1f}x"` with `a = "{1}: {0}"` gives `"x: 3"`; `"@ash"` with no key is unchanged; a
    `TextEdit` value `"@a"` is unchanged.
  - Host test `a_panel_form_and_overlay_from_the_probe_show_german_text_under_de`, using the probe's `de`
    table.
  - Host test `host_locale_returns_the_app_locale`.
  - The widget id of a localised button is the same under `en` and `de` (relation on `PanelTest`).

### U3 widget-additions (cx, M)
- Goal: disable any subtree, give a stable id to a changing label, add semantic tone, links, spinner,
  end-aligned rows, opt-in canvas hover, canvas descriptions and announcements. Also compute menu ids
  once per reply.
- Files:
  - `crates/plugin-sdk/src/wire.rs`
  - `crates/plugin-sdk/src/ui.rs`
  - `crates/plugin-host/src/panel.rs` (`take_announcement`; menu ids in `finish`)
  - `crates/plugin-ui/src/{panel,lib,conformance,tests}.rs` (`Host::open_url` default no-op)
  - `crates/plugin-host/tests/probe/src/lib.rs`
- Depends on: U1.
- Conflicts: U2 on `wire.rs` (different items; whichever lands second rebases); U7 on
  `plugin-ui/src/panel.rs` and `lib.rs`.
- Acceptance:
  - SDK tests:
    - `a_click_on_a_widget_inside_a_disabled_scope_does_nothing`
    - `next_id_keeps_a_buttons_click_when_its_label_changes_in_the_same_call`
    - `a_canvas_without_hover_reports_no_hover_moves` (painter test: 50 pointer moves over a canvas
      without `hover()` emit 0 events; with `hover()`, at least 1)
  - A conformance case per new widget (role and label in the AccessKit tree; tone has an icon and text,
    not only a colour).
  - Host test `push_with_events_does_not_walk_the_tree`, checked by U0's case (b) dropping, or by a
    counter in a test build if no bench slot.
  - Future-JSON test: a reply with `Notice` loads in a copy of the pre-U3 enum (draws Unknown).
- Signature and example: section 2.5.

### U4 open-with-state (cx S + ec S) — first five
- Goal: a panel's first draw sees the current state of every topic it subscribes to.
- cx files: `crates/plugin-host/src/panel.rs` (`take_new_topics`), tests in the same file.
- ec files: `crates/plugin/src/panels.rs` (`Seen::event`; drain after `finish` in `apply`; skip `Seen`
  when there are no slots), `crates/plugin/tests/it/panels.rs`.
- Depends on: U1 for cx (same file; land after it). ec depends on cx U4.
- Conflicts: U1 and U3 on `panel.rs`; U1-EC and U10 on `ec panels.rs`.
- Acceptance:
  - cx `a_reply_that_subscribes_to_a_topic_reports_it_once_and_not_again_while_subscribed`.
  - ec `a_panel_opened_with_a_layer_selected_draws_that_selection_in_its_second_call_and_makes_no_third`,
    using the probe's selection panel, relation `calls == 2`.
  - Existing `a_drawn_panel_is_not_called_again_until_something_happens` is green.
- Signature: section 2.4.

### U5 manager-fixes (cx, S) — first five
- Goal: fix the five manager defects and add the catalogue age.
- Files: `crates/ext-manager/src/{ui,words,model}.rs`, new `crates/ext-manager/tests/ui.rs` (kittest
  dev-dependency, the same version as `plugin-ui`).
- Depends on: nothing.
- Acceptance (kittests over `fake.rs`):
  - `installed_details_in_app_scope_offer_turn_on_and_turn_off`
  - `a_permission_without_a_reason_shows_its_built_in_summary` (literal text from `Permission::summary`)
  - `catalogue_cards_without_known_permissions_show_no_filler_line`
  - `discover_cards_in_one_row_have_equal_widths` (rects within 1 px)
  - `tier_badges_carry_an_icon_and_text`
  - `consent_window_takes_escape_as_cancel_and_focuses_its_first_button`

### U6 overlay-scale (ec, S) — first five
- Goal: overlays and tools get the real preview scale, offset, float and linear flags.
- Files: `crates/plugin/src/viewer.rs`, and the ui-egui call site that builds the overlay request
  (`effect_controls/plugin_overlay.rs` or `viewer.rs`; whichever passes the viewer's `Grid`).
- Depends on: nothing.
- Acceptance: `an_overlay_handle_at_half_preview_resolution_lands_where_the_render_draws_it` (relation:
  the handle's screen position at 50 % equals the one at 100 %, within 0.5 px, for the probe effect).

### U7 theme-and-egui-helpers (cx S + ec S)
- Goal: plugin text follows the app's type scale, and the egui helpers every app needs live in the kit.
- cx files: `crates/plugin-ui/src/{lib,panel,form}.rs`, new `crates/plugin-ui/src/images.rs`.
- ec files: `crates/ui-egui/src/panels/plugin_view.rs` (delete `Images`, `typed`, `float_size`,
  `row_width`; fill `Theme.sizes`), `dock_ui.rs` (`float_size` call).
- Depends on: none for cx. ec after cx.
- Conflicts: U3 on `plugin-ui/src/panel.rs` and `lib.rs`; U1-EC on `plugin_view.rs`.
- Acceptance:
  - cx painter test `body_text_uses_the_theme_size` (a label's galley height scales with
    `theme.sizes.body`).
  - ec: existing `plugin_view` kittests green, and net lines in `plugin_view.rs` go down by at least 100.

### U8 author-test-kit (cx, M)
- Goal: authors test panels through a real `Retained`, with helpers for every input kind, and can paint
  headless.
- Files: `crates/plugin-host/src/testing.rs`, `crates/plugin-ui/Cargo.toml` (public `testing` feature),
  new `crates/plugin-ui/src/testing.rs`, `docs/kit/authoring.md` (one section with the example from
  2.8).
- Depends on: U1 and U4 (the `with_state` semantics).
- Acceptance:
  - The two example tests in 2.8 run against the probe's panels.
  - `pointer_moves_during_a_held_call_reach_the_panel_coalesced` (relation: 10 moves while held give 1
    event in the next call).
  - `a_repeating_timer_fires_by_simulated_time`.
  - Existing `PanelTest` users in `tests/it` are green unchanged.
- Signature: section 2.8.

### U9 keyboard-a11y (ec, M)
- Goal: prove, and fix where a test fails, keyboard and screen-reader paths through docked and floating
  plugin panels and plugin forms.
- Files: `crates/ui-egui/src/panels/plugin_view/input_tests.rs`, `crates/ui-egui/src/panels/plugin_view.rs`,
  `crates/ui-egui/src/menus/shortcuts.rs`. Touch `dock_ui.rs` only where a failing test points.
- Depends on: none. Better after U3, so `announce` can be tested; if run before, skip the announce test.
- Conflicts: U1-EC and U7-EC on `plugin_view.rs`.
- Acceptance (kittests with real egui events):
  - `typed_text_reaches_a_floating_plugin_panel_after_a_click_in_it`
  - `a_panel_chord_works_in_a_floating_plugin_panel`
  - `tab_moves_into_and_out_of_a_docked_plugin_panel`
  - `escape_cancels_a_plugin_form_and_returns_focus`
  - `every_plugin_widget_has_a_role_and_a_label_in_the_accesskit_tree`
  - (after U3) `an_announcement_reaches_the_status_line`

### U10 supervision-ec (cx S + ec L)
- Goal: supervised params show, hide, enable and range-limit dependents live; their edits are one undo
  step; values show the plugin's text; typed text parses. The UI thread never blocks on a plugin.
- cx files: new `crates/plugin-host/src/params.rs` (`Supervisor`, section 2.7), `lib.rs` export, tests.
- ec files:
  - `crates/plugin/src/panels.rs` (lane requests for `ParamChanged`, `FormatValue` and `ParseValue`;
    `Set` folded into the gesture)
  - `crates/plugin/src/effects.rs`
  - `crates/ui-egui/src/panels/effect_controls/{rows,editors}.rs`
  - the automation `property.set` path that the failing test names
  - `crates/plugin/tests/it/*`
  - `crates/ui-egui/tests/it/ui_effect_controls.rs`
- Depends on: cx `kit-caps2` landed with its 5 blockers fixed (NEXT.md section 2), including the instance
  id in `ParamChanged`.
- Conflicts: U1-EC and U4-EC on `ec panels.rs`, and D-ARCH's scheduler move. Run it after them, or
  before the move, by agreement with the coordinator.
- Acceptance (from capabilities study 5.7, made exact):
  - `editing_a_supervising_checkbox_hides_the_dependent_row_and_one_undo_restores_both`
  - `a_project_reloaded_with_the_supervisor_off_shows_the_dependent_hidden_without_saving_view_state`
  - `typed_13_px_on_a_0_to_10_slider_sets_10`
  - `a_format_call_that_fails_shows_the_plain_number_and_the_next_frame_asks_again`
  - `no_frame_waits_on_a_format_call` (the format probe sleeps 50 ms in the plugin; frame time stays
    under the 4 ms budget, relation on `Panels` deadline counters, not wall time)
  - `automation_property_set_on_the_supervisor_applies_the_same_dependent_changes`

### U11 places (cx S + ec S)
- Goal: one pure function turns all plugins' contributions into menu, context, toolbar, status and dock
  entries, with the "From plug-in X" marking rule in one place.
- cx files: new `crates/plugin-host/src/places.rs`, export in `ui`.
- ec files: `crates/ui-egui/src/menus/invoke.rs` (plugin section only), `native_menu.rs` (plugin entries
  only).
- Depends on: none.
- Signature:
  ```rust
  pub struct Entry { pub plugin: String, pub key: EntryKey, pub title: String, pub icon: Option<String>, pub shortcut: Option<String>, pub from: String }
  pub enum EntryKey { Command(String), Panel(String) }
  pub struct Places { pub menus: BTreeMap<String, Vec<Entry>>, pub context: BTreeMap<Context, Vec<Entry>>, pub toolbar: Vec<Entry>, pub status: Vec<Entry>, pub bars: Vec<Entry>, pub docked: Vec<Entry> }
  pub fn places<'a>(plugins: impl IntoIterator<Item = (&'a str, &'a str, &'a Contributions)>, top_levels: &[&str]) -> Places;
  ```
  An unknown top level goes under `"Plug-ins"`. Entries are ordered by plugin name, then declaration
  order.
- Acceptance: cx table tests (`a_command_with_an_unknown_top_menu_goes_to_plugins`,
  `entries_in_a_built_in_menu_name_their_plugin`). ec: existing menu tests green, and the File-order test
  unchanged.

### U12 manager-runner (cx S + ec S)
- Goal: the store job thread and generation polling shared by EffectCraft and the launcher live in
  `craft_ext_manager`.
- cx files: new `crates/ext-manager/src/runner.rs`, `lib.rs`.
- ec files: `crates/ui-egui/src/panels/plugin_store.rs`.
- Depends on: none. U5 touches different files in the same crate (no conflict).
- Signature:
  ```rust
  pub struct Runner<B: StoreBackend + Send + 'static> { /* job thread, last generation */ }
  impl<B: StoreBackend + Send + 'static> Runner<B> {
      pub fn start(backend: B, scope: Scope) -> Self;
      pub fn advance(&mut self, model: &mut Model, wake: impl Fn() + Send + Sync + 'static) -> Vec<Outcome>;
      pub fn run(&mut self, effects: Vec<Effect>);
  }
  ```
- Acceptance: cx `a_job_finished_on_the_thread_is_applied_by_the_next_advance_and_wakes_once`, over the
  fake backend. ec: existing plugin_store kittests green, and `plugin_store.rs` gets shorter by at least
  80 lines.

### U13 memo-subtrees (cx, M) — conditional
- Runs only if U0 case (a) or (b) shows a hover or interaction call over 2 ms, or over 64 KB encoded,
  for the 5,000-shape panel after U3's hover opt-in.
- Goal: a plugin marks a subtree unchanged and sends only its id.
- Signature:
  ```rust
  impl<'a> Ui<'a> { pub fn memo(&mut self, key: &str, version: u64, build: impl FnOnce(&mut Ui<'a>)); }
  ```
  - Wire: `Widget::Same { id: u64, version: u64 }`.
  - `UiInput.kept: Vec<(u64, u64)>`: the memo ids and versions the host still holds, sent each call.
  - The SDK emits `Same` only when `kept` holds `(id, version)`.
  - `Retained::finish` splices the kept subtree in.
- Files: `wire.rs`, `ui.rs`, `plugin-host/src/panel.rs`.
- Acceptance:
  - `an_unchanged_memo_subtree_costs_under_64_bytes_on_the_wire`
  - `a_reset_panel_receives_full_subtrees` (kept is empty after `reset`)
  - painter output identical with and without memo (conformance relation)

### Conflict map (same files)
| File | Units |
|---|---|
| cx `plugin-host/src/panel.rs` | U1, U3, U4, U13 |
| cx `plugin-sdk/src/wire.rs` | U1, U2, U3, U13 |
| cx `plugin-sdk/src/ui.rs` | U1 (Item::key), U3, U13 |
| cx `plugin-ui/src/{panel,lib}.rs` | U1, U3, U7 |
| cx `plugin-host/tests/probe/src/lib.rs` | U1, U2, U3 (append-only; rebase is mechanical) |
| ec `crates/plugin/src/panels.rs` | U1-EC, U4-EC, U10, D-ARCH move |
| ec `ui-egui/src/panels/plugin_view.rs` | U1-EC, U7-EC, U9 |

Suggested waves (each wave runs in parallel):
1. U0, U1, U5, U6, U11, U12.
2. U2, U3, U4-cx (after U1 lands), U1-EC.
3. U4-EC, U7, U8, U9.
4. U10 (after `kit-caps2` lands), then U13 if U0 says so.

## 4. Open product decisions
1. **Locale switch reloads plugins.** That loses open panel state. The alternative keeps raw
   contributions and re-localises in place, for about one more day of work. I recommend reload (rare,
   user-initiated). Owner to confirm.
2. **Framework painter parked.** Reopen when a framework app (PhotoCraft) is scheduled to host plugins.
3. **Manager permissions for catalogue rows.** This design hides the filler line. Showing permissions
   before download needs them in the signed index, which is a distribution change and deferred by owner
   intent.
