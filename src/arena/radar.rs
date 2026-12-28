//! The radar of the player's display (a `RadarDialog` widget) and the frame round what the player
//! looks at, with its words. What they show comes from `script::display`.
use super::script::display::Blip;
use super::ui::{Ui, Widget};
use super::ui_model::{stages, Shown, View};
use crate::assets::Assets;
use crate::materials::Stage;
use macroquad::prelude::*;
use std::collections::BTreeMap;

/// The parts of a `RadarDialog`, from its keys.
#[derive(Clone, Debug, Default)]
pub struct Dial {
    /// The ground, the fan of the view and the arrow to a far objective, which are models.
    grounds: [String; 2],
    fan: String,
    arrow: String,
    /// The shaders of a thing and an objective, plain and chosen.
    marks: [[String; 2]; 2],
    /// How far the camera stands from the middle (assumed: read as `range`), how wide the ground
    /// is drawn there, and the size of the marks.
    range: f32,
    across: f32,
    mark: f32,
    fills: [[f32; 4]; 2],
}

/// Horizontal and vertical field of view of the radar's camera, in degrees.
const FOV: f32 = 30.;
/// How wide the ground models are, which `groundmodelboundingsize` brings to its own size. The
/// others are drawn to the same scale (assumed).
const GROUND: f32 = 384.;

impl Dial {
    pub fn read(&mut self, key: &str, value: &str, colour: [f32; 4]) {
        let model = || value.replace('\\', "/").to_ascii_lowercase();
        let shader = || model().trim_end_matches(".spr").to_owned();
        let number = value.parse().unwrap_or(0.);
        match key {
            "simplegroundmodel" => self.grounds[0] = model(),
            "complexgroundmodel" => self.grounds[1] = model(),
            "fovmodel" => self.fan = model(),
            "objectivearrowmodel" => self.arrow = model(),
            "blipmodel" => self.marks[0][0] = shader(),
            "selectedblipmodel" => self.marks[0][1] = shader(),
            "objectiveblipmodel" => self.marks[1][0] = shader(),
            "objectiveselectedblipmodel" => self.marks[1][1] = shader(),
            "range" => self.range = number,
            "groundmodelboundingsize" => self.across = number,
            "blipscale" => self.mark = number,
            "simplebackgroundcolor" => self.fills[0] = colour,
            "complexbackgroundcolor" => self.fills[1] = colour,
            _ => {}
        }
    }
}

/// What the radar shows this frame.
#[derive(Default)]
pub struct Radar {
    pub blips: Vec<Blip>,
    /// The way the player looks.
    pub look: Vec3,
    /// A radar is in hand. Without one only what shows plainly does, from above.
    pub full: bool,
    /// Which way it turns with the view, as the setting for it says.
    pub turning: i32,
    layers: BTreeMap<String, Vec<(Texture2D, Stage)>>,
}

/// How far down the radar is looked at from, in degrees, when the player looks `pitch` down: from
/// above (2), tilted by the view (1), at a fixed tilt (3), or as the player looks (0).
fn tilt(turning: i32, pitch: f32) -> f32 {
    match turning {
        2 => 90.,
        3 => 30.,
        1 => 90. - 2. * pitch.clamp(0., 40.),
        _ => pitch,
    }
}

/// Turns the level's directions into the radar camera's: x ahead, y left, z up.
fn view(look: Vec3, tilted: impl Fn(f32) -> f32) -> Mat3 {
    let (yaw, pitch) = (look.y.atan2(look.x), -look.z.clamp(-1., 1.).asin().to_degrees());
    (Mat3::from_rotation_z(yaw) * Mat3::from_rotation_y(tilted(pitch).to_radians())).transpose()
}

impl Radar {
    fn view(&self) -> Mat3 {
        let turning = if self.full { self.turning } else { 2 };
        view(self.look, |pitch| tilt(turning, pitch))
    }
    /// The name of the thing looked at, if it is on the radar.
    pub fn words(&self) -> String {
        let name = self.blips.iter().find(|b| b.chosen && !b.name.is_empty()).map(|b| format!("$${}$$", b.name));
        name.unwrap_or_default()
    }
}

/// Where a point of the radar camera's space falls in a square of side 1, from its top left.
fn on_dial(p: Vec3) -> Option<Vec2> {
    let half = p.x * (FOV * 0.5).to_radians().tan();
    (half > 0.).then(|| vec2(0.5 - p.y / half * 0.5, 0.5 - p.z / half * 0.5))
}

