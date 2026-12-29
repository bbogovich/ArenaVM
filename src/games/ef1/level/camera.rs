//! The camera of the level scripts: moved, turned, led along a track of the map's corners, kept at
//! a distance from those it follows, or flown as recorded (`flight`).
//!
//! What the commands' figures mean was read from the game's program without running it; what that
//! left open is marked assumed.
use super::flight::Flight;
use super::{number, Scene, ORIGIN_ABOVE_FEET};
use crate::arena::script::quake::Quake;
use crate::games::ef1::characters;
use crate::games::ef1::ibi::Shot;
use crate::games::ef1::icarus::{Host, Value};
use crate::games::ef1::PROFILE;
use macroquad::prelude::{vec3, Vec3};
use serde::{Deserialize, Serialize};

/// A corner this near is reached.
const REACHED: f32 = 16.;
/// How often the camera looks whether it has reached its corner, in seconds.
const LOOK: f32 = 0.1;
/// The camera goes along in steps no longer than this, so that it takes the same way however fast
/// frames come.
const STEP: f32 = 0.01;
/// How many characters of a group count.
const MOST_FOLLOWED: usize = 16;
/// Slower than this in units a second, whom it follows stands still (assumed: the game's own
/// measure depends on how fast frames come).
const STANDS: f32 = 3.;

/// The camera the scripts work.
#[derive(Default, Serialize, Deserialize)]
pub struct Camera {
    pub on: bool,
    pub origin: Glide,
    pub angles: Glide,
    /// In `x`.
    fov: Glide,
    pub follow: Option<Follow>,
    #[serde(default)]
    track: Option<Track>,
    /// How far it keeps from whom it follows while on a track.
    #[serde(default)]
    distance: Option<Distance>,
    #[serde(default)]
    pub flight: Option<Flight>,
    /// Till when it has been moved, and where whom it follows was then.
    #[serde(default)]
    seen: f32,
    #[serde(default)]
    subject: Option<Vec3>,
}

/// The group kept in view.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Follow {
    group: String,
    /// A tenth of this, a second, is the share of the way it turns: 100 leaves a third of it after
    /// a tenth of a second.
    speed: f32,
    /// It turns there at once the first time.
    #[serde(default)]
    jump: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Track {
    /// The corner it goes for.
    corner: usize,
    /// In units a second; below nothing it goes backwards.
    speed: f32,
    /// The speed a corner with a speed below nothing gives back.
    first: f32,
    heading: Vec3,
    /// When it next looks whether it is there.
    look: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Distance {
    far: f32,
    /// It is put there at once.
    jump: bool,
}

/// Something going evenly from one value to another.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Glide {
    from: Vec3,
    to: Vec3,
    start: f32,
    time: f32,
}

impl Glide {
    pub fn still(to: Vec3) -> Self {
        Self { to, ..Self::default() }
    }
    pub fn at(&self, now: f32) -> Vec3 {
        if self.time > 0. { self.from.lerp(self.to, ((now - self.start) / self.time).clamp(0., 1.)) } else { self.to }
    }
    fn go(&mut self, to: Vec3, now: f32, time: f32) {
        *self = Self { from: self.at(now), to, start: now, time };
    }
}

/// The short way round from one angle to another.
fn short(from: f32, to: f32) -> f32 {
    (to - from + 180.).rem_euclid(360.) - 180.
}

impl Track {
    /// Along for so long: it heads for its corner little by little, so it cuts and rounds them.
    fn along(&mut self, origin: Vec3, corner: Vec3, seconds: f32) -> Vec3 {
        let share = (seconds * 10.).min(1.);
        let heading = self.heading * (1. - share) + (corner - origin).normalize_or_zero() * share;
        self.heading = heading.try_normalize().unwrap_or(self.heading);
        origin + self.heading * self.speed * seconds
    }
    /// Faster or slower, to be so far from whom it follows.
    fn keep(&mut self, origin: Vec3, subject: Vec3, far: f32, seconds: f32) {
        let to = subject - origin;
        let off = (to.length() - far) * 10.;
        let wanted = if self.heading.dot(to) >= 0. { off } else { -off };
        self.speed += (wanted - self.speed).clamp(-1000. * seconds, 1000. * seconds);
    }
}

