//! Portal viewpoints are data references, not executable map scripts.
use crate::{assets::Assets, bsp::Bsp};
use anyhow::Result;
use macroquad::prelude::*;
use std::collections::BTreeSet;

/// What a map's sky does that its script and materials don't say, by map name. A game without
/// this reads them only from those.
#[derive(Debug)]
pub struct Rules {
    /// The targetname of the viewpoint, on a map whose script does not choose one.
    pub marked_viewpoint: fn(&str) -> Option<&'static str>,
    /// The script function whose `+skyorigin` names the sky a map starts with.
    pub starts_in: fn(&str) -> Option<&'static str>,
    /// Where the camera stands from a map's only viewpoint.
    pub offset: fn(&str) -> Vec3,
    pub rotation: fn(&str) -> Quat,
    /// Whether a face, by map, model, material and bounds, opens onto the sky room.
    pub opens: fn(&str, usize, &str, Vec3, Vec3) -> bool,
    /// Whether a map's sky room is drawn over black.
    pub over_black: fn(&str) -> bool,
    /// The moving entity the sky camera rides.
    pub camera: &'static str,
}
pub(crate) fn rules() -> Option<&'static Rules> {
    crate::games::active().rules.drawing.skies
}

/// The body of one function in a map script, comments removed.
pub fn body(text: &str, name: &str) -> String {
    let clean = text
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    let Some(open) = clean
        .match_indices(&format!("void {name}("))
        .find_map(|(start, _)| {
            let tail = &clean[start..];
            let open = tail.find('{')?;
            (!tail[..open].contains(';')).then_some(start + open)
        })
    else {
        return String::new();
    };
    let mut depth = 1;
    for (i, c) in clean[open + 1..].char_indices() {
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
        }
        if depth == 0 {
            return clean[open + 1..open + 1 + i].to_owned();
        }
    }
    String::new()
}

/// The entity a map script marks as its sky camera.
pub fn sky_target(text: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let (target, args) = l.trim().strip_prefix('$')?.split_once(".rendereffects")?;
        args.contains("+skyorigin").then(|| target.to_owned())
    })
}

/// How a piece of a sky moves: spin, a looping path and a shrink, as a map script sets them.
#[derive(Clone, Default)]
pub struct Motion {
    pub(crate) pivot: Vec3,
    pub(crate) rotation: Vec3,
    pub(crate) scale: f32,
    pub(crate) delay: f32,
    pub(crate) path: Vec<(Vec3, f32)>,
    /// From this far along the path, the factor the scale takes by the seconds since.
    pub(crate) shrink: Option<(f32, fn(f32) -> f32)>,
}
impl Motion {
    pub fn transform(&self, time: f32) -> (Vec3, Quat, f32) {
        let a = self.rotation * time;
        let r = Quat::from_rotation_z(a.y.to_radians())
            * Quat::from_rotation_y(a.x.to_radians())
            * Quat::from_rotation_x(a.z.to_radians());
        let mut position = self.pivot;
        let mut scale = self.scale;
        if time >= self.delay && !self.path.is_empty() {
            let duration = self.path.iter().map(|p| p.1).sum::<f32>();
            if let Some((start, factor)) = self.shrink.filter(|s| time >= self.delay + s.0) {
                scale *= factor((time - self.delay - start).rem_euclid(duration));
            }
            let mut t = (time - self.delay).rem_euclid(duration);
            for (i, &(p, d)) in self.path.iter().enumerate() {
                if t <= d {
                    // Interpolating spline through the authored nodes; original
                    // executable spline tension is not available in the assets.
                    let n = self.path.len();
                    let u = t / d;
                    let p0 = self.path[(i + n - 1) % n].0;
                    let p2 = self.path[(i + 1) % n].0;
                    let p3 = self.path[(i + 2) % n].0;
                    position = 0.5
                        * ((2. * p)
                            + (-p0 + p2) * u
                            + (2. * p0 - 5. * p + 4. * p2 - p3) * u * u
                            + (-p0 + 3. * p - 3. * p2 + p3) * u * u * u);
                    break;
                }
                t -= d;
            }
        }
        (position, r, scale)
    }
    pub fn point(&self, p: Vec3, time: f32) -> Vec3 {
        let (o, r, s) = self.transform(time);
        o + r * (p - self.pivot) * s
    }
    pub fn normal(&self, p: Vec3, time: f32) -> Vec3 {
        self.transform(time).1 * p
    }
}

