//! Lens flares: glows an effect, a weapon or a Borg's eye puts on the view (`lensflare` in an
//! emitter), as `global/lensflare1.txt` describes them. A corona sits on the light; flares lie
//! along the line from it through the middle of the screen (0 the light, 1 opposite it).
use macroquad::prelude::*;
use std::collections::BTreeMap;

/// How far a flare without `noMaxDist` carries, fading all the way. Assumed: the file only says
/// that there is such a distance.
const REACH: f32 = 2048.;

/// One picture of a flare: its radius as a share of the screen's height (assumed; the file says
/// "of screen"), its place on the line, its shader and strength.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub size: f32,
    pub place: f32,
    pub shader: String,
    pub alpha: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kind {
    /// The flare starts where the view faces the light this squarely (a cosine).
    pub dot_min: f32,
    /// Seconds to fade when something comes between.
    pub fade: f32,
    pub endless: bool,
    pub pieces: Vec<Piece>,
}

/// An emitter's `lensflare <kind> r g b scale`. The replacement shader isn't read; none uses it.
#[derive(Clone, Debug, PartialEq)]
pub struct Flare {
    pub kind: std::rc::Rc<Kind>,
    pub color: Vec3,
    pub scale: f32,
}

pub fn parse(text: &str) -> BTreeMap<String, std::rc::Rc<Kind>> {
    let (mut kinds, mut open) = (BTreeMap::new(), None::<(String, Kind)>);
    for line in text.lines() {
        let line = line.split("//").next().unwrap_or("");
        let words = line.split_whitespace().collect::<Vec<_>>();
        let Some(key) = words.first().map(|w| w.to_ascii_lowercase()) else { continue };
        let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok());
        if key == "begin" {
            open = words.get(1).map(|n| (n.to_ascii_lowercase(), Kind::default()));
            continue;
        }
        if key == "end" {
            if let Some((name, kind)) = open.take() {
                kinds.insert(name, std::rc::Rc::new(kind));
            }
            continue;
        }
        let Some((_, kind)) = open.as_mut() else { continue };
        let shader = |i: usize| words.get(i).map(|w| w.to_ascii_lowercase()).unwrap_or_default();
        match key.as_str() {
            "dot_min" => kind.dot_min = number(1).unwrap_or(0.),
            "fadetime" => kind.fade = number(1).unwrap_or(0.),
            "nomaxdist" => kind.endless = true,
            "corona" => kind.pieces.push(Piece { size: number(1).unwrap_or(0.), place: 0., shader: shader(2), alpha: number(3).unwrap_or(1.) }),
            "flare" => kind.pieces.push(Piece { size: number(1).unwrap_or(0.), place: number(2).unwrap_or(0.), shader: shader(3), alpha: number(4).unwrap_or(1.) }),
            _ => {}
        }
    }
    kinds
}

/// The view a flare is drawn on: half its height and width at a distance of 1.
#[derive(Clone, Copy)]
pub struct Lens {
    pub eye: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
    pub half: Vec2,
}

impl Flare {
    /// How strong it is from here with nothing between, from 0 to 1.
    pub fn strength(&self, lens: &Lens, at: Vec3) -> f32 {
        let way = at - lens.eye;
        let dot = way.normalize_or_zero().dot(lens.forward);
        if dot <= self.kind.dot_min.max(0.01) {
            return 0.;
        }
        let near = if self.kind.endless { 1. } else { (1. - way.length() / REACH).max(0.) };
        ((dot - self.kind.dot_min) / (1. - self.kind.dot_min).max(0.001)).min(1.) * near
    }
    /// Its pictures, on a plane just beyond the near one so that nothing cuts into them.
    pub fn draws(&self, lens: &Lens, at: Vec3, strength: f32, out: &mut Vec<super::fx::Draw>) {
        const PLANE: f32 = 3.;
        let right = lens.forward.cross(lens.up).normalize_or_zero();
        let up = right.cross(lens.forward);
        let way = at - lens.eye;
        let depth = way.dot(lens.forward);
        if depth <= 0. || strength <= 0. {
            return;
        }
        let light = vec2(way.dot(right), way.dot(up)) / depth;
        // Off the screen's edge there is no light to flare.
        if light.x.abs() > lens.half.x || light.y.abs() > lens.half.y {
            return;
        }
        let color = (self.color.clamp(Vec3::ZERO, Vec3::ONE) * 255.).to_array().map(|c| c as u8);
        for piece in &self.kind.pieces {
            let spot = light * (1. - 2. * piece.place);
            let c = lens.eye + (lens.forward + right * spot.x + up * spot.y) * PLANE;
            let radius = piece.size * self.scale * lens.half.y * 2. * PLANE;
            let (r, u) = (right * radius, up * radius);
            out.push(super::fx::Draw {
                shader: piece.shader.clone(),
                shape: super::fx::Shape::Quad { corners: [c - r + u, c + r + u, c + r - u, c - r - u] },
                color: [color[0], color[1], color[2], (strength * piece.alpha * 255.).clamp(0., 255.) as u8],
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flares_lie_on_the_line_through_the_middle_and_fade_away_from_it() {
        let kinds = parse("// notes\nbegin Sun\ndot_min .5\nflare .1 0 a\nflare .2 1 B .3 // far\nnoMaxDist\nfadetime .1\nend\nbegin corona\ncorona .15 c\nend\n");
        assert_eq!((kinds.len(), kinds["corona"].pieces.len(), kinds["corona"].endless), (2, 1, false));
        let flare = Flare { kind: kinds["sun"].clone(), color: Vec3::X, scale: 1. };
        let lens = Lens { eye: Vec3::ZERO, forward: Vec3::X, up: Vec3::Z, half: vec2(1., 1.) };
        let at = vec3(100., 50., 0.);
        let (ahead, aside) = (flare.strength(&lens, Vec3::X * 9000.), flare.strength(&lens, at));
        assert!(ahead == 1. && aside > 0. && aside < 1. && flare.strength(&lens, Vec3::Y) == 0., "{ahead} {aside}");
        let mut out = Vec::new();
        flare.draws(&lens, at, 1., &mut out);
        let middle = |i: usize| match out[i].shape {
            crate::arena::script::fx::Shape::Quad { corners } => (corners[0] + corners[2]) * 0.5,
            _ => panic!("not a quad"),
        };
        assert!((middle(0) - vec3(3., 1.5, 0.)).length() < 0.01 && (middle(1) - vec3(3., -1.5, 0.)).length() < 0.01);
        assert!(out[1].shader == "b" && out[1].color == [255, 0, 0, 76], "{:?}", out[1].color);
        let near = Flare { kind: kinds["corona"].clone(), color: Vec3::ONE, scale: 1. };
        assert!(near.strength(&lens, Vec3::X * 100.) > near.strength(&lens, Vec3::X * 1000.) && near.strength(&lens, Vec3::X * 3000.) == 0.);
    }
}