/// The rectangle (left, top, right, bottom) in the 640 by 480 page that a box in the world covers,
/// kept inside its edges, and on the left of `right` to leave room for words. None if out of view.
pub fn outline(camera: &Camera3D, aspect: f32, (min, max): (Vec3, Vec3), right: f32) -> Option<[f32; 4]> {
    let ahead = (camera.target - camera.position).normalize_or_zero();
    let side = ahead.cross(camera.up).normalize_or_zero();
    let up = side.cross(ahead);
    let tall = (camera.fovy * 0.5).tan();
    if ((min + max) * 0.5 - camera.position).dot(ahead) <= 0. {
        return None;
    }
    let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for corner in 0..8 {
        let pick = |axis: usize| if corner >> axis & 1 == 0 { min[axis] } else { max[axis] };
        let to = vec3(pick(0), pick(1), pick(2)) - camera.position;
        let depth = to.dot(ahead).max(1.);
        let at = vec2(320. * (1. + to.dot(side) / (depth * tall * aspect)), 240. * (1. - to.dot(up) / (depth * tall)));
        (low, high) = (low.min(at), high.max(at));
    }
    if high.x < 0. || low.x > 640. || high.y < 0. || low.y > 480. {
        return None;
    }
    let (from, to) = (vec2(5., 5.), vec2(right, 475.));
    let (low, high) = (low.clamp(from, to), high.clamp(from, to));
    Some([low.x, low.y, high.x, high.y])
}

/// The most lines written beside a frame, and how far right it may reach with words beside it.
const LINES: usize = 12;
const ROOM: f32 = 507.;

impl Ui {
    /// Draw a `RadarDialog` in this rectangle of the window.
    pub(super) fn draw_radar(&mut self, assets: &mut Assets, w: &Widget, rect: (f32, f32, f32, f32)) {
        let dial = &w.dial;
        let (x, y, width, height) = rect;
        let full = self.radar.full;
        let fill = dial.fills[full as usize];
        if fill[3] > 0. {
            draw_rectangle(x, y, width, height, Color::new(fill[0], fill[1], fill[2], fill[3]));
        }
        let turned = self.radar.view();
        let middle = vec3(dial.range, 0., 0.);
        let scale = dial.across / GROUND;
        self.draw_part(assets, &dial.grounds[full as usize], (middle, turned * scale), rect);
        let yaw = Mat3::from_rotation_z(self.radar.look.y.atan2(self.radar.look.x));
        self.draw_part(assets, &dial.fan, (middle, turned * yaw * scale), rect);
        // Objectives go over the rest.
        let mut blips = std::mem::take(&mut self.radar.blips);
        blips.sort_by_key(|b| b.objective);
        for blip in blips.iter().filter(|b| full || b.plain) {
            if blip.objective && blip.at.length() > 1. {
                let toward = Mat3::from_quat(Quat::from_rotation_arc(Vec3::X, blip.at.normalize()));
                self.draw_part(assets, &dial.arrow, (middle, turned * toward * scale), rect);
                continue;
            }
            let alpha = if blip.objective { 1. } else { (1. - blip.at.z.abs()).max(0.).powi(2) };
            let place = turned * blip.at * dial.across * 0.5 + middle;
            let Some(at) = on_dial(place) else { continue };
            // A sprite is as many units wide as its image, times its scale.
            let unit = width / (2. * place.x * (FOV * 0.5).to_radians().tan());
            let shader = &dial.marks[blip.objective as usize][blip.chosen as usize];
            self.draw_mark(assets, shader, (vec2(x + at.x * width, y + at.y * height), unit * dial.mark), blip.colour.extend(alpha));
        }
        self.radar.blips = blips;
    }

    fn draw_part(&mut self, assets: &mut Assets, model: &str, (middle, turn): (Vec3, Mat3), rect: (f32, f32, f32, f32)) {
        if model.is_empty() {
            return;
        }
        if !self.models.contains_key(model) {
            let shown = Shown::load(assets, &View { model: model.to_owned(), ..View::default() }, &self.specs);
            self.models.insert(model.to_owned(), shown);
        }
        if let Some(shown) = self.models.get_mut(model).and_then(Option::as_mut) {
            shown.draw_turned(super::ui::clock(), rect, FOV, middle, turn);
        }
    }

    fn draw_mark(&mut self, assets: &mut Assets, shader: &str, (at, scale): (Vec2, f32), colour: Vec4) {
        if !self.radar.layers.contains_key(shader) {
            let found = stages(assets, &self.specs, "", shader);
            self.radar.layers.insert(shader.to_owned(), found);
        }
        let now = super::ui::clock() as f32;
        for (texture, stage) in &self.radar.layers[shader] {
            let mut tint = if stage.vertex_alpha { colour } else { vec4(1., 1., 1., colour.w) };
            if let Some(wave) = &stage.alpha {
                tint.w *= wave.sample(now).clamp(0., 1.);
            }
            let size = vec2(texture.width(), texture.height()) * scale;
            let corner = at - size * 0.5;
            // Its image turns as its stage says: seen from the middle, the way its edge goes.
            let edge = stage.uv(vec2(1., 0.5), Vec3::ZERO, now) - Vec2::splat(0.5);
            draw_texture_ex(texture, corner.x, corner.y, Color::from_vec(tint), DrawTextureParams { dest_size: Some(size), rotation: -edge.y.atan2(edge.x), ..Default::default() });
        }
    }

