//! Harm: what hurts a character or a thing and what follows, and what a shot can find.
use super::{BODY_CENTER, CUSTOM_THREAD};
use crate::arena::actors::Actor;
use crate::arena::script::world::{Ent, World};
use crate::arena::script::{arsenal, brain, fx};
use crate::collision::World as Solid;
use macroquad::prelude::*;

/// Kept with a script object's keys: its `ondamage` has run since it was given.
pub(in crate::arena::script) const WENT_OFF: &str = "went_off";

/// `allowattackfromotherscriptobjects ( 0 )`: other script objects and their explosions don't harm it
/// (gamex86.dll `0x102e5055`).
pub(in crate::arena::script) const NO_SCRIPT_HARM: &str = "no_script_harm";

impl Ent {
    /// Whether a shot finds it although it isn't drawn. `hide` only stops a thing being drawn
    /// (gamex86.dll `0x101f1d00`); scripts say `notsolid` as well when it should be out of the way.
    /// The welds of mission 5's gas vents are hidden until the phaser has been over them. Hidden
    /// characters are left out of this: not all of those scripts hide were checked.
    pub(in crate::arena::script) fn takes_shots_unseen(&self) -> bool {
        self.solid && self.actor.is_none() && self.bound_bone.is_none() && !self.on_damage.is_empty()
    }
    /// A living character scripts made `notsolid`: shots and swings go through them. The command
    /// clears the entity's solid type (gamex86.dll `0x101f1c00`); that shots go by it is assumed, as
    /// they are traced in the game's own program. The scripts count on it: m11l3b's serpent is made
    /// solid only while up, and m6-exterior's saboteurs, never quite dead, drift away without it.
    pub(in crate::arena::script) fn lets_shots_by(&self) -> bool {
        !self.solid && self.actor.as_ref().is_some_and(|a| a.rig.is_actor() && a.health > 0.)
    }
    pub(in crate::arena::script) fn damage_bounds(&self, world: &World) -> Option<(Vec3, Vec3)> {
        world.damage_bounds_of(self)
    }
}

impl World {
    /// Harm from a weapon or a blow, and what follows from it.
    pub fn hurt(&mut self, target: usize, amount: f32, from: Option<usize>) {
        self.hurt_at(target, amount, from, "", None);
    }

    /// Harm to a character as its `damagemodifier`s leave it: each one that matches who did it, or
    /// what with, multiplies it in turn.
    fn modified(&self, actor: &Actor, amount: f32, from: Option<usize>, means: &str) -> f32 {
        let by = from.and_then(|id| self.ents.get(id));
        let by_actor = by.and_then(|e| e.actor.as_ref());
        actor.modifiers.iter().fold(amount, |left, m| {
            let matches = match m.kind.as_str() {
                "damagetype" => means.eq_ignore_ascii_case(&m.value),
                "actortype" => by_actor.is_some_and(|a| a.actor_type == m.value),
                "targetname" => by.is_some_and(|e| e.name.eq_ignore_ascii_case(&m.value)),
                "name" => by_actor.is_some_and(|a| a.type_name == m.value),
                "tikiname" => by_actor.is_some_and(|a| a.rig.path.eq_ignore_ascii_case(&m.value)),
                "group" => by.and_then(|e| e.key("setgroupid")).is_some_and(|g| g == m.value),
                _ => false,
            };
            if !matches {
                left
            } else if m.chance < 1. && macroquad::rand::gen_range(0f32, 1.) > m.chance {
                0.
            } else {
                left * m.multiplier
            }
        })
    }

