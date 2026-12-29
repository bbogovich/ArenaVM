use super::*;
use crate::games::alice::{fortress::spline::Spline, level::spec::{SceneSpec, ShotSpec}};
const CAT: &[&str] = &["sit_idle1", "sit_smile_open"];
pub(super) fn spec() -> SceneSpec {
    arrival::spec(
        INTRO,
        &[ShotSpec {
            start: 0.,
            track: "tower2_p1",
            offset: 0.,
            hold: 3600.,
        }],
    )
}
pub(super) fn intro() -> arrival::Intro {
    arrival::Intro::new(&spec())
}
pub(super) struct Data {
    pub yaw: f32,
    pub camera: Spline,
    pub cat: Transform,
    pub idle: f32,
    pub smile: f32,
    pub bubbles: Vec<Vec3>,
    pub bubble_bounds: (Vec3, Vec3),
}
impl Data {
    pub fn load(a: &mut Assets, map: &Bsp) -> Result<Self> {
        let loaded = arrival::load(a, map, "tower2_p1", CAT)?;
        let lengths = loaded.lengths;
        let bubble = crate::tan::Model::parse(&a.read("models/fx/fx_boojum_scream/scream.tan")?)?;
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for p in bubble.surfaces.iter().flat_map(|s| &s.frames).flatten() {
            lo = lo.min(*p * 5.);
            hi = hi.max(*p * 5.);
        }
        let bubbles = map
            .entities
            .iter()
            .filter(|e| e.get("model").is_some_and(|m| m == "fx_bubbles_air.tik"))
            .filter_map(|e| e.get("origin").and_then(|s| crate::bsp::vector(s)))
            .collect();
        Ok(Self {
            yaw: loaded.yaw,
            camera: loaded.camera,
            cat: loaded.cat,
            idle: lengths[0],
            smile: lengths[1],
            bubbles,
            bubble_bounds: (lo, hi),
        })
    }
    fn fade_at(&self) -> f32 {
        2.5 + self.idle + self.smile
    }
}
impl Tower {
    pub(super) fn advance_intro(&mut self, dt: f32, w: &World, p: &mut Player) -> Result<()> {
        let fade_at = self.data.fade_at();
        let ended = arrival::advance(
            &mut self.saved.scene,
            &spec(),
            self.data.yaw,
            dt,
            w,
            p,
            |s| s.clock.time >= fade_at + 1. && s.dialogue_done,
        )?;
        if let Some(_) = ended {
            self.saved.arrived = true;
            self.saved.fade = 0.5;
        }
        Ok(())
    }
    pub(super) fn intro_fade(&self) -> Option<(Color, f32)> {
        arrival::fade(self.saved.scene.as_ref(), self.saved.fade, self.data.fade_at())
    }
    fn cat_alpha(&self) -> f32 {
        self.saved.scene.as_ref().map_or(0., |s| {
            arrival::cat_alpha(s.clock.time, 2.5, self.data.fade_at())
        })
    }
    pub(super) fn sounds(&self, clocks: &mut Vec<crate::audio::world::Clock>) {
        use crate::audio::world::Clock;
        for (i, key) in ["tower2.flush1", "tower2.flush2", "tower2.flush3"]
            .iter()
            .enumerate()
        {
            if let Some(time) = self.saved.stages[i] {
                clocks.push(Clock {
                    key,
                    time,
                    period: None,
                    origin: self
                        .objects
                        .iter()
                        .find(|o| o.name == format!("fliptop{}", i + 1))
                        .unwrap()
                        .base,
                    cues: &[
                        (0., "sound/ambience/special/flush_water.wav"),
                        (0., "sound/ambience/special/flush_platform.wav"),
                    ],
                });
            }
        }
        arrival::cat_sounds(
            self.saved.scene.as_ref(),
            ["tower2.cat.appear", "tower2.cat.leave"],
            self.data.cat.translation,
            &[(2.5, "sound/character/cheshire_cat/appear.wav")],
            self.data.fade_at(),
            clocks,
        );
    }
}
pub(super) struct Art {
    cast: arrival::Cast,
}
impl Art {
    pub fn load(a: &mut Assets) -> Result<Self> {
        let m = crate::texture::read_materials(a)?;
        Ok(Self {
            cast: arrival::Cast::load(a, CAT, &m)?,
        })
    }
}
impl LevelArt for Art {
    fn story_pose(&mut self, s: &Story) {
        self.cast.story_pose(s);
    }
    fn draw(
        &mut self,
        l: &dyn LevelController,
        atmo: &crate::environment::Atmosphere,
        camera: Vec3,
        bright: bool,
    ) {
        let t = l.downcast_ref::<Tower>().unwrap();
        let Some(s) = &t.saved.scene else {
            return;
        };
        self.cast
            .draw_alice(s, t.data.cat, 48., atmo, camera, bright);
        let age = (s.clock.time - 2.5).max(0.);
        let pose = if age < t.data.idle {
            ("sit_idle1", age, false)
        } else if age < t.data.idle + t.data.smile {
            ("sit_smile_open", age - t.data.idle, false)
        } else {
            ("sit_idle1", age - t.data.idle - t.data.smile, true)
        };
        self.cast
            .draw_cat(pose, t.data.cat, t.cat_alpha(), atmo, camera, bright);
    }
    fn handoff_pose(&self) -> Option<&crate::games::alice::cinematic::ActorPose> {
        self.cast.handoff_pose()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
