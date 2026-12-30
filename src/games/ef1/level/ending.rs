//! What becomes of a character's scripts when it dies or is taken away (`efgamex86.dll`
//! `0x2005dc20`, `0x200642e0` and `0x20082ed0`, read without running it). Whoever dies runs its
//! `deathscript`, and one the player's side killed its `ffdeathscript`; with neither, all its scripts
//! end there and then. So do those of one who is no more, whatever they were about.
//!
//! Assumed: one who is killed or removed by its own script lets that go on to where it next waits.
use super::{named, Scene};
use crate::arena::script::fighters::Told;
use crate::games::ef1::characters;
use crate::games::ef1::icarus::Machine;

impl Scene<'_> {
    /// Someone has died: unless a script of theirs is for that, none of them goes on.
    pub(super) fn died(&mut self, machine: &mut Machine, id: usize) {
        let by_own = self.world.stage.told.iter().any(|&(who, what)| who == id && what == Told::KilledByOwn);
        let has = |script| named(self.world, id, script).is_some();
        if !has("deathscript") && !(by_own && has("ffdeathscript")) {
            machine.stop(id);
        }
    }
    /// The scripts of characters who are no more end. What else is gone may have one yet to run: a
    /// brush that has just broken does.
    pub(super) fn bury(&mut self, machine: &mut Machine) {
        let world = &*self.world;
        machine.stop_all(|id| world.ents[id].removed && characters::is(world, id));
    }
}

#[cfg(test)]
#[path = "ending_tests.rs"]
mod tests;