    /// What a hit that did harm throws out, for whatever has a `bloodmodel`: most kinds of hit
    /// every time, some no more than twice a second, some never; larger for the hardier
    /// (gamex86.dll `0x102f29a4` and `0x102f2134`). Facing the attacker rather than back along the
    /// shot, and the middle of the body for a blast, are assumed, as is leaving out the splashes
    /// on walls.
    fn bleed(&mut self, target: usize, amount: f32, health: f32, from: Option<usize>, means: &str, point: Option<Vec3>) {
        let Some(rule) = self.rules.bleeding else { return };
        let Some(effect) = self.ents[target].key("bloodmodel").filter(|m| !m.is_empty()).map(str::to_owned) else { return };
        let is = |list: &[&str]| list.iter().any(|m| m.eq_ignore_ascii_case(means));
        let lucky = rule.lucky.is_some_and(|(kind, chance)| means.eq_ignore_ascii_case(kind) && macroquad::rand::gen_range(0f32, 1.) <= chance);
        if amount <= 0. || is(rule.never) || (is(rule.at_times) && !lucky && self.time < self.ents[target].bleeds_after) {
            return;
        }
        self.ents[target].bleeds_after = self.time + rule.wait;
        let size = (rule.size)(health);
        let middle = self.ents[target].origin + if self.ents[target].is_script_object() { Vec3::ZERO } else { BODY_CENTER };
        let at = point.unwrap_or(middle);
        let toward = from.and_then(|f| self.ents.get(f)).map_or(Vec3::Z, |f| (f.origin + BODY_CENTER - at).normalize_or_zero());
        self.spurts.push((fx::model_path(&effect), at, toward, size));
    }

