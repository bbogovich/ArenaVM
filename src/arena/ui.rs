//! The game's interface files: `.urc` screens, drawn on a 640 by 480 page, with bitmap fonts and
//! the string table. Used for the HUD and the menus.
use crate::assets::Assets;
use crate::texture::MaterialSpec;
use macroquad::prelude::*;
use std::collections::BTreeMap;
use std::rc::Rc;

#[derive(Clone, Debug, Default)]
pub struct Widget {
    pub kind: String,
    pub name: String,
    pub rect: [f32; 4],
    pub title: String,
    pub font: String,
    pub fg: [f32; 4],
    pub bg: [f32; 4],
    pub shader: String,
    pub hover_shader: String,
    pub pressed_shader: String,
    pub commands: Vec<String>,
    pub hover_commands: Vec<String>,
    pub hover_exit: Vec<String>,
    pub stat: String,
    /// A pull-down's choices: the words of each and the command that takes it.
    pub choices: Vec<(String, String)>,
    pub max_stat: String,
    /// The words the game sends for it (`playerstatconfigstring`), as the name on the health bar.
    pub words_of: String,
    pub bar: Option<(f32, f32)>,
    pub bar_shader: String,
    pub bar_repeat: bool,
    pub center_x: bool,
    pub center_y: bool,
    pub right: bool,
    pub order: i32,
    pub click_sound: String,
    pub hover_sound: String,
    pub linked_title: String,
    /// A table's rows, as (words, command), and its line heights. Bind tables list commands.
    pub rows: Vec<(String, String)>,
    pub header_height: f32,
    pub item_height: f32,
    /// Colours for a widget under the pointer, and for one that stays pressed, as tabs do.
    pub hover_fg: Option<[f32; 4]>,
    pub hover_bg: Option<[f32; 4]>,
    pub armed_fg: Option<[f32; 4]>,
    pub armed_bg: Option<[f32; 4]>,
    pub stay_pressed: bool,
    pub shadow: [f32; 4],
    /// Colours an image is drawn in: normally, under the pointer, and pressed.
    pub tint: Option<[f32; 4]>,
    /// A picture for a button's round end, square, hanging off its left side and coloured as it.
    pub lead: String,
    pub hover_tint: Option<[f32; 4]>,
    pub armed_tint: Option<[f32; 4]>,
    /// A level thread a button starts, as the credits' way back to the menu does.
    pub server_thread: String,
    /// The setting a checkbox or slider shows and changes, and how.
    pub cvar: String,
    /// How far the keys or a controller move a slider at a time; nothing for the mouse alone.
    pub step: f32,
    pub checked_shader: String,
    pub unchecked_shader: String,
    pub checked_command: String,
    pub unchecked_command: String,
    pub range: Option<(f32, f32)>,
    /// Moves the widget makes after its screen opens, as (x, y, seconds), and whether they repeat.
    pub moves: Vec<(f32, f32, f32)>,
    pub repeat: bool,
    /// Shown only while another widget, named here, is enabled. ArenaVM's own additions use it.
    pub shown_with: String,
    /// A `RenderModel` widget's model and camera.
    pub view: super::ui_model::View,
    /// A `RadarDialog`'s parts.
    pub dial: super::radar::Dial,
    /// `cvarvisibility`: shown only while a setting compares so. `cvarcheckdisable`: greyed out
    /// in `disabledfgcolor`, and not chosen, while a setting compares so.
    pub shown_if: Option<Condition>,
    pub disabled_if: Option<Condition>,
    pub disabled_fg: Option<[f32; 4]>,
}

/// A test of a setting against a value, as `g_secretCount 10 <`: equal when no comparison is
/// given; numbers compare as numbers.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Condition {
    pub cvar: String,
    pub value: String,
    pub op: String,
}

impl Condition {
    fn read(parts: &[String]) -> Option<Self> {
        Some(Self {
            cvar: parts.get(1)?.to_ascii_lowercase(),
            value: parts.get(2).cloned().unwrap_or_default(),
            op: parts.get(3).cloned().unwrap_or_else(|| "==".into()),
        })
    }
    pub fn holds(&self, settings: &Settings) -> bool {
        let have = settings.get(&self.cvar);
        let order = match (have.trim().parse::<f32>().ok().or(Some(0.).filter(|_| have.is_empty())), self.value.trim().parse::<f32>()) {
            (Some(a), Ok(b)) => a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal),
            _ => have.to_ascii_lowercase().cmp(&self.value.to_ascii_lowercase()),
        };
        use std::cmp::Ordering::*;
        match self.op.as_str() {
            "<" => order == Less,
            "<=" => order != Greater,
            ">" => order == Greater,
            ">=" => order != Less,
            "!=" => order != Equal,
            _ => order == Equal,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Menu {
    pub name: String,
    pub size: (f32, f32),
    pub bg: [f32; 4],
    pub align: (String, String),
    pub fullscreen: bool,
    pub no_escape: bool,
    pub widgets: Vec<Widget>,
    pub on_show: Vec<String>,
    /// `depth`: of two screens, the one with the smaller is in front.
    pub depth: f32,
    /// What fills the screen behind a full-screen menu.
    pub fill: Option<[f32; 4]>,
}

/// The game's own letters, the usual and the small; where it has none, the plain ones are drawn.
pub(super) fn fonts() -> (&'static str, &'static str) {
    crate::games::active().rules.fonts.unwrap_or_default()
}

fn number(words: &[String], at: usize) -> f32 {
    words.get(at).and_then(|w| w.parse().ok()).unwrap_or(0.)
}
/// Three numbers in one quoted word, as "176 0 -85".
fn triple(text: &str) -> Vec3 {
    let mut v = text.split_whitespace().map(|n| n.parse::<f32>().unwrap_or(0.));
    vec3(v.next().unwrap_or(0.), v.next().unwrap_or(0.), v.next().unwrap_or(0.))
}
fn colour(words: &[String]) -> [f32; 4] {
    [number(words, 1), number(words, 2), number(words, 3), number(words, 4)]
}

/// Split a line into words with quotes kept together, and `\"` allowed inside them.
fn words(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {}
            '/' if chars.peek() == Some(&'/') => break,
            '"' => {
                let mut word = String::new();
                while let Some(q) = chars.next() {
                    match q {
                        '\\' if chars.peek() == Some(&'"') => {
                            chars.next();
                            word.push('"');
                        }
                        '"' => break,
                        q => word.push(q),
                    }
                }
                out.push(word);
            }
            '{' | '}' => out.push(c.to_string()),
            c => {
                let mut word = c.to_string();
                while let Some(&n) = chars.peek() {
                    if n.is_whitespace() || n == '{' || n == '}' {
                        break;
                    }
                    word.push(n);
                    chars.next();
                }
                out.push(word);
            }
        }
    }
    out
}

pub fn parse(text: &str, read: &mut dyn FnMut(&str) -> Option<String>) -> Menu {
    let mut menu = Menu::default();
    let mut current: Option<Widget> = None;
    let mut pending_kind = String::new();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    lines.reverse();
    while let Some(line) = lines.pop() {
        let parts = words(&line);
        let Some(first) = parts.first() else { continue };
        let key = first.to_ascii_lowercase();
        if key == "include" {
            if let Some(inner) = parts.get(1).and_then(|p| read(&p.replace('\\', "/").to_ascii_lowercase())) {
                // An included part ends with its own `end.`, which only ends that part.
                lines.extend(inner.lines().rev().filter(|l| l.trim() != "end.").map(str::to_owned));
            }
            continue;
        }
        if key == "end." {
            break;
        }
        if key == "resource" {
            pending_kind.clear();
            continue;
        }
        if key == "{" {
            current = Some(Widget { kind: std::mem::take(&mut pending_kind), fg: [1.; 4], ..Widget::default() });
            continue;
        }
        if key == "}" {
            menu.widgets.extend(current.take());
            continue;
        }
        let Some(widget) = current.as_mut() else {
            match key.as_str() {
                "menu" => {
                    menu.name = parts.get(1).cloned().unwrap_or_default().to_ascii_lowercase();
                    menu.size = (number(&parts, 2), number(&parts, 3));
                }
                "bgcolor" => menu.bg = colour(&parts),
                "fullscreen" => menu.fullscreen = number(&parts, 1) != 0.,
                "bgfill" => menu.fill = Some(colour(&parts)),
                "depth" => menu.depth = number(&parts, 1),
                "noescape" => menu.no_escape = number(&parts, 1) != 0.,
                "align" => {
                    let a = parts.get(1).cloned().unwrap_or_default().to_ascii_lowercase();
                    let b = parts.get(2).cloned().unwrap_or_default().to_ascii_lowercase();
                    menu.align = (a, b);
                }
                "showcommand" | "pushcommand" => menu.on_show.extend(parts.get(1).cloned()),
                _ if parts.len() == 1 => pending_kind = key,
                _ => {}
            }
            continue;
        };
        let value = parts.get(1).cloned().unwrap_or_default();
        match key.as_str() {
            "name" => widget.name = value.to_ascii_lowercase(),
            "rect" => widget.rect = [number(&parts, 1), number(&parts, 2), number(&parts, 3), number(&parts, 4)],
            "title" => widget.title = value,
            "font" => widget.font = value.to_ascii_lowercase(),
            "fgcolor" => widget.fg = colour(&parts),
            "bgcolor" => widget.bg = colour(&parts),
            "shader" => widget.shader = value.to_ascii_lowercase(),
            "hovershader" => widget.hover_shader = value.to_ascii_lowercase(),
            "pressedshader" => widget.pressed_shader = value.to_ascii_lowercase(),
            "stuffcommand" => widget.commands.push(value),
            "hovercommand" => widget.hover_commands.push(value),
            "hoverexitcommand" => widget.hover_exit.push(value),
            "playerstat" => widget.stat = value.to_ascii_lowercase(),
            "playerstatconfigstring" => widget.words_of = value.to_ascii_lowercase(),
            "maxplayerstat" => widget.max_stat = value.to_ascii_lowercase(),
            "statbar" => widget.bar = Some((number(&parts, 2), number(&parts, 3))),
            "statbar_shader" => widget.bar_shader = value.to_ascii_lowercase(),
            "statbar_repeatshader" => {
                widget.bar_shader = value.to_ascii_lowercase();
                widget.bar_repeat = true;
            }
            "horizontaljustify" => {
                let v = value.to_ascii_lowercase();
                widget.center_x = v == "center";
                widget.right = v == "right";
            }
            "verticaljustify" => widget.center_y = value.eq_ignore_ascii_case("center"),
            "ordernumber" => widget.order = number(&parts, 1) as i32,
            "clicksound" => widget.click_sound = value.to_ascii_lowercase(),
            "hoversound" => widget.hover_sound = value.to_ascii_lowercase(),
            "addrow" => widget.rows.push((value, parts.get(2).cloned().unwrap_or_default().to_ascii_lowercase())),
            "headerheight" => widget.header_height = number(&parts, 1),
            "itemheight" => widget.item_height = number(&parts, 1),
            "hoverfgcolor" => widget.hover_fg = Some(colour(&parts)),
            "hoverbgcolor" => widget.hover_bg = Some(colour(&parts)),
            "armedfgcolor" => widget.armed_fg = Some(colour(&parts)),
            "armedbgcolor" => widget.armed_bg = Some(colour(&parts)),
            "staypressed" => widget.stay_pressed = true,
            "textshadowcolor" => widget.shadow = colour(&parts),
            "shadercolor" => widget.tint = Some(colour(&parts)),
            "hovershadercolor" => widget.hover_tint = Some(colour(&parts)),
            "armedshadercolor" => widget.armed_tint = Some(colour(&parts)),
            "serverthreadtorun" => widget.server_thread = value,
            "linkcvar" => widget.cvar = value.to_ascii_lowercase(),
            "checked_shader" => widget.checked_shader = value.to_ascii_lowercase(),
            "unchecked_shader" => widget.unchecked_shader = value.to_ascii_lowercase(),
            "checked_command" => widget.checked_command = value,
            "unchecked_command" => widget.unchecked_command = value,
            "setrange" => widget.range = Some((number(&parts, 1), number(&parts, 2))),
            "mwc_moveto" => widget.moves.push((number(&parts, 1), number(&parts, 2), number(&parts, 3))),
            "mwc_restart" => widget.repeat = true,
            "rendermodel" => widget.view.model = value.to_ascii_lowercase(),
            "rendermodeloffset" => widget.view.offset = triple(&value),
            "rendermodelrotateoffset" => widget.view.rotate_offset = triple(&value),
            "rendermodelangles" => widget.view.angles = triple(&value),
            "rendermodelanimation" => widget.view.animation = value.to_ascii_lowercase(),
            "rendermodelfov" => widget.view.fov = (number(&parts, 1), number(&parts, 2)),
            // A pull-down's choices: `option "words" "command" value` of its box, and
            // `addpopup "menu" "words" command "command"` of the arrow beside it.
            "option" => widget.choices.push((value, parts.get(2).cloned().unwrap_or_default())),
            "addpopup" => widget.choices.push((parts.get(2).cloned().unwrap_or_default(), parts.get(4).cloned().unwrap_or_default())),
            "menushader" => widget.shader = parts.get(2).cloned().unwrap_or_default().to_ascii_lowercase(),
            // A widget's own show command runs with its screen's.
            "showcommand" => menu.on_show.push(value),
            "cvarvisibility" => widget.shown_if = Condition::read(&parts),
            "cvarcheckdisable" => widget.disabled_if = Condition::read(&parts),
            "disabledfgcolor" => widget.disabled_fg = Some(colour(&parts)),
            // Words another widget has, as the radar's of what is chosen on it.
            "stringproperty" => widget.words_of = parts.get(2).cloned().unwrap_or_default().to_ascii_lowercase(),
            _ => widget.dial.read(&key, &value, colour(&parts)),
        }
    }
    menu
}