    /// The frame round a thing, `shown` of the way there, and its words, `written` out so far.
    pub fn draw_frame(&mut self, assets: &mut Assets, camera: &Camera3D, bounds: (Vec3, Vec3), look: (&str, Vec3), words: &str, (shown, written): (f32, f32)) {
        let right = if words.is_empty() { 635. } else { ROOM };
        let Some([left, top, right, bottom]) = outline(camera, screen_width() / screen_height().max(1.), bounds, right) else { return };
        let (sx, sy) = self.page();
        if let Some(texture) = self.image(assets, look.0) {
            let size = vec2((right - left) * sx, (bottom - top) * sy);
            draw_texture_ex(&texture, left * sx, top * sy, Color::from_vec(look.1.extend(shown)), DrawTextureParams { dest_size: Some(size), ..Default::default() });
        }
        let font = super::ui::fonts().1;
        let height = self.line_height(assets, font);
        let mut lines = Vec::new();
        for paragraph in words.replace("\\n", "\n").split('\n') {
            lines.extend(self.wrap(assets, font, paragraph, (635. - right - 10.) * sx));
        }
        lines.truncate(LINES);
        let mut left_over = (lines.iter().map(|l| l.chars().count()).sum::<usize>() as f32 * written).ceil() as usize;
        for (n, line) in lines.iter().enumerate() {
            let part = line.chars().take(left_over).collect::<String>();
            left_over -= part.chars().count();
            self.draw_text_at(assets, font, &part, (right + 10.) * sx, (top + 10.) * sy + height * n as f32, Color::new(1., 1., 1., shown));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: Vec2, b: Vec2) -> bool {
        a.distance(b) < 1e-3
    }

    /// R-EF2-007 TC-1: what is ahead of the player is up on a radar seen from above, and what is on
    /// the left on its left.
    #[test]
    fn a_radar_from_above_has_ahead_up_and_left_left() {
        for look in [Vec3::X, Vec3::Y, vec3(-0.6, 0.8, 0.), vec3(0.6, 0., -0.8)] {
            let radar = Radar { look, full: false, ..Radar::default() };
            let ahead = vec3(look.x, look.y, 0.).normalize();
            let place = |at: Vec3| on_dial(radar.view() * at * 24. + vec3(110., 0., 0.)).unwrap();
            let far = 0.5 * 24. / (110. * 15f32.to_radians().tan());
            assert!(near(place(ahead), vec2(0.5, 0.5 - far)), "{look} {}", place(ahead));
            assert!(near(place(Vec3::Z.cross(ahead)), vec2(0.5 - far, 0.5)));
            assert!(near(place(Vec3::ZERO), vec2(0.5, 0.5)));
        }
    }

    /// R-EF2-007 TC-1: the setting says how it turns with the view.
    #[test]
    fn the_radar_tilts_as_its_setting_says() {
        assert_eq!([0., 20., 60.].map(|pitch| tilt(1, pitch)), [90., 50., 10.]);
        assert_eq!([0., 20.].map(|pitch| tilt(0, pitch)), [0., 20.]);
        assert_eq!((tilt(2, 20.), tilt(3, 20.)), (90., 30.));
    }

    /// R-EF2-007 TC-2: a box in the middle of the view gets a frame there, inside the page.
    #[test]
    fn a_frame_covers_the_box_and_stays_on_the_page() {
        let camera = Camera3D { position: Vec3::ZERO, target: Vec3::X, up: Vec3::Z, fovy: 90f32.to_radians(), ..Default::default() };
        let boxed = |at: Vec3, half: f32, right| outline(&camera, 4. / 3., (at - Vec3::splat(half), at + Vec3::splat(half)), right);
        let [left, top, right, bottom] = boxed(vec3(110., 0., 0.), 10., 635.).unwrap();
        assert!(near(vec2(left, top), vec2(296., 216.)) && near(vec2(right, bottom), vec2(344., 264.)), "{left} {top} {right} {bottom}");
        assert_eq!(boxed(vec3(110., 0., 0.), 100., 507.), Some([5., 5., 507., 475.]));
        assert_eq!(boxed(vec3(-110., 0., 0.), 10., 635.), None);
        assert_eq!(boxed(vec3(110., 400., 0.), 10., 635.), None);
        // Left in the world is left on the page.
        assert!(boxed(vec3(110., 50., 0.), 10., 635.).unwrap()[2] < 320.);
    }

    #[test]
    fn a_radar_reads_its_own_keys() {
        let menu = super::super::ui::parse("menu \"r\" 128 154 NONE 0\nresource\nRadarDialog\n{\nrect 6 6 116 116\nblipmodel \"a/b.spr\"\nobjectiveselectedblipmodel \"a/c.spr\"\nrange 110\ngroundmodelboundingsize 48\nblipScale 0.35\ncomplexbackgroundcolor 0 0 0 0.9\n}\nresource\nLabel\n{\nstringProperty \"RadarDialog\" \"RadarString\"\n}\n", &mut |_| None);
        let dial = &menu.widgets[0].dial;
        assert_eq!((dial.marks[0][0].as_str(), dial.marks[1][1].as_str(), dial.range, dial.across, dial.mark), ("a/b", "a/c", 110., 48., 0.35));
        assert_eq!((dial.fills[1][3], menu.widgets[1].words_of.as_str()), (0.9, "radarstring"));
    }
}
