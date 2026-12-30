//! Whom a script reaches when it tells another what to do (`efgamex86.dll` `0x2005dc20` and
//! `0x200642e0`, read without running it). A character's scripts are freed as it dies, and its name is
//! struck from the list that `affect` looks in, unless a script of its own is for that death. So
//! nobody tells the dead anything: what was meant for them is passed over.
//!
//! Assumed: one with an `ffdeathscript` can still be told, whoever killed it.
use super::super::icarus::Host;
use super::{named, Scene, World};

impl Scene<'_> {
    /// The one of this name who can be told something. Of several, the first who can.
    pub(super) fn who_is_told(&mut self, name: &str, me: usize) -> Option<usize> {
        let first = self.find(name, me)?;
        if !past_telling(self.world, first) {
            return Some(first);
        }
        let others = self.level.names.get(&name.trim().to_ascii_lowercase())?;
        others.iter().copied().find(|&id| !self.world.ents[id].removed && !past_telling(self.world, id))
    }
}

fn past_telling(world: &World, id: usize) -> bool {
    let dead = world.ents[id].figure.as_ref().is_some_and(|f| f.state.dead);
    dead && ["deathscript", "ffdeathscript"].iter().all(|key| named(world, id, key).is_none())
}

#[cfg(test)]
#[path = "telling_tests.rs"]
mod tests;
