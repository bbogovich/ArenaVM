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
    pub max_stat: String,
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
}

fn number(words: &[String], at: usize) -> f32 {
    words.get(at).and_then(|w| w.parse().ok()).unwrap_or(0.)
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
            _ => {}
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
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub health: f32,
    pub armor: f32,
    pub shots: f32,
    pub max_shots: f32,
    pub ammo: f32,
    pub max_ammo: f32,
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
            _ => 0.,
        }
    }
}

#[derive(Default)]
pub struct Ui {
    specs: BTreeMap<String, MaterialSpec>,
    images: BTreeMap<String, Option<Texture2D>>,
    fonts: BTreeMap<String, Option<Rc<Font>>>,
    pub strings: BTreeMap<String, String>,
    menus: BTreeMap<String, Option<Rc<Menu>>>,
    pub stack: Vec<Rc<Menu>>,
    pub huds: Vec<String>,
    titles: BTreeMap<String, String>,
    hovered: Option<(usize, usize)>,
    pub commands: Vec<String>,
    pub sounds: Vec<String>,
    /// The button a controller is on, in the top menu, and whether it was just pressed.
    focus: Option<usize>,
    press: bool,
    last_mouse: (f32, f32),
    /// The row a controller is on in a list of saves.
    pub row: usize,
    /// Widgets switched off by name, as the controls screen does with its four tables.
    disabled: std::collections::BTreeSet<String>,
    /// The table cell chosen, by row and slot, and one waiting for a key.
    cell: (usize, usize),
    capturing: Option<(String, usize)>,
    pub bindings: super::bindings::Bindings,
}

