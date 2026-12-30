//! `SET_WIDTH` and `SET_PLAYER_WIDTH`, which do the same to whoever they are given to (`efgamex86.dll`
//! `0x200a9500`, read without running it). A character grows only where there is room for it: until
//! there is, it stays as it is, and so does the script that asked. Growing no wider takes no time,
//! and a width below nought is none.
//!
//! Assumed: the player's own width comes back with his next step, so that nothing is done to it, nor
//! to a thing's, whose box is its model's; and the room is looked at each tick, not each tenth of a
//! second.
use super::Scene;
use crate::arena::script::figures::{self, ABOVE_FEET};
use crate::games::ef1::characters::{self, UNTIL_THERE};
use crate::games::ef1::icarus::Machine;
use macroquad::prelude::{vec3, Vec3};

impl Scene<'_> {
    /// Make one so wide each way from the middle, and say when what asked for it may go on.
    pub(super) fn widen(&mut self, me: usize, width: f32) -> f32 {
        let now = self.world.time;
        if width < 0. || !characters::is(self.world, me) {
            return now;
        }
        if self.world.ents[me].figure.is_none() {
            characters::undone(self.world, "character SET_WIDTH".into());
            return now;
        }
        if self.widened(me, width) {
            self.level.kept.widening.remove(&me);
            return now;
        }
        self.level.kept.widening.insert(me, width);
        now + UNTIL_THERE
    }

    /// Whether it is so wide now.
    fn widened(&mut self, me: usize, width: f32) -> bool {
        let Some(state) = self.world.ents[me].figure.as_ref().map(|f| &f.state) else { return true };
        let (tall, grows) = (state.tall(), width > state.half_width);
        if grows && !self.room(me, width, tall) {
            return false;
        }
        if let Some(figure) = &mut self.world.ents[me].figure {
            figure.state.half_width = width.max(1.);
        }
        true
    }

    fn room(&mut self, me: usize, width: f32, tall: f32) -> bool {
        let at = self.world.ents[me].origin;
        let solid = std::mem::take(&mut self.world.ents[me].solid);
        let taken = figures::taken(self.world, at, width, tall);
        self.world.ents[me].solid = solid;
        // A little over the floor it stands on.
        let half = vec3(width, width, (tall * 0.5 - 1.).max(1.));
        let middle = at + Vec3::Z * (tall * 0.5 - ABOVE_FEET + 1.);
        !taken && self.solid.is_none_or(|walls| !walls.sweep(middle, middle, half).start_solid)
    }

    pub(super) fn widen_waiting(&mut self, machine: &mut Machine) {
        for (me, width) in self.level.kept.widening.clone() {
            if self.world.ents[me].removed || self.widened(me, width) {
                self.level.kept.widening.remove(&me);
                machine.arrived(me, self.world.time);
            }
        }
    }
}

#[cfg(test)]
#[path = "widening_tests.rs"]
mod tests;
