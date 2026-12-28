//! What the events of a character's clips ask for as they play: sounds, blows, shots and young.
use super::CUSTOM_THREAD;
use crate::arena::actors::Actor;
use crate::arena::actors::rig::ClipEvent;
use crate::arena::actors;
use crate::arena::script::world::{Ent, World};
use crate::arena::script::{arsenal, brain, fx, quake};
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use super::bodies::{give_body, rig_for};
use super::speaking::say;

/// A clip's `loopsound` stops once the clip that started it is left or has ended.
pub(super) fn end_clip_loop(world: &mut World, id: usize, actor: &mut Actor) {
    let Some((clip, path)) = &actor.clip_loop else { return };
    let playing = actor.body.as_ref().is_some_and(|t| t.name == *clip && (t.looping || !t.done()));
    if playing {
        return;
    }
    if world.clip_loops.get(&id) == Some(path) {
        world.clip_loops.remove(&id);
    }
    actor.clip_loop = None;
}

/// What a clip's event asks for, at the moment it goes off.
pub(super) fn apply_event(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, solid: Option<&Solid>, event: &ClipEvent) {
    let first = event.args.first().map(String::as_str).unwrap_or("");
    let number = |i: usize| event.args.get(i).and_then(|a| a.trim_end_matches(',').parse::<f32>().ok());
    match event.command.as_str() {
        "playdialog" => say(world, assets, id, Some(actor), first),
        "sound" => {
            let origin = world.ents[id].origin;
            fx::sound_event(world, &actor.rig.aliases, event, origin);
        }
        // A clip's loop keeps going at the entity for as long as the clip does (`tick_all`
        // ends it): the tricorder's scan hums while its `fire_idle` is held.
        "loopsound" => {
            if let (Some(path), Some(clip)) = (fx::event_sound(&actor.rig.aliases, event), actor.body.as_ref().map(|t| t.name.clone())) {
                world.clip_loops.insert(id, path.clone());
                actor.clip_loop = Some((clip, path));
            }
        }
        "shoot" => arsenal::shoot(world, assets, solid, event.args.first().map(String::as_str)),
        // The hands: `raise` says when the weapon can fire.
        "ready" if world.arsenal.view_ent == Some(id) => world.arsenal.ready_at = world.arsenal.ready_at.min(world.time),
        "changemode" if world.arsenal.view_ent == Some(id) => arsenal::change_view_mode(world),
        // The hands' zoom: the sniper rifle's alternate fire steps through its stages.
        "setzoomstage" if world.arsenal.view_ent == Some(id) => {
            world.arsenal.step_zoom(event.args.iter().filter_map(|a| a.parse::<f32>().ok()).collect());
        }
        "endzoom" if world.arsenal.view_ent == Some(id) => world.arsenal.end_zoom(),
        // One clip handing on to the next as it ends; one handing on to itself loops.
        "anim" => match actor.body.as_mut() {
            Some(track) if track.name.eq_ignore_ascii_case(first) => track.repeat(),
            _ => {
                actor.play(assets, first, false);
            }
        },
        "fire" => {
            let target = actor.brain.as_ref().and_then(|b| b.enemy);
            brain::fire(world, assets, solid, id, actor, target, None);
        }
        "proj" => throw(world, assets, id, actor, &event.args),
        "melee" => {
            // `melee damage tag kind "width length height" knockback …` (gamex86.dll `0x100bef5c`):
            // from the tag, the way the tag points (the queen bug's mouth stoops to her prey), or from
            // the middle of the body, the way it faces, without one; and that far ahead. It goes
            // only for the enemy (assumed). A hit runs the character's `meleehit` thread.
            if let Some(target) = actor.brain.as_ref().and_then(|b| b.enemy).filter(|t| !world.ents[*t].removed) {
                let e = &world.ents[id];
                let ahead = e.rotation * Vec3::X;
                // `origin` is between the feet, where the floor would stop it: that's the middle too.
                let tag = event.args.get(1).filter(|t| !t.eq_ignore_ascii_case("origin")).and_then(|t| actor.bone(t));
                let from = e.origin + tag.map_or(Vec3::Z * 48., |b| e.rotation * b.translation);
                let ahead = tag.map_or(ahead, |b| ahead_of(e.rotation * b.rotation, ahead));
                let size = event.args.get(3).map(|v| v.split_whitespace().filter_map(|n| n.parse::<f32>().ok()).collect::<Vec<_>>());
                let (width, length, height) = match size.as_deref() {
                    Some([w, l, h]) => (*w, *l, *h),
                    _ => (16., 112., 64.),
                };
                let feet = world.stance(target);
                let body = (feet + brain::TARGET_BOX.0, feet + brain::TARGET_BOX.1);
                let room = arsenal::swing_room(solid, from, ahead, length);
                if std::env::var_os("ARENAVM_TRACE_SWING").is_some() {
                    println!("swing {:7.2} #{id} {} {:?} from {from:.0} ahead {ahead:.2} room {room:.0} body {:.0} target {feet:.0}", world.time, world.ents[id].name, event.args, world.ents[id].origin);
                }
                if arsenal::swing_meets(from, ahead, room, width, height, body).is_some() {
                    // The kind is what the damage modifiers go by.
                    let kind = event.args.get(2).map(String::as_str).unwrap_or("");
                    world.hurt_at(target, number(0).unwrap_or(5.), Some(id), kind, None);
                    let thread = world.ents[id].key(&format!("{CUSTOM_THREAD}meleehit")).map(str::to_owned).unwrap_or_default();
                    world.start_thread(&thread, Some(id));
                }
            }
        }
        // `movementmode "anim"`: the clip's own travel moves the body, until it says "normal". A
        // clip going round says both as it starts again, and keeps moving.
        "movementmode" => {
            let round = event.when == actors::rig::When::Last && actor.body.as_ref().is_some_and(|t| t.looping);
            if first.eq_ignore_ascii_case("anim") {
                // Not from a clip that has just been left for another.
                if actor.body.as_ref().is_some_and(|t| t.events.iter().any(|e| e.command == event.command && e.when == event.when && e.args == event.args)) {
                    actor.drift = Some(actors::Drift::Clip);
                }
            } else if !round {
                actor.drift = None;
            }
        }
        "morph" => actor.morph(first, number(1).map(|v| v / 100.)),
        "unmorph" => actor.unmorph(first),
        // Harm to everyone near, the same all the way out: the big aliens' stomp and gore
        // (gamex86.dll `0x100c1ee4`). It goes out from the creature, whatever tag it names; what it
        // throws them isn't done.
        "radiusattack" => {
            let word = |i: usize| event.args.get(i).map_or("", |w| w.trim_matches('"'));
            world.harms.push(quake::Harm {
                at: world.middle_of(id),
                by: Some(id),
                damage: number(2).unwrap_or(0.),
                radius: number(3).unwrap_or(0.),
                means: word(1).to_ascii_lowercase(),
                flat: number(5).is_some_and(|c| c != 0.),
            });
        }
        // Harm to its enemy wherever they are, and an effect on them (`0x100c29e4`).
        "damageenemy" => {
            if let Some(target) = actor.brain.as_ref().and_then(|b| b.enemy).filter(|t| !world.ents[*t].removed) {
                if let Some(effect) = event.args.get(1) {
                    world.bursts.push((fx::model_path(effect.trim_matches('"')), world.middle_of(target)));
                }
                world.hurt_at(target, number(0).unwrap_or(0.), Some(id), "crush", None);
            }
        }
        "spawnactor" => hatch(world, assets, solid, id, actor, &event.args),
        "useactorweapon" => actor.weapon = first.to_ascii_lowercase(),
        "giveactorweapon" => actor.weapons.push(first.to_owned()),
        "attachmodel" | "removeattachedmodel" | "attachanim" => {
            actor.flag_command(&event.command, &event.args);
        }
        // Said to the entity as a script would, once its body is back in the world (`tick_all`).
        command if said_to_itself(command) => {
            world.clip_commands.push((id, event.command.clone(), event.args.clone()));
        }
        _ => {
            fx::clip_event(world, assets, solid, id, actor, event);
        }
    }
}

