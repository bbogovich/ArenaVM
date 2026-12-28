# Interface: menus, HUD, fonts, settings, bindings

The game's own interface files drawn by ArenaVM: `.urc` screens on a 640 by 480 page, bitmap
fonts, the string table, the HUD, the settings the menus change, and rebindable keys. Plan phase:
[7 Game](../implementation-plan/phase-7-game.md). Files:

| File | Role |
|---|---|
| `src/arena/ui.rs` | `.urc` parsing (`Menu`, `Widget`), screen stack, drawing, widget commands, settings (`Settings`), string table, `.ritualfont` fonts, Windows-1252 text (`game_text`) |
| `src/arena/ui_model.rs` | TIKI models in `RenderModel` widgets (`View`, `Shown`), since `07060d2` |
| `src/arena/bindings.rs` | `Bindings`: each command's primary key, alternate key and controller button, saved per game |
| `src/arena/viewer/menus.rs`, `src/arena/viewer/saves.rs` | The main menu loop (`main_menu`), controller navigation (`menu_pad`), menu sounds, save rows, and the console words the interface hands back |
| `src/input.rs` (inherited) | Keyboard, mouse and controller state (`Input`) |

Alice's menus are a separate, inherited system (`src/games/alice/menu.rs`, `src/games/alice/ui.rs`).

**Items.** Realizes the menus and bindings of A-GEN-006; implements R-EF2-003 (C1, C3 to C5, C8 to C19); settings and bindings are M-GEN-002.

## Architecture Overview

### Finding a screen

A screen is asked for by name: `ui/menu_<name>.urc`, then `ui/<name>.urc`, then any `.urc` whose
first line is `menu <name>`. The last is needed because the name inside a file is not always the
file name: `gameoptions` is `menu_gameoption.urc`. ArenaVM adds two rows of its own when it loads
two screens:

| Screen | Addition | Setting |
|---|---|---|
| `controls` (Attack/Look tab) | Invert Look, for the mouse and the right stick | the game's own `m_invert_pitch` |
| `gameoptions` | Whether Caps Lock shows the developer overlay | `arenavm_overlay` |

### Data flow

```mermaid
flowchart LR
    U["ui/*.urc"] --> MP["Ui::menu → parse → Menu<br/>(+ the game's Rules::add_to_menu)"]
    L["*.loc"] --> ST["parse_strings → strings<br/>($$Key$$ → words)"]
    F[".ritualfont + sheet"] --> FO["Font"]
    MP --> SK["stack (menus), huds"]
    TK["*.tik (rendermodel)"] --> SH["ui_model::Shown<br/>(Ui::models cache)"]
    SH --> DR
    SK --> DR["Ui::draw / draw_menus_only"]
    ST --> DR
    FO --> DR
    S["Stats (health, armour, ammo, objectives,<br/>secrets found and total)"] --> DR
    SET["settings.cfg"] <--> SE["Settings (cvars)"]
    BC["bindings.cfg"] <--> BI["Bindings"]
    IN["Input"] --> BI
    SE --> DR
    SE --> CO["Condition::holds<br/>(cvarvisibility, cvarcheckdisable)"] --> DR
```

### Logic flow: a button press

```mermaid
flowchart TD
    P["click, Enter or controller A"] --> W["widget's commands → Ui::commands"]
    W --> R["Ui::run(command)"]
    R --> O{"owned by the interface?"}
    O -->|"pushmenu, showmenu, popmenu,<br/>transitionmenu, ui_addhud, ui_removehud,<br/>globalwidgetcommand, set/seta, exec defaultcontrols"| UI["change stack, widgets, settings"]
    O -->|"ui_showmouse, pause, script, cam, snd, wait…"| IG["ignored"]
    O -->|other| OUT["handed back as words"]
    OUT --> V["game loop: map, quit, disconnect,<br/>ui_load, ui_loadlastsave, ui_save,<br/>ui_savegame, serverthreadtorun"]
```

Level scripts send interface commands too (`World::ui_commands`). Screens a script opened, such
as the credits' pages, don't pause the game (`Ui::scripted`); screens the player opened do.

### Conversation choices

Since `ad04fa1`, a level's `branchdialog` leaves a choice waiting (`World::branch`), and the game
loop opens it with `Ui::push_choice(question, options)`. That copies the game's own
`branchdialog` screen, puts the question on its `branchquestion` label, gives each
`branchoption<n>` button the n-th option's text and, as its `serverthreadtorun`, the option's
thread, and drops buttons past the last option. The copy is pushed as a script-opened screen
(`Ui::scripted`), so the level keeps running, and focus is cleared (`Ui::clear_focus`) so a
controller starts from nothing chosen. A button press hands back `serverthreadtorun <thread>`;
the game loop runs the thread, which clears the choice. With `ARENAVM_CHOICE=<n>` the screen is
never shown. Feature page: [branching dialogue](../features/branching-dialogue.md).

