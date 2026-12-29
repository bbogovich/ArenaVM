//! The game's own menu. It has no screen files: its program draws it (`efuix86.dll`, read, not
//! run). Here the same screens are built as the shared menu's widgets, from the data's pictures,
//! letters and button texts, on the 640x480 page. Places, sizes and colours of the buttons and the
//! frame are the program's; where the titles and the other pages' contents stand is assumed.
use crate::arena::options;
use super::credits::Section;
use crate::arena::ui::{Menu, Widget};
use crate::assets::Assets;
use crate::games::{SaveScreens, Skill};

pub const SAVES: SaveScreens = SaveScreens { load: "loadgame", save: "savegame", delete: "deletesavegame", erase: "ui_deletesavegame", lists: &[], pick: "ui_pickrow" };
/// The menu `Esc` opens in play.
pub const IN_PLAY: &str = "ingame";

const BUTTONS: &str = "ext_data/sp_buttontext.dat";
const STRINGS: &str = "ext_data/sp_normaltext.dat";
const CLICK: &str = "sound/interface/button1.wav";

type Colour = [f32; 4];
const BLACK: Colour = [0., 0., 0., 1.];
const WHITE: Colour = [1., 1., 1., 1.];
const GOLD: Colour = [0.81, 0.53, 0., 1.];
const DARK_GOLD: Colour = [0.61, 0.33, 0., 1.];
const ORANGE: Colour = [0.796, 0.398, 0.199, 1.];
const RED: Colour = [0.558, 0.207, 0.027, 1.];
const CREAM: Colour = [0.996, 0.796, 0.398, 1.];
const LIGHT_VIOLET: Colour = [0.648, 0.562, 0.784, 1.];
const VIOLET: Colour = [0.437, 0.335, 0.597, 1.];
const SLATE: Colour = [0.308, 0.269, 0.375, 1.];
const PLUM: Colour = [0.566, 0.269, 0.457, 1.];

/// The button texts, in the order the file has them, which is how the program asks for one.
const NEW_GAME: (usize, &str) = (0, "NEW GAME");
const LOAD_GAME: (usize, &str) = (1, "LOAD GAME");
const SAVE_GAME: (usize, &str) = (7, "SAVE GAME");
const QUIT_GAME: (usize, &str) = (17, "QUIT GAME");
const EXIT_PROGRAM: (usize, &str) = (18, "EXIT PROGRAM");
const INGAME_MENU: (usize, &str) = (19, "INGAME MENU");
const LOAD: (usize, &str) = (20, "LOAD");
const SAVE: (usize, &str) = (21, "SAVE");
const DELETE: (usize, &str) = (22, "DELETE");
const MAIN_MENU: (usize, &str) = (60, "MAIN MENU");
const VIDEO: (usize, &str) = (61, "VIDEO");
const CONTROLS: (usize, &str) = (62, "CONTROLS");
const SOUND: (usize, &str) = (63, "SOUND");
const VIDEO_OPTIONS: (usize, &str) = (80, "VIDEO OPTIONS");
const VIDEO_MODE: (usize, &str) = (83, "VIDEO MODE");
const FULL_SCREEN: (usize, &str) = (85, "FULL SCREEN");
const YES: (usize, &str) = (78, "YES");
const NO: (usize, &str) = (79, "NO");
const MOUSE_SPEED: (usize, &str) = (127, "MOUSE SPEED");
const INVERT_MOUSE: (usize, &str) = (128, "INVERT MOUSE");
const ALWAYS_RUN: (usize, &str) = (133, "ALWAYS RUN");
const EFFECTS_VOLUME: (usize, &str) = (140, "EFFECTS VOLUME");
const MUSIC_VOLUME: (usize, &str) = (141, "MUSIC VOLUME");
const RESUME_GAME: (usize, &str) = (145, "RESUME GAME");
const CONFIGURE: (usize, &str) = (170, "CONFIGURE");
/// The credits' five buttons, in the order of the groups.
const GROUPS: [(usize, &str); 5] = [(177, "RAVEN SOFTWARE"), (178, "ACTIVISION"), (179, "ADDITIONAL CREDITS"), (180, "VOICE TALENTS"), (181, "SPECIAL THANKS")];
/// The line of the strings file, from none, that says "CREDITS".
const CREDITS_AT: usize = 280;