impl Scene<'_> {
    pub(super) fn camera(&mut self, me: usize, shot: Shot, words: &[Value]) -> f32 {
        let now = self.world.time;
        let seconds = |at: usize| words.get(at).map_or(0., |w| w.number() / 1000.).max(0.);
        let vector = |at: usize| words.get(at).and_then(Value::vector).unwrap_or(Vec3::ZERO);
        let flag = |at: usize| words.get(at).is_some_and(|w| w.number() != 0.);
        let named_none = |name: &str| name.is_empty() || name.eq_ignore_ascii_case("none");
        let camera = &mut self.level.kept.camera;
        match shot {
            Shot::Enable | Shot::Disable => {
                camera.on = shot == Shot::Enable;
                if camera.on {
                    camera.fov = Glide::still(Vec3::splat(80.));
                    camera.follow = None;
                } else {
                    self.world.look_from(None);
                }
                self.world.cinematic = shot == Shot::Enable;
                self.hold();
            }
            Shot::Move => {
                (camera.track, camera.distance, camera.flight) = (None, None, None);
                camera.origin.go(vector(0), now, seconds(1));
                return now + seconds(1);
            }
            Shot::Zoom => {
                camera.fov.go(Vec3::splat(words[0].number().clamp(1., 160.)), now, seconds(1));
                return now + seconds(1);
            }
            Shot::Pan => {
                (camera.follow, camera.distance) = (None, None);
                let (from, way) = (camera.angles.at(now), vector(1));
                let turn = |from: f32, to: f32, way: f32| {
                    // The way round it is told to go (assumed: the sign is all that counts).
                    from + if way > 0. { (to - from).rem_euclid(360.) } else if way < 0. { -(from - to).rem_euclid(360.) } else { short(from, to) }
                };
                let to = vector(0);
                camera.angles.go(vec3(turn(from.x, to.x, way.x), turn(from.y, to.y, way.y), turn(from.z, to.z, way.z)), now, seconds(2));
                return now + seconds(2);
            }
            Shot::Follow => {
                let (group, speed) = (words[0].text().trim().to_ascii_lowercase(), words[1].number());
                camera.angles = Glide::still(camera.angles.at(now));
                camera.subject = None;
                camera.follow = (!named_none(&group)).then(|| Follow { group, speed: if speed > 0. { speed } else { 100. }, jump: !flag(2) });
            }
            Shot::Fade => {
                let (from, to) = (words[1].number(), words[3].number());
                // What fades to nothing keeps the colour it had.
                let colour = if to > 0. { vector(2) } else { vector(0) };
                self.world.fade_over(colour, from, to, seconds(4));
                return now + seconds(4);
            }
            Shot::Shake => {
                // Felt everywhere and at full strength throughout, so many degrees either way (assumed).
                let quake = Quake { from: None, at: Vec3::ZERO, start: now, duration: seconds(1), magnitude: words[0].number() / 2., distance: 0., abrupt: (true, true) };
                self.world.start_quake(quake);
                self.world.camera_shakes = true;
            }
            Shot::Track => {
                let name = words[0].text();
                camera.track = None;
                if !named_none(name.trim()) {
                    self.lead(me, name.trim(), words[1].number(), flag(2));
                }
            }
            Shot::Distance => {
                let far = words[0].number();
                camera.distance = (far != 0.).then(|| Distance { far, jump: !flag(1) });
            }
            Shot::Path => {
                let name = words[0].text();
                if self.recording(&name).is_some() {
                    let camera = &mut self.level.kept.camera;
                    (camera.follow, camera.track) = (None, None);
                    let (origin, angles) = (camera.origin.at(now), camera.angles.at(now));
                    camera.angles = Glide::still(angles);
                    camera.flight = Some(Flight { name, start: now, origin, angles });
                }
            }
        }
        now
    }

    /// Lead the camera along the corners of a track, from the first one or from where it is.
    fn lead(&mut self, me: usize, name: &str, speed: f32, on_it: bool) {
        let now = self.world.time;
        let Some(&corner) = self.world.named(name).first() else {
            self.wrong(me, format!("there is no track {name} for the camera"));
            return;
        };
        let first = self.world.ents[corner].origin;
        let next = self.world.named(self.world.ents[corner].target()).first().map(|&id| self.world.ents[id].origin);
        let camera = &mut self.level.kept.camera;
        let origin = if on_it { first } else { camera.origin.at(now) };
        let heading = (if on_it { next.unwrap_or(first) } else { first }) - origin;
        camera.origin = Glide::still(origin);
        camera.flight = None;
        // A track's speed is told for a tenth of a second, a corner's for a second.
        camera.track = Some(Track { corner, speed: speed * 10., first: speed, heading: heading.normalize_or_zero(), look: now });
    }

    /// Where those it follows are, all together.
    fn followed(&mut self) -> Option<Vec3> {
        let group = self.level.kept.camera.follow.as_ref()?.group.clone();
        let world = &*self.world;
        let ids = (0..world.ents.len()).filter(|&id| !world.ents[id].removed && world.ents[id].key("cameragroup").is_some_and(|g| g.trim().eq_ignore_ascii_case(&group)));
        let members: Vec<Vec3> = ids
            .take(MOST_FOLLOWED)
            .map(|id| {
                // Somebody is looked in the eye; everyone's are taken to be as high as the player's (assumed).
                let eyes = id == world.player || characters::is(world, id);
                self.place(id) + Vec3::Z * if eyes { PROFILE.eye - ORIGIN_ABOVE_FEET } else { 0. }
            })
            .collect();
        if members.is_empty() {
            self.say(format!("nobody is in the group {group} the camera follows"));
            return None;
        }
        Some(members.iter().sum::<Vec3>() / members.len() as f32)
    }

    /// Along the track for so many seconds.
    fn track(&mut self, seconds: f32, subject: Option<Vec3>) {
        let now = self.world.time;
        let camera = &mut self.level.kept.camera;
        let was = camera.subject;
        let mut origin = camera.origin.at(now);
        if camera.track.is_none() {
            return;
        }
        if let (Some(distance), Some(subject)) = (&mut camera.distance, subject) {
            if std::mem::take(&mut distance.jump) {
                origin = subject + (origin - subject).normalize_or_zero() * distance.far;
            }
        }
        let walks = matches!((was, subject), (Some(was), Some(is)) if (is - was).length() > STANDS * seconds);
        let steps = (seconds / STEP - 0.001).ceil().max(1.) as usize;
        let step = seconds / steps as f32;
        for n in 0..steps {
            let time = now - seconds + step * n as f32;
            if self.level.kept.camera.track.as_ref().is_some_and(|t| time >= t.look) {
                self.corner(origin);
            }
            let camera = &mut self.level.kept.camera;
            // At the last corner it stays where it is.
            let Some(track) = &mut camera.track else { break };
            if let (Some(distance), Some(subject), true) = (camera.distance, subject, walks) {
                track.keep(origin, subject, distance.far, step);
            }
            origin = track.along(origin, self.world.ents[track.corner].origin, step);
        }
        self.level.kept.camera.origin = Glide::still(origin);
    }

    /// Look whether the corner is reached, and go for the next one if so.
    fn corner(&mut self, origin: Vec3) {
        let Some(track) = &mut self.level.kept.camera.track else { return };
        track.look += LOOK;
        let corner = track.corner;
        if (self.world.ents[corner].origin - origin).length() >= REACHED {
            return;
        }
        if self.trace {
            println!("script {:8.2} the camera reaches {} at {origin:.0}", self.world.time, self.called(corner));
        }
        let mut next = None;
        for id in self.world.named(&self.world.ents[corner].target().to_owned()) {
            if self.world.ents[id].class == "path_corner" {
                next = next.or(Some(id));
            } else {
                self.world.set_off_by(id, corner);
            }
        }
        let far = next.and_then(|id| number(self.world, id, "radius")).unwrap_or(0.);
        let speed = next.and_then(|id| number(self.world, id, "speed")).unwrap_or(0.);
        let camera = &mut self.level.kept.camera;
        let (Some(next), Some(track)) = (next, &mut camera.track) else {
            camera.track = None;
            return;
        };
        track.corner = next;
        if speed != 0. {
            track.speed = if speed > 0. { speed } else { track.first };
        }
        if far > 0. {
            camera.distance = Some(Distance { far, jump: false });
        } else if far < 0. {
            camera.distance = None;
            track.speed = track.first;
        }
    }

    /// Turn towards those it follows.
    fn turn_to(&mut self, subject: Vec3, seconds: f32) {
        let now = self.world.time;
        let camera = &mut self.level.kept.camera;
        let (to, angles) = (subject - camera.origin.at(now), camera.angles.at(now));
        let Some(follow) = &mut camera.follow else { return };
        let share = if std::mem::take(&mut follow.jump) { 1. } else { 1. - (-follow.speed / 10. * seconds).exp() };
        let turn = |from: f32, to: f32| from + short(from, to) * share;
        let wanted = vec3(-to.z.atan2(to.truncate().length()).to_degrees(), to.y.atan2(to.x).to_degrees(), 0.);
        camera.angles = Glide::still(vec3(turn(angles.x, wanted.x), turn(angles.y, wanted.y), turn(angles.z, wanted.z)));
    }

    /// Show the level through the scripts' camera, as far as it has got.
    pub(super) fn show(&mut self) {
        let now = self.world.time;
        let since = std::mem::replace(&mut self.level.kept.camera.seen, now);
        if !self.level.kept.camera.on {
            return;
        }
        let seconds = (now - since).clamp(0., 0.25);
        let subject = self.followed();
        self.fly_camera(since);
        self.track(seconds, subject);
        self.level.kept.camera.subject = subject;
        if let Some(subject) = subject {
            self.turn_to(subject, seconds);
        }
        let camera = &self.level.kept.camera;
        let (origin, angles, fov) = (camera.origin.at(now), camera.angles.at(now), camera.fov.at(now).x);
        if self.trace && (now * 2.) as i32 != (since * 2.) as i32 {
            println!("script {now:8.2} the camera is at {origin:.1}, turned {angles:.1}, {fov:.0} wide");
        }
        self.world.look_from(Some((origin, angles, fov)));
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::ibi::made::{number, text, wait, word, Block, Member};
    use super::super::tests::{Play, RUNNER, START};
    use super::*;
    use crate::arena::script::savestate;

    fn camera(id: f32, more: Vec<Member>) -> Block {
        (35, [vec![number(id)], more].concat())
    }
    fn shown() -> Block {
        camera(62., vec![])
    }
    fn at(x: f32, y: f32) -> Block {
        camera(59., vec![word(14), number(x), number(y), number(0.), number(0.)])
    }
    fn told(id: f32, name: &str, more: &[f32]) -> Block {
        camera(id, [vec![text(name)], more.iter().map(|n| number(*n)).collect()].concat())
    }
    fn distance(far: f32, flag: f32) -> Block {
        camera(67., vec![number(far), number(flag)])
    }
    type Thing = &'static [(&'static str, &'static str)];
    const ONE: Thing = &[("classname", "path_corner"), ("targetname", "one"), ("target", "two"), ("origin", "100 0 0")];
    const TWO: Thing = &[("classname", "path_corner"), ("targetname", "two"), ("target", "three"), ("origin", "100 100 0")];
    const LAST: Thing = &[("classname", "path_corner"), ("targetname", "three"), ("origin", "300 100 0"), ("speed", "200")];
    /// Something the second corner sets off as well.
    const DOOR: Thing = &[("classname", "func_usable"), ("targetname", "three")];
    const SHIP: Thing = &[("classname", "func_static"), ("targetname", "ship"), ("cameragroup", "Crew"), ("origin", "0 100 0")];

    fn play(name: &str, script: Vec<Block>) -> Play {
        Play::new(name, &[START, RUNNER, ONE, TWO, LAST, DOOR, SHIP], &[("a", script)])
    }
    /// Where the camera is and which way it is turned.
    fn view(play: &Play) -> (Vec3, f32) {
        let view = play.world.view().unwrap();
        (view.position, view.yaw.to_degrees())
    }

    /// TC-2 (R-EF-004.C3): from where it is to the first corner and round the next ones, at its
    /// own speed and then a corner's, to the last, setting off what the corners name.
    #[test]
    fn a_camera_is_led_along_a_track() {
        let mut play = play("track", vec![shown(), at(0., 0.), told(66., "one", &[5., 0.])]);
        let door = play.world.named("three").into_iter().find(|&id| play.world.ents[id].class == "func_usable").unwrap();
        play.go(1.1);
        let (first, _) = view(&play);
        assert!((40. ..60.).contains(&first.x) && first.y.abs() < 0.1, "50 a second: {first:?}");
        play.go(2.);
        let (second, _) = view(&play);
        assert!((95. ..115.).contains(&second.x) && (20. ..70.).contains(&second.y), "round the corner: {second:?}");
        assert!(!play.world.ents[door].hidden);
        play.go(0.8);
        let (third, _) = view(&play);
        assert!(play.world.ents[door].hidden, "the corner sets it off");
        play.go(0.2);
        assert!((view(&play).0.x - third.x - 40.).abs() < 15., "200 a second: {third:?} to {:?}", view(&play).0);
        play.go(3.);
        let end = view(&play).0;
        assert!((end - vec3(300., 100., 0.)).length() < 40., "{end:?}");
        play.go(1.);
        assert_eq!(view(&play).0, end, "it stays at the last");
    }

    /// TC-2 (C3): it may begin on the first corner; a move takes it off the track, as `none` does.
    #[test]
    fn a_track_begins_on_its_corner_and_is_let_go_of() {
        let mut one = play("on", vec![shown(), at(0., 0.), told(66., "one", &[5., 1.]), wait(1000.), told(66., "none", &[0., 0.])]);
        one.go(0.2);
        assert!((view(&one).0 - vec3(100., 0., 0.)).length() < 15.);
        one.go(1.2);
        let held = view(&one).0;
        assert!((30. ..60.).contains(&held.y), "{held:?}");
        one.go(0.5);
        assert_eq!(view(&one).0, held);
        let mut moved = play("moved", vec![shown(), told(66., "one", &[5., 1.]), wait(500.), at(7., 8.)]);
        moved.go(1.5);
        assert_eq!(view(&moved).0, vec3(7., 8., 0.));
        let mut lost = play("lost", vec![shown(), at(1., 2.), told(66., "nowhere", &[5., 1.])]);
        lost.go(0.5);
        assert_eq!(view(&lost).0, vec3(1., 2., 0.));
    }

    /// TC-2 (C3): it turns to whom it follows at once, or little by little when told so, the
    /// quicker the further off.
    #[test]
    fn a_camera_turns_after_a_group() {
        let mut at_once = play("once", vec![shown(), at(0., 0.), told(68., "crew", &[10., 0.])]);
        at_once.go(0.2);
        assert!((view(&at_once).1 - 90.).abs() < 0.1);
        let mut slowly = play("slowly", vec![shown(), at(0., 0.), told(68., "crew", &[10., 1.])]);
        slowly.go(1.1);
        // A share of 10 / 10 a second: 1 - 1/e of the way is left after one.
        assert!((90. * 0.55..90. * 0.7).contains(&view(&slowly).1), "{}", view(&slowly).1);
        slowly.go(8.);
        assert!((view(&slowly).1 - 90.).abs() < 0.5);
    }

    /// TC-2 (C3): on a track it is put as far from whom it follows as told, and goes at the speed
    /// that keeps it there while they move; without a track the distance does nothing.
    #[test]
    fn a_camera_keeps_its_distance_on_a_track() {
        let script = |track: bool| {
            let led = track.then(|| told(66., "one", &[0., 0.]));
            [shown(), at(0., 0.), told(68., "crew", &[100., 0.]), distance(64., 0.)].into_iter().chain(led).collect::<Vec<_>>()
        };
        let mut kept = play("kept", script(true));
        kept.go(0.3);
        assert!((view(&kept).0 - vec3(0., 36., 0.)).length() < 1., "{:?}", view(&kept).0);
        let ship = kept.find("ship");
        kept.world.send(ship, Some(vec3(400., 100., 0.)), None, 4.);
        kept.go(1.);
        assert!(view(&kept).0.x > 10., "it goes after them: {:?}", view(&kept).0);
        let mut free = play("free", script(false));
        free.go(0.3);
        assert_eq!(view(&free).0, Vec3::ZERO);
    }

    /// TC-2 (C3): a recorded flight takes it from where it is, turning too unless it follows.
    #[test]
    fn a_camera_flies_as_recorded() {
        let mut alone = play("alone", vec![shown(), at(10., 0.), told(61., "made/fly", &[])]);
        alone.go(1.1);
        let (origin, yaw) = view(&alone);
        assert!((origin.x - 50.).abs() < 5. && (yaw - 10.).abs() < 2., "{origin:?} {yaw}");
        alone.go(1.5);
        let (origin, yaw) = view(&alone);
        assert!((origin.x - 90.).abs() < 0.01 && (yaw - 20.).abs() < 0.01, "{origin:?} {yaw}");
        let mut watching = play("watching", vec![shown(), at(0., 0.), told(61., "made/fly", &[]), told(68., "crew", &[90., 0.])]);
        watching.go(3.);
        let (origin, yaw) = view(&watching);
        assert!((origin.x - 80.).abs() < 0.01 && (yaw - 128.66).abs() < 0.5, "{origin:?} {yaw}");
    }

    /// TC-2 (C5): saved on a track, or in the middle of a flight, it goes on the same way.
    #[test]
    fn a_camera_saved_on_its_way_goes_on() {
        let track = || vec![shown(), at(0., 0.), told(66., "one", &[5., 0.]), told(68., "crew", &[50., 1.])];
        let flight = || vec![shown(), at(0., 0.), told(61., "made/fly", &[]), (19, vec![text("ship"), number(56.)]), (48, vec![text("PLAY_ROFF"), text("made/fly")]), (25, vec![])];
        for (name, script, seconds) in [("track", track as fn() -> Vec<Block>, 2.3), ("flight", flight, 0.9)] {
            let mut one = play(&format!("{name}-saved"), script());
            one.go(seconds);
            let kept = serde_json::to_string(&savestate::capture(&one.world, None, "m", one.feet, 0., 0., Vec::new())).unwrap();
            let save: savestate::Save = serde_json::from_str(&kept).unwrap();
            let mut back = play(&format!("{name}-restored"), script());
            savestate::apply(&save, &mut back.world, None, &mut back.assets);
            let ship = one.find("ship");
            let from = view(&one).0;
            for _ in 0..3 {
                one.go(0.5);
                back.go(0.5);
                let ((a, turned), (b, turned_too)) = (view(&one), view(&back));
                assert!((a - b).length() < 0.01 && (turned - turned_too).abs() < 0.01, "{name}: {a:?} {turned}, {b:?} {turned_too}");
                assert!((one.world.ents[ship].origin - back.world.ents[ship].origin).length() < 0.01);
            }
            assert!((view(&one).0 - from).length() > 20.);
        }
    }

    /// TC-2 (C5): a save from before there were tracks still says what it followed.
    #[test]
    fn an_older_save_is_still_read() {
        let glide = r#"{"from":[0,0,0],"to":[1,2,3],"start":0,"time":0}"#;
        let old = format!(r#"{{"on":true,"origin":{glide},"angles":{glide},"fov":{glide},"follow":["crew",90.0]}}"#);
        let camera: Camera = serde_json::from_str(&old).unwrap();
        assert!(camera.follow.is_some_and(|f| f.group == "crew" && f.speed == 90. && !f.jump) && camera.track.is_none());
    }
}