/// `$$Key$$` to its words, from every `.loc` file.
pub fn parse_strings(text: &str, out: &mut BTreeMap<String, String>) {
    for line in text.lines() {
        let parts = words(line);
        if let [key, value, ..] = parts.as_slice() {
            out.insert(key.to_ascii_lowercase(), value.clone());
        }
    }
}

struct Font {
    texture: Texture2D,
    height: f32,
    index: Vec<i32>,
    glyphs: Vec<[f32; 4]>,
    /// Its glyphs are told apart by character (up to U+00FF), not by the byte of the words as held.
    by_char: bool,
}

impl Font {
    fn codes(&self, text: &str) -> Vec<u8> {
        if self.by_char {
            text.chars().map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?')).collect()
        } else {
            text.bytes().collect()
        }
    }
    fn has(&self, code: u8) -> bool {
        let glyph = self.index.get(usize::from(code)).copied().unwrap_or(-1);
        usize::try_from(glyph).ok().is_some_and(|i| self.glyphs.get(i).is_some_and(|g| g[2] > 0.))
    }
}

/// A `.ritualfont`: which glyph each character uses, and where each glyph is on the sheet.
fn parse_font(text: &str) -> Option<(f32, Vec<i32>, Vec<[f32; 4]>)> {
    let mut height = 16.;
    let mut index = Vec::new();
    let mut glyphs = Vec::new();
    let tokens = text.split_whitespace().collect::<Vec<_>>();
    let mut at = 0;
    while at < tokens.len() {
        match tokens[at] {
            "height" => height = tokens.get(at + 1)?.parse().ok()?,
            "indirections" => {
                at += 2;
                while tokens.get(at).is_some_and(|t| *t != "}") {
                    index.push(tokens[at].parse().ok()?);
                    at += 1;
                }
            }
            "locations" => {
                at += 2;
                let mut numbers: Vec<f32> = Vec::new();
                let mut depth = 0;
                while let Some(t) = tokens.get(at) {
                    match *t {
                        "{" => depth += 1,
                        "}" if depth == 0 => break,
                        "}" => depth -= 1,
                        number => {
                            numbers.push(number.parse().ok()?);
                            if numbers.len() == 4 {
                                glyphs.push([numbers[0], numbers[1], numbers[2], numbers[3]]);
                                numbers.clear();
                            }
                        }
                    }
                    at += 1;
                }
            }
            _ => {}
        }
        at += 1;
    }
    Some((height, index, glyphs))
}

/// What the HUD reads.
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub health: f32,
    pub armor: f32,
    pub shots: f32,
    pub max_shots: f32,
    pub ammo: f32,
    pub max_ammo: f32,
    pub secrets_found: f32,
    pub secrets_total: f32,
    /// How much of its health is left, 0 to 1, to whoever has the health bar, and their name.
    pub boss: f32,
    pub boss_name: String,
    /// Stats the scripts set themselves (`setstat`): timers and gauges.
    pub set: BTreeMap<String, f32>,
}

impl Stats {
    fn get(&self, name: &str) -> f32 {
        match name {
            "health" => self.health,
            "armor_level" => self.armor,
            "num_shots_left" => self.shots,
            "max_num_shots_left" => self.max_shots,
            "ammo_left" => self.ammo,
            "maxammo_left" => self.max_ammo,
            "num_shots_right" => self.ammo,
            "secretsfound" => self.secrets_found,
            "secretstotal" => self.secrets_total,
            "bosshealth" => self.boss * 100.,
            _ => self.set.get(name).copied().unwrap_or(0.),
        }
    }
}

#[derive(Default)]
pub struct Ui {
    pub(super) specs: BTreeMap<String, MaterialSpec>,
    images: BTreeMap<String, Option<Texture2D>>,
    fonts: BTreeMap<String, Option<Rc<Font>>>,
    pub strings: BTreeMap<String, String>,
    menus: BTreeMap<String, Option<Rc<Menu>>>,
    pub stack: Vec<Rc<Menu>>,
    pub huds: Vec<String>,
    titles: BTreeMap<String, String>,
    /// What `globalwidgetcommand` has changed about widgets, by name.
    looks: BTreeMap<String, Look>,
    /// The scripts' screens that are played with the mouse, while they are up.
    pub played: std::collections::BTreeSet<String>,
    hovered: Option<(usize, usize)>,
    pub commands: Vec<String>,
    pub sounds: Vec<String>,
    /// The button a controller is on, in the top menu, and whether it was just pressed.
    focus: Option<usize>,
    press: bool,
    last_mouse: (f32, f32),
    /// The list of saves, on the screens that have one.
    pub rows: super::rows::Rows,
    /// Widgets switched off by name, as the controls screen does with its four tables.
    disabled: std::collections::BTreeSet<String>,
    /// The table cell chosen, by row and slot, and one waiting for a key.
    cell: (usize, usize),
    capturing: Option<(String, usize)>,
    pub bindings: super::bindings::Bindings,
    /// Buttons held down, as the chosen tab on a screen is.
    armed: std::collections::BTreeSet<String>,
    /// Screens the level's script opened, which don't pause the game, as the credits' pages.
    pub scripted: std::collections::BTreeSet<String>,
    /// When each screen opened, for widgets that move.
    opened: BTreeMap<String, f64>,
    /// Widgets put somewhere by `mwc_setposition`, by name: the place, and when. Their moves
    /// start from there, then.
    placed: BTreeMap<String, (f32, f32, f64)>,
    /// Which file holds each screen, by the name inside it: `gameoptions` is `menu_gameoption.urc`.
    files: Option<BTreeMap<String, String>>,
    /// The game's settings (`cvars`) that screens show and change, kept between runs.
    pub settings: Settings,
    /// What `options` keeps between frames, once a game with such screens is running.
    pub kept: Option<crate::arena::options::Kept>,
    /// A slider being dragged.
    dragging: Option<usize>,
    /// Models shown in `RenderModel` widgets, by definition path.
    pub(super) models: BTreeMap<String, Option<super::ui_model::Shown>>,
    /// What the radar shows.
    pub radar: super::radar::Radar,
    /// Words the game gives a screen's widgets to say, by the stat or name they read, and pictures
    /// by stat; the model whose head a speaker's screen shows.
    pub words: BTreeMap<String, String>,
    /// How far through the words being said, from 0 to 1: a console too small for them shows the
    /// page reached.
    pub said: f32,
    pub pictures: BTreeMap<String, String>,
    pub head: Option<String>,
}

/// Settings the menus change, by their cvar names, saved to `<home>/<game>/settings.cfg`.
#[derive(Clone, Debug, Default)]
pub struct Settings {
    values: BTreeMap<String, String>,
    path: Option<std::path::PathBuf>,
    /// What the game itself sets as it goes, over the saved ones and never saved.
    pub passing: BTreeMap<String, String>,
    /// Settings kept elsewhere, shown and changed here: whoever keeps them puts them here and takes
    /// what was changed. Never saved with these.
    pub shared: BTreeMap<String, String>,
}

/// ArenaVM's own record of which collectibles `g_secretCount` has counted.
const SECRETS_TAKEN: &str = "arenavm_secretstaken";

/// What the game starts with when a setting has never been changed.
const SETTING_DEFAULTS: &[(&str, &str)] = &[("m_invert_pitch", "0"), ("sensitivity", "5"), ("cl_run", "1"), ("cg_crosshair", "1"), ("m_filter", "0"), ("arenavm_overlay", "1"), ("arenavm_puzzles", "1"), ("skill", "1"), ("handicap", "100"), ("ui_dialogdisplaymode", "1"), ("ui_radarviewmode", "0")];

impl Settings {
    pub fn load() -> Self {
        let path = super::script::savestate::home().join(crate::games::active().slug).join("settings.cfg");
        let mut values = BTreeMap::new();
        for line in std::fs::read_to_string(&path).unwrap_or_default().lines() {
            if let Some((name, value)) = line.split_once('\t') {
                values.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
            }
        }
        Self { values, path: Some(path), ..Self::default() }
    }
    pub fn get(&self, name: &str) -> String {
        let name = name.to_ascii_lowercase();
        self.passing
            .get(&name)
            .or_else(|| self.shared.get(&name))
            .or_else(|| self.values.get(&name))
            .cloned()
            .or_else(|| SETTING_DEFAULTS.iter().find(|(n, _)| *n == name).map(|(_, v)| (*v).to_owned()))
            .unwrap_or_default()
    }
    pub fn number(&self, name: &str) -> f32 {
        self.get(name).parse().unwrap_or(0.)
    }
    /// Every setting changed from the game's start, as `name value` lines.
    pub fn lines(&self) -> Vec<String> {
        self.values.iter().map(|(n, v)| format!("{n} {v}")).collect()
    }
    pub fn on(&self, name: &str) -> bool {
        self.number(name) != 0.
    }
    /// Collectibles taken in any game so far count once each towards `g_secretCount`, the setting
    /// the Secrets screen unlocks its levels by. Which ones were taken is kept beside it.
    pub fn add_secrets(&mut self, taken: &std::collections::BTreeSet<String>) {
        let mut known = self.get(SECRETS_TAKEN).split(';').filter(|s| !s.is_empty()).map(str::to_owned).collect::<std::collections::BTreeSet<_>>();
        if taken.is_subset(&known) {
            return;
        }
        known.extend(taken.iter().cloned());
        self.set(SECRETS_TAKEN, &known.iter().cloned().collect::<Vec<_>>().join(";"));
        let count = (known.len() as f32).max(self.number("g_secretcount"));
        self.set("g_secretcount", &count.to_string());
    }
    pub fn set(&mut self, name: &str, value: &str) {
        let name = name.to_ascii_lowercase();
        if let Some(kept) = self.shared.get_mut(&name) {
            value.clone_into(kept);
            return;
        }
        if self.values.get(&name).map(String::as_str) == Some(value) {
            return;
        }
        self.values.insert(name, value.to_owned());
        if let Some(path) = &self.path {
            let text = self.values.iter().map(|(n, v)| format!("{n}\t{v}\n")).collect::<String>();
            let saved = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(path, text));
            if let Err(error) = saved {
                println!("Couldn't save the settings: {error}");
            }
        }
    }
}

