# Interface: menus, HUD, fonts, settings, bindings

The game's own interface files drawn by ArenaVM: `.urc` screens on a 640 by 480 page, bitmap
fonts, the string table, the HUD, the settings the menus change, and rebindable keys. Plan phase:
[7 Game](../implementation-plan/phase-7-game.md). Files:

| File | Role |
|---|---|
| `src/arena/ui.rs` | `.urc` parsing (`Menu`, `Widget`), screen stack, drawing, widget commands, settings (`Settings`), string table, `.ritualfont` fonts, Windows-1252 text (`game_text`) |
| `src/arena/bindings.rs` | `Bindings`: each command's primary key, alternate key and controller button, saved per game |
| `src/arena/viewer.rs` | The main menu loop (`main_menu`), controller navigation (`menu_pad`), menu sounds, save rows, and the console words the interface hands back |
| `src/input.rs` (inherited) | Keyboard, mouse and controller state (`Input`) |

Alice's menus are a separate, inherited system (`src/menu.rs`, `src/ui.rs`).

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
    U["ui/*.urc"] --> MP["Ui::menu → parse → Menu<br/>(+ add_to_controls, add_to_game_options)"]
    L["*.loc"] --> ST["parse_strings → strings<br/>($$Key$$ → words)"]
    F[".ritualfont + sheet"] --> FO["Font"]
    MP --> SK["stack (menus), huds"]
    SK --> DR["Ui::draw / draw_menus_only"]
    ST --> DR
    FO --> DR
    S["Stats (health, armour, ammo, objectives)"] --> DR
    SET["settings.cfg"] <--> SE["Settings (cvars)"]
    BC["bindings.cfg"] <--> BI["Bindings"]
    IN["Input"] --> BI
    SE --> DR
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

### Settings and bindings

| Store | Where | Format | Defaults |
|---|---|---|---|
| Settings (cvars) | `<home>/<game>/settings.cfg` | `name<TAB>value` lines, only changed values | `m_invert_pitch 0`, `sensitivity 5`, `cl_run 1`, `cg_crosshair 1`, `m_filter 0`, `arenavm_overlay 1` |
| Bindings | `<home>/<game>/bindings.cfg` | `command<TAB>primary<TAB>alternate<TAB>controller` | `bindings::DEFAULTS` (see [bindings](../features/bindings.md)) |

`<home>` is `~/Library/Application Support/ArenaVM` or `ARENAVM_HOME`. A setting is written as
soon as it changes. The video and audio pages show but their settings do nothing yet.

### Text

The game's text files are Windows-1252, not UTF-8 (the apostrophe is byte 0x92).
`game_text` decodes them and turns typographic quotes and dashes into the plain ones the fonts
have. Used for every script, menu and string file.

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `Ui` | `ui.rs` | Specs, images, fonts, strings, menu cache, stack, HUDs, focus, bindings, settings |
| `Ui::load`, `menu`, `push`, `run`, `draw`, `draw_menus_only` | `ui.rs` | Load, find and open screens, run commands, draw |
| `Ui::navigate`, `press`, `capture`, `clear_focus` | `ui.rs` | Controller focus; key capture on the controls screen |
| `Ui::push_choice` | `ui.rs` | The `branchdialog` screen filled with a conversation choice |
| `Menu`, `Widget`, `Widget::server_thread`, `parse` | `ui.rs` | A `.urc` screen and its widgets; the level thread a button runs |
| `parse_strings`, `Ui::say` | `ui.rs` | String table; `$$Key$$` to words |
| `Settings`, `SETTING_DEFAULTS` | `ui.rs` | Cvars the menus change |
| `Stats` | `ui.rs` | What the HUD reads |
| `game_text` | `ui.rs` | Windows-1252 decoding |
| `add_to_controls`, `add_to_game_options` | `ui.rs` | ArenaVM's two additions |
| `Bindings`, `DEFAULTS`, `PRIMARY`, `ALTERNATE`, `PAD` | `bindings.rs` | Key slots |
| `Bindings::held`, `pressed`, `axis`, `label`, `set`, `save`, `load` | `bindings.rs` | Queries and persistence |
| `main_menu`, `menu_pad`, `menu_sounds`, `save_rows`, `MenuChoice` | `viewer.rs` | Menu loop outside a level |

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
}
impl Bindings {
    pub fn load() -> Self;
    pub fn held(&self, input: &Input, command: &str) -> bool;
    pub fn pressed(&self, input: &Input, command: &str) -> bool;
    pub fn axis(&self, input: &Input, plus: &str, minus: &str) -> f32;
}
pub fn game_text(bytes: &[u8]) -> String;
```

## Debugging

| Symptom | Check |
|---|---|
| A screen doesn't open | Its name may differ from its file: `Ui::menu_files` maps names from first lines. Open it directly with `ARENAVM_MENU=<name>`. |
| Which screens are open? | The overlay's `menus:` line; scripted screens are marked `(script)`. |
| Settings or keys look wrong | The F8 dump lists every changed setting and every binding. Delete `settings.cfg` or `bindings.cfg` to return to defaults. |
| A conversation choice shows no screen | Is `branchdialog` in the data (`ARENAVM_MENU=branchdialog`)? Without it, option 1 is taken. A choice the data doesn't define prints `Branch dialog <name> isn't in the data`. |
| Odd characters in text | The file was read as UTF-8 instead of through `game_text`. |
| Known gaps | Video and audio settings do nothing; movement and look sticks are fixed to left and right; models behind menus aren't drawn; multimatch isn't supported. |
