//! Elite Force II's adaptive armour (`armor "AdaptiveArmor"`): the Borg learn the player's weapons.
//! The rules are in the game DLL, not its data (gamex86.dll `0x1012457c`, `0x10124eb8`,
//! `0x10124d40`, `0x10124a10`; docs/games/ef2/DLL_TASKS.md, "Adaptive armour").
use crate::arena::script::lang::Value;
use crate::arena::script::world::World;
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
            if let Some(total) = self.game_vars.get(kind).map(|v| crate::arena::script::vm::float(Some(v))) {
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
        let learnt = |w: &Self| w.adaption.kinds.iter().find(|(k, _)| *k == means).map_or(0., |(_, t)| *t);
        let before = learnt(self);
        if from == Some(self.player) {
            if let Some((_, total)) = self.adaption.kinds.iter_mut().find(|(k, _)| *k == means) {
                *total += amount;
                let total = *total;
                // The running total is added, not the hit, so what the next level reads is larger
                // than the harm done: as the original does it.
                let kept = self.game_vars.get(&means).map_or(0., |v| crate::arena::script::vm::float(Some(v)));
                self.game_vars.insert(means.clone(), Value::Float(kept + total));
            } else {
                self.learn(&means, amount);
            }
        }
        let total = learnt(self);
        if total.trunc() <= LIMIT {
            return amount;
        }
        // The player's team remarks on it, once for each weapon.
        if before.trunc() <= LIMIT {
            self.remark_for_all = Some("enemyadapted");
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

impl World {
    /// What is left of a hit on one behind shield armour; where it was stopped, the weapon's
    /// `ReflectionModel` shows. The hit comes from where whoever struck stands.
    pub fn through_guard(&mut self, actor: &mut Actor, target: usize, amount: f32, from: Option<usize>, means: &str, point: Option<Vec3>) -> f32 {
        let Some(guard) = &mut actor.guard else { return amount };
        let here = self.ents[target].origin;
        let source = from.and_then(|f| self.ents.get(f)).map(|e| e.origin).or(point);
        let bearing = source.map_or(0., |s| {
            let d = s - here;
            (d.y.atan2(d.x).to_degrees() - actor.facing + 180.).rem_euclid(360.) - 180.
        });
        let (left, stopped) = guard.take(amount, means, bearing);
        // ARENAVM_TRACE_HURT: hits on shield armour too.
        if std::env::var_os("ARENAVM_TRACE_HURT").is_some() {
            println!("shield {:.2} #{target} {} {amount:.1} by {means:?} from {bearing:.0} degrees: {left:.1} through, {:.0} left", self.time, self.ents[target].name, guard.amount);
        }
        if stopped {
            let body = here + Vec3::Z * 48.;
            let toward = source.map_or(Vec3::Z, |s| (s - here).normalize_or(Vec3::Z));
            self.reflections.push((means.to_ascii_lowercase(), point.unwrap_or(body + toward * 24.), toward));
        }
        left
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
            world.add_named(Ent::fixture(name));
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
        assert_eq!(w.remark_for_all, None);
        assert_eq!(hit(&mut w, 0, "phaser", 90.), 0., "the hit that crosses 300 does nothing either");
        assert_eq!(w.remark_for_all.take(), Some("enemyadapted"));
        assert_eq!(hit(&mut w, 1, "Phaser", 90.), 0., "nor does a teammate's");
        assert_eq!(w.remark_for_all, None, "said once for each weapon");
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
        assert!((crate::arena::script::vm::float(w.game_vars.get("phaser")) - 320.2).abs() < 0.01, "110.1 and then 210.1 more");
        let (mut next, _) = world();
        next.game_vars = w.game_vars.clone();
        next.adaptive_appeared();
        assert_eq!(next.through_adaptive(&drone, 2, 5., Some(1), "phaser", None), 5.);
        next.time = 3.5;
        assert_eq!(next.through_adaptive(&drone, 2, 5., Some(1), "phaser", None), 0.);
        assert_eq!(next.through_adaptive(&drone, 2, 5., Some(1), "vaporize", None), 5.);
    }

    #[test]
    fn a_shield_takes_hits_from_the_front_until_its_armour_runs_out() {
        let (mut w, _) = world();
        let mut rig = Rig::fixture(&[("idle", 4)]);
        let words = |s: &str| s.split(' ').map(str::to_owned).collect::<Vec<_>>();
        rig.server.push(("armor".into(), words("ShieldArmor")));
        rig.server.push(("armorcommand".into(), words("noprotection imod_primary")));
        rig.server.push(("armorcommand".into(), words("usearmordirection -80 80")));
        let mut actor = Actor::new(Rc::new(rig), 1.);
        w.ents[2].origin = Vec3::ZERO;
        w.ents[0].origin = Vec3::X * 100.;
        let mut hit = |actor: &mut Actor, amount: f32, means: &str| w.through_guard(actor, 2, amount, Some(0), means, None);
        assert_eq!(hit(&mut actor, 20., "phaser"), 20., "no armour yet");
        actor.flag_command("addtomyarmor", &words("50"));
        assert_eq!(hit(&mut actor, 20., "phaser"), 0.);
        assert_eq!(hit(&mut actor, 20., "imod_primary"), 20.);
        actor.facing = 180.;
        assert_eq!(hit(&mut actor, 20., "phaser"), 20., "from behind");
        actor.facing = 0.;
        actor.flag_command("setmyarmorstatus", &words("0"));
        assert_eq!(hit(&mut actor, 20., "phaser"), 20., "lowered");
        actor.flag_command("setmyarmorstatus", &words("1"));
        assert_eq!(hit(&mut actor, 30., "phaser"), 30., "the last of it");
        assert_eq!(actor.guard.as_ref().unwrap().amount, 0.);
        assert_eq!(w.reflections.len(), 1);
    }
}