impl Ui {
    pub fn load(assets: &mut Assets) -> Self {
        let mut ui = Self {
            specs: crate::texture::read_materials(assets).unwrap_or_default(),
            bindings: super::bindings::Bindings::load(),
            settings: Settings::load(),
            ..Self::default()
        };
        let files = assets.names().filter(|n| n.ends_with(".loc")).map(str::to_owned).collect::<Vec<_>>();
        for file in files {
            if let Ok(bytes) = assets.read(&file) {
                parse_strings(&game_text(&bytes), &mut ui.strings);
            }
        }
        ui
    }
    /// Words for a `$$Key$$`, or the text as it is.
    pub fn say(&self, text: &str) -> String {
        // Every `$$Key$$` in the text: a message may name one and go on in plain words.
        let mut parts = text.split("$$");
        let mut said = parts.next().unwrap_or_default().to_owned();
        while let Some(key) = parts.next() {
            match parts.next() {
                Some(rest) => {
                    said.push_str(self.strings.get(&key.to_ascii_lowercase()).map_or(key, String::as_str));
                    said.push_str(rest);
                }
                None => said.extend(["$$", key]),
            }
        }
        said
    }
    /// A level's message, centred across the page, a third of the way down (assumed).
    pub fn centre_print(&mut self, assets: &mut Assets, text: &str) {
        let (sx, _) = self.page();
        for (line, words) in self.say(text).replace("\\n", "\n").lines().enumerate() {
            let width = self.measure(assets, fonts().0, words) / sx;
            self.draw_line(assets, words, 320. - width * 0.5, 160. + 16. * line as f32, WHITE);
        }
    }
    pub(super) fn image(&mut self, assets: &mut Assets, shader: &str) -> Option<Texture2D> {
        if let Some(found) = self.images.get(shader) {
            return found.clone();
        }
        let spec = self.specs.get(shader);
        let stage = spec.and_then(|s| s.stages.iter().find(|st| st.images.iter().any(|i| !i.starts_with('$'))));
        let additive = stage.is_some_and(|st| st.blend == crate::materials::Blend::Add);
        let blend = stage.map(|st| st.blend);
        let name = stage.and_then(|s| s.images.first().cloned()).unwrap_or_else(|| shader.to_owned());
        let empty = BTreeMap::new();
        let found = crate::texture::resolve(assets, &name, &empty)
            .and_then(|path| crate::texture::decode(assets, &path).ok())
            .map(|mut image| {
                // The page only blends by alpha, so an additive image's brightness becomes that.
                if additive {
                    for px in image.pixels.chunks_exact_mut(4) {
                        px[3] = px[0].max(px[1]).max(px[2]);
                    }
                }
                // A filter darkens what is under it (the zoom scope's scan lines): drawn as black
                // by how much it darkens. A double filter leaves mid grey as it was.
                if let Some(kind @ (crate::materials::Blend::Filter | crate::materials::Blend::DoubleFilter)) = blend {
                    let neutral = if kind == crate::materials::Blend::Filter { 255. } else { 128. };
                    for px in image.pixels.chunks_exact_mut(4) {
                        let light = px[0].max(px[1]).max(px[2]) as f32;
                        px[3] = (255. * (1. - light / neutral)).clamp(0., 255.) as u8;
                        px[..3].fill(0);
                    }
                }
                let texture = Texture2D::from_rgba8(image.width, image.height, &image.pixels);
                texture.set_filter(FilterMode::Linear);
                texture
            });
        self.images.insert(shader.to_owned(), found.clone());
        found
    }
    fn font(&mut self, assets: &mut Assets, name: &str) -> Option<Rc<Font>> {
        if let Some(found) = self.fonts.get(name) {
            return found.clone();
        }
        let own = crate::games::active().rules.letters.and_then(|letters| letters(name, assets)).and_then(|l| {
            let image = crate::texture::decode(assets, &l.picture).ok()?;
            let texture = Texture2D::from_rgba8(image.width, image.height, &image.pixels);
            texture.set_filter(FilterMode::Linear);
            Some(Rc::new(Font { texture, height: l.height, index: l.index, glyphs: l.glyphs, by_char: true }))
        });
        let font = own.or_else(|| {
            let bytes = assets.read(&format!("fonts/{name}.ritualfont")).ok()?;
            let (height, index, glyphs) = parse_font(&String::from_utf8_lossy(&bytes))?;
            let folder = crate::games::active().rules.files.font_pictures?;
            let image = crate::texture::decode(assets, &format!("{folder}{name}.dds")).ok()?;
            let texture = Texture2D::from_rgba8(image.width, image.height, &image.pixels);
            texture.set_filter(FilterMode::Linear);
            Some(Rc::new(Font { texture, height, index, glyphs, by_char: false }))
        });
        self.fonts.insert(name.to_owned(), font.clone());
        font
    }
    pub fn menu(&mut self, assets: &mut Assets, name: &str) -> Option<Rc<Menu>> {
        let key = name.to_ascii_lowercase();
        if let Some(found) = self.menus.get(&key) {
            return found.clone();
        }
        if let Some(built) = crate::games::active().rules.built_menus.and_then(|build| build(&key, assets)) {
            let built = Some(Rc::new(built));
            self.menus.insert(key, built.clone());
            return built;
        }
        let path = [format!("ui/menu_{key}.urc"), format!("ui/{key}.urc")]
            .into_iter()
            .find(|p| assets.contains(p))
            .or_else(|| self.menu_files(assets).get(&key).cloned());
        let menu = path.and_then(|path| assets.read(&path).ok()).map(|bytes| {
            let text = game_text(&bytes);
            let mut read = |p: &str| assets.read(p).ok().map(|b| game_text(&b));
            let mut menu = parse(&text, &mut read);
            if let Some(add) = crate::games::active().rules.add_to_menu {
                add(&mut menu);
            }
            Rc::new(menu)
        });
        self.menus.insert(key, menu.clone());
        menu
    }
    /// A screen played with the mouse, as the tricorder's puzzles are.
    pub fn needs_mouse(&mut self, assets: &mut Assets, name: &str) -> bool {
        self.menu(assets, name).is_some_and(|m| m.on_show.iter().any(|c| c.to_ascii_lowercase().contains("ui_showmouse")))
    }
    /// The loading screen for a map. Screens are named `loading-<part of the map name>`
    /// (`loading-m5` for `m5l1a-drull_ruins1`, `loading-ent` for the Enterprise decks); the game
    /// code picks one, so ArenaVM tries the map's name cut ever shorter, then plain `loading`.
    pub fn loading_screen(&mut self, assets: &mut Assets, map: &str) -> Option<Rc<Menu>> {
        let map = map.split('$').next().unwrap_or(map).to_ascii_lowercase();
        let mut tries = vec![map.clone()];
        let mut part = map.split('-').next().unwrap_or(&map).to_owned();
        loop {
            tries.push(part.clone());
            // m5l1a -> m5l1 -> m5, and secret1 -> secret.
            let shorter = if part.ends_with(|c: char| c.is_ascii_alphabetic()) && part.contains(|c: char| c.is_ascii_digit()) {
                part.trim_end_matches(|c: char| c.is_ascii_alphabetic()).to_owned()
            } else if let Some(at) = part.char_indices().skip(1).find(|&(i, c)| c == 'l' && part[..i].ends_with(|d: char| d.is_ascii_digit())).map(|(i, _)| i) {
                part[..at].to_owned()
            } else {
                part.trim_end_matches(|c: char| c.is_ascii_digit()).to_owned()
            };
            if shorter.is_empty() || shorter == part {
                break;
            }
            part = shorter;
        }
        tries.dedup();
        let plain = crate::games::active().rules.screens.loading?;
        tries.iter().find_map(|t| self.menu(assets, &format!("{plain}-{t}"))).or_else(|| self.menu(assets, plain))
    }
    /// Draw one screen by itself, as a loading screen is while the level loads.
    pub fn draw_screen(&mut self, assets: &mut Assets, menu: &Menu) {
        self.draw_menu(assets, menu, &Stats::default(), None);
    }
    /// Every screen file by the name it gives itself, which isn't always its file name.
    fn menu_files(&mut self, assets: &mut Assets) -> &BTreeMap<String, String> {
        if self.files.is_none() {
            let language = crate::games::active().rules.files.language;
            let localised = |n: &str| {
                let (folder, ours) = language?;
                Some(n.strip_prefix(folder)?.strip_prefix(ours)?.starts_with("ui/"))
            };
            let names = assets.names().filter(|n| (n.starts_with("ui/") || localised(n) == Some(true)) && n.ends_with(".urc")).map(str::to_owned).collect::<Vec<_>>();
            let mut files = BTreeMap::new();
            for path in names {
                let Ok(bytes) = assets.read(&path) else { continue };
                let text = game_text(&bytes);
                let header = text.lines().map(words).find(|w| !w.is_empty());
                if let Some([first, name, ..]) = header.as_deref() {
                    if first.eq_ignore_ascii_case("menu") {
                        files.entry(name.to_ascii_lowercase()).or_insert(path);
                    }
                }
            }
            self.files = Some(files);
        }
        self.files.as_ref().expect("filled above")
    }
    /// Another screen is in front: nothing on it is chosen, pressed or pointed at yet.
    fn turn_page(&mut self) {
        self.focus = None;
        self.press = false;
        self.hovered = None;
    }
    /// The game's screens of saved games, and whether the one in front is one: true for the one that
    /// saves.
    pub fn save_list(&self) -> Option<bool> {
        let (saves, top) = (crate::games::active().rules.screens.saves?, self.stack.last()?);
        [(saves.load, false), (saves.save, true)].iter().find(|(name, _)| *name == top.name).map(|s| s.1)
    }
    /// The save that the screen in front asks about deleting.
    pub fn asked_about(&self) -> Option<&str> {
        let saves = crate::games::active().rules.screens.saves?;
        self.stack.last().filter(|m| m.name == saves.delete).and_then(|_| self.rows.asking())
    }
    /// Whether a widget is one of a list's own buttons with nothing to act on, as the game greys
    /// them out.
    fn idle(&self, w: &Widget) -> bool {
        let Some(saves) = crate::games::active().rules.screens.saves.filter(|_| self.save_list().is_some()) else { return false };
        w.commands.iter().map(|c| words(&c.replace("\\n", " "))).any(|c| {
            picks_row(saves, &c) && self.rows.empty()
                || self.rows.nothing_to_delete() && c.get(1).is_some_and(|name| name.eq_ignore_ascii_case(saves.delete))
        })
    }
    /// A screen of the heads-up display is never pushed, so its moving widgets count from here:
    /// the first time it is asked for.
    pub(super) fn start_moves(&mut self, name: &str) {
        self.opened.entry(name.to_owned()).or_insert_with(clock);
    }
    pub fn push(&mut self, assets: &mut Assets, name: &str) -> bool {
        match self.menu(assets, name) {
            Some(menu) => {
                // The question about deleting a save keeps the list it is asked from.
                if crate::games::active().rules.screens.saves.is_some_and(|s| s.delete == menu.name) {
                    if self.save_list().is_none() || !self.rows.ask() {
                        return true;
                    }
                } else {
                    self.rows = Default::default();
                }
                self.turn_page();
                self.opened.insert(menu.name.clone(), clock());
                for w in &menu.widgets {
                    self.placed.remove(&w.name);
                    if let Some(look) = self.looks.get_mut(&w.name) {
                        look.hidden = false;
                    }
                }
                self.commands.extend(menu.on_show.iter().cloned());
                self.stack.push(menu);
                true
            }
            None => false,
        }
    }
    /// The game's screen for a conversation choice, filled with a conversation choice: the question on its
    /// label, each option on a button that runs the option's thread. Buttons past the last option
    /// are left out. The level keeps running while it shows.
    pub fn push_choice(&mut self, assets: &mut Assets, question: &str, options: &[(String, String)]) -> bool {
        let Some([screen, asked, button]) = crate::games::active().rules.screens.choice else { return false };
        let Some(base) = self.menu(assets, screen) else { return false };
        let mut menu = (*base).clone();
        menu.widgets.retain_mut(|w| {
            let name = w.name.to_ascii_lowercase();
            if name == asked {
                w.title = question.to_owned();
                return true;
            }
            let Some(n) = name.strip_prefix(button).and_then(|n| n.parse::<usize>().ok()) else { return true };
            match options.get(n.wrapping_sub(1)) {
                Some((text, thread)) => {
                    w.title = text.clone();
                    w.server_thread = thread.clone();
                    true
                }
                None => false,
            }
        });
        self.scripted.insert(menu.name.clone());
        self.opened.insert(menu.name.clone(), clock());
        self.commands.extend(menu.on_show.iter().cloned());
        self.turn_page();
        self.stack.push(Rc::new(menu));
        true
    }
    /// A controller moves between buttons: to the nearest one that way. The first move, or a
    /// press with nothing chosen, lands on the first button.
    pub fn navigate(&mut self, dx: f32, dy: f32) {
        let Some(menu) = self.stack.last().cloned() else { return };
        // Left and Right on a slider move it instead of leaving it.
        if let Some(w) = self.focus.and_then(|f| menu.widgets.get(f)).filter(|w| dx != 0. && w.kind == "slider" && w.step > 0.) {
            let (low, high) = w.range.unwrap_or((0., 1.));
            let value = (self.settings.number(&w.cvar) + w.step * dx.signum()).clamp(low, high);
            self.settings.set(&w.cvar, &format!("{value:.2}"));
            return;
        }
        let (from, mut others) = buttons(&menu, self.focus, &self.disabled, &self.settings);
        others.retain(|(i, _)| !self.idle(&menu.widgets[*i]));
        // Within a table, a move goes cell to cell, and leaves from its edge.
        let table = self.focus.and_then(|f| menu.widgets.get(f)).filter(|w| !w.rows.is_empty());
        let mut from = from;
        if let Some(w) = table {
            let (r, c) = self.cell;
            let (nr, nc) = (r as i32 + dy.signum() as i32, c as i32 + dx.signum() as i32);
            if (0..w.rows.len() as i32).contains(&nr) && (1..4).contains(&nc) {
                self.cell = (nr as usize, nc as usize);
                return;
            }
            let edge = vec2(w.rect[0] + w.rect[2] * 0.5 * (1. + dx.signum()), w.rect[1] + w.rect[3] * 0.5 * (1. + dy.signum()));
            from = Some(if dx != 0. { vec2(edge.x, w.rect[1] + w.rect[3] * 0.5) } else { vec2(w.rect[0] + w.rect[2] * 0.5, edge.y) });
        }
        let next = match from {
            None => others.first().map(|o| o.0),
            Some(here) => nearest(here, &others, dx, dy).or(self.focus),
        };
        if next != self.focus {
            if let Some(w) = next.and_then(|n| menu.widgets.get(n)).filter(|w| !w.rows.is_empty()) {
                self.cell = (if dy < 0. { w.rows.len() - 1 } else { 0 }, 1);
            }
        }
        self.focus = next;
    }
    /// Press the current button: the one the keys or the controller are on, or else the one the
    /// mouse points at.
    pub fn press(&mut self) {
        if self.focus.is_none() {
            let pointed = self.hovered.filter(|(depth, _)| depth + 1 == self.stack.len()).map(|(_, index)| index);
            self.focus = pointed.filter(|index| self.stack.last().and_then(|m| m.widgets.get(*index)).is_some_and(interactive));
        }
        match self.focus {
            Some(_) => self.press = true,
            None => self.navigate(0., 0.),
        }
    }
    pub fn clear_focus(&mut self) {
        self.turn_page();
        self.rows.dismiss();
    }
    /// For tests, which can't draw: add a screen, and work what was pressed as drawing would.
    #[cfg(test)]
    pub fn put(&mut self, menu: Menu) {
        self.menus.insert(menu.name.clone(), Some(Rc::new(menu)));
    }
    #[cfg(test)]
    pub fn work_pressed(&mut self) {
        if let Some(menu) = self.stack.last().cloned() {
            self.act(&menu, self.focus, false);
        }
    }
    /// Whether the keys are on one of the screen's buttons.
    pub fn on_button(&self) -> bool {
        self.focus.is_some()
    }
    /// From a list of saves to its buttons: the one for the current row, or else the first.
    pub fn to_buttons(&mut self) {
        let (Some(menu), Some(saves)) = (self.stack.last(), crate::games::active().rules.screens.saves) else { return };
        let own = menu.widgets.iter().position(|w| w.commands.iter().any(|c| picks_row(saves, &words(&c.replace("\\n", " ")))) && !self.idle(w));
        match own {
            Some(index) => self.focus = Some(index),
            None => self.navigate(0., 0.),
        }
    }
    pub fn open(&self) -> bool {
        !self.stack.is_empty()
    }
    /// Commands the interface handles itself. What it doesn't know, it hands back to the game.
    pub fn run(&mut self, assets: &mut Assets, command: &str, out: &mut Vec<Vec<String>>) {
        let cleaned = command.replace("\\n", ";").replace('\n', ";");
        for piece in cleaned.split(';') {
            let parts = words(piece);
            let Some(first) = parts.first() else { continue };
            let arg = parts.get(1).cloned().unwrap_or_default();
            match first.to_ascii_lowercase().as_str() {
                "pushmenu" | "showmenu" => {
                    if !self.push(assets, &arg) {
                        println!("Menu {arg} isn't in the data");
                    }
                }
                "transitionmenu" => {
                    self.stack.pop();
                    self.turn_page();
                    self.push(assets, &arg);
                }
                "popmenu" => {
                    self.stack.pop();
                    self.clear_focus();
                }
                // Yes to the question about deleting a save, which only its own screen can say.
                word if self.asked_about().is_some() && crate::games::active().rules.screens.saves.is_some_and(|s| s.erase == word) => self.rows.agree(),
                _ if self.save_list().is_some() && crate::games::active().rules.screens.saves.is_some_and(|s| picks_row(s, &parts)) => self.rows.pressed = true,
                "ui_addhud" => {
                    if !self.huds.contains(&arg) {
                        self.huds.push(arg);
                    }
                }
                "ui_removehud" => self.huds.retain(|h| *h != arg),
                "globalwidgetcommand" if parts.get(2).is_some_and(|p| p.eq_ignore_ascii_case("enable")) => {
                    self.disabled.remove(&arg.to_ascii_lowercase());
                }
                "globalwidgetcommand" if parts.get(2).is_some_and(|p| p.eq_ignore_ascii_case("disable")) => {
                    self.disabled.insert(arg.to_ascii_lowercase());
                    if self.focus.is_some_and(|f| self.stack.last().and_then(|m| m.widgets.get(f)).is_some_and(|w| w.name.eq_ignore_ascii_case(&arg))) {
                        self.focus = None;
                    }
                }
                // Restoring the default controls runs a file the discs don't have.
                "exec" if arg.to_ascii_lowercase().contains("defaultcontrols") => {
                    self.bindings = super::bindings::Bindings::default();
                    if let Err(error) = self.bindings.save() {
                        println!("Couldn't save the controls: {error:#}");
                    }
                }
                "globalwidgetcommand" if parts.get(2).is_some_and(|p| p.eq_ignore_ascii_case("widgetstate")) => {
                    let name = arg.to_ascii_lowercase();
                    if parts.get(3).is_some_and(|s| s.eq_ignore_ascii_case("armed")) {
                        self.armed.insert(name);
                    } else {
                        self.armed.remove(&name);
                    }
                }
                "set" | "seta" | "sets" | "setu" if parts.len() > 2 => {
                    let value = parts[2..].join(" ");
                    self.settings.set(&arg, &value);
                }
                "globalwidgetcommand" if parts.get(2).is_some_and(|p| p.eq_ignore_ascii_case("mwc_setposition")) => {
                    self.placed.insert(arg.to_ascii_lowercase(), (number(&parts, 3), number(&parts, 4), clock()));
                }
                "globalwidgetcommand" if parts.len() > 2 && !parts[2].eq_ignore_ascii_case("title") => {
                    self.looks.entry(arg.to_ascii_lowercase()).or_default().change(&parts[2..]);
                }
                "globalwidgetcommand" => {
                    if parts.len() > 3 && parts[2].eq_ignore_ascii_case("title") {
                        self.titles.insert(arg.to_ascii_lowercase(), parts[3].clone());
                    } else if parts.len() == 3 && parts[2].eq_ignore_ascii_case("title") {
                        self.titles.remove(&arg.to_ascii_lowercase());
                    }
                }
                "ui_showmouse" | "ui_hidemouse" | "unpause" | "pause" | "script" | "cam" | "snd" | "wait" => {
                    out.push(parts.clone());
                }
                _ => out.push(parts.clone()),
            }
        }
    }
    /// Pictures of a game's own display, stretched over the screen as its page is.
    pub fn draw_pictures(&mut self, assets: &mut Assets, pictures: &[crate::arena::script::arms::Picture]) {
        let (sx, sy) = self.page();
        for p in pictures {
            if p.image.is_empty() {
                draw_rectangle(p.x * sx, p.y * sy, p.w * sx, p.h * sy, p.colour);
            } else if let Some(texture) = self.image(assets, &p.image) {
                let params = DrawTextureParams { dest_size: Some(vec2(p.w * sx, p.h * sy)), ..Default::default() };
                draw_texture_ex(&texture, p.x * sx, p.y * sy, p.colour, params);
            }
        }
    }
    pub(super) fn page(&self) -> (f32, f32) {
        (screen_width() / 640., screen_height() / 480.)
    }
    pub(super) fn draw_text_at(&mut self, assets: &mut Assets, font: &str, text: &str, x: f32, y: f32, colour: Color) -> (f32, f32) {
        let (sx, sy) = self.page();
        let name = if font.is_empty() { fonts().0 } else { font };
        let Some(font) = self.font(assets, name) else {
            draw_text(text, x, y + 16., 18., colour);
            return (text.len() as f32 * 8., 16.);
        };
        let mut pen = x;
        for byte in font.codes(text) {
            let glyph = font.index.get(byte as usize).copied().unwrap_or(-1);
            let Some(g) = usize::try_from(glyph).ok().and_then(|i| font.glyphs.get(i)) else {
                pen += font.height * 0.3 * sx;
                continue;
            };
            draw_texture_ex(
                &font.texture,
                pen,
                y,
                colour,
                DrawTextureParams {
                    source: Some(Rect::new(g[0], g[1], g[2], g[3])),
                    dest_size: Some(vec2(g[2] * sx, g[3] * sy)),
                    ..Default::default()
                },
            );
            pen += g[2] * sx;
        }
        (pen - x, font.height * sy)
    }
    /// How high a line of these letters is, in the window.
    pub(super) fn line_height(&mut self, assets: &mut Assets, font: &str) -> f32 {
        self.font(assets, font).map_or(12., |f| f.height) * self.page().1
    }
    fn measure(&mut self, assets: &mut Assets, font: &str, text: &str) -> f32 {
        let (sx, _) = self.page();
        let name = if font.is_empty() { fonts().0 } else { font };
        let Some(font) = self.font(assets, name) else { return text.len() as f32 * 8. };
        font.codes(text)
            .into_iter()
            .map(|b| {
                let glyph = font.index.get(b as usize).copied().unwrap_or(-1);
                usize::try_from(glyph).ok().and_then(|i| font.glyphs.get(i)).map_or(font.height * 0.3 * sx, |g| g[2] * sx)
            })
            .sum()
    }
    /// Whether these letters are there and have every sign of the words.
    pub(super) fn holds(&mut self, assets: &mut Assets, font: &str, text: &str) -> bool {
        self.font(assets, font).is_some_and(|f| f.codes(text).into_iter().all(|c| c == b' ' || f.has(c)))
    }
    /// A line of one of the screens' lists, in the game's own letters where it has some for lists
    /// and they hold every sign; else as `draw_line` draws it.
    pub fn draw_listed(&mut self, assets: &mut Assets, text: &str, x: f32, y: f32, colour: Color) {
        match self.listed(assets, text) {
            Some(font) => {
                let (sx, sy) = self.page();
                self.draw_text_at(assets, font, text, x * sx, y * sy, colour);
            }
            None => self.draw_line(assets, text, x, y, colour),
        }
    }
    /// The font of the running game's lists, if it has one that holds these words.
    fn listed(&mut self, assets: &mut Assets, text: &str) -> Option<&'static str> {
        crate::games::active().rules.screens.list_letters.filter(|font| self.holds(assets, font, text))
    }
    /// How far apart rows of `draw_row` stand; nothing where they are plain.
    pub(super) fn list_pitch(&mut self, assets: &mut Assets) -> f32 {
        let Some(font) = crate::games::active().rules.screens.list_letters else { return 0. };
        let sy = self.page().1;
        self.font(assets, font).map_or(0., |f| (f.height + 2.) * sy)
    }
    /// A row of a list drawn over the whole window, its foot at `y` in the window's own pixels.
    pub(super) fn draw_row(&mut self, assets: &mut Assets, text: &str, x: f32, y: f32, colour: Color) {
        match self.listed(assets, text) {
            Some(font) => {
                let top = y - self.list_pitch(assets) * 0.7;
                self.draw_text_at(assets, font, text, x, top, colour);
            }
            None => {
                draw_text(text, x, y, 22., colour);
            }
        }
    }
    pub fn draw_line(&mut self, assets: &mut Assets, text: &str, x: f32, y: f32, colour: Color) {
        let (sx, sy) = self.page();
        self.draw_text_at(assets, fonts().0, text, x * sx, y * sy, colour);
    }
    /// Where the page puts a menu smaller than itself.
    fn origin(menu: &Menu) -> (f32, f32) {
        let (a, b) = (&menu.align.0, &menu.align.1);
        let has = |word: &str| a == word || b == word;
        let x = if has("right") { 640. - menu.size.0 } else if has("left") { 0. } else { (640. - menu.size.0) * 0.5 };
        let y = if has("bottom") { 480. - menu.size.1 } else if has("top") { 0. } else { (480. - menu.size.1) * 0.5 };
        (x, y)
    }
    fn draw_menu(&mut self, assets: &mut Assets, menu: &Menu, stats: &Stats, depth: Option<usize>) {
        let (sx, sy) = self.page();
        let (ox, oy) = Self::origin(menu);
        // A HUD (the zoom scope) may be marked full-screen too; it goes over the world, not
        // instead of it.
        let hud = self.huds.iter().any(|h| *h == menu.name) && depth.is_none();
        // So does a puzzle the player works while the level goes on.
        if menu.fullscreen && !hud && !self.played.contains(&menu.name) {
            // A full-screen menu hides the world: its fill colour, and any model widget over it.
            let f = menu.fill.unwrap_or([0., 0., 0., 1.]);
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(f[0], f[1], f[2], f[3].max(1.)));
        } else if menu.bg[3] > 0. {
            let c = Color::new(menu.bg[0], menu.bg[1], menu.bg[2], menu.bg[3]);
            draw_rectangle(ox * sx, oy * sy, menu.size.0 * sx, menu.size.1 * sy, c);
        }
        let (mx, my) = mouse_position();
        // The choice of the keys or a controller stands until the mouse moves or clicks.
        if depth.is_some() && ((mx, my) != self.last_mouse || is_mouse_button_pressed(MouseButton::Left)) {
            self.last_mouse = (mx, my);
            self.focus = None;
        }
        let focus = if depth.is_some() { self.focus } else { None };
        let opened = self.opened.get(&menu.name).copied().unwrap_or_else(clock);
        let mut hovered = None;
        for (index, w) in menu.widgets.iter().enumerate() {
            if !w.name.is_empty() && self.disabled.contains(&w.name) {
                continue;
            }
            let look = self.looks.get(&w.name).cloned().unwrap_or_default();
            if look.hidden {
                continue;
            }
            let changed = look.on(w);
            let w = changed.as_ref().unwrap_or(w);
            if !w.shown_with.is_empty() && self.disabled.contains(&w.shown_with) {
                continue;
            }
            if w.shown_if.as_ref().is_some_and(|c| !c.holds(&self.settings)) {
                continue;
            }
            let greyed = w.disabled_if.as_ref().is_some_and(|c| c.holds(&self.settings)) || self.idle(w);
            let (rx, ry) = match self.placed.get(&w.name) {
                Some(&(px, py, at)) => moved(w, (px, py), (clock() - at.max(opened)) as f32),
                None => moved(w, (w.rect[0], w.rect[1]), (clock() - opened) as f32),
            };
            let x = (ox + rx) * sx;
            let y = (oy + ry) * sy;
            let (width, height) = (w.rect[2] * sx, w.rect[3] * sy);
            if !w.rows.is_empty() {
                self.draw_table(assets, w, (x, y, width, height), depth.is_some(), focus == Some(index));
                continue;
            }
            let inside = focus == Some(index) || (focus.is_none() && depth.is_some() && mx >= x && mx < x + width && my >= y && my < y + height);
            if inside && interactive(w) && !greyed {
                hovered = Some(index);
            } else if inside && hovered.is_none() && !w.hover_commands.is_empty() {
                // Only something to say about itself, as the tricorder's labels have.
                hovered = Some(index);
            }
            let armed = !w.name.is_empty() && self.armed.contains(&w.name);
            let lit = inside && interactive(w) && !greyed;
            let pick = |normal: [f32; 4], hover: Option<[f32; 4]>, held: Option<[f32; 4]>| {
                if armed {
                    held.or(hover).unwrap_or(normal)
                } else if lit {
                    hover.unwrap_or(normal)
                } else {
                    normal
                }
            };
            let bg = pick(w.bg, w.hover_bg, w.armed_bg);
            let fg = if greyed { w.disabled_fg.unwrap_or([w.fg[0], w.fg[1], w.fg[2], w.fg[3] * 0.35]) } else { pick(w.fg, w.hover_fg, w.armed_fg) };
            let tint = pick(w.tint.unwrap_or([1.; 4]), w.hover_tint, w.armed_tint);
            if bg[3] > 0. {
                draw_rectangle(x, y, width, height, Color::new(bg[0], bg[1], bg[2], bg[3]));
            }
            if w.kind == "rendermodel" {
                self.draw_model(assets, w, (x, y, width, height));
            }
            if w.kind == "radardialog" {
                self.draw_radar(assets, w, (x, y, width, height));
            }
            if w.kind == "dialoghead" {
                if let Some(model) = self.head.clone() {
                    self.draw_head(assets, &model, (x, y, width, height));
                }
            }
            if let Some(picture) = self.pictures.get(&w.stat).cloned() {
                if let Some(texture) = self.image(assets, &picture) {
                    draw_texture_ex(&texture, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(width, height)), ..Default::default() });
                }
                continue;
            }
            let pressing = inside && is_mouse_button_down(MouseButton::Left);
            let shader = if pressing && !w.pressed_shader.is_empty() {
                &w.pressed_shader
            } else if (inside || armed) && !w.hover_shader.is_empty() {
                &w.hover_shader
            } else {
                &w.shader
            };
            if !w.lead.is_empty() {
                if let Some(texture) = self.image(assets, &w.lead.clone()) {
                    let colour = Color::new(tint[0], tint[1], tint[2], tint[3]);
                    draw_texture_ex(&texture, x - 8. * sx, y, colour, DrawTextureParams { dest_size: Some(vec2(18. * sx, height)), ..Default::default() });
                }
            }
            if !shader.is_empty() {
                if let Some(texture) = self.image(assets, &shader.clone()) {
                    let colour = Color::new(tint[0], tint[1], tint[2], tint[3]);
                    match look.coordinates {
                        Some([_, from, _, to]) => {
                            let scroll = self.specs.get(shader.as_str()).and_then(|s| s.stages.first()).map_or(0., |s| s.uv(Vec2::ZERO, Vec3::ZERO, clock() as f32).y);
                            for (top, bottom, start, end) in tiles(from + scroll, to + scroll) {
                                draw_texture_ex(
                                    &texture,
                                    x,
                                    y + top * height,
                                    colour,
                                    DrawTextureParams {
                                        dest_size: Some(vec2(width, (bottom - top) * height)),
                                        source: Some(Rect::new(0., start * texture.height(), texture.width(), (end - start) * texture.height())),
                                        ..Default::default()
                                    },
                                );
                            }
                        }
                        // A width or height below nothing turns the picture over where it stands.
                        None => draw_texture_ex(&texture, x, y, colour, DrawTextureParams { dest_size: Some(vec2(width.abs(), height.abs())), flip_x: width < 0., flip_y: height < 0., ..Default::default() }),
                    }
                }
            }
            match w.kind.as_str() {
                "checkbox" => {
                    self.draw_checkbox(assets, w, (x, y, width, height), fg);
                    continue;
                }
                "slider" => {
                    self.draw_slider(w, index, (x, y, width, height), inside, fg);
                    continue;
                }
                _ => {}
            }
            let value = stats.get(&w.stat);
            if !w.bar_shader.is_empty() && !w.stat.is_empty() {
                let top = if !w.max_stat.is_empty() { stats.get(&w.max_stat) } else if let Some((_, hi)) = w.bar { hi } else { 100. };
                let fraction = if top > 0. { (value / top).clamp(0., 1.) } else { 0. };
                if let Some(texture) = self.image(assets, &w.bar_shader.clone()) {
                    draw_texture_ex(
                        &texture,
                        x,
                        y,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(width * fraction, height)),
                            source: Some(Rect::new(0., 0., texture.width() * fraction, texture.height())),
                            ..Default::default()
                        },
                    );
                }
                continue;
            }
            let text = if let Some(words) = self.words.get(&w.words_of).or_else(|| self.words.get(&w.name)) {
                words.clone()
            } else if let Some(at) = self.chosen(w).filter(|_| w.kind == "switchbox") {
                w.choices[at].0.clone()
            } else if w.words_of == "bossnameindex" {
                stats.boss_name.clone()
            } else if w.words_of == "radarstring" {
                self.radar.words()
            } else if w.bar.is_none() && !w.stat.is_empty() {
                format!("{value:.0}")
            } else if w.title.is_empty() && !w.cvar.is_empty() && w.kind != "rendermodel" {
                // A label linked to a setting shows its value, as the Secrets screen's count.
                self.settings.get(&w.cvar)
            } else {
                match self.titles.get(&w.name) {
                    Some(title) => title.clone(),
                    None => w.title.clone(),
                }
            };
            if !text.is_empty() {
                let text = self.say(&text);
                self.draw_block(assets, w, &text, (x, y, width, height), fg);
            }
        }
        let Some(depth) = depth else { return };
        let now = hovered.map(|h| (depth, h));
        if now != self.hovered {
            if let Some((d, h)) = self.hovered {
                if d == depth {
                    if let Some(w) = menu.widgets.get(h) {
                        self.commands.extend(w.hover_exit.iter().cloned());
                    }
                }
            }
            if let Some(h) = hovered {
                self.commands.extend(menu.widgets[h].hover_commands.iter().cloned());
                if !menu.widgets[h].hover_sound.is_empty() {
                    self.sounds.push(menu.widgets[h].hover_sound.clone());
                }
            }
            self.hovered = now;
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.dragging = None;
        }
        self.act(menu, hovered, is_mouse_button_pressed(MouseButton::Left));
    }
    /// Work the widget pointed at, if it was clicked or pressed. A press that finds nothing is over.
    fn act(&mut self, menu: &Menu, pointed: Option<usize>, clicked: bool) {
        let pressed = std::mem::take(&mut self.press);
        if let Some(index) = pointed.filter(|_| clicked || pressed) {
            self.focus = self.focus.filter(|_| menu.widgets[index].kind == "checkbox");
            self.choose(menu, index);
            // A slider is dragged by the mouse; a key on it mustn't take it to wherever the pointer is.
            if !clicked {
                self.dragging = None;
            }
        }
    }
    /// A widget chosen with a click or a controller: its commands, its sound, and what it changes.
    fn choose(&mut self, menu: &Menu, index: usize) {
        let w = &menu.widgets[index];
        self.commands.extend(w.commands.iter().cloned());
        // A click on a pull-down takes the next of its choices: the list itself isn't opened.
        if let Some(at) = self.chosen(w) {
            self.commands.push(w.choices[(at + 1) % w.choices.len()].1.clone());
        }
        if !w.server_thread.is_empty() {
            self.commands.push(format!("serverthreadtorun {}", w.server_thread));
        }
        if w.stay_pressed && !w.name.is_empty() {
            // One tab of a set stays down: the others that stay pressed come up.
            for other in menu.widgets.iter().filter(|o| o.stay_pressed) {
                self.armed.remove(&other.name);
            }
            self.armed.insert(w.name.clone());
        }
        match w.kind.as_str() {
            "checkbox" if !w.cvar.is_empty() => {
                let on = !self.settings.on(&w.cvar);
                self.settings.set(&w.cvar, if on { "1" } else { "0" });
                let command = if on { &w.checked_command } else { &w.unchecked_command };
                if !command.is_empty() {
                    self.commands.push(command.clone());
                }
            }
            "slider" => self.dragging = Some(index),
            _ => {}
        }
        if !w.click_sound.is_empty() {
            self.sounds.push(w.click_sound.clone());
        }
    }
    /// A checkbox: its box, ticked or not, then its words.
    /// Draw a `RenderModel` widget's model, if it has one that can be shown. A linked setting,
    /// when set, names the model instead.
    fn draw_model(&mut self, assets: &mut Assets, w: &Widget, rect: (f32, f32, f32, f32)) {
        let mut view = w.view.clone();
        if !w.cvar.is_empty() {
            let linked = self.settings.get(&w.cvar);
            if linked.ends_with(".tik") {
                view.model = linked.to_ascii_lowercase();
            }
        }
        if view.model.is_empty() {
            return;
        }
        if !self.models.contains_key(&view.model) {
            let shown = super::ui_model::Shown::load(assets, &view, &self.specs);
            if shown.is_none() {
                println!("Menu model {} can't be shown", view.model);
            }
            self.models.insert(view.model.clone(), shown);
        }
        if let Some(shown) = self.models.get_mut(&view.model).and_then(Option::as_mut) {
            shown.draw(&view, clock(), rect);
        }
    }
    fn draw_checkbox(&mut self, assets: &mut Assets, w: &Widget, (x, y, width, height): (f32, f32, f32, f32), fg: [f32; 4]) {
        let on = self.settings.on(&w.cvar);
        let side = height;
        let shader = if on { &w.checked_shader } else { &w.unchecked_shader };
        let image = (!shader.is_empty()).then(|| self.image(assets, &shader.clone())).flatten();
        let colour = Color::new(fg[0], fg[1], fg[2], fg[3]);
        match image {
            Some(texture) => draw_texture_ex(&texture, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(side, side)), ..Default::default() }),
            None => {
                draw_rectangle_lines(x + 2., y + 2., side - 4., side - 4., 1., colour);
                if on {
                    draw_rectangle(x + 5., y + 5., side - 10., side - 10., colour);
                }
            }
        }
        let text = self.say(&w.title);
        let mut label = w.clone();
        label.center_x = false;
        label.right = false;
        label.center_y = true;
        self.draw_block(assets, &label, &text, (x + side + 4., y, width - side - 4., height), fg);
    }
    /// A slider: a track with a mark at the setting's place in its range. Dragging moves it.
    /// Which of a pull-down's choices its setting has now; the first where it has none of them.
    fn chosen(&self, w: &Widget) -> Option<usize> {
        let held = |command: &String| {
            let c = words(command);
            c.len() == 3 && self.settings.get(&c[1].to_ascii_lowercase()) == c[2]
        };
        (!w.choices.is_empty()).then(|| w.choices.iter().position(|c| held(&c.1)).unwrap_or(0))
    }
    fn draw_head(&mut self, assets: &mut Assets, model: &str, rect: (f32, f32, f32, f32)) {
        let path = model.replace('\\', "/").to_ascii_lowercase();
        let path = if path.starts_with("models/") { path } else { format!("models/{path}") };
        let view = super::ui_model::View { model: path.clone(), ..Default::default() };
        let key = format!("head:{path}");
        if !self.models.contains_key(&key) {
            let shown = super::ui_model::Shown::load(assets, &view, &self.specs);
            self.models.insert(key.clone(), shown);
        }
        if let Some(shown) = self.models.get_mut(&key).and_then(Option::as_mut) {
            shown.draw_head(clock(), rect);
        }
    }
    fn draw_slider(&mut self, w: &Widget, index: usize, (x, y, width, height): (f32, f32, f32, f32), inside: bool, fg: [f32; 4]) {
        let (lo, hi) = w.range.unwrap_or((0., 1.));
        let colour = Color::new(fg[0], fg[1], fg[2], fg[3]);
        if self.dragging == Some(index) && hi > lo {
            let (mx, _) = mouse_position();
            let fraction = ((mx - x) / width).clamp(0., 1.);
            let value = lo + (hi - lo) * fraction;
            self.settings.set(&w.cvar, &format!("{value:.2}"));
        }
        let fraction = if hi > lo { ((self.settings.number(&w.cvar) - lo) / (hi - lo)).clamp(0., 1.) } else { 0. };
        let middle = y + height * 0.5;
        draw_line(x, middle, x + width, middle, 2., Color::new(colour.r, colour.g, colour.b, 0.5));
        let mark = x + width * fraction;
        draw_rectangle(mark - 3., y + 2., 6., height - 4., if inside { colour } else { Color::new(colour.r, colour.g, colour.b, 0.8) });
        // Where the keys move it, it shows that they are on it.
        if inside && w.step > 0. {
            draw_rectangle_lines(x - 6., y, width + 12., height, 2., colour);
        }
    }
    /// A widget's words, broken at `\n` and wrapped to its width, placed as it asks.
    fn draw_block(&mut self, assets: &mut Assets, w: &Widget, text: &str, (x, y, width, height): (f32, f32, f32, f32), fg: [f32; 4]) {
        let (_, sy) = self.page();
        let mut font = if w.font.is_empty() { fonts().0 } else { w.font.as_str() };
        let mut line = self.font(assets, font).map_or(16., |f| f.height) * sy;
        // Words with no font of their own, too long for a box one line high (the health bar's
        // name), stay on their line in smaller letters.
        let one_line = w.font.is_empty() && height > 0. && height < line * 2. && self.measure(assets, font, text) > width;
        if one_line {
            font = fonts().1;
            line = self.font(assets, font).map_or(12., |f| f.height) * sy;
        }
        let mut lines = Vec::new();
        for paragraph in text.replace("\\n", "\n").split('\n') {
            lines.extend(self.wrap(assets, font, paragraph, if one_line { 0. } else { width }));
        }
        while lines.last().is_some_and(String::is_empty) {
            lines.pop();
        }
        if w.kind == "dialogtextconsole" && line > 0. {
            lines = lines[page_of(lines.len(), (height / line) as usize, self.said)].to_vec();
        }
        let total = line * lines.len() as f32;
        let top = if w.center_y { y + (height - total) * 0.5 } else { y };
        let colour = Color::new(fg[0], fg[1], fg[2], fg[3]);
        let shadow = (w.shadow[3] > 0.).then(|| Color::new(w.shadow[0], w.shadow[1], w.shadow[2], w.shadow[3] * fg[3]));
        for (n, text) in lines.iter().enumerate() {
            let tw = self.measure(assets, font, text);
            let tx = if w.center_x { x + (width - tw) * 0.5 } else if w.right { x + width - tw } else { x };
            let ty = top + line * n as f32;
            if let Some(shadow) = shadow {
                self.draw_text_at(assets, font, text, tx + 1., ty + 1., shadow);
            }
            self.draw_text_at(assets, font, text, tx, ty, colour);
        }
    }
    /// Words split into lines no wider than the room, breaking between words where it can.
    pub(super) fn wrap(&mut self, assets: &mut Assets, font: &str, text: &str, room: f32) -> Vec<String> {
        if room <= 0. || self.measure(assets, font, text) <= room {
            return vec![text.to_owned()];
        }
        let mut lines = Vec::new();
        let mut current = String::new();
        for word in text.split(' ') {
            let candidate = if current.is_empty() { word.to_owned() } else { format!("{current} {word}") };
            if !current.is_empty() && self.measure(assets, font, &candidate) > room {
                lines.push(std::mem::take(&mut current));
                current = word.to_owned();
            } else {
                current = candidate;
            }
        }
        lines.push(current);
        lines
    }
    /// A table of commands with their keys, as on the controls screen. Choosing a key cell waits
    /// for the next key, or controller button in the controller column.
    fn draw_table(&mut self, assets: &mut Assets, w: &Widget, (x, y, width, _height): (f32, f32, f32, f32), live: bool, focused: bool) {
        let (_, sy) = self.page();
        let header = if w.header_height > 0. { w.header_height } else { 18. } * sy;
        let line = if w.item_height > 0. { w.item_height } else { 16. } * sy;
        // The command takes its column; the primary, alternate and controller keys share the rest.
        let first = width * 115. / 325.;
        let column = |c: usize| if c == 0 { x } else { x + first + (width - first) / 3. * (c - 1) as f32 };
        let colour = Color::new(w.fg[0], w.fg[1], w.fg[2], w.fg[3].max(0.6));
        // The cells take the column templates' small font; the table itself names none.
        let font = if w.font.is_empty() { fonts().1.to_owned() } else { w.font.clone() };
        let headers = [self.say("$$Command$$"), self.say("$$Primary$$"), self.say("$$Alternate$$"), "Controller".to_owned()];
        for (c, text) in headers.iter().enumerate() {
            let room = if c == 3 { x + width } else { column(c + 1) } - column(c) - 6.;
            let text = self.fit(assets, &font, text, room);
            self.draw_text_at(assets, &font, &text, column(c) + 4., y + 2., colour);
        }
        draw_line(x, y + header - 1., x + width, y + header - 1., 1., Color::new(colour.r, colour.g, colour.b, 0.5));
        let (mx, my) = mouse_position();
        let mut pointed = None;
        for (r, (words, command)) in w.rows.iter().enumerate() {
            let top = y + header + line * r as f32;
            for c in 0..4 {
                let left = column(c);
                let right = if c == 3 { x + width } else { column(c + 1) };
                let waiting = c > 0 && self.capturing.as_ref().is_some_and(|(cmd, slot)| cmd == command && *slot == c - 1);
                let chosen = if focused { self.cell == (r, c) } else { live && self.focus.is_none() && mx >= left && mx < right && my >= top && my < top + line };
                if c > 0 && chosen {
                    pointed = Some((r, c));
                }
                if c > 0 && (chosen || waiting) {
                    draw_rectangle(left, top, right - left - 2., line, Color::new(0.35, 0.5, 0.9, if waiting { 0.55 } else { 0.3 }));
                }
                let text = match c {
                    0 => self.say(words),
                    _ if waiting => "...".to_owned(),
                    _ => self.bindings.label(command, c - 1),
                };
                let text = self.fit(assets, &font, &text, right - left - 6.);
                self.draw_text_at(assets, &font, &text, left + 4., top + 1., colour);
            }
        }
        let click = live && self.capturing.is_none() && (is_mouse_button_pressed(MouseButton::Left) && pointed.is_some() || focused && std::mem::take(&mut self.press));
        if let (true, Some((r, c))) = (click, pointed) {
            self.capturing = Some((w.rows[r].1.clone(), c - 1));
            self.disabled.remove("presskey");
            self.sounds.extend(crate::games::active().rules.click_sound.map(str::to_owned));
        }
    }
    /// Text cut short, with a dot, to fit a width in pixels.
    fn fit(&mut self, assets: &mut Assets, font: &str, text: &str, room: f32) -> String {
        if self.measure(assets, font, text) <= room {
            return text.to_owned();
        }
        let mut cut = text.to_owned();
        while !cut.is_empty() && self.measure(assets, font, &format!("{cut}.")) > room {
            cut.pop();
        }
        format!("{}.", cut.trim_end())
    }
    /// While a key is being chosen for a command, everything pressed goes to that. True while
    /// waiting and on the frame it ends, so that key does nothing else.
    pub fn capture(&mut self, input: &crate::input::Input) -> bool {
        let Some((command, slot)) = self.capturing.clone() else { return false };
        let pad = slot == super::bindings::PAD;
        let chosen = if is_key_pressed(KeyCode::Escape) || pad && input.pad_pressed("Start") {
            Some(None)
        } else if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Delete) {
            Some(Some(String::new()))
        } else if pad {
            input.capture_pad().map(|b| Some(b.to_owned()))
        } else {
            crate::input::capture_binding().filter(|k| crate::input::valid_binding(k)).map(Some)
        };
        if let Some(choice) = chosen {
            if let Some(name) = choice {
                self.bindings.set(&command, slot, &name);
                if let Err(error) = self.bindings.save() {
                    println!("Couldn't save the controls: {error:#}");
                }
            }
            self.capturing = None;
            self.disabled.insert("presskey".into());
        }
        true
    }
    pub fn draw_menus_only(&mut self, assets: &mut Assets, stats: &Stats) {
        let count = self.stack.len();
        for (depth, menu) in self.stack.clone().iter().enumerate() {
            let live = (depth + 1 == count).then_some(depth);
            self.draw_menu(assets, menu, stats, live);
        }
    }
    /// The HUD screens in use, and any menus on top.
    pub fn draw(&mut self, assets: &mut Assets, stats: &Stats) {
        for name in self.huds.clone() {
            if let Some(menu) = self.menu(assets, &name) {
                self.draw_menu(assets, &menu, stats, None);
            }
        }
        let count = self.stack.len();
        for (depth, menu) in self.stack.clone().iter().enumerate() {
            let live = (depth + 1 == count).then_some(depth);
            self.draw_menu(assets, menu, stats, live);
        }
        // A puzzle's help is a screen of its own, in front of it.
        let Some(top) = self.stack.last().filter(|m| self.played.contains(&m.name)).cloned() else { return };
        for name in self.huds.clone() {
            if let Some(menu) = self.menu(assets, &name).filter(|m| m.depth > 0. && m.depth < top.depth) {
                self.draw_menu(assets, &menu, stats, None);
            }
        }
    }
    /// Put up, and take down, the screens a script wants the player to work.
    pub fn play(&mut self, assets: &mut Assets, wanted: &[String]) {
        for name in self.played.clone() {
            if !wanted.iter().any(|w| w.eq_ignore_ascii_case(&name)) {
                self.played.remove(&name);
                self.stack.retain(|m| m.name != name);
                self.clear_focus();
            }
        }
        for name in wanted {
            let Some(menu) = self.menu(assets, name) else { continue };
            if self.played.insert(menu.name.clone()) {
                self.scripted.insert(menu.name.clone());
                self.push(assets, name);
                self.clear_focus();
            }
        }
    }
    /// Work the button by this name, or that runs this thread, on the screen in front, for tests
    /// that have no hands.
    pub fn press_named(&mut self, name: &str) -> bool {
        let Some(menu) = self.stack.last().cloned() else { return false };
        let found = menu.widgets.iter().position(|w| (w.name.eq_ignore_ascii_case(name) || w.server_thread.eq_ignore_ascii_case(name)) && interactive(w) && !self.disabled.contains(&w.name));
        if let Some(index) = found {
            self.choose(&menu, index);
        }
        found.is_some()
    }
}