    /// With what it was and where it landed, which pain reactions depend on.
    pub fn hurt_at(&mut self, target: usize, amount: f32, from: Option<usize>, means: &str, point: Option<Vec3>) {
        if target == self.player {
            if self.arsenal.no_damage || self.mission_failed {
                return;
            }
            // While a stand-in plays their part the player isn't solid (gamex86.dll `0x10299db4`), so nothing
            // aimed or thrown finds them; m11l1a ends in a battle round the place they stand.
            if from.is_some_and(|by| by != target) && !self.all_named("fakeplayer").is_empty() {
                return;
            }
            // Armour doesn't soften a fall, and the skill level doesn't change it (assumed).
            let through = if means == "falling" { amount } else { self.arsenal.absorb(amount * self.player_damage_scale.unwrap_or(1.)) };
            self.damage_taken += amount;
            if amount > 0. {
                self.make_noise(self.ents[target].origin, Some(target));
            }
            self.player_health = (self.player_health - through).max(0.);
            // ARENAVM_TRACE_HURT: print each harm to the player, what it was and who did it.
            if std::env::var_os("ARENAVM_TRACE_HURT").is_some() {
                let who = from.and_then(|id| self.ents.get(id).map(|e| format!("#{id} {} ({}) at {:.0}", e.name, e.class, e.origin)));
                println!("hurt {:7.2} {amount:.1} ({through:.1} through) by {means:?} from {} health {:.0}", self.time, who.unwrap_or_else(|| "nothing".into()), self.player_health);
            }
            self.arsenal.flash = 0.35;
            return;
        }
        // ARENAVM_TRACE_HURT=all: harm to everyone else too.
        if std::env::var_os("ARENAVM_TRACE_HURT").is_some_and(|v| v == "all") {
            let who = from.and_then(|id| self.ents.get(id).map(|e| format!("#{id} {} ({})", e.name, e.class)));
            let e = &self.ents[target];
            println!("harm {:7.2} #{target} {} ({}) {amount:.1} by {means:?} from {}", self.time, e.name, e.class, who.unwrap_or_else(|| "nothing".into()));
        }
        // Only the means it requires reach it (gamex86.dll event `0x103e6420`; that the check
        // comes before `ondamage` is assumed).
        if self.ents[target].no_damage {
            return;
        }
        let required = &self.ents[target].required_means;
        if !required.is_empty() && !required.iter().any(|m| m.eq_ignore_ascii_case(means)) {
            return;
        }
        let scripted = from.and_then(|id| self.ents.get(id)).is_some_and(|e| e.class == "effect" || e.is_script_object());
        if scripted && self.ents[target].key(NO_SCRIPT_HARM).is_some() {
            return;
        }
        if self.ents[target].key(crate::arena::script::stage::STRUCK).is_some() {
            self.stage.struck.push((target, amount));
            return;
        }
        let thread = self.ents[target].on_damage.clone();
        if !thread.is_empty() && self.ents[target].is_script_object() {
            // What has gone off isn't set off again by an explosion a script placed, or its own
            // would set it off for ever (m1l1b's plasma conduit). How the original stops that
            // wasn't found, so this rule is assumed.
            if scripted && self.ents[target].key(WENT_OFF).is_some() {
                return;
            }
            self.ents[target].keys.insert(WENT_OFF.into(), "1".into());
        }
        self.start_thread(&thread, Some(target));
        if self.ents[target].actor.is_some() {
            let damaged = self.ents[target].key(&format!("{CUSTOM_THREAD}damaged")).map(str::to_owned).unwrap_or_default();
            self.start_thread(&damaged, Some(target));
        }
        let by_player = from == Some(self.player);
        let script_object = self.ents[target].is_script_object();
        let Some(mut actor) = self.ents[target].actor.take() else {
            self.bleed(target, amount, 0., from, means, point);
            crate::arena::script::fighters::harm(self, target, amount, from, means);
            if self.hurt_fixture(target, amount, from) {
                return;
            }
            if script_object {
                // Its scripts read what is left with `gethealth`, and change or remove it. That
                // the engine never removes it at no health is assumed.
                let e = &mut self.ents[target];
                if let Some(left) = e.durability.as_mut().filter(|_| e.handles_damage) {
                    *left -= amount;
                }
                return;
            }
            if self.shrugs_off(target, amount) {
                return;
            }
            if let Some(left) = &mut self.ents[target].durability {
                *left -= amount;
                if *left <= 0. {
                    self.collision_dirty = true;
                    if self.ents[target].triggers_on_death() {
                        // A trigger set off by being destroyed, as cracks in a wall are by shots.
                        self.fire(target);
                    } else if self.ents[target].breaks_when_fired(self.rules.classes) || self.ents[target].explosive.is_some() {
                        self.ents[target].activator = from;
                        self.fire(target);
                    } else {
                        let thread = self.ents[target].thread.clone();
                        self.start_thread(&thread, Some(target));
                    }
                    self.ents[target].removed = !self.is_flying_off(target);
                }
            }
            return;
        };
        let was_alive = actor.health > 0.;
        let asked = amount;
        let mut amount = self.modified(&actor, amount, from, means);
        if let Some(armour) = self.rules.adaptive.filter(|a| (a.wears)(&actor)) {
            amount = (armour.through)(self, &actor, target, amount, from, means, point);
        }
        if let Some(guard) = self.rules.guard {
            amount = guard(self, &mut actor, target, amount, from, means, point);
        }
        self.bleed(target, amount, actor.max_health, from, means, point);
        if !actor.invulnerable {
            actor.health -= amount;
            if actor.immortal && was_alive {
                actor.health = actor.health.max(1.);
            }
        }
        // A stray shot from the player or its own side never turns a friend against them (assumed,
        // from the friends' own `damagemodifier`s; the DLL's enemy manager isn't read yet).
        let sided = |kind: &str| matches!(kind, "friend" | "teammate");
        let own_side = sided(&actor.actor_type) && from.is_some_and(|f| f == self.player || self.ents[f].actor.as_ref().is_some_and(|a| sided(&a.actor_type)));
        let spot = point.map(|p| self.ents[target].rotation.inverse() * (p - self.ents[target].origin));
        let bone = spot.and_then(|spot| actor.nearest_bone(spot));
        if let Some(brain) = &mut actor.brain {
            // It knows it was attacked even when that did nothing, but shows no pain (assumed).
            if amount > 0. || asked <= 0. {
                let roll = || macroquad::rand::gen_range(0f32, 1.);
                brain.pain.take(amount, means, self.time, (roll(), roll()));
            }
            brain.attacked = true;
            brain.hurt_by_player |= by_player;
            brain.hurt_bone = bone.unwrap_or_default();
            brain.hurt_means = means.to_ascii_lowercase();
            brain.threshold.take(amount, self.time);
            if brain.enemy.is_none() && !own_side {
                brain.enemy = from;
            }
        }
        let died = actor.health <= 0. && was_alive;
        if died {
            actor.brain = None;
            actor.walk = None;
            actor.turn = None;
            actor.torso = None;
            actor.ai = false;
            self.ents[target].solid = false;
            let clip = actor.rig.clips.keys().find(|c| c.starts_with("death")).cloned();
            self.deaths.push((target, clip));
        }
        self.ents[target].actor = Some(actor);
        if was_alive && amount > 0. {
            self.make_noise(self.ents[target].origin, Some(target));
        }
        if died {
            self.slain(target, means);
            self.died(target);
        }
    }

    /// For checks: the point to aim at on the nearest live enemy, or on the nearest thing a script
    /// waits to see damaged (a target), within `reach` of `eye` and with a clear line from it.
    pub fn aim_point(&self, solid: Option<&Solid>, eye: Vec3, reach: f32) -> Option<Vec3> {
        self.in_sight(solid, eye, reach, |_, _| true).map(|(_, at)| at)
    }

