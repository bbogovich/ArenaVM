//! Recorded flights (`.rof` files): how something moved and turned, ten times a second, as the
//! difference from one moment to the next. A script plays one on the camera or on a thing.
//!
//! The format was worked out from the game's files; how the figures are used was read from its
//! program without running it.
use super::{Glide, Scene};
use crate::games::ef1::level::undone;
use anyhow::{ensure, Result};
use macroquad::math::EulerRot;
use macroquad::prelude::{vec3, Vec3};
use serde::{Deserialize, Serialize};
use std::rc::Rc;

/// Seconds from one moment of a flight to the next.
const STEP: f32 = 0.1;

/// A flight as it is read: how far from its beginning it has moved, and turned (pitch, yaw and
/// roll in degrees), after each step. The first is the beginning itself.
#[derive(Debug)]
pub struct Recording(Vec<(Vec3, Vec3)>);

impl Recording {
    pub fn read(data: &[u8]) -> Result<Self> {
        let word = |at: usize| data.get(at..at + 4).map(|b| [b[0], b[1], b[2], b[3]]);
        ensure!(word(0) == Some(*b"ROFF"), "not a recorded flight");
        ensure!(word(4).map(i32::from_le_bytes) == Some(1), "a kind of recorded flight that isn't known");
        // The number of steps is kept as a fraction.
        let steps = word(8).map_or(0., f32::from_le_bytes);
        ensure!(steps >= 1. && data.len() >= 12 && steps as usize <= (data.len() - 12) / 24, "{steps} steps in {} bytes", data.len());
        let mut at = vec![(Vec3::ZERO, Vec3::ZERO)];
        for step in data[12..].chunks_exact(24).take(steps as usize) {
            let n = |i: usize| f32::from_le_bytes([step[i * 4], step[i * 4 + 1], step[i * 4 + 2], step[i * 4 + 3]]);
            let (moved, turned) = (vec3(n(0), n(1), n(2)), vec3(n(3), n(4), n(5)));
            ensure!(moved.is_finite() && turned.is_finite(), "step {} is no number", at.len());
            let last = at[at.len() - 1];
            at.push((last.0 + moved, last.1 + turned));
        }
        Ok(Self(at))
    }
    pub fn seconds(&self) -> f32 {
        (self.0.len() - 1) as f32 * STEP
    }
    /// How far it has moved and turned after so many seconds, going evenly from step to step.
    pub fn at(&self, seconds: f32) -> (Vec3, Vec3) {
        let steps = (seconds / STEP).clamp(0., (self.0.len() - 1) as f32);
        let (from, to) = (self.0[steps as usize], self.0[(steps as usize + 1).min(self.0.len() - 1)]);
        (from.0.lerp(to.0, steps.fract()), from.1.lerp(to.1, steps.fract()))
    }
}

/// A flight under way. The recording itself is read again after a save is loaded.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Flight {
    pub name: String,
    pub start: f32,
    pub origin: Vec3,
    pub angles: Vec3,
}

