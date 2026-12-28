//! Armature cinematics: a cast on its marks and the cameras that look at it.
use crate::arena::actors::cin::Cin;
use crate::arena::actors::cin;
use crate::arena::script::world::{Ent, Fade, View, World};
use crate::assets::Assets;
use macroquad::prelude::*;
use std::collections::BTreeMap;
use std::rc::Rc;
use super::bodies::{give_body, rig_for};

/// Cinematic frames a second.
const CIN_RATE: f32 = 20.;

/// Cinematic in progress.
pub struct CinRun {
    pub ent: usize,
    pub start: f32,
    pub length: f32,
    pub origin: Vec3,
    pub yaw: f32,
    pub cast: Vec<(usize, bool)>,
    pub cuts: Vec<(u32, Rc<Vec<cin::Sample>>)>,
    pub fades: Vec<(u32, f32, f32)>,
    pub next_fade: usize,
}

impl CinRun {
    fn frame(&self, now: f32) -> f32 {
        (now - self.start) * CIN_RATE
    }
    pub fn view(&self, now: f32) -> Option<View> {
        let frame = self.frame(now);
        let (_, path) = self.cuts.iter().rev().find(|(at, _)| *at as f32 <= frame).or(self.cuts.first())?;
        let s = cin::sample(path, frame)?;
        let turn = Quat::from_rotation_z(self.yaw.to_radians());
        // Stored inverted: across all the game's cinematics, this is the sense in which the
        // cameras point at their actors (within 15 degrees, against 50 for the other).
        let forward = turn * (s.rotation.inverse() * Vec3::X);
        let up = turn * (s.rotation.inverse() * Vec3::Z);
        let right = forward.cross(Vec3::Z).normalize_or_zero();
        Some(View {
            position: self.origin + turn * s.position,
            yaw: forward.y.atan2(forward.x),
            pitch: forward.z.atan2(forward.truncate().length()),
            roll: up.dot(right).atan2(up.dot(right.cross(forward))),
            fov: s.fov,
        })
    }
}

impl World {
    /// `createcinematic`: an object scripts hold on to, and the file behind it.
    pub fn create_cinematic(&mut self, assets: &mut Assets, name: &str) -> usize {
        let key = name.to_ascii_lowercase();
        let parsed = self.read_cinematic(assets, &key);
        self.add_named(Ent {
            name: format!("cinematic:{key}"),
            class: "cinematic".into(),
            cin: Some(Rc::new(parsed)),
            ..Default::default()
        })
    }

    /// The `.cin` file behind a cinematic object, read again for one restored from a save (a
    /// save holds only its name).
    pub fn read_cinematic(&mut self, assets: &mut Assets, key: &str) -> Cin {
        let file = self.rules.files.scenes.and_then(|folder| assets.read(&format!("{folder}{key}.cin")).ok());
        file.map(|b| cin::parse(&String::from_utf8_lossy(&b))).unwrap_or_else(|| {
            *self.unknown.entry(format!("missing cinematic {key}")).or_default() += 1;
            Cin::default()
        })
    }