/// The words on the screens, read from the data.
#[derive(Default)]
pub struct Words {
    buttons: Vec<String>,
    title: String,
    credits: String,
}

impl Words {
    pub fn read(assets: &mut Assets) -> Self {
        let mut text = |path: &str| assets.read(path).map(|bytes| crate::arena::ui::game_text(&bytes)).unwrap_or_default();
        Self::of(&text(BUTTONS), &text(STRINGS))
    }

    fn of(buttons: &str, strings: &str) -> Self {
        let first_quoted = |line: &str| line.trim().strip_prefix('"')?.split('"').next().map(str::to_owned);
        Self {
            buttons: buttons.lines().filter_map(first_quoted).collect(),
            title: strings.lines().filter_map(first_quoted).find(|l| l.contains("MAIN MENU") && l.contains(':')).unwrap_or_else(|| "ELITE FORCE : MAIN MENU".into()),
            credits: strings.lines().filter_map(first_quoted).nth(CREDITS_AT).filter(|w| !w.is_empty()).unwrap_or_else(|| "CREDITS".into()),
        }
    }

    fn get(&self, (at, plain): (usize, &str)) -> String {
        self.buttons.get(at).filter(|w| !w.is_empty()).cloned().unwrap_or_else(|| plain.to_owned())
    }
}

/// What the screens are built from besides their words.
pub struct Parts {
    pub words: Words,
    pub skills: Vec<Skill>,
    /// The campaign's first level, when the data has it.
    pub first_map: Option<&'static str>,
    /// The credits' groups of sections; none when the data has none.
    pub credits: Vec<Vec<Section>>,
}

/// The screen of this name, for the shared menu.
pub fn menu(name: &str, assets: &mut Assets) -> Option<Menu> {
    let credits = name.starts_with("credits");
    if !NAMES.contains(&name) && !credits {
        return None;
    }
    let first = super::skill::NEW_GAME.first_map;
    let parts = Parts { words: Words::read(assets), skills: (super::skill::NEW_GAME.skills)(assets), first_map: assets.contains(&format!("maps/{first}.bsp")).then_some(first), credits: if credits || name == "main" { super::credits::read(assets) } else { Vec::new() } };
    build(name, &parts)
}

const NAMES: &[&str] = &["main", IN_PLAY, "skill", SAVES.load, SAVES.save, SAVES.delete, "settings", "video", "sound", "movement", "weapons"];

