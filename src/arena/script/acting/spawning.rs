//! Characters that come in while a level plays: what spawners produce, and the bodies that
//! stand in for the player.
use crate::arena::script::arsenal;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::Host;
use crate::arena::script::world::{Binding, Ent, World};
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use super::SPAWN_KEY;
use super::bodies::{give_body, rig_for, show_prop};

/// The player's own body, in the model the script gave them (`$player.model`), drawn while they
/// play through a scene camera: `run` while moving, else `idle`. Hidden otherwise. A level that
/// gave no model but forces the way they move (m4l1a's side-scroller) shows the stand-in, turned
/// the way they run (assumed).
pub fn tick_player_body(world: &mut World, assets: &mut Assets, show: bool, yaw: f32, velocity: Vec3) {
    let moving = velocity.truncate().length() > 20.;
    let forced = world.ents[world.player].key(crate::arena::script::world::MOVE_TYPE).map(str::to_owned);
    let yaw = if moving && forced.as_deref() == Some("3rdperson") { velocity.y.atan2(velocity.x) } else { yaw };
    let model = match world.rules.stand_in_model {
        Some(model) if world.player_model.is_empty() && forced.is_some() => model.to_owned(),
        _ => world.player_model.clone(),
    };
    if world.player_body.as_ref().is_some_and(|(_, m)| *m != model) {
        if let Some((old, _)) = world.player_body.take() {
            world.ents[old].removed = true;
        }
    }
    if !show || model.is_empty() {
        if let Some((id, _)) = &world.player_body {
            world.ents[*id].hidden = true;
        }
        return;
    }
    if world.player_body.is_none() {
        let Some(rig) = rig_for(world, assets, &model) else { return };
        let id = world.add_named(Ent { class: "playerbody".into(), solid: false, ..Default::default() });
        give_body(world, assets, id, rig, 1., Some("idle"));
        if let Some(actor) = &mut world.ents[id].actor {
            actor.ai = false;
        }
        world.player_body = Some((id, model));
    }
    let Some((id, _)) = world.player_body.clone() else { return };
    world.ents[id].hidden = false;
    world.ents[id].origin = world.ents[world.player].origin;
    world.ents[id].rotation = Quat::from_rotation_z(yaw);
    if let Some(actor) = &mut world.ents[id].actor {
        actor.facing = yaw.to_degrees();
        let clip = if moving { "run" } else { "idle" };
        if actor.body.as_ref().is_none_or(|t| t.name != clip) {
            actor.play(assets, clip, true);
        }
    }
}

/// Spawners a trigger has told to go.
pub(super) fn run_spawners(world: &mut World, assets: &mut Assets, solid: Option<&Solid>) {
    for spawner in std::mem::take(&mut world.spawn_requests) {
        if world.rules.classes.spawn_unseen.contains(&world.ents[spawner].class.as_str()) && watched(world, solid, spawner) {
            continue;
        }
        spawn_from(world, assets, spawner);
    }
}

/// Would the player see someone come out of this `func_spawnoutofsight`? Then nobody does, and
/// nothing tries again (gamex86.dll `0x1030ae0c`): a clear line from the spot to the player's
/// middle or, with `checkFOV`, the spot within their field of view and 5 degrees each side,
/// whatever stands between. A dead player sees nothing.
fn watched(world: &World, solid: Option<&Solid>, spawner: usize) -> bool {
    /// The original's own field of view, in degrees (assumed: its usual setting).
    const FOV: f32 = 80.;
    if world.player_health <= 0. {
        return false;
    }
    let spot = world.ents[spawner].origin;
    let player = world.stance(world.player) + Vec3::Z * 40.;
    if world.ents[spawner].key("checkfov").and_then(|v| v.trim().parse::<f32>().ok()).is_some_and(|v| v != 0.) {
        let (to, look) = ((spot - player).normalize_or_zero(), world.player_look.normalize_or_zero());
        return to.dot(look).clamp(-1., 1.).acos() < ((FOV + 10.) * 0.5).to_radians();
    }
    solid.is_some_and(|solid| {
        let line = solid.shot_sweep(spot, player, Vec3::ZERO);
        !line.start_solid && line.fraction >= 1.
    })
}

