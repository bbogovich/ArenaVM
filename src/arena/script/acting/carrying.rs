//! What a character holds or wears on its bones: its weapon, what that weapon does, and models
//! attached to it.
use crate::arena::actors::Actor;
use crate::arena::actors::rig::Rig;
use crate::arena::actors;
use crate::arena::script::world::{Ent, Event, World, sound_path};
use crate::arena::script::{brain, fx};
use crate::assets::Assets;
use macroquad::prelude::*;
use std::rc::Rc;
use super::bodies::{give_body, rig_for, spawned};

/// What a carried weapon does, from its own definition.
#[derive(Default)]
pub struct Weapon {
    pub name: String,
    pub path: String,
    pub damage: f32,
    pub range: f32,
    pub sound: String,
    pub projectile: String,
    /// The gameplay database's name for it, which names how it is held (`Hold<archetype>`).
    pub archetype: String,
    /// Bullets in each shot (a shotgun's pellets).
    pub bullets: u32,
    /// It is swung, not shot (`firetype melee`).
    pub melee: bool,
    /// How long its own firing clip runs: it can't fire again until that ends.
    pub refire: f32,
    /// Held, it fires on every server frame (`loopfire`, and `every shoot` in its firing clip):
    /// the phasers and the tetryon guns.
    pub stream: bool,
    pub hold: brain::Hold,
}

/// The weapon an actor has in hand: one of those given to it, by the name it answers to.
pub fn weapon_info(world: &mut World, assets: &mut Assets, actor: &Actor) -> Option<Rc<Weapon>> {
    let wanted = actor.weapon.clone();
    if wanted.is_empty() || wanted == "none" {
        return None;
    }
    for path in &actor.weapons {
        let key = path.replace('\\', "/").to_ascii_lowercase();
        let key = if key.starts_with("models/") { key } else { format!("models/{key}") };
        let gameplay = world.gameplay.clone();
        let found = world
            .weapons
            .entry(key.clone())
            .or_insert_with(|| {
                read_weapon(assets, &key).map(|mut w| {
                    w.hold = brain::Hold::read(&gameplay, &w);
                    Rc::new(w)
                })
            })
            .clone();
        if let Some(weapon) = found {
            if weapon.name == wanted {
                return Some(weapon);
            }
        }
    }
    None
}

/// The game's server runs 20 frames a second.
pub(super) const SERVER_FRAME: f32 = 0.05;