pub fn build(name: &str, parts: &Parts) -> Option<Menu> {
    let words = &parts.words;
    let mut page = Page::new(name);
    match name {
        "main" => {
            page.title(&words.title);
            // The map first: the frame's bars lie over it.
            page.map();
            page.frame();
            if parts.first_map.is_some() {
                page.button((129., 62.), words.get(NEW_GAME), "pushmenu skill");
            }
            page.button((129., 86.), words.get(LOAD_GAME), "pushmenu loadgame");
            page.button((129., 109.), words.get(CONFIGURE), "pushmenu settings");
            if !parts.credits.is_empty() {
                page.button((305., 86.), words.credits.clone(), "pushmenu credits");
            }
            page.button((305., 109.), words.get(EXIT_PROGRAM), "quit");
            // ArenaVM's own, for testing.
            page.coloured((481., 86.), "MAP LIST".into(), "maps", DARK_GOLD, GOLD);
        }
        IN_PLAY => {
            page.over_the_level();
            page.title(&words.get(INGAME_MENU));
            // The map first: the frame's bars lie over it.
            page.map();
            page.frame();
            page.button((129., 62.), words.get(RESUME_GAME), "popmenu");
            page.button((129., 86.), words.get(SAVE_GAME), "pushmenu savegame");
            page.button((129., 109.), words.get(LOAD_GAME), "pushmenu loadgame");
            page.button((305., 62.), words.get(CONFIGURE), "pushmenu settings");
            page.button((305., 86.), words.get(MAIN_MENU), "disconnect");
            page.button((305., 109.), words.get(QUIT_GAME), "quit");
        }
        "skill" => {
            page.title(&words.get(NEW_GAME));
            page.frame();
            let first = parts.first_map?;
            for (at, skill) in parts.skills.iter().enumerate() {
                let top = 208. + 48. * at as f32;
                page.button((223., top), skill.name.clone(), &format!("set skill {};set handicap {};map {first}", skill.skill, skill.health));
                page.text([120., top + 20., 336., 16.], skill.note.clone(), "tiny", CREAM, Place::Centre);
            }
            page.back((129., 430.));
        }
        "loadgame" | "savegame" => {
            let saving = name == SAVES.save;
            page.title(&words.get(if saving { SAVE_GAME } else { LOAD_GAME }));
            page.button((129., 430.), words.get(if saving { SAVE } else { LOAD }), SAVES.pick);
            page.button((305., 430.), words.get(DELETE), "pushmenu deletesavegame");
            page.back((481., 430.));
        }
        "deletesavegame" => {
            page.title(&words.get(DELETE));
            page.text([120., 200., 400., 20.], "DELETE SAVED GAME?".into(), "medium", CREAM, Place::Centre);
            page.button((129., 300.), words.get(YES), &format!("{};popmenu", SAVES.erase));
            page.button((381., 300.), words.get(NO), "popmenu");
        }
        "settings" => {
            page.title(&words.get(CONFIGURE));
            page.tick([200., 150., 240., 16.], words.get(INVERT_MOUSE), "m_invert_pitch");
            page.tick([200., 182., 240., 16.], words.get(ALWAYS_RUN), "cl_run");
            // The bar stands under its name, in the buttons' column, where Down and Up reach it.
            page.text([200., 210., 240., 16.], words.get(MOUSE_SPEED), "medium", CREAM, Place::Centre);
            page.slider([260., 232., 120., 14.], "sensitivity", (1., 15.), 1.);
            page.button((255., 260.), words.get(VIDEO), "pushmenu video");
            page.button((255., 288.), words.get(SOUND), "pushmenu sound");
            page.button((255., 316.), words.get(CONTROLS), "pushmenu movement");
            page.back((481., 430.));
        }
        "video" => {
            page.title(&words.get(VIDEO_OPTIONS));
            page.tick([200., 160., 240., 16.], words.get(FULL_SCREEN), options::FULLSCREEN);
            page.text([200., 202., 140., 16.], words.get(VIDEO_MODE), "medium", CREAM, Place::Left);
            page.sizes([350., 200., 130., 18.]);
            page.back((481., 430.));
        }
        "sound" => {
            page.title(&words.get(SOUND));
            for (top, label, setting) in [(160., EFFECTS_VOLUME, options::EFFECTS), (200., MUSIC_VOLUME, options::MUSIC)] {
                page.text([180., top, 170., 16.], words.get(label), "medium", CREAM, Place::Left);
                page.slider([360., top, 130., 16.], setting, (0., 1.), 0.1);
            }
            page.tick([180., 240., 240., 16.], "MUTE ALL SOUND".into(), options::MUTE);
            page.back((481., 430.));
        }
        "credits" => {
            page.title(&words.credits);
            page.frame();
            for (at, group) in GROUPS.iter().enumerate().take(parts.credits.len()) {
                page.button((223., 208. + 36. * at as f32), words.get(*group), &format!("pushmenu credits{at}_0"));
            }
            page.back((129., 430.));
        }
        _ if name.starts_with("credits") => {
            let (group, at) = name.strip_prefix("credits")?.split_once('_')?;
            let (group, at) = (group.parse::<usize>().ok()?, at.parse::<usize>().ok()?);
            let sections = parts.credits.get(group)?;
            let section = sections.get(at)?;
            page.title(&words.get(*GROUPS.get(group)?));
            page.text([40., 52., 560., 16.], section.heading.clone(), "medium", ORANGE, Place::Left);
            for (row, [name, did, more]) in section.rows.iter().enumerate() {
                let top = 76. + 12.5 * row as f32;
                page.text([40., top, 190., 13.], name.clone(), "tiny", WHITE, Place::Left);
                // A third column carries on what the second says.
                let did = if more.is_empty() { did.clone() } else { format!("{did} {more}") };
                page.text([236., top, 400., 13.], did, "tiny", CREAM, Place::Left);
            }
            if at > 0 {
                page.button((129., 440.), "PREVIOUS".into(), &format!("transitionmenu credits{group}_{}", at - 1));
            }
            if at + 1 < sections.len() {
                page.button((305., 440.), "NEXT".into(), &format!("transitionmenu credits{group}_{}", at + 1));
            }
            page.back((481., 440.));
        }
        "movement" | "weapons" => {
            let weapons = name == "weapons";
            page.title(&words.get(CONTROLS));
            page.table(keys(weapons));
            // The other half of the commands.
            page.button((129., 430.), if weapons { "MOVEMENT".into() } else { "WEAPONS".into() }, if weapons { "transitionmenu movement" } else { "transitionmenu weapons" });
            page.back((481., 430.));
        }
        _ => return None,
    }
    Some(page.0)
}