impl Ui {
    pub fn load(assets: &mut Assets) -> Self {
        let mut ui = Self {
            specs: crate::texture::read_materials(assets).unwrap_or_default(),
            bindings: super::bindings::Bindings::load(),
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
        match text.strip_prefix("$$").and_then(|t| t.strip_suffix("$$")) {
            Some(key) => self.strings.get(&key.to_ascii_lowercase()).cloned().unwrap_or_else(|| key.to_owned()),
            None => text.to_owned(),
        }
    }
    fn image(&mut self, assets: &mut Assets, shader: &str) -> Option<Texture2D> {
        if let Some(found) = self.images.get(shader) {
            return found.clone();
        }
        let spec = self.specs.get(shader);
        let stage = spec.and_then(|s| s.stages.iter().find(|st| st.images.iter().any(|i| !i.starts_with('$'))));
        let additive = stage.is_some_and(|st| st.blend == crate::materials::Blend::Add);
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
        let font = (|| {
            let bytes = assets.read(&format!("fonts/{name}.ritualfont")).ok()?;
            let (height, index, glyphs) = parse_font(&String::from_utf8_lossy(&bytes))?;
            let image = crate::texture::decode(assets, &format!("sysimg/fonts/{name}.dds")).ok()?;
            let texture = Texture2D::from_rgba8(image.width, image.height, &image.pixels);
            texture.set_filter(FilterMode::Linear);
            Some(Rc::new(Font { texture, height, index, glyphs }))
        })();
        self.fonts.insert(name.to_owned(), font.clone());
        font
    }
    pub fn menu(&mut self, assets: &mut Assets, name: &str) -> Option<Rc<Menu>> {
        let key = name.to_ascii_lowercase();
        if let Some(found) = self.menus.get(&key) {
            return found.clone();
        }
        let path = [format!("ui/menu_{key}.urc"), format!("ui/{key}.urc")].into_iter().find(|p| assets.contains(p));
        let menu = path.and_then(|path| assets.read(&path).ok()).map(|bytes| {
            let text = game_text(&bytes);
            let mut read = |p: &str| assets.read(p).ok().map(|b| game_text(&b));
            Rc::new(parse(&text, &mut read))
        });
        self.menus.insert(key, menu.clone());
        menu
    }
    pub fn push(&mut self, assets: &mut Assets, name: &str) -> bool {
        match self.menu(assets, name) {
            Some(menu) => {
                self.commands.extend(menu.on_show.iter().cloned());
                self.stack.push(menu);
                true
            }
            None => false,
        }
    }
    /// A controller moves between buttons: to the nearest one that way. The first move, or a
    /// press with nothing chosen, lands on the first button.
    pub fn navigate(&mut self, dx: f32, dy: f32) {
        let Some(menu) = self.stack.last().cloned() else { return };
        let (from, others) = buttons(&menu, self.focus, &self.disabled);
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
    pub fn press(&mut self) {
        match self.focus {
            Some(_) => self.press = true,
            None => self.navigate(0., 0.),
        }
    }
    pub fn clear_focus(&mut self) {
        self.focus = None;
        self.press = false;
        self.row = 0;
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
                    self.push(assets, &arg);
                }
                "popmenu" => {
                    self.stack.pop();
                }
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
                "globalwidgetcommand" => {
                    if parts.len() > 3 && parts[2].eq_ignore_ascii_case("title") {
                        self.titles.insert(arg.to_ascii_lowercase(), parts[3].clone());
                    } else if parts.len() == 3 && parts[2].eq_ignore_ascii_case("title") {
                        self.titles.remove(&arg.to_ascii_lowercase());
                    }
                }
                "ui_showmouse" | "ui_hidemouse" | "unpause" | "pause" | "set" | "seta" | "script" | "cam" | "snd" | "wait" => {
                    out.push(parts.clone());
                }
                _ => out.push(parts.clone()),
            }
        }
    }
    fn page(&self) -> (f32, f32) {
        (screen_width() / 640., screen_height() / 480.)
    }
    fn draw_text_at(&mut self, assets: &mut Assets, font: &str, text: &str, x: f32, y: f32, colour: Color) -> (f32, f32) {
        let (sx, sy) = self.page();
        let name = if font.is_empty() { "serpentinemedium-10" } else { font };
        let Some(font) = self.font(assets, name) else {
            draw_text(text, x, y + 16., 18., colour);
            return (text.len() as f32 * 8., 16.);
        };
        let mut pen = x;
        for byte in text.bytes() {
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
    fn measure(&mut self, assets: &mut Assets, font: &str, text: &str) -> f32 {
        let (sx, _) = self.page();
        let name = if font.is_empty() { "serpentinemedium-10" } else { font };
        let Some(font) = self.font(assets, name) else { return text.len() as f32 * 8. };
        text.bytes()
            .map(|b| {
                let glyph = font.index.get(b as usize).copied().unwrap_or(-1);
                usize::try_from(glyph).ok().and_then(|i| font.glyphs.get(i)).map_or(font.height * 0.3 * sx, |g| g[2] * sx)
            })
            .sum()
    }
    pub fn draw_line(&mut self, assets: &mut Assets, text: &str, x: f32, y: f32, colour: Color) {
        let (sx, sy) = self.page();
        self.draw_text_at(assets, "serpentinemedium-10", text, x * sx, y * sy, colour);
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
        if menu.bg[3] > 0. {
            let c = Color::new(menu.bg[0], menu.bg[1], menu.bg[2], menu.bg[3]);
            draw_rectangle(ox * sx, oy * sy, menu.size.0 * sx, menu.size.1 * sy, c);
        }
        let (mx, my) = mouse_position();
        // A controller's choice stands until the mouse moves.
        if depth.is_some() && (mx, my) != self.last_mouse {
            self.last_mouse = (mx, my);
            self.focus = None;
        }
        let focus = if depth.is_some() { self.focus } else { None };
        let mut hovered = None;
        for (index, w) in menu.widgets.iter().enumerate() {
            if !w.name.is_empty() && self.disabled.contains(&w.name) {
                continue;
            }
            let x = (ox + w.rect[0]) * sx;
            let y = (oy + w.rect[1]) * sy;
            let (width, height) = (w.rect[2] * sx, w.rect[3] * sy);
            if !w.rows.is_empty() {
                self.draw_table(assets, w, (x, y, width, height), depth.is_some(), focus == Some(index));
                continue;
            }
            let inside = focus == Some(index) || (focus.is_none() && depth.is_some() && mx >= x && mx < x + width && my >= y && my < y + height);
            if inside && !w.commands.is_empty() {
                hovered = Some(index);
            }
            // A model turning behind a screen isn't drawn, so nor is the backdrop for it.
            if w.bg[3] > 0. && w.kind != "rendermodel" {
                draw_rectangle(x, y, width, height, Color::new(w.bg[0], w.bg[1], w.bg[2], w.bg[3]));
            }
            let pressing = inside && is_mouse_button_down(MouseButton::Left);
            let shader = if pressing && !w.pressed_shader.is_empty() {
                &w.pressed_shader
            } else if inside && !w.hover_shader.is_empty() {
                &w.hover_shader
            } else {
                &w.shader
            };
            if !shader.is_empty() {
                if let Some(texture) = self.image(assets, &shader.clone()) {
                    draw_texture_ex(&texture, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(width, height)), ..Default::default() });
                }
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
            let text = if w.bar.is_none() && !w.stat.is_empty() {
                format!("{value:.0}")
            } else {
                match self.titles.get(&w.name) {
                    Some(title) => title.clone(),
                    None => w.title.clone(),
                }
            };
            if !text.is_empty() {
                let text = self.say(&text);
                let tw = self.measure(assets, &w.font, &text);
                let tx = if w.center_x { x + (width - tw) * 0.5 } else if w.right { x + width - tw } else { x };
                let line = self.font(assets, if w.font.is_empty() { "serpentinemedium-10" } else { &w.font }).map_or(16., |f| f.height) * sy;
                let ty = if w.center_y { y + (height - line) * 0.5 } else { y };
                self.draw_text_at(assets, &w.font, &text, tx, ty, Color::new(w.fg[0], w.fg[1], w.fg[2], w.fg[3]));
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
        if let Some(h) = hovered {
            if is_mouse_button_pressed(MouseButton::Left) || std::mem::take(&mut self.press) {
                self.focus = None;
                let w = &menu.widgets[h];
                self.commands.extend(w.commands.iter().cloned());
                if !w.click_sound.is_empty() {
                    self.sounds.push(w.click_sound.clone());
                }
            }
        }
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
        let font = if w.font.is_empty() { "serpentinemedium-8".to_owned() } else { w.font.clone() };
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
            self.sounds.push("sound/misc/menu/click.wav".into());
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
    }
}

/// The menu's buttons and tables as (widget, centre), with the chosen one's centre if there is one.
fn buttons(menu: &Menu, chosen: Option<usize>, disabled: &std::collections::BTreeSet<String>) -> (Option<Vec2>, Vec<(usize, Vec2)>) {
    let list = menu
        .widgets
        .iter()
        .enumerate()
        .filter(|(_, w)| (!w.commands.is_empty() || !w.rows.is_empty()) && !disabled.contains(&w.name))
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

#[cfg(test)]
mod tests {
    use super::*;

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
    }

    #[test]
    fn a_font_file_gives_a_glyph_for_each_character() {
        let (height, index, glyphs) = parse_font("RitFont\nheight 19.0\naspect 1.0\nindirections {\n-1 0\n1 -1\n}\nlocations {\n{ 0.0 0.0 6.0 19.0 } { 7.0 0.0 5.0 19.0 }\n}\n").unwrap();
        assert_eq!(height, 19.);
        assert_eq!(index, [-1, 0, 1, -1]);
        assert_eq!(glyphs, [[0., 0., 6., 19.], [7., 0., 5., 19.]]);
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