fn read_weapon(assets: &mut Assets, path: &str) -> Option<Weapon> {
    let text = crate::arena::models::expand(assets, path).ok()?;
    let found = crate::arena::actors::rig::sections(&text);
    let mut weapon = brain::default_weapon();
    weapon.path = path.to_owned();
    let mut ranged = false;
    for (command, args) in &found.server {
        match (command.as_str(), args.as_slice()) {
            ("name", [name, ..]) => weapon.name = name.to_ascii_lowercase(),
            ("archetype", [name, ..]) => weapon.archetype = name.trim_matches('"').to_owned(),
            // For choosing a weapon; a bullet goes by its mode's own range, below.
            ("maxrange", [range, ..]) if !ranged => weapon.range = range.parse().unwrap_or(weapon.range),
            ("modeset", [mode, key, value, ..]) if mode.eq_ignore_ascii_case("mode1") => {
                match key.to_ascii_lowercase().as_str() {
                    "bulletdamage" => weapon.damage = value.parse().unwrap_or(weapon.damage),
                    "bulletrange" => {
                        weapon.range = value.parse().unwrap_or(weapon.range);
                        ranged = true;
                    }
                    "projectile" => weapon.projectile = value.replace('\\', "/").to_ascii_lowercase(),
                    "bulletcount" => weapon.bullets = value.parse().unwrap_or(1),
                    "firetype" => weapon.melee = value.eq_ignore_ascii_case("melee"),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    // Its sound comes with its firing clip.
    let sound = found
        .clips
        .iter()
        .filter(|(name, _)| name.contains("fire"))
        .flat_map(|(_, clip)| &clip.events)
        .find(|e| e.command == "sound" && e.args.first().is_some_and(|a| a.contains('/')));
    if let Some(event) = sound {
        weapon.sound = sound_path(&event.args[0]);
    }
    // The clip that lets go its shot (`shoot`) runs before the weapon can fire again.
    let shooting = found.clips.iter().find(|(_, clip)| clip.events.iter().any(|e| e.command == "shoot")).map(|(name, _)| name.clone());
    if let (Some(name), Ok(Some(rig))) = (shooting, Rig::load(assets, path)) {
        weapon.refire = rig.clip(assets, &name).map_or(0., |a| a.duration());
    }
    let every = found.clips.iter().any(|(_, clip)| clip.events.iter().any(|e| e.command == "shoot" && e.when == actors::rig::When::Every));
    let looped = found.server.iter().any(|(command, args)| command == "modeset" && matches!(args.as_slice(), [mode, key, ..] if mode.eq_ignore_ascii_case("mode1") && key.eq_ignore_ascii_case("loopfire")));
    if every && looped {
        weapon.stream = true;
        weapon.refire = SERVER_FRAME;
    }
    (!weapon.name.is_empty()).then_some(weapon)
}

/// The weapon a character holds rides on its hand, and changes when it does.
#[allow(clippy::too_many_arguments)]
pub(super) fn carry_weapon(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, origin: Vec3, rotation: Quat, hidden: bool, draw: bool) {
    if actor.carried_name != actor.weapon {
        if let Some(old) = actor.carried.take() {
            world.ents[old].removed = true;
        }
        actor.carried_name = actor.weapon.clone();
        if let Some(weapon) = weapon_info(world, assets, actor) {
            if let Some(rig) = rig_for(world, assets, &weapon.path) {
                let held = world.add_named(Ent { class: "weapon".into(), solid: false, ..Default::default() });
                give_body(world, assets, held, rig, 1., None);
                if let Some(body) = &mut world.ents[held].actor {
                    // Held still as its resting clip starts: the clip may be a firing one, and the
                    // model has no pose without one (all its parts end up at the hand).
                    body.play(assets, "idle", true);
                    body.hold_still();
                    body.skin(None, 0., true);
                }
                actor.carried = Some(held);
            }
        }
    }
    let Some(held) = actor.carried else { return };
    let bone = actor.clips.hand.and_then(|hand| actor.bone(hand));
    // It fades as its holder does (a transporter beam), and is gone when the holder is.
    let alpha = world.ents[id].alpha;
    let e = &mut world.ents[held];
    e.hidden = hidden || !draw;
    e.alpha = alpha;
    if let Some(bone) = bone {
        e.origin = origin + rotation * bone.translation;
        e.rotation = rotation * bone.rotation;
    }
}

/// What an attached model is among the entities.
pub const ATTACHED: &str = "attached";

/// Every model attached to a character stands at its bone, shows and fades with the character, and
/// plays the clip it was last told to.
pub(super) fn carry_attached(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, hidden: bool) {
    let (origin, rotation, alpha) = (world.ents[id].origin, world.ents[id].rotation, world.ents[id].alpha);
    let mut list = std::mem::take(&mut actor.attached);
    for a in &mut list {
        let shown = a.ent.filter(|e| world.ents[*e].class == ATTACHED && !world.ents[*e].removed);
        let ent = shown.unwrap_or_else(|| {
            let model = fx::model_path(&a.model);
            let ent = world.add_named(Ent { class: ATTACHED.into(), solid: false, origin, start_origin: origin, hidden: true, ..Default::default() });
            world.ents[ent].keys.insert("model".into(), model);
            world.ents[ent].keys.insert("scale".into(), a.scale.to_string());
            spawned(world, assets, ent);
            a.playing.clear();
            ent
        });
        a.ent = Some(ent);
        if a.playing != a.clip {
            let looping = a.clip.starts_with("idle");
            if let Some(body) = &mut world.ents[ent].actor {
                body.play(assets, &a.clip, looping);
                a.playing.clone_from(&a.clip);
            } else if !world.new_props.contains(&ent) {
                world.events.push(Event::VertexClip(ent, a.clip.clone(), looping));
                a.playing.clone_from(&a.clip);
            }
        }
        let bone = actor.bone(&a.bone);
        let e = &mut world.ents[ent];
        e.hidden = hidden || bone.is_none();
        e.alpha = alpha;
        if let Some(bone) = bone {
            let turn = Quat::from_rotation_z(a.turn.y.to_radians()) * Quat::from_rotation_y(a.turn.x.to_radians()) * Quat::from_rotation_x(a.turn.z.to_radians());
            e.origin = origin + rotation * (bone.translation + bone.rotation * a.offset);
            e.rotation = rotation * bone.rotation * turn;
        }
    }
    actor.attached = list;
}

/// Attached models nothing holds any more go: taken off, or their character has gone or changed
/// its body.
pub(super) fn drop_loose(world: &mut World) {
    let held: std::collections::BTreeSet<usize> = world.ents.iter().filter_map(|e| e.actor.as_ref()).flat_map(|a| a.attached.iter().filter_map(|a| a.ent)).collect();
    for (id, e) in world.ents.iter_mut().enumerate() {
        if e.class == ATTACHED && !held.contains(&id) {
            e.removed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::testing::*;

    #[test]
    fn a_model_fixed_to_a_bone_follows_it_until_it_is_taken_off() {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 10)], "", None);
        let bone = w.ents[id].actor.as_ref().unwrap().rig.skeleton.bones[0].name.clone();
        let words = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let tell = |w: &mut World, name: &str, args: &[&str]| assert!(w.ents[id].actor.as_mut().unwrap().flag_command(name, &words(args)));
        tell(&mut w, "attachmodel", &["char/shield.tik", &bone, "1", "None", "0", "-1", "0", "-1", "0", "0 0 5", "0 90 0"]);
        run(&mut w, &mut assets, None, 0.05);
        let shield = w.ents.iter().position(|e| e.class == ATTACHED).expect("made");
        w.new_props.clear();
        tell(&mut w, "attachanim", &["expand", &bone]);
        w.ents[id].origin = vec3(70., 0., 0.);
        run(&mut w, &mut assets, None, 0.1);
        let at = w.ents[shield].origin - w.ents[id].origin;
        assert!((at - w.ents[id].actor.as_ref().unwrap().bone(&bone).unwrap().translation).length() - 5. < 0.1, "{at}");
        assert!(w.events.iter().any(|e| matches!(e, Event::VertexClip(e, clip, false) if *e == shield && clip == "expand")));
        tell(&mut w, "removeattachedmodel", &[&bone]);
        run(&mut w, &mut assets, None, 0.05);
        assert!(w.ents[shield].removed);
    }

    #[test]
    fn a_held_weapon_fades_with_its_holder_and_goes_with_it() {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "", None);
        let held = w.add_named(Ent { name: "gun".into(), class: "weapon".into(), ..Default::default() });
        w.ents[id].actor.as_mut().unwrap().carried = Some(held);
        w.ents[id].alpha = Some(0.4);
        run(&mut w, &mut assets, None, 0.1);
        assert_eq!(w.ents[held].alpha, Some(0.4));
        w.ents[id].alpha = Some(0.);
        run(&mut w, &mut assets, None, 0.1);
        assert!(w.fades().iter().all(|(_, a)| *a > 0.), "nothing at no opacity is drawn");
        w.ents[id].removed = true;
        run(&mut w, &mut assets, None, 0.1);
        assert!(w.ents[held].removed);
    }
}