/// The commands of the controls page: the weapons and what fires them, or everything else.
fn keys(weapons: bool) -> Vec<(String, String)> {
    let armed = |command: &str| super::controls::WEAPONS.contains(&command) || ["+attack", "+altattack", "+zoom"].contains(&command);
    super::controls::DEFAULTS.iter().map(|(command, _)| *command).filter(|c| !c.starts_with("arenavm_") && armed(c) == weapons).map(|c| (label(c), c.to_owned())).collect()
}

fn label(command: &str) -> String {
    let plain = match command {
        "+forward" => "Forward",
        "+back" => "Back",
        "+left" => "Turn left",
        "+right" => "Turn right",
        "+moveleft" => "Step left",
        "+moveright" => "Step right",
        "+speed" => "Walk",
        "+moveup" => "Jump",
        "+movedown" => "Crouch",
        "+use" => "Use",
        "+lookup" => "Look up",
        "+lookdown" => "Look down",
        "centerview" => "Centre view",
        "+objectives_score" => "Objectives",
        "ui_quicksave" => "Quick save",
        "ui_quickload" => "Quick load",
        "+attack" => "Fire",
        "+altattack" => "Alt fire",
        "+zoom" => "Zoom",
        "weapprev" => "Previous weapon",
        "weapnext" => "Next weapon",
        _ => return command.replacen("weapon", "Weapon", 1),
    };
    plain.to_owned()
}

enum Place {
    Left,
    Right,
    Centre,
}

struct Page(Menu);

impl Page {
    fn new(name: &str) -> Self {
        Self(Menu { name: name.to_owned(), size: (640., 480.), fullscreen: true, ..Menu::default() })
    }

    /// The level stays in view, darkened.
    fn over_the_level(&mut self) {
        self.0.fullscreen = false;
        self.0.bg = [0., 0., 0., 0.8];
    }

    fn text(&mut self, rect: [f32; 4], title: String, font: &str, fg: Colour, place: Place) {
        let (center_x, right) = match place {
            Place::Left => (false, false),
            Place::Right => (false, true),
            Place::Centre => (true, false),
        };
        self.0.widgets.push(Widget { rect, title, font: font.into(), fg, center_x, right, ..Widget::default() });
    }

    fn title(&mut self, words: &str) {
        self.text([110., 18., 500., 28.], words.to_owned(), "big", ORANGE, Place::Right);
    }

    fn solid(&mut self, colour: Colour, rect: [f32; 4]) {
        self.0.widgets.push(Widget { rect, bg: colour, ..Widget::default() });
    }

    /// A picture in a colour. A width or height below nothing turns it over.
    fn picture(&mut self, shader: &str, colour: Colour, rect: [f32; 4]) {
        self.0.widgets.push(Widget { rect, shader: shader.into(), tint: Some(colour), ..Widget::default() });
    }

    /// One of the game's buttons: the round end, the bar, and its words in small black letters.
    fn coloured(&mut self, (x, y): (f32, f32), words: String, command: &str, colour: Colour, lit: Colour) {
        self.0.widgets.push(Widget {
            rect: [x, y, 130., 18.],
            shader: "menu/new/bar1".into(),
            lead: "menu/common/barbuttonleft".into(),
            tint: Some(colour),
            hover_tint: Some(lit),
            commands: vec![command.to_owned()],
            click_sound: CLICK.into(),
            ..Widget::default()
        });
        self.text([x + 5., y + 3., 120., 14.], words, "tiny", BLACK, Place::Left);
    }

    fn button(&mut self, at: (f32, f32), words: String, command: &str) {
        self.coloured(at, words, command, VIOLET, LIGHT_VIOLET);
    }