    /// `beginCinematic`: the cast takes its marks and the cameras take over.
    pub fn begin_cinematic(&mut self, assets: &mut Assets, id: usize, origin: &str) {
        let Some(data) = self.ents[id].cin.clone() else { return };
        self.end_cinematic(false);
        let (place, yaw) = data
            .origins
            .iter()
            .find(|(n, ..)| *n == origin.to_ascii_lowercase())
            .or(data.origins.first())
            .map_or((Vec3::ZERO, 0.), |(_, p, y)| (*p, *y));
        let turn = Quat::from_rotation_z(yaw.to_radians());
        let mut length = 0f32;
        let mut cast = Vec::new();
        for member in &data.actors {
            let at = place + turn * member.origin;
            let facing = yaw + member.yaw;
            let existing = (!member.always_spawn).then(|| self.lookup_public(&member.name)).flatten();
            let who = match existing {
                Some(who) => who,
                None => {
                    let who = self.add_named(Ent {
                        name: member.name.clone(),
                        class: "actor".into(),
                        solid: false,
                        ..Default::default()
                    });
                    let Some(rig) = rig_for(self, assets, &member.tiki) else { continue };
                    give_body(self, assets, who, rig, 1., None);
                    who
                }
            };
            let e = &mut self.ents[who];
            e.origin = at;
            e.rotation = Quat::from_rotation_z(facing.to_radians());
            e.hidden = false;
            if let Some(mut actor) = e.actor.take() {
                actor.facing = facing;
                actor.walk = None;
                actor.ai = false;
                if actor.play(assets, &member.anim, false) {
                    length = length.max(actor.clip_length(assets, &member.anim).unwrap_or(0.));
                }
                self.ents[who].actor = Some(actor);
            }
            cast.push((who, member.remove_after));
        }
        let mut paths = BTreeMap::new();
        for (camera, file) in &data.cameras {
            let path = format!("cams/{file}.kfc");
            if let Ok(bytes) = assets.read(&path) {
                paths.insert(camera.clone(), Rc::new(cin::parse_kfc(&String::from_utf8_lossy(&bytes))));
            }
        }
        let mut cuts = Vec::new();
        let mut fades = Vec::new();
        for cut in &data.cuts {
            if let Some(path) = paths.get(&cut.camera) {
                cuts.push((cut.frame, path.clone()));
            }
            fades.push((cut.frame, cut.fade_out / CIN_RATE, cut.fade_in / CIN_RATE));
        }
        cuts.sort_by_key(|c| c.0);
        fades.sort_by_key(|c| c.0);
        length = cuts.iter().map(|(_, p)| p.len() as f32 / CIN_RATE).fold(length, f32::max);
        self.cin_run = Some(CinRun { ent: id, start: self.time, length, origin: place, yaw, cast, cuts, fades, next_fade: 0 });
    }

    /// The cinematic is over, by running out or by being told. Its cast leaves as written.
    pub fn end_cinematic(&mut self, run_thread: bool) {
        let Some(run) = self.cin_run.take() else { return };
        for (who, remove) in run.cast {
            if remove {
                self.ents[who].removed = true;
            }
        }
        if run_thread {
            let thread = self.ents[run.ent].on_end.clone();
            self.start_thread(&thread, None);
        }
    }
}

pub(super) fn tick_cinematic(world: &mut World, _assets: &mut Assets) {
    let now = world.time;
    let Some(run) = &mut world.cin_run else { return };
    let frame = run.frame(now);
    if now - run.start >= run.length {
        world.end_cinematic(true);
        return;
    }
    let mut fade = None;
    while let Some(&(at, out, into)) = run.fades.get(run.next_fade) {
        if at as f32 > frame {
            break;
        }
        run.next_fade += 1;
        if into > 0. {
            fade = Some(Fade { from: 1., to: 0., start: now, time: into, colour: Vec3::ZERO });
        } else if out > 0. {
            fade = Some(Fade { from: 0., to: 1., start: now, time: out, colour: Vec3::ZERO });
        }
    }
    if fade.is_some() {
        world.set_fade(fade);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cinematic_camera_cuts_on_its_frames_and_looks_the_stored_way() {
        // Camera 1 looks along +X; camera 2's stored turn is a quarter round, so it looks to -Y.
        let still = |p: Vec3, r: Quat| Rc::new(vec![cin::Sample { position: p, rotation: r, fov: 40. }; 100]);
        let run = CinRun {
            ent: 0,
            start: 0.,
            length: 5.,
            origin: vec3(1000., 0., 0.),
            yaw: 0.,
            cast: Vec::new(),
            cuts: vec![(0, still(Vec3::X, Quat::IDENTITY)), (20, still(Vec3::Y, Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)))],
            fades: Vec::new(),
            next_fade: 0,
        };
        let first = run.view(0.5).unwrap();
        assert_eq!(first.position, vec3(1001., 0., 0.));
        assert!(first.yaw.abs() < 0.001);
        let second = run.view(2.).unwrap();
        assert_eq!(second.position, vec3(1000., 1., 0.));
        assert!((second.yaw + std::f32::consts::FRAC_PI_2).abs() < 0.001, "{}", second.yaw);
    }
}
