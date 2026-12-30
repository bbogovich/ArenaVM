//! The map's own teleporters: a volume, and the entity it takes a body to. One that is switched off
//! takes nobody. Where the destination's origin is the body's and not its feet, and it says which
//! way the body then faces, is the game's to say (`Classes::teleport_origin`).
use super::script::world::World;
use macroquad::prelude::{vec3, Vec3};
use std::collections::BTreeMap;

type Keys = BTreeMap<String, String>;

pub struct Teleport {
    /// The volume's own inline model, by which the entity is known.
    model: usize,
    min: Vec3,
    max: Vec3,
    to: Vec3,
    /// The way its destination faces, in degrees.
    yaw: f32,
}

/// Where a teleporter puts the player's feet, and the way they then look, if it turns them.
pub type Arrival = (Vec3, Option<f32>);

impl Teleport {
    /// The one an entity is; none without a destination in the map.
    pub fn read(entities: &[Keys], e: &Keys, model: usize, (min, max): (Vec3, Vec3)) -> Option<Self> {
        let target = e.get("target")?;
        let to = entities.iter().find(|d| d.get("targetname") == Some(target))?;
        let yaw = to.get("angle").and_then(|a| a.trim().parse().ok());
        let yaw = yaw.or_else(|| to.get("angles").and_then(|a| crate::bsp::vector(a)).map(|a| a.y)).unwrap_or(0.);
        Some(Self { model, min, max, to: crate::bsp::vector(to.get("origin")?)?, yaw })
    }
    fn holds(&self, at: Vec3) -> bool {
        at.cmpge(self.min).all() && at.cmple(self.max).all()
    }
}

/// Where the teleporter the player stands in takes them, if they stand in one that is on.
pub fn taken(all: &[Teleport], world: &World, feet: Vec3) -> Option<Arrival> {
    let on = |t: &Teleport| world.ents.iter().find(|e| e.model == Some(t.model)).is_none_or(|e| e.triggerable && !e.removed);
    let through = all.iter().find(|t| t.holds(feet + Vec3::Z * 28.) && on(t))?;
    Some(match world.rules.classes.teleport_origin {
        Some(above) => (through.to + vec3(0., 0., 1. - above), Some(through.yaw)),
        None => (through.to + Vec3::Z, None),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bsp::Bsp, games::{Classes, Rules}};

    static CLASSES: Classes = Classes { teleport_origin: Some(24.), ..Classes::NONE };
    static BY_ORIGIN: Rules = Rules { classes: &CLASSES, ..Rules::NONE };

    fn keys(all: &[(&str, &str)]) -> Keys {
        all.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    /// TC-2 (R-EF-009.C1): a teleporter takes the player while it is on, and faces them as its
    /// destination does only where the game's destinations are places for a body.
    #[test]
    fn a_teleporter_takes_the_player_only_while_it_is_on() {
        let gate = keys(&[("classname", "trigger_teleport"), ("model", "*1"), ("target", "far")]);
        let entities = vec![gate.clone(), keys(&[("classname", "info_notnull"), ("targetname", "far"), ("origin", "9 8 100"), ("angle", "90")])];
        let bounds = (vec3(-20., -20., 0.), vec3(20., 20., 60.));
        let all = [Teleport::read(&entities, &gate, 1, bounds).unwrap()];
        for (rules, arrival) in [(&Rules::NONE, (vec3(9., 8., 101.), None)), (&BY_ORIGIN, (vec3(9., 8., 77.), Some(90.)))] {
            let mut world = World::new_by(&Bsp { entities: entities.clone(), ..Bsp::two_boxes() }, rules);
            assert_eq!(taken(&all, &world, Vec3::ZERO), Some(arrival));
            assert_eq!(taken(&all, &world, vec3(50., 0., 0.)), None);
            let id = world.ents.iter().position(|e| e.class == "trigger_teleport").unwrap();
            world.ents[id].triggerable = false;
            assert_eq!(taken(&all, &world, Vec3::ZERO), None);
        }
        let lost = keys(&[("classname", "trigger_teleport"), ("model", "*1"), ("target", "nowhere")]);
        assert!(Teleport::read(&entities, &lost, 1, bounds).is_none());
    }
}