### Models in menus

Since `07060d2` a `RenderModel` widget's `rendermodel*` keys fill `Widget::view`
(`ui_model::View`: model, offset, rotate offset, angles, animation, fov). When the screen is drawn,
`Ui::draw_model` picks the widget's model, or the `.tik` its linked cvar names, loads it once into
`Ui::models` (`Shown::load`: a `Rig` and `Actor` playing the widget's clip, each shader stage made
a texture) and calls `Shown::draw`, which skins it and draws it in a `Camera3D` whose viewport is
the widget's rectangle (+x ahead, z up, the widget's vertical fov). The model turns about its own
origin and is then moved by the offset plus the rotate offset; until `67f11ee` the rotate offset
was the turning point, which left the controls screen's player preview low in its box (the new
reading is **assumed**). Each shader layer is drawn in
turn with its `tcMod`s; added layers blend by brightness and opaque ones ignore alpha, because
the page blends only by alpha. Models aren't lit, and `visibilityProperty` isn't read. Feature
page: [menu models](../features/menu-models.md).

### Loading screens

Since `0404192` `Ui::loading_screen(map)` finds the level's `loading-*` screen by trying the map
name cut ever shorter (`m5l1a-drull_ruins1`, `m5l1a`, `m5l1`, `m5`, …), then `loading`; the
choice is **inferred**, the game code holding the real one. `Ui::draw_screen` draws one screen by
itself; the game loop's `show_loading` shows it for one frame before each level load. Feature
page: [loading screens](../features/loading-screens.md).

### HUD screens: the scope and the pause sign

`Ui::huds` lists the HUD screens drawn over play: the scripts' (`ui_addhud`, `ui_removehud`) and
those the game loop sets each frame, the weapon panel (`weaphud<pool>`) and, since `cda5733`,
`zoomhud` while a weapon's zoom is on and `pausehud` while the `pause` command holds the game
([aim and zoom](../features/aim-zoom.md), [lean, holster and pause](../features/lean-holster-pause.md)).
Two drawing rules changed with them:

| Rule | Before | Since `cda5733` |
|---|---|---|
| A screen marked `fullscreen` | Filled the window with its fill colour (black), hiding the world | Only when it is a menu; a HUD in `Ui::huds` drawn outside a menu stack (`Ui::draw_menu` with no depth) goes over the world. The zoom scope is one |
| An image whose first stage blends as a filter (`filter`, or the double filter) | Drawn as an opaque picture | `Ui::image` turns each pixel black with an opacity of how much it darkens: `1 − brightness` for a filter, `1 − brightness / 0.5` for a double filter (mid grey leaves what is under it). The scope's scan lines |

### Widgets that test settings

Since `1bedc2a` three widget keys are read. `cvarvisibility <cvar> <value> [op]`
(`Widget::shown_if`) draws and lets a widget be chosen only while its test holds;
`cvarcheckdisable <cvar> <value> [op]` (`Widget::disabled_if`) greys it out while its test holds,
in `disabledfgcolor` (`Widget::disabled_fg`, else the text colour at 35% opacity), with no hover
and no choosing by mouse or controller (`buttons` skips it). A `Condition` compares the setting
with the value by `<`, `<=`, `>`, `>=`, `!=` or, with no operator, equality: as numbers when both
are numbers (an unset setting is 0), otherwise as text without case. A label linked to a setting
(`linkcvar`) with no title shows the setting's value.

`Settings::add_secrets(taken)`, called by the game loop each frame, merges the collectibles
taken into `arenavm_secretstaken` (`SECRETS_TAKEN`) and sets `g_secretcount` to how many are
known, never lowering it. The Secrets screen's own tests on `g_secretCount` then open its maps.
`Stats::secrets_found` and `secrets_total` answer the `secretsfound` and `secretstotal`
statistics. Feature page: [secrets and the Secrets menu](../features/secrets.md).

### Settings and bindings

