//! The frames of a thing's model that scripts go through: `SET_STARTFRAME`, `SET_ENDFRAME` and
//! `SET_LOOP_ANIM` (`efgamex86.dll`, the step `0x20069490`, read without running it). Told where to end,
//! a thing goes there a frame at a time from where it is, or from its start frame if it is outside the
//! two; there it stops, or begins again if it is to go round. The script that named the end waits
//! until it is first reached.
//!
//! Assumed: a step is a twentieth of a second; one that rests on the frame it is told to end on is
//! done at once; and these do nothing to a character, whose clips are its own.
use super::Scene;
use crate::arena::script::world::{Event, World};
use crate::games::ef1::characters::{self, UNTIL_THERE};
use crate::games::ef1::icarus::Machine;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Seconds a frame is there.
const STEP: f32 = 0.05;

pub(super) type All = BTreeMap<usize, Frames>;

/// Where one thing is in its frames.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Frames {
    start: i32,
    end: i32,
    frame: i32,
    loops: bool,
    running: bool,
    /// A script waits for the end.
    waited: bool,
    next: f32,
    /// What the renderer was last told.
    #[serde(skip)]
    shown: i32,
}
impl Frames {
    /// The next step. Says whether it is at its end.
    fn step(&mut self) -> bool {
        let (low, high) = (self.start.min(self.end), self.start.max(self.end));
        if self.frame == self.end {
            if self.running && self.loops {
                self.frame = self.start;
            } else {
                self.running = false;
            }
            return true;
        }
        self.running = true;
        self.frame = if low == high {
            self.end
        } else if !(low..=high).contains(&self.frame) {
            self.start
        } else {
            self.frame + (self.end - self.start).signum()
        };
        false
    }
}

pub(super) fn takes(key: &str) -> bool {
    matches!(key, "SET_STARTFRAME" | "SET_ENDFRAME" | "SET_LOOP_ANIM")
}

/// Those scripts may take through their frames are drawn by themselves, with a name or without.
pub(super) fn prepare(world: &mut World) {
    for e in &mut world.ents {
        e.loose |= crate::games::ef1::placed::scripted(&e.keys);
    }
}

impl Scene<'_> {
    /// What a script sets, and when it may go on.
    pub(super) fn set_frames(&mut self, me: usize, key: &str, number: f32, yes: bool) -> f32 {
        let now = self.world.time;
        if me == self.world.player || characters::is(self.world, me) {
            return now;
        }
        let one = self.level.kept.frames.entry(me).or_default();
        match key {
            "SET_LOOP_ANIM" => one.loops = yes,
            _ if number < 0. => {}
            "SET_STARTFRAME" => one.start = number as i32,
            _ => {
                one.end = number as i32;
                if one.running || one.frame != one.end {
                    one.waited = true;
                    return now + UNTIL_THERE;
                }
            }
        }
        now
    }

    pub(super) fn step_frames(&mut self, machine: &mut Machine) {
        let now = self.world.time;
        let mut all = std::mem::take(&mut self.level.kept.frames);
        all.retain(|&id, _| !self.world.ents[id].removed);
        for (&id, one) in &mut all {
            if one.next <= now {
                one.next = now + STEP;
                if one.step() && std::mem::take(&mut one.waited) {
                    machine.arrived(id, now);
                }
            }
            if one.shown != one.frame {
                show(self.world, id, one.shown, one.frame);
                one.shown = one.frame;
            }
        }
        self.level.kept.frames = all;
    }
}

fn show(world: &mut World, id: usize, from: i32, to: i32) {
    if let Some(map_index) = world.ents[id].map_index {
        let drawn = world.ents[id].version.drawn_as(map_index);
        world.events.push(Event::Frame(drawn, from as usize, to as usize));
    }
}

#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;