/// The way a tag points, or `body`, the way its body faces, if it points nowhere.
fn ahead_of(turned: Quat, body: Vec3) -> Vec3 {
    (turned * Vec3::X).try_normalize().unwrap_or(body)
}

/// What a clip can tell its own entity that a script could have said as well.
pub(super) fn said_to_itself(command: &str) -> bool {
    const SAID: &[&str] = &[
        "hide", "show", "remove", "solid", "notsolid", "nodamage", "takedamage", "immortal", "alpha", "fadein", "fadeout", "fade", "displayeffect",
        "setactorflag", "flags", "gotostage", "removeactorweapon",
    ];
    SAID.contains(&command)
}

/// `spawnactor model tag how_many attack width height offset [force add_height]`: a creature gives
/// birth, as mission 5's bugs do (gamex86.dll `0x100e9084`, `0x100eab48`). The young come out
/// `offset` ahead of the tag, unless something is in the way there, and with `attack` go for the
/// player. With no offset the game sets them in a ring of 250 round their parent; no definition
/// asks for that and it isn't done.
fn hatch(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &Actor, args: &[String]) {
    let [model, tag, ..] = args else { return };
    let number = |i: usize| args.get(i).and_then(|a| a.parse::<f32>().ok()).unwrap_or(0.);
    let model = fx::model_path(model.trim_matches('"'));
    let Some(rig) = rig_for(world, assets, &model) else { return };
    let frame = fx::tag_frame(world, id, Some(actor), tag.trim_matches('"'));
    let origin = frame.at + frame.axes * Vec3::X * number(6) + Vec3::Z * number(8);
    let half = vec3(number(4), number(4), number(5) * 0.5);
    let middle = origin + Vec3::Z * half.z;
    if number(7) == 0. && solid.is_some_and(|s| s.sweep(middle, middle, half).start_solid) {
        return;
    }
    let name = format!("{}_spawned", world.ents[id].name);
    for _ in 0..number(2).max(1.) as usize {
        let new = world.add_named(Ent {
            name: name.clone(),
            class: "actor".into(),
            origin,
            start_origin: origin,
            rotation: world.ents[id].rotation,
            solid: true,
            triggerable: true,
            ..Default::default()
        });
        world.ents[new].keys.insert("model".into(), model.clone());
        give_body(world, assets, new, rig.clone(), 1., None);
        if number(3) != 0. {
            world.clip_commands.push((new, "attackplayer".into(), Vec::new()));
        }
    }
}