    /// For drives: the nearest live enemy within `reach` with a clear line from `eye`, but for `spared` ones.
    pub fn foe_in_sight(&self, solid: Option<&Solid>, eye: Vec3, reach: f32, spared: &[usize]) -> Option<usize> {
        let foe = |id: usize, e: &Ent| e.solid && !spared.contains(&id) && (e.actor.as_ref().is_some_and(|a| a.ai) || super::super::fighters::against_player(self, id));
        self.in_sight(solid, eye, reach, foe).map(|(id, _)| id)
    }

    fn in_sight(&self, solid: Option<&Solid>, eye: Vec3, reach: f32, wanted: impl Fn(usize, &Ent) -> bool) -> Option<(usize, Vec3)> {
        let mut found = self
            .ents
            .iter()
            .enumerate()
            .filter(|(id, e)| !e.removed && !e.hidden && wanted(*id, e))
            .filter_map(|(id, e)| match &e.actor {
                Some(a) if a.actor_type == "enemy" && a.health > 0. && !a.invulnerable => Some((id, e.origin + Vec3::Z * 48.)),
                None if super::super::fighters::against_player(self, id) => super::super::figures::target(e).map(|(min, max)| (id, (min + max) * 0.5)),
                None if !e.on_damage.is_empty() || e.triggers_on_death() => self.damage_bounds_of(e).map(|(min, max)| (id, (min + max) * 0.5)),
                _ => None,
            })
            .filter(|(_, p)| p.distance(eye) < reach)
            .collect::<Vec<_>>();
        found.sort_by(|a, b| a.1.distance_squared(eye).total_cmp(&b.1.distance_squared(eye)));
        found
            .into_iter()
            .find_map(|(id, chest)| {
                // One firing over cover shows only his head.
                let head = match super::super::figures::target(&self.ents[id]) {
                    Some((_, max)) if self.ents[id].actor.is_none() => Some(chest.with_z(max.z - 6.)),
                    _ => self.ents[id].actor.is_some().then_some(chest + Vec3::Z * 20.),
                };
                // And one as large as a house has its chest elsewhere.
                let body = self.ents[id].actor.as_ref().and_then(|a| a.drawn_bounds()).map(|(lo, hi)| self.ents[id].origin + self.ents[id].rotation * ((lo + hi) * 0.5));
                let clear = |p: &Vec3| arsenal::trace(self, solid, eye, (*p - eye).normalize_or_zero(), reach, self.player).1 == Some(id);
                [Some(chest), head, body].into_iter().flatten().find(clear).map(|at| (id, at))
            })
    }

    /// For drives: the point to aim at on the entity named `name` (a script's `targetname`, without
    /// the `$`): the middle of the posed model drawn for it, or else the centre of the box a shot
    /// can hit, of its placed model, of its brush model or of its volume. When several share the name, the first one shown is taken.
    pub fn aim_centre(&self, name: &str) -> Option<(Vec3, &'static str)> {
        let name = name.trim_start_matches('$');
        let named = || self.ents.iter().filter(|e| !e.removed && e.name.eq_ignore_ascii_case(name));
        let e = named().find(|e| !e.hidden).or_else(|| named().next())?;
        let hidden = if e.hidden { " (hidden)" } else { "" };
        let found = |how: &'static str, shown: &'static str| if shown.is_empty() { how } else { "hidden" };
        if let Some(actor) = &e.actor {
            // A model (a character, or a prop such as a power coupling) is aimed at the middle of
            // what is drawn; one not drawn yet at a character's chest.
            return Some(match actor.drawn_bounds() {
                Some((lo, hi)) => (e.origin + e.rotation * ((lo + hi) * 0.5), found("drawn model", hidden)),
                None => (e.origin + Vec3::Z * 48., found("chest", hidden)),
            });
        }
        let shift = e.origin - e.start_origin;
        if let Some((min, max)) = self.damage_bounds_of(e) {
            return Some(((min + max) * 0.5, found("damage box", hidden)));
        }
        // A placed model is solid in a box round what it draws (see the props' colliders).
        if let Some((min, max)) = e.collider.as_ref().and_then(|c| c.extent()).filter(|_| e.model.is_none()) {
            return Some(((min + max) * 0.5 + shift, found("model box", hidden)));
        }
        if let Some((a, b)) = e.model.and_then(|m| self.model_bounds.get(m)) {
            return Some(((*a + *b) * 0.5 + shift, found("brush model", hidden)));
        }
        if let Some((min, max)) = e.volume {
            return Some(((min + max) * 0.5, found("volume", hidden)));
        }
        Some((e.origin, found("origin", hidden)))
    }