| Store | Where | Format | Defaults |
|---|---|---|---|
| Settings (cvars) | `<home>/<game>/settings.cfg` | `name<TAB>value` lines, only changed values; also `g_secretcount` and `arenavm_secretstaken` once a secret is taken | `m_invert_pitch 0`, `sensitivity 5`, `cl_run 1`, `cg_crosshair 1`, `m_filter 0`, `arenavm_overlay 1`, `skill 1` (since `33c204b`) |
| Bindings | `<home>/<game>/bindings.cfg` | `command<TAB>primary<TAB>alternate<TAB>controller` | `Rules::keys` (`games/ef2/controls.rs` `DEFAULTS`): a key for every command on the controls screen since `e85bff1`, a command for every controller button but Start since `6703a32`, all **assumed** (see [default controls](../features/default-controls.md)) |

`<home>` is `~/Library/Application Support/ArenaVM` or `ARENAVM_HOME`. A setting is written as
soon as it changes. Since `e85bff1` `Bindings::load` lays the file over the defaults with
`read_over_defaults`: the file's commands keep their keys, and a default for a command the file
doesn't name gives up any key or button the file gives another command. The controls screen's
Restore Defaults (`exec defaultcontrols`, whose file isn't on the discs) puts back
`Bindings::default`. The defaults avoid the keys the game loop keeps (Esc, F1, F2, F6, V, T,
Caps Lock; backquote, `[`, `]` and Return in developer mode). Menus read the d-pad, left stick,
A, B and Start directly, whatever is bound. The video and audio pages show but their settings do nothing yet.

Since `33c204b` the skill level the New Game screen sets (`skill`, 0 Easy to 3 Very Hard) is
read: each frame the game loop passes `Settings::number("skill")` to `World::set_skill`, which
scales harm to the player, and scripts read it with `getcvarfloat`. Feature page:
[skill levels](../features/skill-levels.md).

### Scan captions

Since `425d449`, while the tricorder's scan is on something with an archetype, the game loop
draws its descriptions (`World::scan_lines`, string-table keys) through `Ui::say` and
`Ui::draw_line`, one line under another in a pale blue, left of centre. The puzzle progress bar
is hidden for a puzzle whose timer screen is `emptyhud`. Feature page:
[puzzles and tricorder scanning](../features/puzzles-scanning.md).

### Moving widgets and captions over script screens

A widget's `mwc_moveto` moves take it from where the last left it to a new place over its time
(`moved`). Since `5fd1a84` (merged `bbf1629`) `Ui::run` takes `globalwidgetcommand <name>
mwc_setposition x y` and records the place and time in `Ui::placed`; the widget's moves then
start from there, timed from the later of the place's time and the menu's opening. Before, the
command was ignored and moves started from the widget's own rectangle, so `m0-intro`'s two
prologue pages slid down over each other. Opening a menu clears its widgets' places.

The game loop draws spoken lines' subtitles only while no screen a level script opened
(`Ui::scripted`) is on the stack (**assumed**: the game's menus have no subtitle option, and such
screens show their own words). Feature page: [moving menu widgets and
captions](../features/menu-widget-motion.md).

### Text

The game's text files are Windows-1252, not UTF-8 (the apostrophe is byte 0x92).
`game_text` decodes them and turns typographic quotes and dashes into the plain ones the fonts
have. Used for every script, menu and string file.

## Added between 2fc2c6c and 7f62fbd

| Change | Where it is described |
|---|---|
| The tricorder puzzles play on their own screens (`74d477e`) | [puzzles and scanning](../features/puzzles-scanning.md) |
| Scripts add HUDs and show a boss's health | [bosses](../features/bosses.md) |

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `Ui` | `ui.rs` | Specs, images, fonts, strings, menu cache, stack, HUDs, focus, bindings, settings |
| `Ui::load`, `menu`, `push`, `run`, `draw`, `draw_menus_only` | `ui.rs` | Load, find and open screens, run commands, draw |
| `Ui::navigate`, `press`, `capture`, `clear_focus` | `ui.rs` | Controller focus; key capture on the controls screen |
| `Ui::push_choice` | `ui.rs` | The `branchdialog` screen filled with a conversation choice |
| `Ui::loading_screen`, `draw_screen` | `ui.rs` | A map's loading screen; drawing one screen alone |
| `Ui::draw_model`, `Ui::models`, `Widget::view` | `ui.rs` | `RenderModel` widgets: which model, the cache, the parsed keys |
| `View`, `Shown`, `Shown::load`, `Shown::draw`, `stage_image` | `ui_model.rs` | A menu widget's model, camera and layers |
| `Menu`, `Widget`, `Widget::server_thread`, `parse` | `ui.rs` | A `.urc` screen and its widgets; the level thread a button runs |
| `parse_strings`, `Ui::say` | `ui.rs` | String table; `$$Key$$` to words |
| `Settings`, `SETTING_DEFAULTS`, `Settings::number` | `ui.rs` | Cvars the menus change; `skill` among the defaults since `33c204b`; a setting as a number |
| `Settings::add_secrets`, `SECRETS_TAKEN` | `ui.rs` | Collectibles counted once each into `g_secretcount`; the list kept as `arenavm_secretstaken` (since `1bedc2a`) |
| `Condition`, `Condition::holds`, `Widget::shown_if`, `disabled_if`, `disabled_fg` | `ui.rs` | `cvarvisibility`, `cvarcheckdisable`, `disabledfgcolor` (since `1bedc2a`) |
| `Stats` | `ui.rs` | What the HUD reads; `secrets_found`, `secrets_total` since `1bedc2a` |
| `Ui::huds`, `Ui::draw_menu` (private), `Ui::image` (private) | `ui.rs` | HUD screens shown (`zoomhud`, `pausehud` since `cda5733`); a full-screen HUD drawn over the world; filter-blend images as darkening |
| `game_text` | `ui.rs` | Windows-1252 decoding |
| `add_to_controls`, `add_to_game_options` | `games/ef2/menus.rs` | ArenaVM's two additions, through `Rules::add_to_menu` |
| `Bindings`, `PRIMARY`, `ALTERNATE`, `PAD`; `DEFAULTS` | `bindings.rs`; `games/ef2/controls.rs` | Key slots; `DEFAULTS` covers every command on the controls screen (since `e85bff1`) and every pad button but Start (since `6703a32`) |
| `Bindings::held`, `pressed`, `axis`, `label`, `set`, `save`, `load` | `bindings.rs` | Queries and persistence |
| `Bindings::read_over_defaults` | `bindings.rs` | A saved file laid over the defaults; new defaults give up keys the file uses (since `e85bff1`) |
| `PAD_BUTTONS`, `valid_binding` | `input.rs` | The controller buttons a binding can name (Start is not one); which key names can be bound |
| `main_menu`, `menu_pad`, `menu_sounds`, `MenuChoice` | `viewer/menus.rs` | Menu loop outside a level |
| `Rows` (`update`, `showing`, `at`, `said`), `Moves`; `Ui::rows`; `save_rows` | `rows.rs`; `ui.rs`; `viewer/saves.rs` | The list of saves: which row is current and which show, without a window; its state, begun again when a screen opens; drawing it and reading the controls, for the main menu and a level alike (since issue #19) |
| `Ui::press`, `navigate`, `turn_page`, `save_list`, `asked_about`, `idle`, `on_button`, `to_buttons`; `SaveScreens` | `ui.rs`; `games/mod.rs` | Pressing the current button; nothing current on a screen just opened; which save screen is in front, its buttons and when they are greyed, by the names the game's profile gives (since issue #33) |
| `Rows::ask`, `agree`, `dismiss`, `doomed`; `save_screen`, `delete_save` | `rows.rs`; `viewer/saves.rs` | Deleting a save: the question, the answer, and the name given once to be deleted (since issue #33) |
| `Ui::placed`, `moved`, `Ui::scripted` | `ui.rs` | `mwc_setposition` places and the moves from them (since `5fd1a84`); screens a script opened, over which captions aren't drawn |

## API Reference

```rust
impl Ui {
    pub fn load(assets: &mut Assets) -> Self;
    pub fn push(&mut self, assets: &mut Assets, name: &str) -> bool;     // false: no such screen
    pub fn push_choice(&mut self, assets: &mut Assets, question: &str,
                       options: &[(String, String)]) -> bool;            // (text, thread); false: no screen
    pub fn clear_focus(&mut self);
    pub fn run(&mut self, assets: &mut Assets, command: &str, out: &mut Vec<Vec<String>>);
    pub fn open(&self) -> bool;
    pub fn capture(&mut self, input: &Input) -> bool;                     // true: waiting for a key
    pub fn draw(&mut self, assets: &mut Assets, stats: &Stats);
    pub fn loading_screen(&mut self, assets: &mut Assets, map: &str) -> Option<Rc<Menu>>;
    pub fn draw_screen(&mut self, assets: &mut Assets, menu: &Menu);
}
impl Settings {
    pub fn get(&self, name: &str) -> String;
    pub fn number(&self, name: &str) -> f32;                             // e.g. "skill"
    pub fn set(&mut self, name: &str, value: &str);                      // written at once
    pub fn add_secrets(&mut self, taken: &BTreeSet<String>);             // "map x y z" entries
}
pub struct Condition { pub cvar: String, pub value: String, pub op: String }   // op "==" when none given
impl Condition {
    pub fn holds(&self, settings: &Settings) -> bool;
}
// ui_model.rs
pub struct View { pub model: String, pub offset: Vec3,
                  pub rotate_offset: Vec3,   // added to offset after turning (67f11ee; assumed reading)
                  pub angles: Vec3, pub animation: String, pub fov: (f32, f32) }
impl Shown {
    pub fn load(assets: &mut Assets, view: &View, specs: &BTreeMap<String, MaterialSpec>) -> Option<Self>;
    pub fn draw(&mut self, view: &View, now: f64, rect: (f32, f32, f32, f32));   // window coordinates
}
impl Bindings {
    pub fn load() -> Self;                                                // the game's keys, then bindings.cfg over them
    pub fn held(&self, input: &Input, command: &str) -> bool;
    pub fn pressed(&self, input: &Input, command: &str) -> bool;
    pub fn axis(&self, input: &Input, plus: &str, minus: &str) -> f32;
}
pub fn game_text(bytes: &[u8]) -> String;
```

## Debugging

| Symptom | Check |
|---|---|
| Moving labels overlap or start in the wrong place | Does the menu's `showcommand` place them with `globalwidgetcommand <name> mwc_setposition`? Honoured since `5fd1a84`; `Ui::placed` holds the places. |
| No subtitles while a screen is up | Since `5fd1a84` captions are hidden while a screen a level script opened is up (assumed); they show again if the line outlasts it. |
| A screen doesn't open | Its name may differ from its file: `Ui::menu_files` maps names from first lines. Open it directly with `ARENAVM_MENU=<name>`. |
| Which screens are open? | The overlay's `menus:` line; scripted screens are marked `(script)`. |
| Settings or keys look wrong | The F8 dump lists every changed setting and every binding. Delete `settings.cfg` or `bindings.cfg` to return to defaults. |
| A conversation choice shows no screen | Is `branchdialog` in the data (`ARENAVM_MENU=branchdialog`)? Without it, option 1 is taken. A choice the data doesn't define prints `Branch dialog <name> isn't in the data`. |
| A button never shows, or stays grey | Its `cvarvisibility` or `cvarcheckdisable` test: the F8 dump lists the settings it compares. For the Secrets screen, `g_secretcount` in `settings.cfg`. |
| The secret count doesn't rise | `arenavm_secretstaken` in `settings.cfg` lists every ship counted; a ship already listed doesn't count again. |
| The skill level seems not to apply | `skill` in `settings.cfg` (missing means `1`, Normal); the F8 dump lists changed settings. Only harm to the player, not falls, is scaled. |
| A scan shows no caption | The archetype's `Description1` key must be in the string table; `ARENAVM_DRIVE` prints the keys on its `scan` line. |
| Odd characters in text | The file was read as UTF-8 instead of through `game_text`. |
| A menu model is missing | `Menu model <path> can't be shown` is printed once when its definition doesn't load. Open the screen with `ARENAVM_MENU=<name>` and capture it. |
| A menu model sits too low or high in its box | `rendermodelrotateoffset` is added to the offset after turning since `67f11ee` (assumed reading); compare a capture of the controls screen's player preview. |
| A key does nothing after an update, or a new command has no key | A `bindings.cfg` saved earlier wins: a new default gives up any key the file already uses (`read_over_defaults`). Restore Defaults on the controls screen, or delete the file. |
| A default key does two things | It shouldn't: `every_command_on_the_screen_has_a_key_and_no_key_does_two_things` checks the defaults, reserved keys included. |
| A menu model is black or a solid block | Check its layers' blends in `stage_image`: added layers take brightness as alpha, opaque ones drop alpha. |
| The wrong loading screen | `Ui::loading_screen` tries the name cut shorter; the training levels get `loading-ent` and `m6-exterior` `loading-m6` (known). |
| The world goes black behind a HUD | A HUD marked `fullscreen` is drawn over the world since `cda5733`; before, it filled the screen as a menu does. Check the screen is in `Ui::huds` (the overlay's `menus:` line lists open menus, not HUDs). |
| A HUD image is a solid block | A filter-blend image should darken by its brightness since `cda5733`; an additive one takes brightness as alpha; check the shader's first stage's blend. |
| Known gaps | Video and audio settings do nothing; movement and look sticks are fixed to left and right; menu models are unlit and ignore `visibilityProperty`; multimatch isn't supported. |