    fn back(&mut self, at: (f32, f32)) {
        self.button(at, "BACK".into(), "popmenu");
    }

    fn tick(&mut self, rect: [f32; 4], title: String, cvar: &str) {
        self.0.widgets.push(Widget { kind: "checkbox".into(), rect, title, font: "medium".into(), fg: CREAM, hover_fg: Some(WHITE), cvar: cvar.into(), click_sound: CLICK.into(), ..Widget::default() });
    }

    /// A bar that is dragged with the mouse, or moved a step at a time by the keys and controller.
    fn slider(&mut self, rect: [f32; 4], setting: &str, range: (f32, f32), step: f32) {
        self.0.widgets.push(Widget { kind: "slider".into(), rect, fg: GOLD, cvar: setting.into(), range: Some(range), step, ..Widget::default() });
    }

    /// A button that shows the window's size and takes the next one when pressed.
    fn sizes(&mut self, [x, y, width, height]: [f32; 4]) {
        let choices = crate::preferences::SIZES.iter().enumerate().map(|(at, (w, h))| (format!("{w} X {h}"), format!("set {} {at}", options::WINDOW_SIZE))).collect();
        self.0.widgets.push(Widget { kind: "switchbox".into(), rect: [x, y, width, height], bg: VIOLET, hover_bg: Some(LIGHT_VIOLET), font: "tiny".into(), fg: BLACK, center_x: true, center_y: true, choices, click_sound: CLICK.into(), ..Widget::default() });
    }

    fn table(&mut self, rows: Vec<(String, String)>) {
        self.0.widgets.push(Widget { rect: [60., 80., 520., 330.], font: "tiny".into(), fg: CREAM, rows, item_height: 17., ..Widget::default() });
        // Said while a key is waited for; the table shows it then.
        self.text([60., 412., 520., 14.], "PRESS A KEY. ESCAPE CANCELS, BACKSPACE CLEARS.".into(), "tiny", GOLD, Place::Centre);
        if let Some(last) = self.0.widgets.last_mut() {
            last.name = "presskey".into();
        }
        self.0.on_show.push("globalwidgetcommand presskey disable".into());
    }

    /// The bars and brackets round the page, as the program lays them out.
    fn frame(&mut self) {
        self.solid(ORANGE, [482., 136., 108., 18.]);
        self.picture("menu/common/barbuttonleft", ORANGE, [586., 136., -19., 18.]);
        self.solid(ORANGE, [30., 203., 47., 186.]);
        for (words, x, y) in [("7617", 74., 66.), ("4396", 74., 84.), ("81453", 74., 188.), ("93433", 74., 206.), ("431108", 74., 395.), ("2112", 584., 142.)] {
            self.text([x - 60., y, 60., 12.], words.into(), "tiny", if x > 500. { BLACK } else { ORANGE }, Place::Right);
        }
        // The outer bracket, left then right.
        for (x, turned) in [(105., 1.), (485., -1.)] {
            let bar = if turned > 0. { 105. } else { 493. };
            self.picture("menu/common/corner_lu", PLUM, [x, 169., 16. * turned, 16.]);
            self.solid(PLUM, [bar, 185., 8., 87.]);
            self.solid(RED, [bar, 275., 8., 10.]);
            self.solid(GOLD, [if turned > 0. { 107. } else { 493. }, 288., 6., 21.]);
            self.solid(RED, [bar, 312., 8., 10.]);
            self.solid(PLUM, [bar, 325., 8., 87.]);
            self.picture("menu/common/corner_lu", PLUM, [x, 412., 16. * turned, -16.]);
        }
        for (shader, x, y, w) in [("sm_top", 84., 188., -32.), ("sm_bottom", 84., 392., -32.), ("sm_top", 458., 188., 32.), ("sm_bottom", 458., 392., 32.)] {
            self.picture(&format!("menu/common/{shader}"), SLATE, [x, y, w, 32.]);
        }
        self.solid(SLATE, [114., 188., 346., 18.]);
        self.solid(SLATE, [114., 396., 346., 8.]);
        for x in [96., 462.] {
            self.solid(SLATE, [x, 206., 16., 66.]);
            self.solid(SLATE, [x, 275., 16., 50.]);
            self.solid(SLATE, [x, 328., 16., 66.]);
        }
    }

