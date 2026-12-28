//! The commands level scripts give: what each does to the world. A file for each kind of thing
//! commands act on, each answering `None` for a command that isn't one of its own. A command to an
//! entity is asked of the handlers that stand alone (arsenal, talk, acting) first, then the files.

mod camera;
mod characters;
mod damage;
mod entities;
mod groups;
mod level;
mod movement;
mod player;
mod sound;
mod triggers;
mod values;

use super::lang::Value;
// The moved tests name it from where they stood.
#[cfg(test)]
use super::vehicle;
use super::vm::{Host, Reply, Wake};
use super::world::World;
use crate::assets::Assets;

/// Commands that belong to later phases. Scripts expect them to succeed.
const LATER: &[&str] = &[
    // Actors: Phase 6.
    "follow_actor", "attack", "aggressive", "immortal",
    "followpath",
    "setactorflag", "archetype",
    "immobilize", "health", "gethealth", "pushable",
    "fuzzyengine", "maxdist", "enablepain", "disablepain",
    // Player, weapons, objectives and menus: Phase 7.
    "setobjectiveshow", "setobjectivecomplete", "setobjectivefailed", "missionobjective", "loadobjectives",
    "give", "use", "ammo", "viewmode", "playerdeaththread", "sendclientcommand",
    "allowmusicducking", "dontsaveorientation", "spawneffectname",
    "surface", "rendereffects",
    "entity_fade_dist", "contents", "pushable", "model",
    "flags", "farplane", "farplane_color", "weather", "wind_direction", "wind_intensity", "playerviewangles", "physicsvar", "useentity", "watercolor", "dialog", "stopdialog", "alias",
    "precache", "cache", "force_music", "setplayerusable",
];

/// `world` for the length of one script step, with the game data at hand.
pub struct Binding<'a> {
    pub world: &'a mut World,
    pub assets: &'a mut Assets,
}

impl Host for Binding<'_> {
    fn named(&mut self, name: &str) -> Value {
        self.world.lookup(name).map_or(Value::Null, Value::Entity)
    }
    fn waiting(&self, wake: &Wake) -> bool {
        match wake {
            Wake::Entity(id) => self.world.busy(*id),
            Wake::Dialog(id) => self.world.ents.get(*id).is_some_and(|e| e.speaking_until > self.world.time),
            Wake::Condition(what) if what == "dialog" => {
                self.world.ents.iter().any(|e| e.speaking_until > self.world.time)
            }
            Wake::Condition(what) if what == "player" => self.world.time <= 0.,
            _ => false,
        }
    }
    fn take_threads(&mut self) -> Vec<(String, Option<usize>)> {
        self.world.take_threads()
    }
    fn missing_target(&mut self, _name: &str) {
        self.world.missing_targets += 1;
    }
    fn command(&mut self, current: Option<usize>, target: Option<usize>, name: &str, args: &[Value]) -> Reply {
        if let Some(id) = target {
            // Several entities can share a name, and a command to the name is to all of them:
            // scripts stage whole groups of props this way. What only makes sense once, or asks
            // a question, stays with the first.
            let reply = self.method(current, id, name, args);
            let once = name.starts_with("get") || name.starts_with("is") || matches!(name, "playsound" | "loopsound" | "stoploopsound" | "playdialog" | "simpleplaydialog" | "stopdialog" | "waitforanimation");
            if !once && !self.world.ents[id].name.is_empty() {
                let group = self.world.all_named(&self.world.ents[id].name.clone());
                for other in group.into_iter().filter(|o| *o != id) {
                    let _ = self.method(current, other, name, args);
                }
            }
            return reply;
        }
        self.global(current, name, args)
    }
}

impl Binding<'_> {
    /// A command to no entity.
    fn global(&mut self, current: Option<usize>, name: &str, args: &[Value]) -> Reply {
        values::global(self, name, args)
            .or_else(|| triggers::global(self, current, name, args))
            .or_else(|| camera::global(self, name, args))
            .or_else(|| player::global(self, name, args))
            .or_else(|| sound::global(self, name, args))
            .or_else(|| level::global(self, name, args))
            .or_else(|| entities::global(self, name, args))
            .or_else(|| characters::global(self, name, args))
            .unwrap_or_else(|| self.other(name))
    }
    fn other(&mut self, name: &str) -> Reply {
        let bucket = if LATER.contains(&name) { &mut self.world.deferred } else { &mut self.world.unknown };
        *bucket.entry(name.to_owned()).or_default() += 1;
        Reply::Value(Value::Float(0.))
    }
    /// A command to the entity `id`.
    fn method(&mut self, current: Option<usize>, id: usize, name: &str, args: &[Value]) -> Reply {
        let done = Reply::Value(Value::Float(0.));
        if id >= self.world.ents.len() {
            return done;
        }
        if let Some(reply) = super::arsenal::player_command(self, id, name, args) {
            return reply;
        }
        if super::talk::command(self.world, id, name, args) {
            return done;
        }
        if let Some(reply) = super::acting::command(self, id, name, args) {
            return reply;
        }
        if let Some(reply) = values::entity(self, id, name, args)
            .or_else(|| triggers::entity(self, id, name, args))
            .or_else(|| camera::entity(self, id, name, args))
            .or_else(|| player::entity(self, id, name, args))
            .or_else(|| sound::entity(self, id, name, args))
            .or_else(|| level::entity(self, id, name, args))
            .or_else(|| entities::entity(self, id, name, args))
            .or_else(|| damage::entity(self, id, name, args))
            .or_else(|| movement::entity(self, id, name, args))
            .or_else(|| characters::entity(self, id, name, args))
            .or_else(|| groups::entity(self, current, id, name, args))
        {
            return reply;
        }
        let world = &mut *self.world;
        match name {
            "ondamage" | "ontrigger2" | "onblock" | "mass" | "dmg" | "destructible"
            | "triggerondeath" | "setmovetype" | "fade" | "duration" | "magnitude"
            | "visiondistance" | "blink"
            | "farplane_cull" => {
                *world.deferred.entry(name.to_owned()).or_default() += 1;
                done
            }
            // Nothing to do. Distance fog is on wherever a far plane is set (levels only ever turn
            // it on), nothing in the game reads the strict path flag, and characters here already
            // take any drop on their way (gamex86.dll refuses more than 33 units, 1,000 with
            // `allowfall`: `0x101172dc`).
            "farplane_fog" | "strictlyfollowpath" | "allowfall" => done,
            // Only characters answer it in the original; the player, which scripts also tell, doesn't.
            "turntowardsentity" => done,
            _ => self.other(name),
        }
    }
}
