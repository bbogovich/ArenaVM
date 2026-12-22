//! Elite Force II's adaptive armour (`armor "AdaptiveArmor"`): the Borg learn the player's weapons.
//! The rules are in the game DLL, not its data (gamex86.dll `0x1012457c`, `0x10124eb8`,
//! `0x10124d40`, `0x10124a10`; docs/games/ef2/DLL_TASKS.md, "Adaptive armour").
use super::lang::Value;
use super::world::World;
use crate::arena::actors::Actor;
use macroquad::prelude::Vec3;
use serde::{Deserialize, Serialize};

/// `g_armoradaptionlimit`: past this much harm of one kind, that kind does nothing.
const LIMIT: f32 = 300.;
/// The most kinds of harm they learn.
const KINDS: usize = 3;
/// How long after the first of them appears what earlier levels taught is loaded.
const LOAD_AFTER: f32 = 3.;
/// Never learnt: the I-Mod, whose frequency keeps changing (means 56, 57 and 2).
const NEVER: [&str; 3] = ["imod_primary", "imod_secondary", "suicide"];
/// What earlier levels taught, kept in game variables of these names.
const CARRIED: [&str; 4] = ["phaser", "vaporize", "comp_rifle", "vaporize_comp"];
/// These show the shield for the longer of its two times (means 10 and 55).
const LONG: [&str; 2] = ["explosion", "vaporize_comp"];

/// What they have learnt on this level, shared by all of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Adaption {
    /// Harm taken from the player so far, by its means.
    pub kinds: Vec<(String, f32)>,
    /// When to load what earlier levels taught; none once done, or before one appears.
    pub load_at: Option<f32>,
    pub loaded: bool,
}

/// A shield patch to show: which of the three, where, facing which way, for how long.
#[derive(Clone, Debug)]
pub struct Shield {
    pub at: Vec3,
    pub toward: Vec3,
    pub life: f32,
}

pub fn adapts(actor: &Actor) -> bool {
    actor.rig.server.iter().any(|(c, a)| c == "armor" && a.first().is_some_and(|a| a.eq_ignore_ascii_case("AdaptiveArmor")))
}

/// `armorcommand setFXlife short long`: how long the shield shows.
fn shield_life(actor: &Actor, means: &str) -> f32 {
    let set = actor.rig.server.iter().find(|(c, a)| c == "armorcommand" && a.first().is_some_and(|a| a.eq_ignore_ascii_case("setfxlife")));
    let given = |i: usize| set.and_then(|(_, a)| a.get(i)).and_then(|a| a.parse::<f32>().ok());
    if LONG.contains(&means) {
        given(2).unwrap_or(1.)
    } else {
        given(1).unwrap_or(0.15)
    }
}

impl World {
    /// One with adaptive armour has appeared.
    pub fn adaptive_appeared(&mut self) {
        if !self.adaption.loaded && self.adaption.load_at.is_none() {
            self.adaption.load_at = Some(self.time + LOAD_AFTER);
        }
    }

    fn load_adaption(&mut self) {
        if self.adaption.load_at.is_none_or(|at| self.time < at) {
            return;
        }
        self.adaption.load_at = None;
        self.adaption.loaded = true;
        for kind in CARRIED {
            if let Some(total) = self.game_vars.get(kind).map(|v| super::vm::float(Some(v))) {
                self.learn(kind, total);
            }
        }
    }

    /// A kind of harm not met before, if there is room for one.
    fn learn(&mut self, means: &str, amount: f32) {
        if self.adaption.kinds.len() < KINDS && !self.adaption.kinds.iter().any(|(k, _)| k == means) {
            self.adaption.kinds.push((means.to_owned(), amount + 0.1));
            self.game_vars.entry(means.to_owned()).or_insert(Value::Float(amount + 0.1));
        }
    }

    /// `cleararmoradaptions`: they forget, on this level; the game variables stay.
    pub fn clear_adaption(&mut self) {
        self.load_adaption();
        self.adaption.kinds.clear();
    }

