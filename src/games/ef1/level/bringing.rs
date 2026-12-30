//! How characters come into a level. One without a name is there from the start; one with a name is
//! where such characters come from, and each time it is set off brings one, called by its
//! `npc_targetname`, until its `count` is used up; the last one of them sets off what the place's
//! `closetarget` names when it falls.
//!
//! One with spawn flag 2048 comes only unseen: a second after it is asked for, and every second
//! after, until the player is neither within 128 units of the place nor facing it with nothing
//! between (`efgamex86.dll` `0x2009c890`, read without running it). One brought during play without flag 32 is
//! seen to arrive (`games::ef1::arriving`).
use super::{facing, flags, named, number, Later, Level, Scene};
use crate::arena::script::figures::{self, Figure};
use crate::arena::script::world::{Ent, World};
use crate::assets::Assets;
use crate::games::ef1::{arriving, characters, fighting, skill};
use crate::games::ef1::icarus::{Machine, There};
use crate::games::ef1::people::{kinds, NOT_SOLID};

/// How long one waits to come where someone else stands, in seconds, unless it says.
const AGAIN: f32 = 0.5;
/// Spawn flags: no beam shows it arriving; it waits until the player isn't looking.
const UNANNOUNCED: u32 = 32;
const UNSEEN: u32 = 2048;
/// How often one waiting looks again, in seconds.
const LOOKS: f32 = 1.;

fn wait_unseen(world: &mut World, level: &mut Level, id: usize) {
    if world.watched.insert(id, true).is_none() {
        level.kept.later.push((world.time + LOOKS, Later::Unseen(id)));
    }
}

/// Make the character an entity is for, there, from the game's list. One the list doesn't have is
/// only spoken of. `shown` says its coming may be seen.
fn stand(world: &mut World, assets: &mut Assets, level: &mut Level, id: usize, shown: bool) {
    let roll = || macroquad::rand::gen_range(0., 1.);
    let (class, flags) = (world.ents[id].class.clone(), flags(world, id));
    let kinds = kinds(&class, &named(world, id, "npc_type").unwrap_or_default(), flags);
    let kind = &kinds[((roll() * kinds.len() as f32) as usize).min(kinds.len() - 1)];
    level.kept.spawned.insert(id);
    level.cast.skill = skill::of(world);
    let Some(state) = level.cast.state(assets, kind, &class, flags, number(world, id, "health"), roll()) else { return };
    let team = state.team.clone();
    let mut figure = Figure::new(state);
    figure.body = Some(level.cast.body(assets, &figure.state));
    let turned = facing(world, id);
    world.send(id, None, Some(turned), 0.);
    let e = &mut world.ents[id];
    e.solid = flags & NOT_SOLID == 0;
    e.figure = Some(figure);
    if shown && flags & UNANNOUNCED == 0 {
        arriving::arrive(world, id, &team);
    }
}

/// Before the level begins: those who are there from the start.
pub(super) fn first(world: &mut World, assets: &mut Assets, level: &mut Level, id: usize) {
    if world.ents[id].name.is_empty() {
        if let Some(name) = named(world, id, "npc_targetname") {
            world.also_called(id, &name);
        }
        match number(world, id, "delay").filter(|d| *d > 0.) {
            Some(delay) => level.kept.later.push((delay, Later::Character(id))),
            None if flags(world, id) & UNSEEN != 0 => wait_unseen(world, level, id),
            None => {
                // What happens as the level is made is over before the player sees it (assumed).
                stand(world, assets, level, id, false);
                if let Some(script) = named(world, id, "spawnscript") {
                    level.kept.later.push((0., Later::Script(id, script)));
                }
            }
        }
    }
}