pub fn origin(assets: &mut Assets, name: &str, map: &Bsp) -> Result<Option<Vec3>> {
    let rules = rules();
    if let Some(marked) = rules.and_then(|r| (r.marked_viewpoint)(name)) {
        return Ok(map.entities.iter().find(|e| e.get("targetname").is_some_and(|n| n == marked)).and_then(|e| e.get("origin")).and_then(|s| crate::bsp::vector(s)));
    }
    let script = format!("maps/{name}.scr");
    let mut names = BTreeSet::new();
    if assets.contains(&script) {
        let text = String::from_utf8_lossy(&assets.read(&script)?).into_owned();
        if let Some(function) = rules.and_then(|r| (r.starts_in)(name)) {
            let initial = sky_target(&body(&text, function));
            if let Some(p) = map
                .entities
                .iter()
                .find(|e| e.get("targetname") == initial.as_ref())
                .and_then(|e| e.get("origin"))
                .and_then(|p| crate::bsp::vector(p))
            {
                return Ok(Some(p));
            }
        }
        for line in crate::materials::lines(&text) {
            // Scripts differ in spelling (`renderEffects`) and spacing. Only the case changes.
            let line = line.join(" ");
            let lower = line.to_ascii_lowercase();
            if let Some((target, effect)) = lower.find(".rendereffects").map(|at| line.split_at(at)) {
                let effect = &effect[".rendereffects".len()..];
                if effect.to_ascii_lowercase().contains("+skyorigin") {
                    if let Some(target) = target.trim().strip_prefix('$') {
                        names.insert(target.to_owned());
                    }
                }
            }
        }
    }
    let points = map
        .entities
        .iter()
        .filter(|e| {
            e.get("classname").is_some_and(|c| c == "script_skyorigin")
                || e.get("targetname").is_some_and(|n| names.contains(n))
        })
        .filter_map(|e| e.get("origin").and_then(|p| crate::bsp::vector(p)))
        .collect::<Vec<_>>();
    // A changing sky camera needs its owning level controller. Do not pick an
    // arbitrary room from mutually exclusive views.
    Ok((points.len() == 1).then(|| points[0] + rules.map_or(Vec3::ZERO, |r| (r.offset)(name))))
}

/// Script-owned sky-camera orientation, independent of the player's position.
pub fn rotation(name: &str) -> Quat {
    rules().map_or(Quat::IDENTITY, |r| (r.rotation)(name))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sky_path_delay_loop_and_shrink_are_bounded_and_repeatable() {
        let m = Motion {
            pivot: Vec3::X * 4.,
            rotation: vec3(4., 11., 0.),
            scale: 1.5,
            delay: 2.,
            path: vec![
                (Vec3::ZERO, 10.),
                (Vec3::X, 10.),
                (Vec3::X + Vec3::Y, 10.),
                (Vec3::Y, 10.),
            ],
            // Down to nothing over twelve seconds and back.
            shrink: Some((30., |age| (age - 12.).abs().min(12.) / 15.)),
        };
        assert_eq!(m.transform(1.).0, m.pivot);
        assert_eq!(m.transform(2.).0, Vec3::ZERO);
        assert!((m.transform(44.).2).abs() < 0.00001);
        assert!((m.transform(56.).2 - 1.2).abs() < 0.00001);
        assert_eq!(m.transform(12.).0, m.transform(52.).0);
        for time in [0., 1., 2., 8., 32., 44., 56., 72., 84., 10000.] {
            let (p, r, s) = m.transform(time);
            assert!(p.is_finite() && r.is_finite() && (0. ..=1.5).contains(&s));
            assert_eq!(m.point(Vec3::ONE, time), m.point(Vec3::ONE, time));
        }
    }
}
