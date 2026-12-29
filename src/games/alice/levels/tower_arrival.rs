//! What the three tower levels share: the Cheshire arrival scene (saved state, playback, skip,
//! fade, story hand-off, cast and sounds). Each level keeps its timings and what differs.
use super::state;
use crate::games::alice::{
    cinematic::{ActorPose, Camera, Track},
    facial::Watch,
    fortress::spline::Spline,
    interaction,
    level::{
        scene::{SceneRunner, SceneState},
        spec::{EndSpec, SceneSpec, ShotSpec},
    },
    npc::Puppet,
    story::Story,
};
use crate::{
    assets::Assets,
    audio::world::Clock,
    bsp::Bsp,
    collision::World,
    environment::Atmosphere,
    movement::Player,
    skeletal::{Animation, Definition, Skeleton, Transform},
    texture::MaterialSpec,
};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An arrival scene: one camera track, ended by its level.
pub(super) fn spec(id: &'static str, shots: &'static [ShotSpec]) -> SceneSpec {
    SceneSpec {
        id,
        version: 1,
        duration: 3600.,
        shots,
        cues: &[],
        end: EndSpec {
            landing: None,
            exit: None,
        },
    }
}
/// The saved state of a running arrival.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Intro {
    pub clock: SceneState,
    pub skip: Option<f32>,
    pub dialogue_done: bool,
}
impl Intro {
    pub fn new(spec: &SceneSpec) -> Self {
        Self {
            clock: SceneState::new(spec),
            skip: None,
            dialogue_done: false,
        }
    }
    pub fn validate(&self, spec: &SceneSpec) -> Result<()> {
        self.clock.validate(spec)?;
        ensure!(
            !self.clock.finished && self.clock.line < 1,
            "Invalid Tower scene"
        );
        if let Some(t) = self.skip {
            state::clock("Tower skip", t, 0.5)?;
        }
        Ok(())
    }
}
/// What every arrival reads from the game data.
pub(super) struct Loaded {
    pub yaw: f32,
    pub camera: Spline,
    pub cat: Transform,
    /// Durations of the requested Cat clips, in the order given.
    pub lengths: Vec<f32>,
}
pub(super) fn load(a: &mut Assets, map: &Bsp, track: &str, clips: &[&str]) -> Result<Loaded> {
    let e = map
        .entities
        .iter()
        .find(|e| e.get("targetname").is_some_and(|s| s == "cat_pos1"))
        .context("Missing Tower Cat marker")?;
    let cat = Transform {
        translation: crate::bsp::vector(&e["origin"]).context("Bad Cat position")?,
        rotation: Quat::from_rotation_z(
            e.get("angle")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(0.)
                .to_radians(),
        ),
    };
    let d = Definition::load(a, "models/c_cheshire.tik")?;
    let rig = Skeleton::parse(&a.read(&format!("{}/{}", d.path, d.model))?)?;
    let mut lengths = vec![];
    for n in clips {
        let c = Animation::parse(
            &a.read(&format!("{}/{}", d.path, d.animations[*n]))?,
            rig.bones.len(),
        )?;
        lengths.push(c.duration());
    }
    Ok(Loaded {
        yaw: interaction::spawn(map, None).1,
        camera: Spline::camera_track(Track::load(a, track)?.controls().collect()),
        cat,
        lengths,
    })
}
/// The level's own Cat, which the map's cast leaves alone.
pub(super) fn owns_npc(name: &str, model: &str) -> bool {
    name == "cat_actor1" && model == "c_cheshire"
}
/// Plays one step and holds Alice. The scene ends when a skip has faded out or `watched` says
/// so; it is then cleared, and the result says whether it was skipped.
#[allow(clippy::too_many_arguments)]
pub(super) fn advance(
    scene: &mut Option<Intro>,
    spec: &SceneSpec,
    yaw: f32,
    dt: f32,
    w: &World,
    p: &mut Player,
    watched: impl FnOnce(&Intro) -> bool,
) -> Result<Option<bool>> {
    let Some(s) = scene else {
        return Ok(None);
    };
    if s.clock.home.is_none() {
        p.script_facing = yaw;
    }
    {
        let mut r = SceneRunner {
            spec,
            state: &mut s.clock,
        };
        r.capture(p);
        r.advance(dt);
    }
    p.velocity = Vec3::ZERO;
    p.script_motion = 1;
    p.cancel_climb();
    p.release_rope();
    let done = if let Some(t) = &mut s.skip {
        *t = (*t + dt).min(0.5);
        *t >= 0.5
    } else {
        watched(s)
    };
    if !done {
        return Ok(None);
    }
    SceneRunner {
        spec,
        state: &mut s.clock,
    }
    .finish_at_home(w, p)?;
    let skipped = s.skip.is_some();
    *scene = None;
    p.script_motion = 0;
    Ok(Some(skipped))
}
/// `after` is what is left of the half second of white once the scene is over; `fade_at` is when
/// the Cat starts to leave.
pub(super) fn fade(scene: Option<&Intro>, after: f32, fade_at: f32) -> Option<(Color, f32)> {
    let Some(s) = scene else {
        return (after > 0.).then_some((WHITE, after / 0.5));
    };
    if let Some(t) = s.skip {
        return Some((WHITE, t / 0.5));
    }
    if s.clock.time < 2. {
        Some((BLACK, 1. - s.clock.time / 2.))
    } else {
        Some((WHITE, ((s.clock.time - fade_at - 0.5) / 0.5).clamp(0., 1.)))
    }
}
/// The Cat fades in over two seconds from `appear_at` and out over two seconds from `fade_at`.
pub(super) fn cat_alpha(time: f32, appear_at: f32, fade_at: f32) -> f32 {
    ((time - appear_at) / 2.).clamp(0., 1.) * (1. - (time - fade_at) / 2.).clamp(0., 1.)
}
pub(super) fn scene_id(scene: &Option<Intro>, id: &'static str) -> Option<&'static str> {
    scene.as_ref().filter(|s| s.skip.is_none()).map(|_| id)
}
pub(super) fn camera(scene: &Option<Intro>, track: &Spline) -> Option<Camera> {
    scene.as_ref().map(|s| track.camera(s.clock.time))
}
/// Starts the Cat's line at `start` seconds; holds the story until then and while skipping.
pub(super) fn prepare_story(
    scene: &Option<Intro>,
    id: &str,
    start: f32,
    story: &mut Story,
) -> bool {
    let Some(s) = scene else {
        return true;
    };
    if s.clock.time < start || s.skip.is_some() {
        return false;
    }
    if !story.busy() && !story.has_seen(id) {
        story.trigger(id);
    }
    true
}
pub(super) fn sync_story(scene: &mut Option<Intro>, id: &str, story: &Story) {
    if let Some(s) = scene {
        s.dialogue_done |= story.has_seen(id);
        if let Some((line, time)) = story.progress(id) {
            s.clock.line = line;
            s.clock.line_time = time;
        }
    }
}
pub(super) fn skip(
    scene: &mut Option<Intro>,
    spec: &SceneSpec,
    yaw: f32,
    p: &mut Player,
    story: &mut Story,
) -> Result<bool> {
    let Some(s) = scene else {
        return Ok(false);
    };
    if s.skip.is_some() {
        return Ok(false);
    }
    if s.clock.home.is_none() {
        p.script_facing = yaw;
    }
    SceneRunner {
        spec,
        state: &mut s.clock,
    }
    .capture(p);
    if !story.has_seen(spec.id) {
        story.trigger(spec.id);
    }
    story.finish_sequence(spec.id);
    s.dialogue_done = true;
    s.skip = Some(0.);
    Ok(true)
}
/// The sounds of the Cat coming and going; `appear` is heard at its cue, `keys` name the two.
pub(super) fn cat_sounds(
    scene: Option<&Intro>,
    keys: [&'static str; 2],
    origin: Vec3,
    appear: &'static [(f32, &'static str)],
    fade_at: f32,
    clocks: &mut Vec<Clock>,
) {
    let Some(s) = scene.filter(|s| s.skip.is_none()) else {
        return;
    };
    clocks.push(Clock {
        key: keys[0],
        time: s.clock.time,
        period: None,
        origin,
        cues: appear,
    });
    if s.clock.time >= fade_at {
        clocks.push(Clock {
            key: keys[1],
            time: s.clock.time - fade_at,
            period: None,
            origin,
            cues: &[(0., "sound/character/cheshire_cat/disappear.wav")],
        });
    }
}
/// The two actors on stage: the Cat and, standing where the scene took her, Alice.
pub(super) struct Cast {
    pub cat: Puppet,
    alice: Puppet,
}
impl Cast {
    pub fn load(a: &mut Assets, clips: &[&str], m: &BTreeMap<String, MaterialSpec>) -> Result<Self> {
        Ok(Self {
            cat: Puppet::load(a, "c_cheshire", clips, m)?,
            alice: Puppet::load(a, "alice", &["idle_stand"], m)?,
        })
    }
    pub fn story_pose(&mut self, s: &Story) {
        self.cat.mouth(s.mouth(&["cat_actor1"]));
        self.cat.mouth_angle(45.);
    }
    /// Draws Alice and turns the Cat to look at her, `eye` units above her feet.
    pub fn draw_alice(
        &mut self,
        s: &Intro,
        cat: Transform,
        eye: f32,
        atmo: &Atmosphere,
        camera: Vec3,
        bright: bool,
    ) {
        let Some(home) = s.clock.home else {
            return;
        };
        self.alice.atmosphere(atmo, camera);
        self.alice
            .draw("idle_stand", s.clock.time, true, home, 1., bright);
        let mut watch = Watch::default();
        watch.update(
            10.,
            Some(cat.rotation.conjugate() * (home.translation + Vec3::Z * eye - cat.translation)),
        );
        self.cat.watch(watch);
    }
    /// `pose` is the clip, its time and whether it loops.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_cat(
        &mut self,
        pose: (&str, f32, bool),
        at: Transform,
        alpha: f32,
        atmo: &Atmosphere,
        camera: Vec3,
        bright: bool,
    ) {
        if alpha <= 0. {
            return;
        }
        let (clip, time, looping) = pose;
        self.cat.atmosphere(atmo, camera);
        if alpha >= 0.999 {
            self.cat.draw(clip, time, looping, at, 1., bright);
        } else {
            self.cat.draw_afterimage(clip, time, at, alpha);
        }
    }
    pub fn handoff_pose(&self) -> Option<&ActorPose> {
        self.alice.handoff_pose()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SHOTS: &[ShotSpec] = &[ShotSpec {
        start: 0.,
        track: "a",
        offset: 0.,
        hold: 3600.,
    }];
    #[test]
    fn scene_ends_by_the_level_rule_or_after_half_a_second_of_skipping() {
        let spec = spec("fixture", SHOTS);
        let world = World::fixture(&[(vec3(-100., -100., -20.), vec3(100., 100., 0.))]);
        for skip in [false, true] {
            let mut scene = Some(Intro::new(&spec));
            let mut p = Player::new(vec3(0., 0., 1.));
            let home = p.feet;
            let mut steps = 0;
            let ended = loop {
                if skip && steps == 3 {
                    scene.as_mut().unwrap().skip = Some(0.);
                }
                steps += 1;
                let out = advance(&mut scene, &spec, 1., 0.1, &world, &mut p, |s| {
                    s.clock.time >= 1.95
                })
                .unwrap();
                if let Some(skipped) = out {
                    break skipped;
                }
                assert!(p.script_motion == 1 && steps < 100);
            };
            assert_eq!(ended, skip);
            assert_eq!(steps, if skip { 8 } else { 20 });
            assert!(scene.is_none() && p.feet == home && p.script_motion == 0);
        }
    }
    #[test]
    fn fade_and_cat_alpha_follow_the_scene_clock() {
        let spec = spec("fixture", SHOTS);
        let mut s = Intro::new(&spec);
        assert_eq!(fade(Some(&s), 0., 10.), Some((BLACK, 1.)));
        s.clock.time = 10.75;
        assert_eq!(fade(Some(&s), 0., 10.), Some((WHITE, 0.5)));
        s.skip = Some(0.25);
        assert_eq!(fade(Some(&s), 0., 10.), Some((WHITE, 0.5)));
        assert_eq!(scene_id(&Some(s), "fixture"), None);
        assert_eq!(fade(None, 0.25, 10.), Some((WHITE, 0.5)));
        assert_eq!(fade(None, 0., 10.), None);
        assert_eq!(cat_alpha(1.5, 0.5, 10.), 0.5);
        assert_eq!(cat_alpha(5., 0.5, 10.), 1.);
        assert_eq!(cat_alpha(11., 0.5, 10.), 0.5);
    }
}
