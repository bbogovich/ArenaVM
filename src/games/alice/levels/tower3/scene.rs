use super::*;
use crate::games::alice::{fortress::spline::Spline, level::spec::{SceneSpec, ShotSpec}};
const CAT: &[&str] = &["sit_idle1", "sit_talk1", "sit_talk3"];
pub(super) fn spec() -> SceneSpec {
    arrival::spec(
        INTRO,
        &[ShotSpec {
            start: 0.,
            track: "tower3_p1",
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
    pub talk: f32,
}
impl Data {
    pub fn load(a: &mut Assets, map: &Bsp) -> Result<Self> {
        let loaded = arrival::load(a, map, "tower3_p1", CAT)?;
        let lengths = loaded.lengths;
        Ok(Self {
            yaw: loaded.yaw,
            camera: loaded.camera,
            cat: loaded.cat,
            talk: lengths[1],
        })
    }
    fn fade_at(&self) -> f32 {
        2.5 + self.talk + 1.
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
            arrival::cat_alpha(s.clock.time, 0.5, self.data.fade_at())
        })
    }
    pub(super) fn sounds(&self, clocks: &mut Vec<crate::audio::world::Clock>) {
        use crate::audio::world::Clock;
        let latch = self.objects.iter().find(|o| o.id == 24).unwrap();
        let k = self
            .roots
            .iter()
            .position(|i| self.objects[*i].id == 24)
            .unwrap();
        clocks.push(Clock {
            key: "tower3.latch",
            time: self.saved.clocks[k] as f32,
            period: Some(4.),
            origin: latch.pose.translation,
            cues: &[(4., "sound/ambience/special/fork_hit.wav")],
        });
        arrival::cat_sounds(
            self.saved.scene.as_ref(),
            ["tower3.cat.appear", "tower3.cat.leave"],
            self.data.cat.translation,
            &[(0.5, "sound/character/cheshire_cat/appear.wav")],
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
            .draw_alice(s, t.data.cat, 56., atmo, camera, bright);
        let pose = if s.clock.time < 2.5 {
            ("sit_idle1", (s.clock.time - 0.5).max(0.), true)
        } else if s.clock.time < 2.5 + t.data.talk {
            ("sit_talk1", s.clock.time - 2.5, false)
        } else {
            ("sit_talk3", s.clock.time - 2.5 - t.data.talk, true)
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
