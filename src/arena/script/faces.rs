//! What the faces of characters show: they blink, frown and move by themselves from time to time,
//! or as a script tells them to. Each such look is a skin of its own for the head.
use super::world::World;
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};

/// The looks there are, by their places in [`Body::faces`](super::figures::Body::faces).
pub const LOOKS: usize = 5;
const PLAIN: usize = 0;
/// Eyes shut and frowning at once, as the dead look.
const BOTH: usize = 3;
const OTHER: usize = 4;

/// What a face does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Blink,
    Frown,
    /// A third look, which hides the other two.
    Other,
}
impl Move {
    pub const ALL: [Self; 3] = [Self::Blink, Self::Frown, Self::Other];
    /// How long it is held when nobody asked for it, and the least and the most between two.
    fn times(self) -> (f32, (f32, f32)) {
        match self {
            Self::Blink => (0.2, (3., 5.)),
            Self::Frown | Self::Other => (3., (6., 10.)),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Held {
    until: f32,
    next: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Face {
    held: [Held; 3],
    begun: bool,
}
impl Face {
    /// Hold some of its looks for `seconds`, which ends them when it isn't above nothing. The others
    /// wait until after that.
    pub fn hold(&mut self, which: &[Move], seconds: f32, now: f32) {
        self.begun = true;
        for one in Move::ALL {
            let held = &mut self.held[one as usize];
            if which.contains(&one) {
                held.until = now + seconds.max(0.);
            }
            if !which.contains(&one) || seconds <= 0. {
                held.next = now + seconds.max(0.) + between(one);
            }
        }
    }
    /// What it does by itself.
    fn tick(&mut self, now: f32) {
        for one in Move::ALL {
            let held = &mut self.held[one as usize];
            if !self.begun {
                held.next = now + between(one);
            } else if held.until <= now && held.next <= now {
                let long = one.times().0;
                *held = Held { until: now + long, next: now + long + between(one) };
            }
        }
        self.begun = true;
    }
    /// Which look it has now.
    pub fn shows(&self, now: f32, dead: bool) -> usize {
        let on = |one: Move| self.held[one as usize].until > now;
        match (dead, on(Move::Other)) {
            (true, _) => BOTH,
            (_, true) => OTHER,
            _ => PLAIN + usize::from(on(Move::Blink)) + 2 * usize::from(on(Move::Frown)),
        }
    }
}
fn between(one: Move) -> f32 {
    let (least, most) = one.times().1;
    gen_range(least, most)
}

/// Move every face that has more than one look.
pub(super) fn tick(world: &mut World) {
    let now = world.time;
    for figure in world.ents.iter_mut().filter_map(|e| e.figure.as_mut()) {
        if figure.body.as_ref().is_some_and(|b| !b.faces.is_empty()) {
            figure.state.face.tick(now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TC (R-EF-004): the looks add up, the third hides them, and the dead have the one of both.
    #[test]
    fn looks_add_up() {
        let shows = |which: &[Move]| {
            let mut face = Face::default();
            face.hold(which, 2., 10.);
            assert_eq!(face.shows(12.5, false), 0, "over");
            assert_eq!(face.shows(11., true), 3);
            face.shows(11., false)
        };
        assert_eq!(shows(&[]), 0);
        assert_eq!(shows(&[Move::Blink]), 1);
        assert_eq!(shows(&[Move::Frown]), 2);
        assert_eq!(shows(&[Move::Blink, Move::Frown]), 3);
        assert_eq!(shows(&Move::ALL), 4);
    }

    /// By itself it blinks for a moment every few seconds, but not while it was told to do something.
    #[test]
    fn a_face_moves_by_itself() {
        let mut face = Face::default();
        let mut seen = [0; LOOKS];
        for n in 0..6000 {
            face.tick(n as f32 * 0.02);
            seen[face.shows(n as f32 * 0.02, false)] += 1;
        }
        assert!(seen.iter().take(3).all(|&n| n > 0) && seen[4] > 0 && seen[0] > seen[1], "{seen:?}");
        let mut face = Face::default();
        face.hold(&[Move::Frown], 1000., 120.);
        for n in 0..6000 {
            let now = 120. + n as f32 * 0.02;
            face.tick(now);
            assert_eq!(face.shows(now, false), 2);
        }
        face.hold(&[Move::Frown], -1., 240.);
        face.tick(240.02);
        assert_eq!(face.shows(240.02, false), 0, "told to stop");
    }
}