/// A widget as scripts have changed it (`globalwidgetcommand name ...`).
#[derive(Clone, Debug, Default, PartialEq)]
struct Look {
    rect: Option<[f32; 4]>,
    fg: Option<[f32; 4]>,
    bg: Option<[f32; 4]>,
    tint: Option<[f32; 4]>,
    hover_tint: Option<[f32; 4]>,
    armed_tint: Option<[f32; 4]>,
    shader: Option<String>,
    model: Option<String>,
    roll: Option<f32>,
    /// `texturecoordinates`: left, top, right and bottom. Past 1 the picture repeats.
    coordinates: Option<[f32; 4]>,
    hidden: bool,
}

impl Look {
    /// The command's own word, then what it takes.
    fn change(&mut self, words: &[String]) {
        let four = Some(colour(words));
        let said = words.get(1).map(|w| w.to_ascii_lowercase()).unwrap_or_default();
        match words[0].to_ascii_lowercase().as_str() {
            "rect" => self.rect = four,
            "fgcolor" => self.fg = four,
            "bgcolor" => self.bg = four,
            "shadercolor" => self.tint = four,
            "hovershadercolor" => self.hover_tint = four,
            "armedshadercolor" => self.armed_tint = four,
            "texturecoordinates" => self.coordinates = four,
            "shader" => self.shader = Some(said),
            "rendermodel" => self.model = Some(if said == "null" { String::new() } else { said }),
            "rendermodelroll" => self.roll = Some(number(words, 1)),
            "hide" => self.hidden = true,
            "show" => self.hidden = false,
            _ => {}
        }
    }
    fn on(&self, widget: &Widget) -> Option<Widget> {
        if *self == Self::default() {
            return None;
        }
        let mut w = widget.clone();
        w.rect = self.rect.unwrap_or(w.rect);
        w.fg = self.fg.unwrap_or(w.fg);
        w.bg = self.bg.unwrap_or(w.bg);
        w.tint = self.tint.or(w.tint);
        w.hover_tint = self.hover_tint.or(w.hover_tint);
        w.armed_tint = self.armed_tint.or(w.armed_tint);
        if let Some(shader) = &self.shader {
            w.shader.clone_from(shader);
        }
        if let Some(model) = &self.model {
            w.view.model.clone_from(model);
        }
        w.view.angles.z = self.roll.unwrap_or(w.view.angles.z);
        Some(w)
    }
}