/// A spawner (`func_spawn`) produces what it holds: the model it was given, with the name it was
/// given, then the commands set with `setspawnkeyvalue` and its kind, as if a script had said them
/// to the new character. Gives the new entity, or nothing when the model can't be loaded.
pub fn spawn_from(world: &mut World, assets: &mut Assets, spawner: usize) -> Option<usize> {
    // Scripts name models from inside `models/` (`item/ammo_small.tik`); definitions are read by
    // their full path.
    let given = &world.ents[spawner];
    let model = given.key("modelname").or_else(|| given.key("model"))?.replace('\\', "/");
    let model = if model.to_ascii_lowercase().starts_with("models/") { model } else { format!("models/{model}") };
    let rig = rig_for(world, assets, &model);
    let pickup = arsenal::pickup_of(assets, &model);
    if rig.is_none() && pickup.is_none() {
        return None;
    }
    let origin = world.ents[spawner].origin;
    if world.ents[spawner].key("checkforspace").is_some() && !room_at(world, origin) {
        return None;
    }
    let rotation = world.ents[spawner].key("angle").and_then(|a| a.parse::<f32>().ok()).unwrap_or(0.);
    let id = world.add_named(Ent {
        name: world.ents[spawner].key("spawntargetname").map(|n| n.to_ascii_lowercase()).unwrap_or_default(),
        class: "actor".into(),
        origin,
        start_origin: origin,
        rotation: Quat::from_rotation_z(rotation.to_radians()),
        solid: true,
        triggerable: true,
        ..Default::default()
    });
    world.ents[id].keys.insert("model".into(), model.clone());
    // What comes out is the spawner's own size (gamex86.dll `0x10309584`): scripts set the size of
    // explosions and of larger aliens on their spawners.
    if let Some(scale) = world.ents[spawner].key("scale").map(str::to_owned) {
        world.ents[id].keys.insert("scale".into(), scale);
    }
    match rig {
        Some(rig) => give_body(world, assets, id, rig, 1., None),
        None => show_prop(world, id),
    }
    // An item comes as something to pick up, not to walk into.
    if let Some(pickup) = pickup {
        world.ents[id].class = "item".into();
        world.ents[id].solid = false;
        world.ents[id].pickup = Some(pickup);
    }
    // Its arrival effect (`spawneffectname`), as a script's `displayeffect` would show it.
    let effect = world.ents[spawner].key("spawneffect").map(str::to_owned);
    let commands = world.ents[spawner]
        .keys
        .iter()
        .filter_map(|(k, v)| Some((k.strip_prefix(SPAWN_KEY)?.to_owned(), v.clone())))
        .collect::<Vec<_>>();
    let mut binding = Binding { world, assets };
    for (command, value) in commands {
        let _ = binding.command(None, Some(id), &command, &[Value::Str(value)]);
    }
    if let Some(effect) = effect {
        // What beams in is there to see and to take, though its script had it made hidden: mission
        // 11's ammunition is, and nothing in the script shows it again (assumed; gamex86.dll's
        // `hide` only stops a thing being drawn, and what draws it again wasn't found).
        if binding.world.rules.clips.arriving.is_some_and(|arriving| effect.to_ascii_lowercase().starts_with(arriving)) {
            binding.world.ents[id].hidden = false;
        }
        let args = effect.split_whitespace().map(|w| Value::Str(w.to_owned())).collect::<Vec<_>>();
        let _ = binding.command(None, Some(id), "displayeffect", &args);
    }
    Some(id)
}

/// Does nobody, living and solid, stand where a character put at `spot` would? Characters are
/// taken as 32 wide and 96 tall (assumed); walls aren't tested, as mappers place the spots.
fn room_at(world: &World, spot: Vec3) -> bool {
    !world.ents.iter().enumerate().any(|(id, e)| {
        let stands = id == world.player || (e.solid && !e.hidden && e.actor.as_ref().is_some_and(|a| a.health > 0.));
        let apart = (e.origin - spot).abs();
        stands && !e.removed && apart.x < 32. && apart.y < 32. && apart.z < 96.
    })
}

/// `fakeplayer`: a character named `fakeplayer` standing where the player stands and facing the
/// way they face, for a scene to move and speak through (gamex86.dll event `0x104c3ae0`: "create
/// a fake version of the player"). It starts with its AI off; `removefakeplayer` takes it away.
/// Gives the stand-in, or nothing when no model can be loaded.
pub fn make_player_stand_in(world: &mut World, assets: &mut Assets) -> Option<usize> {
    remove_player_stand_in(world);
    let fallback = world.rules.stand_in_model;
    let model = if world.player_model.is_empty() { fallback?.to_owned() } else { world.player_model.clone() };
    let rig = rig_for(world, assets, &model).or_else(|| rig_for(world, assets, fallback?))?;
    let origin = world.ents[world.player].origin;
    let ahead = world.arsenal.forward;
    let id = world.add_named(Ent {
        name: "fakeplayer".into(),
        class: "actor".into(),
        origin,
        start_origin: origin,
        rotation: Quat::from_rotation_z(ahead.y.atan2(ahead.x)),
        solid: true,
        triggerable: true,
        ..Default::default()
    });
    world.ents[id].keys.insert("model".into(), model);
    give_body(world, assets, id, rig, 1., None);
    if let Some(actor) = &mut world.ents[id].actor {
        actor.ai = false;
    }
    Some(id)
}