    /// Where someone stands, as those after them see it. A thing that can be shot at (a trigger set
    /// off by harm) counts as someone whose chest is at its middle, for shots go to the chest.
    pub fn stance(&self, id: usize) -> Vec3 {
        let e = &self.ents[id];
        if id == self.player || e.actor.is_some() {
            return e.origin;
        }
        let middle = self.damage_bounds_of(e).map_or(e.origin, |(lo, hi)| (lo + hi) * 0.5);
        middle - brain::HEIGHT
    }

    /// The box a shot can hit on something that breaks or reacts.
    pub fn damage_bounds_of(&self, e: &Ent) -> Option<(Vec3, Vec3)> {
        if let Some(body) = crate::arena::script::figures::target(e) {
            return Some(body);
        }
        if e.fixture.is_some() {
            return e.fixture_hull();
        }
        if e.durability.is_none() && e.on_damage.is_empty() {
            return None;
        }
        let shift = e.origin - e.start_origin;
        // A placed model that is solid is hit where it stops the player, or a shot that meets
        // its solid box would never reach the smaller one round its origin.
        let solid = e.collider.as_ref().filter(|_| e.solid).and_then(|c| c.extent());
        match (e.model.and_then(|m| self.model_bounds.get(m)), solid) {
            (Some((min, max)), _) => Some((*min + shift, *max + shift)),
            (None, Some((min, max))) => Some((min + shift, max + shift)),
            (None, None) => Some((e.origin - Vec3::splat(24.), e.origin + Vec3::splat(24.))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::testing::*;

    #[test]
    fn a_thing_that_requires_a_means_of_harm_ignores_the_rest() {
        let (mut world, _assets) = world();
        let panel = world.add_named(Ent { name: "panel".into(), class: "script_object".into(), durability: Some(10.), on_damage: "hurt".into(), required_means: vec!["phaser".into(), "vaporize".into()], ..Default::default() });
        world.hurt_at(panel, 4., Some(0), "plasma", None);
        assert_eq!(world.ents[panel].durability, Some(10.), "another weapon does nothing");
        assert!(world.start_threads.is_empty(), "not even its ondamage");
        world.hurt_at(panel, 4., Some(0), "Phaser", None);
        assert_eq!(world.start_threads.len(), 1);
    }

    #[test]
    fn a_script_object_loses_health_only_when_told_to_and_stays_at_none() {
        let (mut world, mut assets) = world();
        let part = world.add_named(Ent { name: "part".into(), class: "script_model".into(), on_damage: "hit".into(), ..Default::default() });
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let _ = binding.command(None, Some(part), "health", &[Value::Float(10.)]);
        world.hurt_at(part, 4., Some(0), "phaser", None);
        assert_eq!(world.ents[part].durability, Some(10.), "only its ondamage runs");
        assert_eq!(world.start_threads.len(), 1);
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let _ = binding.command(None, Some(part), "handlesdamage", &[Value::Float(1.)]);
        world.hurt_at(part, 14., Some(0), "phaser", None);
        assert!(!world.ents[part].removed, "its scripts decide what becomes of it");
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        assert!(matches!(binding.command(None, Some(part), "gethealth", &[]), Reply::Value(Value::Float(h)) if h == -4.));
    }

    #[test]
    fn nodamage_stops_harm_to_a_thing_and_takes_a_script_objects_damage_thread() {
        let (mut world, mut assets) = world();
        let crate_ = world.add_named(Ent { name: "crate".into(), class: "func_breakable".into(), durability: Some(10.), ..Default::default() });
        let slave = world.add_named(Ent { name: "slave".into(), class: "script_object".into(), on_damage: "hit".into(), on_touch: "touched".into(), ..Default::default() });
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let _ = binding.command(None, Some(crate_), "nodamage", &[]);
        let _ = binding.command(None, Some(slave), "nodamage", &[]);
        let _ = binding.command(None, Some(slave), "notouch", &[]);
        world.hurt_at(crate_, 5., Some(0), "phaser", None);
        assert_eq!(world.ents[crate_].durability, Some(10.));
        assert!(world.ents[slave].on_damage.is_empty() && world.ents[slave].on_touch.is_empty());
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let _ = binding.command(None, Some(crate_), "takedamage", &[]);
        world.hurt_at(crate_, 5., Some(0), "phaser", None);
        assert_eq!(world.ents[crate_].durability, Some(5.));
    }

    #[test]
    fn a_scripted_explosion_sets_a_thing_off_once_and_a_shot_every_time() {
        let (mut world, mut assets) = world();
        let blast = world.add_named(Ent { class: "effect".into(), ..Default::default() });
        let conduit = world.add_named(Ent { name: "conduit".into(), class: "script_model".into(), ..Default::default() });
        let give = |world: &mut World, assets: &mut Assets, name: &str, v: Value| {
            let _ = Binding { world, assets }.command(None, Some(conduit), name, &[v]);
        };
        give(&mut world, &mut assets, "ondamage", Value::Str("destroy".into()));
        let mut set_off = |world: &mut World, by: usize| {
            world.hurt_at(conduit, 5., Some(by), "explosion", None);
            std::mem::take(&mut world.start_threads).len()
        };
        assert_eq!(set_off(&mut world, blast), 1);
        assert_eq!(set_off(&mut world, blast), 0, "its own explosion would go on for ever");
        let player = world.player;
        assert_eq!(set_off(&mut world, player), 1);
        give(&mut world, &mut assets, "ondamage", Value::Str("again".into()));
        assert_eq!(set_off(&mut world, blast), 1, "a new thread has yet to run");
        give(&mut world, &mut assets, "ondamage", Value::Str("again".into()));
        give(&mut world, &mut assets, "allowattackfromotherscriptobjects", Value::Float(0.));
        assert_eq!(set_off(&mut world, blast), 0);
        assert_eq!(set_off(&mut world, player), 1);
    }

    #[test]
    fn scripts_put_up_a_health_bar_and_wear_it_down() {
        let (mut world, mut assets) = world();
        let mut rig = Rig::fixture(&[("idle", 4)]);
        rig.server = vec![("name".into(), vec!["Base".into()]), ("name".into(), vec!["Chang".into()])];
        let mut actor = Actor::new(Rc::new(rig), 1.);
        actor.actor_type = "enemy".into();
        actor.ai = true;
        let id = world.add_named(Ent { name: "chang".into(), actor: Some(Box::new(actor)), ..Default::default() });
        let far = world.add_named(Ent { name: "node".into(), origin: vec3(0., 64., 0.), ..Default::default() });
        let number = |v: f32| Value::Float(v);
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let _ = binding.command(None, Some(id), "health", &[number(200.)]);
        let _ = binding.command(None, Some(id), "maxhealth", &[number(200.)]);
        let _ = binding.command(None, Some(id), "maxbosshealth", &[number(200.)]);
        let _ = binding.command(None, Some(id), "updatebosshealth", &[number(1.)]);
        assert_eq!(binding.world.boss(), None, "an enemy with nobody to fight");
        let _ = binding.command(None, Some(id), "updatebosshealth", &[number(1.), number(1.)]);
        let _ = binding.command(None, Some(id), "addhealth", &[number(-50.)]);
        assert_eq!(binding.world.boss(), Some(("Chang".into(), 1.)), "at its most already, nothing changes");
        let _ = binding.command(None, Some(id), "maxhealth", &[number(201.)]);
        let _ = binding.command(None, Some(id), "addhealth", &[number(-50.)]);
        assert_eq!(binding.world.boss(), Some(("Chang".into(), 0.75)));
        let mut within = |d: f32| matches!(binding.command(None, Some(id), "iswithindistanceof", &[Value::Entity(far), number(d)]), Reply::Value(Value::Float(v)) if v == 1.);
        assert!(within(65.) && !within(64.));
        let _ = binding.command(None, Some(id), "updatebosshealth", &[number(0.)]);
        assert_eq!(binding.world.boss(), None);
    }

    #[test]
    fn an_unseen_gauge_holds_health_and_fills_the_bar() {
        let (mut world, mut assets) = world();
        let mut rig = Rig::fixture(&[("idle", 1)]);
        rig.classname = "actor".into();
        rig.drawn.clear();
        rig.skeleton.bones.clear();
        rig.skeleton.surfaces.clear();
        let words = |w: &[&str]| w.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        rig.server = vec![
            ("name".into(), words(&["Gauge"])),
            ("updatebosshealth".into(), Vec::new()),
            ("health".into(), words(&["1000"])),
            ("maxhealth".into(), words(&["1001"])),
            ("maxbosshealth".into(), words(&["1000"])),
        ];
        let id = world.add_named(Ent { name: "gauge".into(), solid: true, ..Default::default() });
        give_body(&mut world, &mut assets, id, Rc::new(rig), 1., None);
        assert!(!world.ents[id].solid);
        assert_eq!(world.boss(), Some(("Gauge".into(), 1.)));
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let _ = binding.command(None, Some(id), "addhealth", &[Value::Float(-75.)]);
        assert!(matches!(binding.command(None, Some(id), "gethealth", &[]), Reply::Value(Value::Float(h)) if h == 925.));
        let _ = binding.command(None, Some(id), "ai_off", &[]);
        assert_eq!(binding.world.boss(), None);
    }

    #[test]
    fn one_stray_shot_is_forgiven_and_eight_turn_a_teammate_on_the_player() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n entrycommands\n {\n setvartime ( \"hit\" )\n }\n states\n {\n MAIN : default\n }\n}\nstate MAIN\n{\n states\n {\n STRUCK : ATTACKED_BY_PLAYER\n }\n}\nstate STRUCK\n{\n states\n {\n UPGRADE : CHECK_VAR_TIME_DIFFERENCE ( \"hit\" , .75 )\n MAIN : default\n }\n}\nstate UPGRADE\n{\n entrycommands\n {\n gotonextstage\n setvartime ( \"hit\" )\n }\n states\n {\n TURN : STAGE ( 8 )\n MAIN : default\n }\n}\nstate TURN\n{\n entrycommands\n {\n attackplayer\n failmission 1\n }\n}\n";
        for (shots, turned) in [(1, false), (8, true)] {
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(machine));
            let player = w.player;
            run(&mut w, &mut assets, Some(&open), 1.);
            for _ in 0..10 {
                if w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().stage < shots {
                    w.hurt_at(id, 1., Some(player), "phaser", None);
                }
                run(&mut w, &mut assets, Some(&open), 1.);
            }
            let enemy = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy;
            assert_eq!(enemy == Some(player), turned, "after {shots}");
            assert_eq!(w.fails_at.is_some(), turned);
            let feet = w.ents[player].origin;
            w.tick(2., feet, false);
            assert_eq!(w.mission_failed, turned);
        }
    }

    #[test]
    fn enough_harm_kills_and_an_immortal_shrugs_it_off() {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("death1", 4)], "enemy", Some(MACHINE));
        w.ents[id].keys.insert("killthread".into(), "after".into());
        w.hurt(id, 30., Some(0));
        let actor = w.ents[id].actor.as_ref().unwrap();
        assert_eq!(actor.health, 70.);
        assert!(actor.brain.as_ref().unwrap().pain.shown, "it felt that");
        w.hurt(id, 100., Some(0));
        assert!(w.ents[id].actor.as_ref().unwrap().brain.is_none(), "no more thinking");
        assert!(!w.ents[id].solid);
        assert_eq!(w.take_threads(), [("after".to_owned(), Some(id))]);
        run(&mut w, &mut assets, None, 0.1);
        assert_eq!(w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "death1");

        let other = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(MACHINE));
        w.ents[other].actor.as_mut().unwrap().invulnerable = true;
        w.hurt(other, 1000., Some(id));
        assert_eq!(w.ents[other].actor.as_ref().unwrap().health, 100.);
        w.ents[other].actor.as_mut().unwrap().invulnerable = false;
        w.ents[other].actor.as_mut().unwrap().immortal = true;
        w.hurt(other, 30., Some(id));
        assert_eq!(w.ents[other].actor.as_ref().unwrap().health, 70., "the immortal are hurt");
        w.hurt(other, 1000., Some(id));
        assert_eq!(w.ents[other].actor.as_ref().unwrap().health, 1., "but don't die");
    }