/// A repeating picture shown from one coordinate to another, as pieces that each stay within one
/// copy of it: where each starts and ends in the widget and in the picture, all 0 to 1.
fn tiles(from: f32, to: f32) -> Vec<(f32, f32, f32, f32)> {
    let span = to - from;
    if span <= 0. {
        return vec![(0., 1., 0., 1.)];
    }
    let mut out = Vec::new();
    let mut at = from;
    while at < to - 1e-4 && out.len() < 64 {
        let copy = (at + 1e-4).floor();
        let end = (copy + 1.).min(to);
        out.push(((at - from) / span, (end - from) / span, (at - copy).max(0.), end - copy));
        at = end;
    }
    out
}

/// Seconds since the interface first asked, for widgets that move. Not the window's clock, so
/// it works without a window.
pub(super) fn clock() -> f64 {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64()
}

/// Whether a command is that of a list's own button for the current row.
fn picks_row(saves: &crate::games::SaveScreens, command: &[String]) -> bool {
    let is = |at: usize, what: &str| command.get(at).is_some_and(|w| w.eq_ignore_ascii_case(what));
    is(0, saves.pick) || is(0, "globalwidgetcommand") && is(2, "activate") && saves.lists.iter().any(|list| is(1, list))
}

/// Whether a widget answers the pointer: buttons, settings and anything that runs something.
fn interactive(w: &Widget) -> bool {
    !w.commands.is_empty() || !w.choices.is_empty() || !w.server_thread.is_empty() || w.stay_pressed || (!w.cvar.is_empty() && matches!(w.kind.as_str(), "checkbox" | "slider"))
}

