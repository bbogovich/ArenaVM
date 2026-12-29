use super::*;
use crate::games::alice::{fortress::spline::Spline, level::spec::{SceneSpec, ShotSpec}};
const CAT: &[&str] = &["sit_idle1", "sit_talk3", "sit_smile_open"];
pub(super) fn spec() -> SceneSpec {
    arrival::spec(
        INTRO,
        &[ShotSpec {
            start: 0.,
            track: "tower1_p1",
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
    pub talk: f32,
}
impl Data {
    pub fn load(a: &mut Assets, map: &Bsp) -> Result<Self> {
        let loaded = arrival::load(a, map, "tower1_p1", CAT)?;
        let lengths = loaded.lengths;
        Ok(Self {
            yaw: loaded.yaw,
            camera: loaded.camera,
            cat: loaded.cat,
            idle: lengths[0],
            talk: lengths[1],
        })
    }
    fn fade_at(&self) -> f32 {
        4.5 + self.idle + self.talk + 0.5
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
            |s| s.clock.time >= fade_at + 1.,
        )?;
        if let Some(skipped) = ended {
            self.saved.cat_tail = if skipped { 0. } else { 1. };
            self.saved.arrived = true;
            self.saved.fade = 0.5;
        }
        Ok(())
    }
    pub(super) fn intro_fade(&self) -> Option<(Color, f32)> {
        arrival::fade(self.saved.scene.as_ref(), self.saved.fade, self.data.fade_at())
    }
    fn cat_alpha(&self) -> f32 {
        self.saved.scene.as_ref().map_or(self.saved.cat_tail / 2., |s| {
            arrival::cat_alpha(s.clock.time, 4.5, self.data.fade_at())
        })
    }
    pub(super) fn sounds(&self, clocks: &mut Vec<crate::audio::world::Clock>) {
        arrival::cat_sounds(
            self.saved.scene.as_ref(),
            ["tower1.cat.appear", "tower1.cat.leave"],
            self.data.cat.translation,
            &[(4.5, "sound/character/cheshire_cat/appear.wav")],
            self.data.fade_at(),
            clocks,
        );
    }
}
pub(super) struct Art {
    cast: arrival::Cast,
    faces: super::faces::Art,
}
impl Art {
    pub fn load(a: &mut Assets) -> Result<Self> {
        let m = crate::texture::read_materials(a)?;
        Ok(Self {
            faces: super::faces::Art::load(a, &m)?,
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
        self.faces.draw(t, bright);
        let Some(s) = &t.saved.scene else {
            if t.saved.cat_tail > 0. {
                self.cast.cat.atmosphere(atmo, camera);
                self.cast.cat.draw_afterimage(
                    "sit_smile_open",
                    2.5 - t.saved.cat_tail,
                    t.data.cat,
                    t.saved.cat_tail / 2.,
                );
            }
            return;
        };
        self.cast
            .draw_alice(s, t.data.cat, 56., atmo, camera, bright);
        let pose = if s.clock.time < 4.5 + t.data.idle {
            ("sit_idle1", (s.clock.time - 4.5).max(0.), true)
        } else if s.clock.time < 4.5 + t.data.idle + t.data.talk {
            ("sit_talk3", s.clock.time - 4.5 - t.data.idle, false)
        } else {
            (
                "sit_smile_open",
                s.clock.time - 4.5 - t.data.idle - t.data.talk,
                true,
            )
        };
        self.cast
            .draw_cat(pose, t.data.cat, t.cat_alpha(), atmo, camera, bright);
    }
    fn effects(
        &mut self,
        l: &dyn LevelController,
        camera: Vec3,
        atmo: &crate::environment::Atmosphere,
    ) {
        self.faces
            .effects(l.downcast_ref::<Tower>().unwrap(), camera, atmo);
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