    fn map(&mut self) {
        self.picture("menu/special/quadrants", WHITE, [168., 168., 256., 256.]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::ui::Ui;

    fn parts() -> Parts {
        let skill = |name: &str, skill, health| Skill { name: name.into(), note: format!("for {name}"), skill, health };
        let skills = vec![skill("SOFT", 0, 200.), skill("ONE", 0, 100.), skill("TWO", 1, 100.), skill("THREE", 2, 100.)];
        Parts { words: Words::default(), skills, first_map: Some("borg1"), credits: credits() }
    }

    fn credits() -> Vec<Vec<Section>> {
        let section = |heading: &str| Section { heading: heading.into(), rows: vec![["A".into(), "did".into(), "more".into()]; 28] };
        (0..5).map(|_| vec![section("ONE"), section("TWO")]).collect()
    }

    fn commands(menu: &Menu) -> Vec<&str> {
        menu.widgets.iter().flat_map(|w| w.commands.iter().map(String::as_str)).collect()
    }

    /// The words a screen's buttons hand the engine, and the settings they leave.
    fn press(command: &str) -> (Vec<String>, String) {
        let mut ui = Ui::default();
        let mut out = Vec::new();
        ui.run(&mut Assets::fixture(), command, &mut out);
        (out.into_iter().map(|w| w.join(" ")).collect(), ui.settings.get("skill"))
    }

    /// TC-5 (R-EF-009.C1): New Game is in the game's own menu, asks the skill and starts borg1 on it.
    #[test]
    fn new_game_asks_the_skill_and_starts_the_campaign() {
        let main = build("main", &parts()).unwrap();
        assert_eq!(commands(&main), ["pushmenu skill", "pushmenu loadgame", "pushmenu settings", "pushmenu credits", "quit", "maps"]);
        let skill = build("skill", &parts()).unwrap();
        let chosen = [(0, 200), (0, 100), (1, 100), (2, 100)].map(|(skill, health)| format!("set skill {skill};set handicap {health};map borg1"));
        assert_eq!(commands(&skill), [&chosen[0], &chosen[1], &chosen[2], &chosen[3], "popmenu"]);
        assert_eq!(press(&chosen[3]), (vec!["map borg1".to_owned()], "2".to_owned()));
        assert_eq!(press("maps").0, ["maps"]);
        let without = Parts { first_map: None, ..parts() };
        assert_eq!(commands(&build("main", &without).unwrap())[0], "pushmenu loadgame", "data without the level");
    }

    /// TC-5 (R-EF-009.C1): in play the menu resumes, saves, loads, sets and leaves.
    #[test]
    fn the_menu_in_play_has_resume_save_and_load() {
        let menu = build(IN_PLAY, &parts()).unwrap();
        assert_eq!(commands(&menu), ["popmenu", "pushmenu savegame", "pushmenu loadgame", "pushmenu settings", "disconnect", "quit"]);
        assert!(!menu.fullscreen && menu.bg[3] > 0.);
    }

    /// TC-5 (R-EF-009.C1): no button leads nowhere, and every screen has a way back.
    #[test]
    fn no_button_is_dead() {
        let pages = (0..5).flat_map(|g| (0..2).map(move |s| format!("credits{g}_{s}")));
        let all = NAMES.iter().map(|n| (*n).to_owned()).chain(["credits".to_owned()]).chain(pages).collect::<Vec<_>>();
        for name in &all {
            let menu = build(name, &parts()).unwrap();
            assert_eq!(&menu.name, name);
            for command in commands(&menu).iter().flat_map(|c| c.split(';')) {
                let mut words = command.split(' ');
                match words.next().unwrap() {
                    "pushmenu" | "transitionmenu" => assert!(all.iter().any(|n| Some(n.as_str()) == words.clone().next()), "{command}"),
                    other => assert!(["popmenu", "quit", "maps", "set", "map", "disconnect", SAVES.pick, SAVES.erase].contains(&other), "{command}"),
                }
            }
            if !["main", IN_PLAY].contains(&name.as_str()) {
                assert!(commands(&menu).iter().any(|c| c.contains("popmenu")), "{name}");
            }
        }
        assert!(build("credits5_0", &parts()).is_none() && build("credits0_2", &parts()).is_none());
    }

    /// TC-6 (R-EF-009.C10): video and sound are under Configure, on the settings the engine reads.
    #[test]
    fn video_and_sound_are_under_configure() {
        let settings = build("settings", &parts()).unwrap();
        assert_eq!(commands(&settings), ["pushmenu video", "pushmenu sound", "pushmenu movement", "popmenu"]);
        let setting = |name: &str| build(name, &parts()).unwrap().widgets.iter().filter(|w| !w.cvar.is_empty()).map(|w| (w.cvar.clone(), w.step > 0.)).collect::<Vec<_>>();
        assert_eq!(setting("sound"), [(options::EFFECTS.to_owned(), true), (options::MUSIC.to_owned(), true), (options::MUTE.to_owned(), false)]);
        assert_eq!(setting("video"), [(options::FULLSCREEN.to_owned(), false)]);
        let video = build("video", &parts()).unwrap();
        let sizes = video.widgets.iter().find(|w| w.kind == "switchbox").unwrap();
        assert_eq!(sizes.choices.len(), crate::preferences::SIZES.len());
        assert_eq!(sizes.choices[3], ("1280 X 720".to_owned(), "set arenavm_windowsize 3".to_owned()));
    }

    /// TC-6 (R-EF-009.C10): Down and Up reach the mouse's bar, which stands in the buttons' column.
    #[test]
    fn the_mouse_bar_is_in_the_column_the_keys_walk() {
        let settings = build("settings", &parts()).unwrap();
        let centre = |w: &Widget| w.rect[0] + w.rect[2] * 0.5;
        let video = settings.widgets.iter().find(|w| w.commands.first().is_some_and(|c| c == "pushmenu video")).unwrap();
        let bar = settings.widgets.iter().find(|w| w.kind == "slider").unwrap();
        assert!((centre(bar) - centre(video)).abs() < 1., "{} and {}", centre(bar), centre(video));
    }

    /// TC-6 (R-EF-009.C10): the credits list every section of every group; without them, no button.
    #[test]
    fn the_credits_are_listed_by_group_and_section() {
        let page = build("credits", &parts()).unwrap();
        assert_eq!(commands(&page), ["pushmenu credits0_0", "pushmenu credits1_0", "pushmenu credits2_0", "pushmenu credits3_0", "pushmenu credits4_0", "popmenu"]);
        let first = build("credits2_0", &parts()).unwrap();
        assert_eq!(commands(&first), ["transitionmenu credits2_1", "popmenu"]);
        assert!(first.widgets.iter().any(|w| w.title == "ONE") && first.widgets.iter().filter(|w| w.title == "did more").count() == 28);
        assert!(first.widgets.iter().all(|w| w.rect[1] + w.rect[3] <= 480.), "all on the page");
        assert_eq!(commands(&build("credits2_1", &parts()).unwrap()), ["transitionmenu credits2_0", "popmenu"]);
        let without = Parts { credits: Vec::new(), ..parts() };
        assert!(!commands(&build("main", &without).unwrap()).contains(&"pushmenu credits"));
    }

    #[test]
    fn every_command_has_a_key_to_set() {
        let listed = keys(false).into_iter().chain(keys(true)).map(|(_, c)| c).collect::<Vec<_>>();
        let all = super::super::controls::DEFAULTS.iter().map(|d| d.0).filter(|c| !c.starts_with("arenavm_")).collect::<Vec<_>>();
        assert_eq!(listed.len(), all.len());
        assert!(all.iter().all(|c| listed.iter().any(|l| l == c)));
        assert!(keys(false).len() * 17 + 18 <= 330 && keys(true).len() * 17 + 18 <= 330, "each page holds its rows");
    }

    /// TC-5 (R-EF-009.C1): the words are the data's own.
    #[test]
    fn the_words_are_the_datas() {
        let words = Words::of("// x\r\n\"NEUES SPIEL\"\t\"d\"\r\n\"LADEN\" \"d\"\r\n", "\"A\"\r\n\"ELITE FORCE : MAIN MENU\"\r\n");
        assert_eq!((words.get(NEW_GAME), words.get(LOAD_GAME), words.get(CONFIGURE)), ("NEUES SPIEL".into(), "LADEN".into(), "CONFIGURE".into()));
        assert_eq!(words.title, "ELITE FORCE : MAIN MENU");
        assert_eq!(words.credits, "CREDITS");
    }
}