/// Where a moving widget is, some seconds after it started from a place: its own rectangle when its
/// screen opened, or where `mwc_setposition` put it. Each move takes the widget from where the last
/// one left it to a new place over its time; a move of no time jumps.
fn moved(w: &Widget, start: (f32, f32), since: f32) -> (f32, f32) {
    let (mut x, mut y) = start;
    if w.moves.is_empty() {
        return (x, y);
    }
    let length: f32 = w.moves.iter().map(|m| m.2).sum();
    let mut left = if w.repeat && length > 0. { since % length } else { since };
    for &(tx, ty, seconds) in &w.moves {
        if left >= seconds {
            (x, y) = (tx, ty);
            left -= seconds;
            continue;
        }
        let f = if seconds > 0. { left / seconds } else { 1. };
        return (x + (tx - x) * f, y + (ty - y) * f);
    }
    (x, y)
}

/// The menu's buttons and tables as (widget, centre), with the chosen one's centre if there is one.
fn buttons(menu: &Menu, chosen: Option<usize>, disabled: &std::collections::BTreeSet<String>, settings: &Settings) -> (Option<Vec2>, Vec<(usize, Vec2)>) {
    let list = menu
        .widgets
        .iter()
        .enumerate()
        .filter(|(_, w)| (interactive(w) || !w.rows.is_empty()) && !disabled.contains(&w.name) && (w.shown_with.is_empty() || !disabled.contains(&w.shown_with)))
        .filter(|(_, w)| w.shown_if.as_ref().is_none_or(|c| c.holds(settings)) && w.disabled_if.as_ref().is_none_or(|c| !c.holds(settings)))
        .map(|(i, w)| (i, vec2(w.rect[0] + w.rect[2] * 0.5, w.rect[1] + w.rect[3] * 0.5)))
        .collect::<Vec<_>>();
    let here = chosen.and_then(|c| list.iter().find(|b| b.0 == c)).map(|b| b.1);
    (here, list)
}