impl Scene<'_> {
    /// A recording by the name scripts give it.
    pub(super) fn recording(&mut self, name: &str) -> Option<Rc<Recording>> {
        if let Some(known) = self.level.recordings.get(name) {
            return known.clone();
        }
        let plain = name.trim().to_ascii_lowercase().replace('\\', "/");
        let path = format!("real_scripts/{}.rof", plain.strip_suffix(".rof").unwrap_or(&plain));
        let read = match self.assets.read(&path).and_then(|bytes| Recording::read(&bytes)) {
            Ok(recording) => Some(Rc::new(recording)),
            Err(error) => {
                self.say(format!("the flight {path} can't be played: {error:#}"));
                None
            }
        };
        self.level.recordings.insert(name.to_owned(), read.clone());
        read
    }

    /// Play something on an entity. Says when it is over.
    pub(super) fn play(&mut self, me: usize, kind: &str, name: String) -> f32 {
        let now = self.world.time;
        if !kind.eq_ignore_ascii_case("PLAY_ROFF") {
            undone(self.world, format!("play {kind}"));
            return now;
        }
        let Some(recording) = self.recording(&name) else { return now };
        let angles = if me == self.world.player {
            let look = self.world.player_look;
            vec3(-look.z.atan2(look.truncate().length()).to_degrees(), look.y.atan2(look.x).to_degrees(), 0.)
        } else {
            let (yaw, pitch, roll) = self.world.ents[me].rotation.to_euler(EulerRot::ZYX);
            vec3(pitch.to_degrees(), yaw.to_degrees(), roll.to_degrees())
        };
        let origin = self.place(me);
        self.level.kept.flights.retain(|(id, _)| *id != me);
        self.level.kept.flights.push((me, Flight { name, start: now, origin, angles }));
        now + recording.seconds()
    }

    /// Everything in flight, but the camera, to where it is by now.
    pub(super) fn fly(&mut self) {
        let now = self.world.time;
        for (id, flight) in std::mem::take(&mut self.level.kept.flights) {
            let Some(recording) = self.recording(&flight.name).filter(|_| !self.world.ents[id].removed) else { continue };
            let (moved, turned) = recording.at(now - flight.start);
            self.put(id, Some(flight.origin + moved), Some(flight.angles + turned), 0.);
            if now - flight.start < recording.seconds() {
                self.level.kept.flights.push((id, flight));
            }
        }
    }

    /// The camera along its own flight.
    pub(super) fn fly_camera(&mut self, since: f32) {
        let Some(flight) = self.level.kept.camera.flight.clone() else { return };
        let Some(recording) = self.recording(&flight.name) else { return };
        let now = self.world.time - flight.start;
        let camera = &mut self.level.kept.camera;
        camera.origin = Glide::still(flight.origin + recording.at(now).0);
        if camera.follow.is_none() {
            // Added on, as what it kept in view may have turned it before.
            let turned = recording.at(now).1 - recording.at(since - flight.start).1;
            camera.angles = Glide::still(camera.angles.at(self.world.time) + turned);
        }
        if now >= recording.seconds() {
            camera.flight = None;
        }
    }
}

/// A made-up flight for tests: two seconds, 4 along x each step and a degree of yaw.
#[cfg(test)]
pub fn made() -> Vec<u8> {
    let mut data = b"ROFF\x01\0\0\0".to_vec();
    data.extend(20f32.to_le_bytes());
    for _ in 0..20 {
        data.extend([4f32, 0., 0., 0., 1., 0.].iter().flat_map(|n| n.to_le_bytes()));
    }
    data
}

#[cfg(test)]
mod tests {
    use super::super::super::ibi::made::{affect, end, say};
    use super::super::tests::{Play, RUNNER, START};
    use super::*;

    /// TC-1 (R-EF-004.C1): a recorded flight is read whole or not at all.
    #[test]
    fn a_recorded_flight_is_read() {
        let flight = Recording::read(&made()).unwrap();
        assert_eq!(flight.seconds(), 2.);
        assert_eq!(flight.at(-1.), (Vec3::ZERO, Vec3::ZERO));
        assert!((flight.at(0.25).0.x - 10.).abs() < 0.001 && (flight.at(0.25).1.y - 2.5).abs() < 0.001);
        assert_eq!(flight.at(9.), (vec3(80., 0., 0.), vec3(0., 20., 0.)));
        for bad in [&made()[..100], &made()[..9], b"ROFX\x01\0\0\0\0\0\x80?", b"ROFF\x02\0\0\0\0\0\x80?", b"ROFF\x01\0\0\0\0\0\xc0\x7f"] {
            assert!(Recording::read(bad).is_err());
        }
    }

    /// TC-2 (R-EF-004.C3): a thing flies as recorded from where it stands, and what waits for it
    /// waits till it is there. A flight that isn't there is said and passed over.
    #[test]
    fn a_thing_flies_as_recorded() {
        let world = [START, RUNNER, &[("classname", "func_static"), ("targetname", "ship"), ("origin", "5 6 7")][..]];
        let script = vec![
            affect("ship", 56.),
            say(48, &["PLAY_ROFF", "made/nowhere"]),
            say(41, &["flight"]),
            say(48, &["PLAY_ROFF", "made\\fly"]),
            end(),
            say(42, &["flight"]),
            say(23, &["flight"]),
            say(29, &["there"]),
            end(),
        ];
        let mut play = Play::new("flies", &world, &[("a", script)]);
        let ship = play.find("ship");
        play.go(1.1);
        let e = &play.world.ents[ship];
        assert!((35. ..60.).contains(&e.origin.x) && e.origin.y == 6. && e.origin.z == 7., "{:?}", e.origin);
        assert!((5. ..15.).contains(&e.rotation.to_euler(EulerRot::ZYX).0.to_degrees()));
        assert!(play.world.centerprint.is_none(), "it isn't there yet");
        play.go(1.3);
        assert!((play.world.ents[ship].origin - vec3(85., 6., 7.)).length() < 0.01);
        assert!(play.world.centerprint.is_some());
    }
}
