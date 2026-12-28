//! What the tests of characters share: a world with a player, and characters in it.
pub(super) use super::carrying::SERVER_FRAME;
pub(super) use super::commands::walk_to;
pub(super) use super::{command, give_body, tick, Weapon};
pub(super) use crate::arena::actors::fsm::{expand, StateMap};
pub(super) use crate::arena::actors::rig::Rig;
pub(super) use crate::arena::actors::Walk;
pub(super) use std::collections::VecDeque;
pub(super) use crate::arena::script::lang::Value;
pub(super) use crate::arena::script::vm::{Host, Reply};
pub(super) use crate::arena::script::world::{Binding, Ent, World};
pub(super) use crate::assets::Assets;
pub(super) use crate::arena::actors;
pub(super) use crate::collision::World as Solid;
pub(super) use macroquad::prelude::*;
pub(super) use std::rc::Rc;

pub(super) fn world() -> (World, Assets) {
    let mut world = World::default();
    world.player_health = 100.;
    world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
    (world, Assets::fixture())
}

pub(super) fn cast(world: &mut World, assets: &mut Assets, clips: &[(&str, usize)], actor_type: &str, map: Option<&str>) -> usize {
    let id = world.add_named(Ent { name: "who".into(), class: "actor".into(), solid: true, ..Default::default() });
    let rig = Rc::new(Rig::fixture(clips));
    give_body(world, assets, id, rig, 1., None);
    let actor = world.ents[id].actor.as_mut().unwrap();
    actor.actor_type = actor_type.to_owned();
    if let Some(text) = map {
        let mut none = |_: &str| None;
        world.library.insert("test.st", StateMap::parse(&expand(text, &mut none, 0)));
        let actor = world.ents[id].actor.as_mut().unwrap();
        actor.statemap = "test.st".into();
        actor.ai = true;
        actor.brain = Some(Box::new(crate::arena::script::brain::Brain::new()));
    }
    id
}

pub(super) fn run(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, seconds: f32) {
    for _ in 0..(seconds * 20.) as usize {
        world.time += 0.05;
        tick(world, assets, solid, Vec3::ZERO, 0.05);
    }
}

pub(super) const MACHINE: &str = "state START\n{\n states\n {\n FIGHT : HAVE_ENEMY\n WAIT : default\n }\n}\nstate WAIT\n{\n states\n {\n FIGHT : HAVE_ENEMY\n }\n}\nstate FIGHT\n{\n states\n {\n WAIT : !HAVE_ENEMY\n }\n}\n";

pub(super) fn master_state(world: &World, id: usize) -> String {
    let brain = world.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap();
    let layer = brain.master.as_ref().unwrap();
    layer.map.states[layer.state].name.clone()
}