/// The way to throw from `from` so as to land on `to`, and how fast: `speed` is how fast it
/// crosses the ground, and the usual gravity brings it down (gamex86.dll `0x100c06f0`).
fn lob(from: Vec3, to: Vec3, speed: f32) -> (Vec3, f32) {
    let d = to - from;
    let time = (d.truncate().length() / speed).max(0.05);
    let velocity = vec3(d.x / time, d.y / time, d.z / time + 0.5 * 800. * time);
    (velocity.normalize_or_zero(), velocity.length())
}

/// A clip's `proj tag projectile tags arc speed offset lead spread`: a creature's own projectile,
/// from its body at its enemy (gamex86.dll `0x100c06f0`). Lurkers spit so, and the large aliens'
/// guns fire so. With no enemy nothing is fired. `tags` above 1 numbers the tag, and the one
/// nearest the enemy is used; `offset` turns the shot aside, in degrees.
fn throw(world: &mut World, assets: &mut Assets, id: usize, actor: &Actor, args: &[String]) {
    let [tag, path, ..] = args else { return };
    let number = |i: usize| args.get(i).and_then(|a| a.trim_end_matches(',').parse::<f32>().ok()).unwrap_or(0.);
    let Some(target) = actor.brain.as_ref().and_then(|b| b.enemy).filter(|t| !world.ents[*t].removed) else { return };
    let e = &world.ents[id];
    let (origin, rotation) = (e.origin, e.rotation);
    let mut to = world.middle_of(target);
    let at = |name: &str| actor.bone(name).map(|b| origin + rotation * b.translation);
    let from = match number(2) as usize {
        0 | 1 => at(tag),
        tags => (1..=tags).filter_map(|n| at(&format!("{tag}{n}"))).min_by(|a, b| a.distance(to).total_cmp(&b.distance(to))),
    };
    let from = from.unwrap_or_else(|| world.middle_of(id));
    let mut speed = Some(number(4)).filter(|s| *s > 0.);
    // Where the player will be when it gets there; how others move isn't kept, so they aren't led.
    if number(6) != 0. && target == world.player {
        to += world.player_velocity * (origin.distance(to) / speed.unwrap_or(1.).max(1.)).min(1.);
    }
    let spread = number(7);
    if spread > 0. {
        let stray = || macroquad::rand::gen_range(-spread, spread);
        to += vec3(stray(), stray(), stray());
    }
    let mut ahead = (to - from).normalize_or_zero();
    if number(3) != 0. {
        let (way, fast) = lob(from, to, speed.unwrap_or(500.));
        (ahead, speed) = (way, Some(fast));
    }
    let ahead = Quat::from_rotation_z(number(5).to_radians()) * ahead;
    if ahead != Vec3::ZERO {
        arsenal::launch_at(world, assets, path, from, ahead, id, speed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::testing::*;

    #[test]
    fn a_script_sends_a_projectile_straight_at_its_target() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        w.rounds.insert("models/projectile/bolt.tik".into(), Some(super::super::arsenal::Round { speed: 500., ..Default::default() }));
        let turret = w.add_named(Ent { name: "turret".into(), class: "script_model".into(), origin: vec3(0., 0., 100.), ..Default::default() });
        let _mark = w.add_named(Ent { name: "mark".into(), class: "script_origin".into(), origin: vec3(300., 400., 100.), ..Default::default() });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        let words = |target: &str| [Value::Str("models/projectile/bolt.tik".into()), Value::Str(target.into()), Value::Float(70.)];
        binding.command(None, Some(turret), "projectileattackentity", &words("$nobody"));
        binding.command(None, Some(turret), "projectileattackentity", &words("$mark"));
        assert_eq!(w.flying.len(), 1, "no target, no projectile");
        assert!(w.flying[0].velocity.distance(vec3(300., 400., 0.)) < 0.01, "{:?}", w.flying[0].velocity);
        assert_eq!(w.flying[0].owner, turret);
    }

    #[test]
    fn a_script_lobs_a_projectile_that_falls_and_it_goes_off_when_it_is_due() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        w.rounds.insert("models/projectile/mortar.tik".into(), Some(super::super::arsenal::Round { speed: 500., gravity: 1., ..Default::default() }));
        let turret = w.add_named(Ent { name: "turret".into(), class: "script_model".into(), origin: vec3(0., 0., 100.), ..Default::default() });
        w.add_named(Ent { name: "mark".into(), class: "script_origin".into(), origin: vec3(1500., -2000., -300.), ..Default::default() });
        let words = |rest: &[f32]| [Value::Str("models/projectile/mortar.tik".into()), Value::Str("$mark".into())].into_iter().chain(rest.iter().map(|n| Value::Float(*n))).collect::<Vec<_>>();
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(turret), "projectileattackentity", &words(&[70.]));
        let v = w.flying[0].velocity;
        assert!((v.z / v.truncate().length() - 70f32.to_radians().tan()).abs() < 0.01, "{v:?}");
        let mut last = Vec3::ZERO;
        let mut high = 0f32;
        while let Some(shot) = w.flying.first() {
            (last, high) = (shot.at, high.max(shot.at.z));
            w.time += 0.02;
            super::super::arsenal::tick_flying(&mut w, &mut assets, None, 0.02);
        }
        assert!(high > 1000. && last.distance(vec3(1500., -2000., -300.)) < 60., "went off at {last:?}, up to {high}");
        // A fuse of its own, before it gets there.
        let start = w.time;
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(turret), "projectileattackentity", &words(&[70., 1.]));
        while !w.flying.is_empty() {
            w.time += 0.02;
            super::super::arsenal::tick_flying(&mut w, &mut assets, None, 0.02);
        }
        assert!((w.time - start - 1.).abs() < 0.05);
    }

    #[test]
    fn a_projectile_with_health_can_be_shot_down_and_one_without_cannot() {
        use super::super::arsenal;
        for health in [10., 0.] {
            let (mut w, mut assets) = world();
            let size = (Vec3::splat(-50.), Vec3::splat(50.));
            w.rounds.insert("models/projectile/ball.tik".into(), Some(arsenal::Round { speed: 100., health, size, ..Default::default() }));
            let foe = w.add_named(Ent { name: "ship".into(), class: "script_model".into(), origin: vec3(1000., 0., 40.), ..Default::default() });
            arsenal::launch(&mut w, &mut assets, "models/projectile/ball.tik", vec3(900., 30., 40.), -Vec3::X, foe);
            let met = arsenal::shot_in_the_way(&w, vec3(0., 0., 40.), Vec3::X, 2000.);
            assert_eq!(met.map(|(t, _)| t), (health > 0.).then_some(850.));
            assert!(arsenal::shot_in_the_way(&w, vec3(0., 0., 40.), Vec3::X, 800.).is_none(), "something nearer takes the shot");
            if let Some((_, shot)) = met {
                let player = w.player;
                arsenal::shot_down(&mut w, shot, 5., player);
                arsenal::tick_flying(&mut w, &mut assets, None, 0.02);
                assert_eq!(w.flying.len(), 1, "half its health is left");
                arsenal::shot_down(&mut w, shot, 5., player);
                arsenal::tick_flying(&mut w, &mut assets, None, 0.02);
            }
            assert_eq!(w.flying.len(), usize::from(health == 0.));
        }
    }

    #[test]
    fn a_stationary_fighter_aims_fires_for_its_time_and_is_done() {
        let open = Solid::fixture(&[]);
        let (mut w, mut assets) = world();
        w.ents[w.player].origin = vec3(500., 0., 0.);
        let map = "state START\n{\n behavior StationaryFireCombat ( \"aim\" , \"\" , \"shoot\" , \"\" , \"idle\" , 1.0 , 1.0 , 0.5 , 0.5 )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("aim", 4), ("shoot", 4)], "enemy", Some(map));
        let player = w.player;
        w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = Some(player);
        let (mut aiming, mut firing) = (0., 0.);
        for _ in 0..60 {
            w.time += 0.05;
            tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
            match w.ents[id].actor.as_ref().unwrap().body.as_ref().map_or("", |t| t.name.as_str()) {
                "aim" => aiming += 0.05,
                "shoot" => firing += 0.05,
                _ => {}
            }
            let brain = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap();
            if brain.master.as_ref().is_some_and(|l| l.map.states[l.state].name.eq_ignore_ascii_case("done")) {
                assert!((0.9..1.2).contains(&aiming) && (0.4..0.7).contains(&firing), "aimed {aiming}, fired {firing}");
                return;
            }
        }
        panic!("never done: aimed {aiming}, fired {firing}");
    }

    #[test]
    fn a_streaming_weapon_fires_on_until_its_clip_ends() {
        let mut w = World::default();
        let mut assets = crate::assets::Assets::fixture();
        for (name, at) in [("player", vec3(200., 0., 0.)), ("drone", Vec3::ZERO)] {
            w.add_named(Ent { name: name.into(), class: name.into(), origin: at, rotation: Quat::IDENTITY, ..Default::default() });
        }
        let phaser = Weapon { name: "phaser".into(), damage: 0.5, range: 2500., refire: SERVER_FRAME, stream: true, ..super::super::brain::default_weapon() };
        w.weapons.insert("models/weapons/phaser.tik".into(), Some(Rc::new(phaser)));
        let mut actor = Actor::new(Rc::new(Rig::fixture(&[("idle", 4), ("fire", 40)])), 1.);
        actor.brain = Some(Box::new(super::super::brain::Brain::new()));
        (actor.weapon, actor.weapons) = ("phaser".into(), vec!["models/weapons/phaser.tik".into()]);
        actor.play(&mut assets, "fire", true);
        actor.brain.as_mut().unwrap().enemy = Some(0);
        assert!(super::super::brain::fire(&mut w, &mut assets, None, 1, &mut actor, Some(0), None));
        assert_eq!(actor.stream.as_deref(), Some("fire"));
        let (mut bullets, mut ready) = (1, actor.weapon_ready);
        for _ in 0..60 {
            w.time += 1. / 60.;
            super::super::brain::stream(&mut w, &mut assets, None, 1, &mut actor);
            bullets += (actor.weapon_ready != ready) as u32;
            ready = actor.weapon_ready;
        }
        assert!((19..=22).contains(&bullets), "20 a second whatever the frame rate: {bullets}");
        assert_eq!(actor.shots, 1, "all one shot, to what counts them");
        actor.play(&mut assets, "idle", true);
        super::super::brain::stream(&mut w, &mut assets, None, 1, &mut actor);
        assert_eq!(actor.stream, None);
    }

    #[test]
    fn a_lobbed_projectile_comes_down_on_its_target() {
        for to in [vec3(600., 0., 0.), vec3(-300., 400., 120.), vec3(50., 900., -200.)] {
            let (way, speed) = lob(Vec3::ZERO, to, 500.);
            let time = to.truncate().length() / 500.;
            let there = way * speed * time - Vec3::Z * 0.5 * 800. * time * time;
            assert!(there.distance(to) < 0.5, "{to} missed: {there}");
        }
    }

    #[test]
    fn a_creature_spits_at_its_enemy_and_only_then() {
        let mut w = World::default();
        for (name, at) in [("player", vec3(400., 0., 0.)), ("lurker", Vec3::ZERO)] {
            w.add_named(Ent { name: name.into(), class: name.into(), origin: at, rotation: Quat::IDENTITY, ..Default::default() });
        }
        w.rounds.insert("projectile/goo.tik".into(), Some(super::super::arsenal::Round { speed: 700., ..Default::default() }));
        let mut assets = crate::assets::Assets::fixture();
        let mut actor = Actor::new(Rc::new(crate::arena::actors::rig::Rig::fixture(&[("idle", 4)])), 1.);
        actor.brain = Some(Box::new(super::super::brain::Brain::new()));
        let args = |line: &str| line.split_whitespace().map(str::to_owned).collect::<Vec<_>>();
        throw(&mut w, &mut assets, 1, &actor, &args("tag_mouth projectile/goo.tik 1 0 400 0"));
        assert!(w.flying.is_empty(), "nothing to spit at");
        actor.brain.as_mut().unwrap().enemy = Some(0);
        throw(&mut w, &mut assets, 1, &actor, &args("tag_mouth projectile/goo.tik 1 0 400 0"));
        let v = w.flying[0].velocity;
        assert!((v.length() - 400.).abs() < 1. && v.x > 390., "at the speed the clip gives: {v}");
        throw(&mut w, &mut assets, 1, &actor, &args("tag_mouth projectile/goo.tik 1 0 0 90"));
        let v = w.flying[1].velocity;
        assert!((v.length() - 700.).abs() < 1. && v.y > 690., "turned aside, at its own speed: {v}");
    }

    #[test]
    fn an_enemys_projectile_hits_the_player_and_a_teammates_passes() {
        for (kind, left) in [("enemy", 88.), ("teammate", 100.)] {
            let (mut w, mut assets) = world();
            w.player_health = 100.;
            w.ents[w.player].origin = vec3(300., 0., 0.);
            w.rounds.insert("models/projectile/bolt.tik".into(), Some(super::super::arsenal::Round { speed: 1000., direct: 12., ..Default::default() }));
            let shooter = cast(&mut w, &mut assets, &[("idle", 4)], kind, None);
            super::super::arsenal::launch(&mut w, &mut assets, "models/projectile/bolt.tik", vec3(0., 0., 56.), Vec3::X, shooter);
            for _ in 0..30 {
                super::super::arsenal::tick_flying(&mut w, &mut assets, None, 1. / 30.);
            }
            assert_eq!(w.player_health, left, "from a {kind}");
        }
    }

    #[test]
    fn a_mouth_through_a_shut_door_spits_at_the_door() {
        let door = Solid::fixture(&[(vec3(20., -100., 0.), vec3(24., 100., 200.))]);
        for (solid, left) in [(None, 88.), (Some(&door), 100.)] {
            let (mut w, mut assets) = world();
            w.player_health = 100.;
            w.ents[w.player].origin = vec3(300., 0., 0.);
            w.rounds.insert("models/projectile/bolt.tik".into(), Some(super::super::arsenal::Round { speed: 1000., direct: 12., ..Default::default() }));
            let shooter = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
            super::super::arsenal::launch(&mut w, &mut assets, "models/projectile/bolt.tik", vec3(40., 0., 56.), Vec3::X, shooter);
            for _ in 0..30 {
                super::super::arsenal::tick_flying(&mut w, &mut assets, solid, 1. / 30.);
            }
            assert_eq!(w.player_health, left, "door: {}", solid.is_some());
        }
    }

    #[test]
    fn a_projectile_warns_who_it_is_heading_for_and_who_it_passes() {
        use super::super::arsenal::{bears_on, launch, tick_flying, Round};
        let (mut w, mut assets) = world();
        w.rounds.insert("models/projectile/bolt.tik".into(), Some(Round { speed: 1000., warns: true, ..Default::default() }));
        let ids = [vec3(600., 0., 0.), vec3(100., 150., 0.), vec3(100., 300., 0.), vec3(100., -100., 0.)].map(|at| {
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
            w.ents[id].origin = at;
            let actor = w.ents[id].actor.as_mut().unwrap();
            (actor.brain, actor.ai) = (Some(Default::default()), true);
            id
        });
        w.ents[ids[3]].actor.as_mut().unwrap().actor_type = "teammate".into();
        let player = w.player;
        launch(&mut w, &mut assets, "models/projectile/bolt.tik", vec3(0., 0., 56.), Vec3::X, player);
        tick_flying(&mut w, &mut assets, None, 0.05);
        let told = |w: &World, id: usize| w.ents[id].actor.as_ref().unwrap().brain.as_ref().map(|b| (b.incoming.is_some(), b.projectile_close)).unwrap();
        assert_eq!(ids.map(|id| told(&w, id)), [(true, false), (false, true), (false, false), (false, false)]);
        let shot = w.flying[0].id;
        assert!(bears_on(&w, None, shot, ids[0], None) && !bears_on(&w, None, shot, ids[1], None));
        assert!(!bears_on(&w, None, shot, ids[0], Some(0.2)) && bears_on(&w, None, shot, ids[0], Some(0.6)));
        w.ents[ids[0]].origin.y = 60.;
        assert!(!bears_on(&w, None, shot, ids[0], None), "stepped out of its way");
        // A swing is seen coming within 160 units, while it lasts.
        (w.arsenal.eye, w.arsenal.forward) = (vec3(500., 60., 56.), Vec3::X);
        assert!(!super::super::arsenal::swing_reaches(&w, None, ids[0]));
        w.arsenal.swing_until = w.time + 1.;
        assert!(super::super::arsenal::swing_reaches(&w, None, ids[0]));
        w.arsenal.eye.x = 400.;
        assert!(!super::super::arsenal::swing_reaches(&w, None, ids[0]));
    }

    #[test]
    fn a_clip_can_hide_and_remove_its_own_body_and_a_prop_has_no_mind() {
        use crate::arena::actors::rig::{ClipEvent, When};
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("gib", 4)], "enemy", None);
        let event = |when, command: &str| ClipEvent { when, command: command.into(), args: Vec::new(), block: None };
        let actor = w.ents[id].actor.as_mut().unwrap();
        let rig = Rc::get_mut(&mut actor.rig).expect("its own");
        rig.clips.get_mut("gib").unwrap().events = vec![event(When::Entry, "hide"), event(When::Frame(2), "remove")];
        command(&mut Binding { world: &mut w, assets: &mut assets }, id, "anim", &[Value::Str("gib".into())]);
        run(&mut w, &mut assets, None, 0.05);
        assert!(w.ents[id].hidden && !w.ents[id].removed);
        run(&mut w, &mut assets, None, 0.5);
        assert!(w.ents[id].removed);
        // The same model put up by the map as a prop only does what it's told.
        for (class, mind) in [("actor", true), ("script_model", false)] {
            let mut rig = Rig::fixture(&[("idle", 4)]);
            rig.server.extend([("classname".to_owned(), vec!["Actor".to_owned()]), ("statemap".to_owned(), vec!["x.st".to_owned()])]);
            let id = w.add_named(Ent { class: class.into(), ..Default::default() });
            give_body(&mut w, &mut assets, id, Rc::new(rig), 1., None);
            assert_eq!(w.ents[id].actor.as_ref().unwrap().brain.is_some(), mind, "{class}");
        }
    }
}
