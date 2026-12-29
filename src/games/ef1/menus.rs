//! The game's own menu. It has no screen files: its program draws it (`efuix86.dll`, read, not
//! run). Here the same screens are built as the shared menu's widgets, from the data's pictures,
//! letters and button texts, on the 640x480 page. Places, sizes and colours of the buttons and the
//! frame are the program's; where the titles and the other pages' contents stand is assumed.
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
const CONTROLS: (usize, &str) = (62, "CONTROLS");
const YES: (usize, &str) = (78, "YES");
const NO: (usize, &str) = (79, "NO");
const MOUSE_SPEED: (usize, &str) = (127, "MOUSE SPEED");
const INVERT_MOUSE: (usize, &str) = (128, "INVERT MOUSE");
const ALWAYS_RUN: (usize, &str) = (133, "ALWAYS RUN");
const RESUME_GAME: (usize, &str) = (145, "RESUME GAME");
const CONFIGURE: (usize, &str) = (170, "CONFIGURE");

/// The words on the screens, read from the data.
#[derive(Default)]
pub struct Words {
    buttons: Vec<String>,
    title: String,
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
}

/// The screen of this name, for the shared menu.
pub fn menu(name: &str, assets: &mut Assets) -> Option<Menu> {
    if !NAMES.contains(&name) {
        return None;
    }
    let first = super::skill::NEW_GAME.first_map;
    let parts = Parts { words: Words::read(assets), skills: (super::skill::NEW_GAME.skills)(assets), first_map: assets.contains(&format!("maps/{first}.bsp")).then_some(first) };
    build(name, &parts)
}

const NAMES: &[&str] = &["main", IN_PLAY, "skill", SAVES.load, SAVES.save, SAVES.delete, "settings", "movement", "weapons"];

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
            page.text([200., 214., 140., 16.], words.get(MOUSE_SPEED), "medium", CREAM, Place::Left);
            page.0.widgets.push(Widget { kind: "slider".into(), rect: [350., 214., 120., 16.], fg: GOLD, cvar: "sensitivity".into(), range: Some((1., 15.)), ..Widget::default() });
            page.button((255., 260.), words.get(CONTROLS), "pushmenu movement");
            page.back((481., 430.));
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
        Parts { words: Words::default(), skills, first_map: Some("borg1") }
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
        assert_eq!(commands(&main), ["pushmenu skill", "pushmenu loadgame", "pushmenu settings", "quit", "maps"]);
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
        for name in NAMES {
            let menu = build(name, &parts()).unwrap();
            assert_eq!(&menu.name, name);
            for command in commands(&menu).iter().flat_map(|c| c.split(';')) {
                let mut words = command.split(' ');
                match words.next().unwrap() {
                    "pushmenu" | "transitionmenu" => assert!(NAMES.contains(&words.next().unwrap()), "{command}"),
                    other => assert!(["popmenu", "quit", "maps", "set", "map", "disconnect", SAVES.pick, SAVES.erase].contains(&other), "{command}"),
                }
            }
            if !["main", IN_PLAY].contains(name) {
                assert!(commands(&menu).iter().any(|c| c.contains("popmenu")), "{name}");
            }
        }
        assert!(build("credits", &parts()).is_none());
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
    }
}
