//! ArenaVM's own additions to Elite Force II's menus, placed on the game's screens in its letters.
use crate::arena::ui::{Menu, Widget};

pub const FONT: &str = "serpentinemedium-10";
pub const SMALL_FONT: &str = "serpentinemedium-8";
pub const CLICK_SOUND: &str = "sound/misc/menu/click.wav";
const CHECKED: &str = "textures/menu/checkbox_checked";
const UNCHECKED: &str = "textures/menu/checkbox_unchecked";

/// What goes on the screen of this name.
pub fn add(menu: &mut Menu) {
    match menu.name.as_str() {
        "controls" => add_to_controls(menu),
        "gameoptions" => add_to_game_options(menu),
        _ => {}
    }
}

/// ArenaVM's own addition to the controls screen: invert looking up and down, for the mouse and
/// the right stick, on the Attack/Look tab. It sets the game's own `m_invert_pitch`, which the
/// Game Options screen's Invert Mouse box also sets.
fn add_to_controls(menu: &mut Menu) {
    // And a key for the debug dump, on the Gameplay tab, so it can move if it's in the way.
    if let Some(table) = menu.widgets.iter_mut().find(|w| w.name == "gameplaybindlist") {
        table.rows.push(("Debug Dump".into(), "arenavm_dump".into()));
    }
    menu.widgets.push(Widget {
        kind: "checkbox".into(),
        name: "arenavm_invertlook".into(),
        rect: [46., 382., 200., 16.],
        title: "Invert Look".into(),
        font: SMALL_FONT.into(),
        fg: [1., 1., 1., 1.],
        hover_fg: Some([0.953, 0.667, 0.271, 1.]),
        cvar: "m_invert_pitch".into(),
        shown_with: "attacklookbindlist".into(),
        click_sound: CLICK_SOUND.into(),
        checked_shader: CHECKED.into(),
        unchecked_shader: UNCHECKED.into(),
        ..Widget::default()
    });
}

/// ArenaVM's own addition to Game Options: whether Caps Lock shows the developer overlay.
fn add_to_game_options(menu: &mut Menu) {
    menu.widgets.push(Widget {
        kind: "checkbox".into(),
        name: "arenavm_overlay".into(),
        rect: [38., 360., 312., 16.],
        title: "Developer overlay while Caps Lock is on".into(),
        font: FONT.into(),
        fg: [1., 1., 1., 1.],
        hover_fg: Some([0.953, 0.667, 0.271, 1.]),
        cvar: "arenavm_overlay".into(),
        click_sound: CLICK_SOUND.into(),
        checked_shader: CHECKED.into(),
        unchecked_shader: UNCHECKED.into(),
        ..Widget::default()
    });
    // Off, holding Use works a tricorder puzzle, with no screen to play.
    let overlay = menu.widgets.last().cloned().unwrap_or_default();
    menu.widgets.push(Widget {
        name: "arenavm_puzzles".into(),
        rect: [38., 378., 312., 16.],
        title: "Play the tricorder's puzzles (off: hold Use)".into(),
        cvar: "arenavm_puzzles".into(),
        ..overlay
    });
}