/// The closest button in a direction, counting sideways distance against it.
fn nearest(here: Vec2, others: &[(usize, Vec2)], dx: f32, dy: f32) -> Option<usize> {
    let way = vec2(dx, dy);
    others
        .iter()
        .filter_map(|(i, at)| {
            let d = *at - here;
            let along = d.dot(way);
            (along > 1.).then(|| (*i, along + (d - way * along).length() * 2.))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// The lines on show, of `count` in a box that holds `fit`, when `through` of them have been
/// reached.
fn page_of(count: usize, fit: usize, through: f32) -> std::ops::Range<usize> {
    let fit = fit.max(1);
    let reached = ((through.clamp(0., 1.) * count as f32) as usize).min(count.saturating_sub(1));
    let first = reached / fit * fit;
    first..(first + fit).min(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_console_too_small_shows_the_page_reached() {
        assert_eq!(page_of(3, 5, 0.9), 0..3);
        assert_eq!(page_of(7, 5, 0.), 0..5);
        assert_eq!(page_of(7, 5, 0.8), 5..7);
        assert_eq!(page_of(7, 5, 1.), 5..7);
        assert_eq!(page_of(0, 5, 0.), 0..0);
    }

    #[test]
    fn a_click_on_a_pull_down_takes_the_next_choice() {
        let text = "menu \"o\" 640 480 NONE 0\nresource\nSwitchBox\n{\nlinkcvar \"ui_radarviewmode\"\noption \"$$TopDown$$\" \"set ui_radarviewmode 2\" 2\noption \"$$Tilt$$\" \"set ui_radarviewmode 1\" 1\noption \"$$FreeLook$$\" \"set ui_radarviewmode 0\" 0\n}\n";
        let menu = parse(text, &mut |_| None);
        let mut ui = Ui::default();
        ui.settings.set("ui_radarviewmode", "0");
        ui.choose(&menu, 0);
        ui.settings.set("ui_radarviewmode", "2");
        ui.choose(&menu, 0);
        assert_eq!(ui.commands, ["set ui_radarviewmode 2", "set ui_radarviewmode 1"]);
    }

    #[test]
    fn widgets_test_settings_and_count_secrets_once() {
        let menu = parse("menu \"secrets\" 640 480 NONE 0\nresource\nButton\n{\ncvarcheckdisable g_secretCount 10 <\ncvarvisibility g_secretCount 1 >=\ndisabledfgcolor 0.3 0.3 0.3 0.3\nstuffcommand \"map secret1\"\n}\n", &mut |_| None);
        let w = &menu.widgets[0];
        assert_eq!(w.disabled_fg, Some([0.3; 4]));
        let mut settings = Settings::default();
        assert!(!w.shown_if.as_ref().unwrap().holds(&settings), "no secrets yet: hidden");
        let taken = ["m1 0 0 0", "m1 5 0 0"].map(String::from).into_iter().collect::<std::collections::BTreeSet<_>>();
        settings.add_secrets(&taken);
        settings.add_secrets(&taken);
        assert_eq!(settings.number("g_secretCount"), 2.);
        assert!(w.shown_if.as_ref().unwrap().holds(&settings));
        assert!(w.disabled_if.as_ref().unwrap().holds(&settings));
        settings.set("g_secretcount", "10");
        assert!(!w.disabled_if.as_ref().unwrap().holds(&settings));
        let plain = Condition::read(&["c".into(), "temp".into(), "3".into()]).unwrap();
        settings.set("temp", "3");
        assert!(plain.holds(&settings));
    }

    #[test]
    fn a_controller_moves_to_the_nearest_button_that_way() {
        let grid = [(0, vec2(100., 100.)), (1, vec2(300., 100.)), (2, vec2(100., 300.)), (3, vec2(300., 300.))];
        assert_eq!(nearest(grid[0].1, &grid, 1., 0.), Some(1));
        assert_eq!(nearest(grid[0].1, &grid, 0., 1.), Some(2));
        assert_eq!(nearest(grid[0].1, &grid, -1., 0.), None, "nothing that way");
        assert_eq!(nearest(grid[3].1, &grid, -1., 0.), Some(2), "same row before the far corner");
    }

    const SAMPLE: &str = "menu \"Main\" 640 480 NONE 0\nbgcolor 0 0 0 .75\nnoEscape 1\nalign bottom left\nshowcommand \"ui_showmouse\\n\"\ninclude \"a.inc\"\n\nresource\nButton\n{\ntitle \"$$NewGame$$\"\nname \"Default\"\nrect 44 55 138 32\nfgcolor 0.1 0.2 0.3 1.00\nhorizontaljustify center\nhovercommand \"globalwidgetcommand tip title \\\"$$Start$$\\\"\"\nstuffcommand \"pushmenu newgame\"\nordernumber 12\n}\nend.\nresource\nLabel\n{\nname \"after\"\n}\n";

    fn menu() -> Menu {
        let mut read = |p: &str| (p == "a.inc").then(|| "resource\nLabel\n{\nname \"Shared\"\nordernumber 1\nplayerstat health\nstatbar horizontal 0 100\nstatbar_shader \"hud/bar\"\n}\n".to_owned());
        parse(SAMPLE, &mut read)
    }

    /// TC-6 (R-EF-009.C10): Left and Right move a slider by its step, and pressing it doesn't hand
    /// it to the pointer.
    #[test]
    fn the_keys_move_a_stepped_slider() {
        let mut ui = Ui::default();
        let slider = Widget { kind: "slider".into(), rect: [100., 100., 100., 16.], cvar: "volume".into(), range: Some((0., 1.)), step: 0.1, ..Widget::default() };
        ui.put(Menu { name: "sound".into(), widgets: vec![slider], ..Menu::default() });
        ui.stack.push(ui.menus["sound"].clone().unwrap());
        ui.settings.shared.insert("volume".into(), "0.50".into());
        ui.navigate(0., 1.);
        ui.navigate(1., 0.);
        assert_eq!(ui.settings.get("volume"), "0.60");
        for _ in 0..9 {
            ui.navigate(-1., 0.);
        }
        assert_eq!(ui.settings.get("volume"), "0.00");
        ui.press();
        ui.work_pressed();
        assert_eq!((ui.dragging, ui.settings.get("volume").as_str()), (None, "0.00"));
    }

    #[test]
    fn a_screen_has_its_header_widgets_and_included_parts() {
        let m = menu();
        assert_eq!(m.name, "main");
        assert_eq!(m.size, (640., 480.));
        assert_eq!(m.bg[3], 0.75);
        assert!(m.no_escape);
        assert_eq!(m.align, ("bottom".to_owned(), "left".to_owned()));
        assert_eq!(m.widgets.len(), 2, "stops at end.");
        assert_eq!(m.widgets[0].name, "shared", "in file order, so what's included first is behind");
        assert_eq!(m.widgets[0].stat, "health");
        assert_eq!(m.widgets[0].bar, Some((0., 100.)));
        assert_eq!(m.widgets[1].kind, "button");
    }

    #[test]
    fn a_button_keeps_its_commands_with_inner_quotes() {
        let w = menu().widgets.remove(1);
        assert_eq!(w.commands, ["pushmenu newgame"]);
        assert_eq!(w.hover_commands, ["globalwidgetcommand tip title \"$$Start$$\""]);
        assert_eq!(w.rect, [44., 55., 138., 32.]);
        assert!(w.center_x);
        assert_eq!(w.fg, [0.1, 0.2, 0.3, 1.]);
    }

    #[test]
    fn the_string_table_gives_words_for_keys() {
        let mut table = BTreeMap::new();
        parse_strings("//note\nNewGame\t\t\"New Game\"\r\nother\n", &mut table);
        assert_eq!(table["newgame"], "New Game");
        let ui = Ui { strings: table, ..Ui::default() };
        assert_eq!(ui.say("$$NewGame$$"), "New Game");
        assert_eq!(ui.say("plain"), "plain");
        assert_eq!(ui.say("$$Absent$$"), "Absent");
        assert_eq!(ui.say("$$NewGame$$ now"), "New Game now");
    }

    #[test]
    fn a_font_file_gives_a_glyph_for_each_character() {
        let (height, index, glyphs) = parse_font("RitFont\nheight 19.0\naspect 1.0\nindirections {\n-1 0\n1 -1\n}\nlocations {\n{ 0.0 0.0 6.0 19.0 } { 7.0 0.0 5.0 19.0 }\n}\n").unwrap();
        assert_eq!(height, 19.);
        assert_eq!(index, [-1, 0, 1, -1]);
        assert_eq!(glyphs, [[0., 0., 6., 19.], [7., 0., 5., 19.]]);
    }

    #[test]
    fn scripts_change_widgets_by_name() {
        let words = |s: &str| super::words(s);
        let mut look = Look::default();
        let widget = Widget { name: "wave".into(), rect: [1., 2., 3., 4.], shader: "old".into(), ..Widget::default() };
        assert!(look.on(&widget).is_none());
        for command in ["rect 10 20 30 40 1", "shadercolor 1 0.5 0 1", "shader textures/New", "rendermodel null", "rendermodelroll 90", "texturecoordinates 0 0.5 1 2", "hide"] {
            look.change(&words(command));
        }
        let w = look.on(&widget).unwrap();
        assert_eq!((w.rect, w.tint, w.shader.as_str(), w.view.angles.z), ([10., 20., 30., 40.], Some([1., 0.5, 0., 1.]), "textures/new", 90.));
        assert!(look.hidden && w.view.model.is_empty());
        look.change(&words("show"));
        assert!(!look.hidden);
        // Half a copy, then a whole one, each in its share of the widget.
        let shown = tiles(0.5, 2.);
        assert_eq!(shown.len(), 2);
        assert!((shown[0].1 - 1. / 3.).abs() < 1e-4 && shown[0].2 == 0.5 && shown[1].2 == 0. && shown[1].3 == 1.);
    }
    #[test]
    fn menus_stack_commands_the_interface_owns_and_hand_back_the_rest() {
        let mut assets = Assets::fixture();
        let mut ui = Ui::default();
        ui.menus.insert("a".into(), Some(Rc::new(Menu { name: "a".into(), ..Menu::default() })));
        ui.menus.insert("b".into(), Some(Rc::new(Menu { name: "b".into(), ..Menu::default() })));
        let mut out = Vec::new();
        ui.run(&mut assets, "pushmenu a;pushmenu b\\n", &mut out);
        assert_eq!(ui.stack.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["a", "b"]);
        ui.run(&mut assets, "transitionmenu a 0", &mut out);
        assert_eq!(ui.stack.last().unwrap().name, "a");
        ui.run(&mut assets, "popmenu 0\npopmenu 0", &mut out);
        assert!(!ui.open());
        ui.run(&mut assets, "map ent-training1", &mut out);
        assert_eq!(out, [vec!["map".to_owned(), "ent-training1".to_owned()]]);
    }

    #[test]
    fn a_moving_hud_counts_from_when_it_first_went_up() {
        let mut ui = Ui::default();
        ui.start_moves("targetedhud");
        let first = ui.opened["targetedhud"];
        std::thread::sleep(std::time::Duration::from_millis(5));
        ui.start_moves("targetedhud");
        assert_eq!(ui.opened["targetedhud"], first);
        assert!(clock() > first);
    }

    #[test]
    fn a_widget_set_somewhere_moves_on_from_there() {
        let mut assets = Assets::fixture();
        let mut ui = Ui::default();
        let mut out = Vec::new();
        ui.run(&mut assets, "globalwidgetcommand Scroll mwc_setposition 0 416\\n", &mut out);
        assert!(out.is_empty());
        let (x, y, _) = ui.placed["scroll"];
        let w = Widget { moves: vec![(0., 75., 54.)], ..Widget::default() };
        assert_eq!(moved(&w, (x, y), 0.), (0., 416.));
        assert_eq!(moved(&w, (x, y), 27.), (0., 245.5));
        assert_eq!(moved(&w, (x, y), 60.), (0., 75.));
        // Without a place, the move starts from the widget's own rectangle.
        assert_eq!(moved(&w, (w.rect[0], w.rect[1]), 27.), (0., 37.5));
    }
}

/// Text the player reads, from the game's files. They are Windows-1252, not UTF-8: the apostrophe
/// in "let's" is byte 0x92. Typographic quotes and dashes become the plain ones the fonts have.
pub fn game_text(bytes: &[u8]) -> String {
    let plain = |c: char| match c {
        '\u{2018}' | '\u{2019}' => "'".to_string(),
        '\u{201C}' | '\u{201D}' => "\"".to_string(),
        '\u{2013}' | '\u{2014}' => "-".to_string(),
        '\u{2026}' => "...".to_string(),
        c => c.to_string(),
    };
    if let Ok(text) = std::str::from_utf8(bytes) {
        return text.chars().map(plain).collect();
    }
    bytes
        .iter()
        .map(|&b| match b {
            0x91 | 0x92 => "'".to_string(),
            0x93 | 0x94 => "\"".to_string(),
            0x96 | 0x97 => "-".to_string(),
            0x85 => "...".to_string(),
            0x80..=0x9f => "?".to_string(),
            b => char::from(b).to_string(),
        })
        .collect()
}

#[cfg(test)]
mod game_text_tests {
    #[test]
    fn windows_quotes_become_plain() {
        assert_eq!(super::game_text(b"let\x92s go \x93now\x94"), "let's go \"now\"");
        assert_eq!(super::game_text("it\u{2019}s".as_bytes()), "it's");
    }
}