    #[test]
    fn harm_to_the_player_is_counted_and_stops_at_zero() {
        let (mut w, _) = world();
        w.hurt(0, 30., None);
        assert_eq!(w.player_health, 70.);
        w.hurt(0, 300., None);
        assert_eq!(w.player_health, 0.);
        assert_eq!(w.damage_taken, 330.);
    }

    #[test]
    fn the_skill_level_scales_harm_to_the_player_but_not_falls() {
        let (mut w, _) = world();
        let mut gameplay = crate::arena::gameplay::Gameplay::default();
        gameplay.add("OBJECT SkillLevel-PlayerDamage SkillLevel\n{\n float Easy 0.5\n float Normal 1\n float Hard 3\n}\n");
        w.gameplay = Rc::new(gameplay);
        w.set_skill(0.);
        w.hurt(0, 20., None);
        assert_eq!(w.player_health, 90.);
        w.set_skill(2.);
        w.hurt(0, 10., None);
        assert_eq!(w.player_health, 60.);
        w.hurt_at(0, 10., None, "falling", None);
        assert_eq!(w.player_health, 50.);
    }

    #[test]
    fn harm_is_modified_by_who_did_it_and_friends_never_turn_on_the_player() {
        let (mut w, mut assets) = world();
        let calm = "state START\n{\n states\n {\n }\n}\n";
        let friend = cast(&mut w, &mut assets, &[("idle", 4)], "friend", Some(calm));
        let foe = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(calm));
        let player = w.player;
        let words = |line: &str| line.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        for (id, line) in [(friend, "targetname player 0"), (friend, "actortype enemy 0.5"), (friend, "damagetype phaser 2 1 50"), (foe, "actortype friend 0")] {
            w.ents[id].actor.as_mut().unwrap().flag_command("damagemodifier", &words(line));
        }
        let health = |w: &World, id: usize| w.ents[id].actor.as_ref().unwrap().health;
        let enemy = |w: &World, id: usize| w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy;
        w.hurt_at(friend, 20., Some(player), "bullet", None);
        assert_eq!((health(&w, friend), enemy(&w, friend)), (100., None));
        assert!(w.ents[friend].actor.as_ref().unwrap().brain.as_ref().unwrap().hurt_by_player, "it still knows");
        w.hurt_at(friend, 20., Some(foe), "phaser", None);
        assert_eq!((health(&w, friend), enemy(&w, friend)), (80., Some(foe)), "halved and doubled");
        w.hurt_at(foe, 20., Some(friend), "bullet", None);
        assert_eq!(health(&w, foe), 100.);
        w.hurt_at(foe, 20., Some(player), "bullet", None);
        assert_eq!(health(&w, foe), 80.);
        w.ents[foe].actor.as_mut().unwrap().flag_command("damagemodifier", &words("damagetype bullet 1 0 50"));
        w.hurt_at(foe, 20., Some(player), "bullet", None);
        assert_eq!(health(&w, foe), 80., "never, at no chance");
    }

    /// Falling draws none, bullets one in half a second.
    const BLEEDS: crate::games::Bleeding = crate::games::Bleeding { never: &["falling"], at_times: &["bullet"], lucky: None, wait: 0.5, size: |_| 1. };

    #[test]
    fn a_hit_draws_a_spurt_as_its_kind_allows() {
        let (mut w, mut assets) = world();
        w.rules = &crate::games::Rules { bleeding: Some(&BLEEDS), ..crate::games::Rules::NONE };
        let id = cast(&mut w, &mut assets, &[("idle", 10)], "", None);
        (w.ents[id].actor.as_mut().unwrap().health, w.ents[id].actor.as_mut().unwrap().max_health) = (200., 200.);
        w.hurt_at(id, 1., Some(0), "phaser", Some(Vec3::ONE));
        assert!(w.spurts.is_empty(), "nothing to bleed");
        w.ents[id].keys.insert("bloodmodel".into(), "fx/spurt.tik".into());
        for means in ["bullet", "bullet", "phaser", "phaser", "falling"] {
            w.hurt_at(id, 1., Some(0), means, Some(Vec3::ONE));
        }
        assert_eq!(w.spurts.len(), 3);
        assert_eq!((w.spurts[0].0.as_str(), w.spurts[0].1, w.spurts[0].3), ("models/fx/spurt.tik", Vec3::ONE, 1.));
        w.time += 0.6;
        w.hurt_at(id, 1., Some(0), "bullet", None);
        assert_eq!(w.spurts.len(), 4);
        w.rules = &crate::games::Rules::NONE;
        w.hurt_at(id, 1., Some(0), "phaser", None);
        assert_eq!(w.spurts.len(), 4, "a game with no rule for blood draws none");
    }
}