impl Scene<'_> {
    /// Bring the character an entity is for, once it may be seen to come.
    pub(super) fn bring(&mut self, machine: &mut Machine, id: usize) {
        if self.world.ents[id].removed {
            return;
        }
        if flags(self.world, id) & UNSEEN != 0 {
            wait_unseen(self.world, self.level, id);
        } else {
            self.come(machine, id);
        }
    }

    /// One that waits to be unseen looks again, and comes if it is.
    pub(super) fn look_again(&mut self, machine: &mut Machine, id: usize) {
        // A game read back has not been told yet, and so is as good as seen.
        if !self.world.ents[id].removed && self.world.watched.get(&id) != Some(&false) {
            self.world.watched.insert(id, true);
            self.level.kept.later.push((self.world.time + LOOKS, Later::Unseen(id)));
            return;
        }
        self.world.watched.remove(&id);
        if !self.world.ents[id].removed {
            self.come(machine, id);
        }
    }

    /// Bring it now, or try again in a while if someone is in its place.
    fn come(&mut self, machine: &mut Machine, id: usize) {
        let who = if self.world.ents[id].name.is_empty() {
            stand(self.world, self.assets, self.level, id, true);
            id
        } else {
            if figures::taken(self.world, self.world.ents[id].origin, 15., 56.) {
                let wait = number(self.world, id, "wait").unwrap_or(AGAIN);
                if wait >= 0. {
                    self.level.kept.later.push((self.world.time + wait.max(0.05), Later::Character(id)));
                } else {
                    let instead = named(self.world, id, "target3").unwrap_or_default().to_ascii_lowercase();
                    self.world.fire_named(&instead, Some(id));
                    self.world.ents[id].removed = true;
                }
                return;
            }
            let count = number(self.world, id, "count").unwrap_or(1.);
            let last = count >= 0. && count <= 1.;
            if count >= 0. {
                self.world.ents[id].put_key("count", &(count - 1.).to_string());
            }
            let who = self.new_from(id);
            self.level.brought.push((id, who));
            stand(self.world, self.assets, self.level, who, true);
            if last {
                self.used_up(id, who);
            }
            who
        };
        if let Some(script) = named(self.world, who, "spawnscript") {
            self.start(machine, who, &script);
        }
    }

    /// What a script told one right after calling it is done by who came, after what its own script does at
    /// once: the original brings it as it is used (`0x2009c9bf`), and the next command already finds it.
    pub(super) fn hand_over(&mut self, machine: &mut Machine) -> bool {
        let brought = std::mem::take(&mut self.level.brought);
        brought.into_iter().fold(false, |any, (from, who)| machine.hand_over(from, who) || any)
    }

    /// A place that has brought its last fires its `target`, and its last sets off its
    /// `closetarget` in place of its own `npc_target` (`efgamex86.dll` `0x2009c724`).
    fn used_up(&mut self, id: usize, last: usize) {
        if let Some(name) = named(self.world, id, "target") {
            self.world.fire_named(&name.to_ascii_lowercase(), Some(id));
        }
        if let Some(name) = named(self.world, id, "closetarget") {
            self.world.ents[last].put_key("target", &name);
        }
        self.world.ents[id].removed = true;
    }

    /// Another entity like this one, called what those it brings are.
    fn new_from(&mut self, id: usize) -> usize {
        let from = &self.world.ents[id];
        let (name, target) = (named(self.world, id, "npc_targetname").unwrap_or_default(), named(self.world, id, "npc_target").unwrap_or_default());
        let gone = ["targetname", "script_targetname", "npc_targetname", "npc_target", "target", "count", "delay", "wait"];
        let keys = from.keys.iter().filter(|(k, _)| !gone.iter().any(|g| k.eq_ignore_ascii_case(g))).map(|(k, v)| (k.clone(), v.clone())).collect();
        let (class, origin, rotation) = (from.class.clone(), from.origin, from.rotation);
        let mut new = Ent::default();
        new.name = name.to_ascii_lowercase();
        new.class = class;
        (new.origin, new.start_origin, new.rotation) = (origin, origin, rotation);
        new.triggerable = true;
        new.keys = keys;
        new.put_key("target", &target);
        if !name.is_empty() {
            new.put_key("targetname", &name);
            new.put_key("script_targetname", &name);
        }
        let who = self.world.add_named(new);
        if !name.is_empty() {
            // Before where it came from, and after those who came earlier.
            let called = self.level.names.entry(name.to_ascii_lowercase()).or_default();
            let at = called.iter().position(|&other| !self.level.kept.spawned.contains(&other)).unwrap_or(called.len());
            called.insert(at, who);
        }
        who
    }

    /// Whether a character is yet to come, so that setting it off brings it.
    pub(super) fn to_come(&self, id: usize) -> bool {
        characters::is(self.world, id) && !self.level.kept.spawned.contains(&id)
    }

    /// Whether a script that calls this name finds it: a place where someone comes from has a name of its
    /// own (`0x20064450`), and nobody has that of who is yet to come.
    pub(super) fn is_there(&self, id: usize, name: &str) -> There {
        let own = named(self.world, id, "script_targetname").or_else(|| named(self.world, id, "targetname"));
        let brings = named(self.world, id, "npc_targetname").is_some_and(|n| n.eq_ignore_ascii_case(name.trim()));
        match self.to_come(id) {
            true if brings && !self.world.stage.fired.is_empty() => There::Soon,
            true if !own.is_some_and(|n| n.eq_ignore_ascii_case(name.trim())) => There::No,
            _ => There::Yes,
        }
    }

    /// Give those who have none something to be drawn with, and tell the scripts who has got where
    /// they were sent.
    pub(super) fn look_after(&mut self, machine: &mut Machine) {
        for id in 0..self.world.ents.len() {
            let e = &mut self.world.ents[id];
            let Some(figure) = e.figure.as_mut().filter(|_| !e.removed) else { continue };
            if figure.body.is_none() {
                let body = self.level.cast.body(self.assets, &figure.state);
                fighting::practise(&mut figure.state, &body.clips);
                figure.body = Some(body);
            }
        }
        let (world, now) = (&*self.world, self.world.time);
        self.level.kept.walking.retain(|&id| {
            let on = !world.ents[id].removed && world.ents[id].figure.as_ref().is_some_and(|f| f.state.walk.as_ref().is_some_and(|w| w.pursuit.is_none()));
            if !on {
                machine.arrived(id, now);
            }
            on
        });
    }
}

#[cfg(test)]
#[path = "handing_tests.rs"]
mod tests;