    /// What is left of a hit on one with adaptive armour. Only the player's hits teach them, but
    /// what they have learnt stops anyone's.
    pub fn through_adaptive(&mut self, actor: &Actor, target: usize, amount: f32, from: Option<usize>, means: &str, point: Option<Vec3>) -> f32 {
        let means = means.to_ascii_lowercase();
        if amount <= 0. || NEVER.contains(&means.as_str()) {
            return amount;
        }
        self.load_adaption();
        if from == Some(self.player) {
            if let Some((_, total)) = self.adaption.kinds.iter_mut().find(|(k, _)| *k == means) {
                *total += amount;
                let total = *total;
                // The running total is added, not the hit, so what the next level reads is larger
                // than the harm done: as the original does it.
                let kept = self.game_vars.get(&means).map_or(0., |v| super::vm::float(Some(v)));
                self.game_vars.insert(means.clone(), Value::Float(kept + total));
            } else {
                self.learn(&means, amount);
            }
        }
        let total = self.adaption.kinds.iter().find(|(k, _)| *k == means).map_or(0., |(_, t)| *t);
        if total.trunc() <= LIMIT {
            return amount;
        }
        // The shield shows about 15 units out from where the hit landed, towards whoever fired.
        let body = self.ents[target].origin + Vec3::Z * 48.;
        let at = point.unwrap_or(body);
        let eye = from.and_then(|f| self.ents.get(f)).map_or(body, |e| e.origin + Vec3::Z * 48.);
        let toward = (eye - at).normalize_or(Vec3::Z);
        self.shields.push(Shield { at: at + toward * 15., toward, life: shield_life(actor, &means) });
        0.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::actors::rig::Rig;
    use crate::arena::script::world::Ent;
    use std::rc::Rc;

    /// A world with a player (0), a teammate (1) and a drone (2) whose shield shows for 0.3 or 2 s.
    fn world() -> (World, Rc<Rig>) {
        let mut world = World::default();
        for name in ["player", "chell", "drone"] {
            world.add_named(Ent { name: name.into(), class: name.into(), ..Default::default() });
        }
        let mut rig = Rig::fixture(&[("idle", 4)]);
        let words = |line: &str| line.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        rig.server.push(("armor".into(), words("AdaptiveArmor")));
        rig.server.push(("armorcommand".into(), words("setFXlife .30 2.0")));
        (world, Rc::new(rig))
    }

    #[test]
    fn the_borg_learn_three_kinds_of_harm_but_never_the_i_mod() {
        let (mut w, rig) = world();
        let drone = Actor::new(rig, 1.);
        assert!(adapts(&drone));
        let hit = |w: &mut World, from: usize, means: &str, amount: f32| w.through_adaptive(&drone, 2, amount, Some(from), means, None);
        for _ in 0..20 {
            assert_eq!(hit(&mut w, 1, "phaser", 100.), 100., "only the player's hits teach them");
        }
        for _ in 0..3 {
            assert_eq!(hit(&mut w, 0, "phaser", 90.), 90.);
        }
        assert_eq!(hit(&mut w, 0, "phaser", 90.), 0., "the hit that crosses 300 does nothing either");
        assert_eq!(hit(&mut w, 1, "Phaser", 90.), 0., "nor does a teammate's");
        assert_eq!((w.shields.len(), w.shields[0].life), (2, 0.3));
        for _ in 0..20 {
            assert_eq!(hit(&mut w, 0, "imod_primary", 100.), 100.);
        }
        assert_eq!(hit(&mut w, 0, "explosion", 400.), 0.);
        assert_eq!(w.shields[2].life, 2.);
        assert_eq!(hit(&mut w, 0, "comp_rifle", 10.), 10.);
        assert_eq!(hit(&mut w, 0, "vaporize_comp", 900.), 900., "a fourth is never learnt");
        w.clear_adaption();
        assert_eq!(hit(&mut w, 0, "phaser", 90.), 90.);
    }

    #[test]
    fn what_they_learn_carries_to_the_next_level_three_seconds_in() {
        let (mut w, rig) = world();
        let drone = Actor::new(rig, 1.);
        w.through_adaptive(&drone, 2, 110., Some(0), "phaser", None);
        w.through_adaptive(&drone, 2, 100., Some(0), "phaser", None);
        assert!((super::super::vm::float(w.game_vars.get("phaser")) - 320.2).abs() < 0.01, "110.1 and then 210.1 more");
        let (mut next, _) = world();
        next.game_vars = w.game_vars.clone();
        next.adaptive_appeared();
        assert_eq!(next.through_adaptive(&drone, 2, 5., Some(1), "phaser", None), 5.);
        next.time = 3.5;
        assert_eq!(next.through_adaptive(&drone, 2, 5., Some(1), "phaser", None), 0.);
        assert_eq!(next.through_adaptive(&drone, 2, 5., Some(1), "vaporize", None), 5.);
    }
}