/// `removefakeplayer` (gamex86.dll event `0x104c3b40`, `0x1029a1c4`): the player takes the
/// stand-in's place, facing as it did. m11l3b puts it past the bridge that is about to fall.
pub fn end_player_stand_in(world: &mut World) {
    if let Some(&id) = world.all_named("fakeplayer").first() {
        let e = &world.ents[id];
        let yaw = e.actor.as_ref().map_or(0., |a| a.facing);
        (world.player_warp, world.player_turn) = (Some(e.origin), Some((0., yaw)));
    }
    remove_player_stand_in(world);
}

fn remove_player_stand_in(world: &mut World) {
    for id in world.all_named("fakeplayer") {
        world.ents[id].removed = true;
        world.ents[id].solid = false;
        world.collision_dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::testing::*;

    #[test]
    fn nobody_comes_out_of_a_spawner_kept_out_of_sight_while_it_is_seen() {
        // A wall 40 units to the player's left, a spot behind it and one in the open.
        let solid = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.)), (vec3(-100., 40., 0.), vec3(100., 60., 200.))]);
        let (mut w, _) = world();
        w.player_health = 100.;
        w.player_look = Vec3::X;
        let player = w.player;
        w.ents[player].origin = Vec3::ZERO;
        let mut spot = |at: Vec3, fov: &str| {
            let mut e = Ent { class: "func_spawnoutofsight".into(), origin: at, ..Default::default() };
            e.keys.insert("checkfov".into(), fov.into());
            w.add_named(e)
        };
        let (hidden, open) = (spot(vec3(0., 200., 40.), "0"), spot(vec3(200., 0., 40.), "0"));
        let (behind, ahead) = (spot(vec3(-200., 0., 40.), "1"), spot(vec3(200., 100., 40.), "1"));
        assert!(!watched(&w, Some(&solid), hidden));
        assert!(watched(&w, Some(&solid), open));
        assert!(!watched(&w, Some(&solid), behind), "only the way they look counts");
        assert!(watched(&w, Some(&solid), ahead));
        w.player_health = 0.;
        assert!(!watched(&w, Some(&solid), open));
    }

    #[test]
    fn spawnnow_gives_the_spawner_s_character_with_its_name_and_commands() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        w.rigs.insert("models/char/x.tik".into(), Some(Rc::new(Rig::fixture(&[("idle", 4)]))));
        let spawner = w.add_named(Ent { name: "spawner".into(), class: "func_spawn".into(), origin: vec3(5., 6., 7.), ..Default::default() });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        let words = |list: &[&str]| list.iter().map(|s| Value::Str((*s).into())).collect::<Vec<_>>();
        assert!(matches!(binding.command(None, Some(spawner), "spawnnow", &[]), Reply::Value(Value::Null)), "nothing to spawn yet");
        binding.command(None, Some(spawner), "modelname", &words(&["char/x.tik"]));
        binding.command(None, Some(spawner), "spawntargetname", &words(&["Bug"]));
        binding.command(None, Some(spawner), "setspawnkeyvalue", &words(&["killthread", "bugDead"]));
        binding.command(None, Some(spawner), "setspawngroupid", &[Value::Float(4.)]);
        binding.command(None, Some(spawner), "scale", &[Value::Float(1.5)]);
        let Reply::Value(Value::Entity(id)) = binding.command(None, Some(spawner), "spawnnow", &[]) else { panic!("no entity") };
        assert_eq!(w.ents[id].name, "bug");
        assert_eq!(w.ents[id].origin, vec3(5., 6., 7.));
        assert_eq!(w.ents[id].key("killthread"), Some("bugDead"));
        assert_eq!(w.ents[id].key("setgroupid"), Some("4"));
        let size = |w: &World| w.ents[id].actor.as_ref().map(|a| a.scale / a.rig.scale);
        assert_eq!(size(&w), Some(1.5), "as large as its spawner");
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "scale", &[Value::Float(0.5)]);
        assert_eq!(size(&w), Some(0.5), "a size set replaces the last");
    }

    const STAND_IN: &str = "models/stand-in.tik";

    const WITH_STAND_IN: crate::games::Rules = crate::games::Rules { stand_in_model: Some(STAND_IN), ..crate::games::Rules::NONE };

    #[test]
    fn a_game_with_no_stand_in_of_its_own_makes_none() {
        let (mut w, mut assets) = world();
        w.rules = &crate::games::Rules::NONE;
        assert_eq!(make_player_stand_in(&mut w, &mut assets), None);
        // The model the script gave the player is stood in for all the same.
        w.rigs.insert(STAND_IN.into(), Some(Rc::new(Rig::fixture(&[("idle", 4)]))));
        w.player_model = STAND_IN.into();
        assert!(make_player_stand_in(&mut w, &mut assets).is_some());
    }

    #[test]
    fn nobody_can_hurt_the_player_while_a_stand_in_plays_their_part() {
        let (mut w, mut assets) = world();
        w.rules = &WITH_STAND_IN;
        w.rigs.insert(STAND_IN.into(), Some(Rc::new(Rig::fixture(&[("idle", 4)]))));
        w.player_health = 100.;
        let (player, foe) = (w.player, w.add_named(Ent { name: "foe".into(), ..Default::default() }));
        make_player_stand_in(&mut w, &mut assets).expect("a stand-in");
        w.hurt_at(player, 10., Some(foe), "bullet", None);
        assert_eq!(w.player_health, 100.);
        w.hurt_at(player, 10., None, "crush", None);
        assert_eq!(w.player_health, 90., "what the level itself does still counts");
        end_player_stand_in(&mut w);
        w.hurt_at(player, 10., Some(foe), "bullet", None);
        assert_eq!(w.player_health, 80.);
    }

    #[test]
    fn the_player_takes_the_place_of_the_stand_in_as_it_goes() {
        let (mut w, mut assets) = world();
        w.rules = &WITH_STAND_IN;
        w.rigs.insert(STAND_IN.into(), Some(Rc::new(Rig::fixture(&[("idle", 4)]))));
        let id = make_player_stand_in(&mut w, &mut assets).expect("a stand-in");
        assert_eq!(w.player_warp, None, "making one moves nobody");
        w.ents[id].origin = vec3(-232., 4712., -1016.);
        w.ents[id].actor.as_mut().unwrap().facing = -90.;
        end_player_stand_in(&mut w);
        assert_eq!(w.player_warp.take(), Some(vec3(-232., 4712., -1016.)));
        let (pitch, yaw) = w.player_turn.take().unwrap();
        assert_eq!((pitch, yaw), (0., -90.));
        end_player_stand_in(&mut w);
        assert_eq!(w.player_warp, None, "none there: nobody moves");
    }

    #[test]
    fn what_a_spawner_beams_in_is_seen_though_made_hidden() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        w.rigs.insert("models/char/x.tik".into(), Some(Rc::new(Rig::fixture(&[("idle", 4)]))));
        let spawner = w.add_named(Ent { name: "spawner".into(), class: "func_spawn".into(), ..Default::default() });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        let words = |list: &[&str]| list.iter().map(|s| Value::Str((*s).into())).collect::<Vec<_>>();
        binding.command(None, Some(spawner), "modelname", &words(&["char/x.tik"]));
        binding.command(None, Some(spawner), "setspawnkeyvalue", &words(&["hide", "1"]));
        let Reply::Value(Value::Entity(plain)) = binding.command(None, Some(spawner), "spawnnow", &[]) else { panic!("no entity") };
        binding.command(None, Some(spawner), "spawneffectname", &words(&["TransportIn", "Federation"]));
        let Reply::Value(Value::Entity(beamed)) = binding.command(None, Some(spawner), "spawnnow", &[]) else { panic!("no entity") };
        assert!(w.ents[plain].hidden, "its script shows it when it likes");
        assert!(!w.ents[beamed].hidden);
    }

    #[test]
    fn a_spawner_told_to_check_for_space_waits_for_its_spot_to_clear() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        w.rigs.insert("models/char/x.tik".into(), Some(Rc::new(Rig::fixture(&[("idle", 4)]))));
        let spawner = w.add_named(Ent { name: "spawner".into(), class: "func_spawn".into(), origin: vec3(500., 600., 7.), ..Default::default() });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(spawner), "modelname", &[Value::Str("char/x.tik".into())]);
        binding.command(None, Some(spawner), "checkforspace", &[]);
        let Reply::Value(Value::Entity(first)) = binding.command(None, Some(spawner), "spawnnow", &[]) else { panic!("the spot is clear") };
        assert!(matches!(binding.command(None, Some(spawner), "spawnnow", &[]), Reply::Value(Value::Null)), "the first stands there");
        w.ents[first].origin.x += 64.;
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        assert!(matches!(binding.command(None, Some(spawner), "spawnnow", &[]), Reply::Value(Value::Entity(_))));
    }
}
