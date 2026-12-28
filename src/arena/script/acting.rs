//! Commands that act on a character or an animated prop, and the running of them each frame:
//! clips, walking, facing, speech and faces, and armature cinematics.
use super::lang::Value;
use super::vm::{float, text, Host, Reply, Wake};
use super::world::{sound_length, sound_path, Binding, Ent, Event, Fade, View, World};
use crate::arena::actors::cin::{self, Cin};
use crate::arena::actors::rig::{ClipEvent, Rig};
use crate::arena::actors::{self, parse_lip, Actor, Walk};
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

/// Where a skinned character is checked against the floor.
const BODY_CENTER: Vec3 = vec3(0., 0., 40.);
const BODY_HALF: Vec3 = vec3(14., 14., 38.);
/// The box a character moves about in: its middle and half its size. One its definition makes lower
/// than a person (`setsize`, a lurker's 48) is that low, or it would be stuck under a ceiling it has
/// room below; the width, and the height of taller ones, stay a person's.
fn body_box(actor: &Actor) -> (Vec3, Vec3) {
    let gap = BODY_CENTER.z - BODY_HALF.z;
    let top = BODY_CENTER.z + BODY_HALF.z;
    let top = actor.height.map_or(top, |height| height.clamp(gap + 8., top));
    let half = 0.5 * (top - gap);
    (Vec3::Z * (gap + half), BODY_HALF.with_z(half))
}
/// How fast a character left in the air falls, units a second (assumed).
const FALL_SPEED: f32 = 600.;
/// Beyond this a character is not worth skinning.
const DRAW_DISTANCE: f32 = 6000.;
/// Cinematic frames a second.
const CIN_RATE: f32 = 20.;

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
    pub hold: super::brain::Hold,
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
                    w.hold = super::brain::Hold::read(&gameplay, &w);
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
const SERVER_FRAME: f32 = 0.05;

fn read_weapon(assets: &mut Assets, path: &str) -> Option<Weapon> {
    let text = crate::arena::models::expand(assets, path).ok()?;
    let found = crate::arena::actors::rig::sections(&text);
    let mut weapon = super::brain::default_weapon();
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

/// Cinematic in progress.
pub struct CinRun {
    pub ent: usize,
    pub start: f32,
    pub length: f32,
    pub origin: Vec3,
    pub yaw: f32,
    pub cast: Vec<(usize, bool)>,
    pub cuts: Vec<(u32, Rc<Vec<cin::Sample>>)>,
    pub fades: Vec<(u32, f32, f32)>,
    pub next_fade: usize,
}

impl CinRun {
    fn frame(&self, now: f32) -> f32 {
        (now - self.start) * CIN_RATE
    }
    pub fn view(&self, now: f32) -> Option<View> {
        let frame = self.frame(now);
        let (_, path) = self.cuts.iter().rev().find(|(at, _)| *at as f32 <= frame).or(self.cuts.first())?;
        let s = cin::sample(path, frame)?;
        let turn = Quat::from_rotation_z(self.yaw.to_radians());
        // Stored inverted: across all the game's cinematics, this is the sense in which the
        // cameras point at their actors (within 15 degrees, against 50 for the other).
        let forward = turn * (s.rotation.inverse() * Vec3::X);
        let up = turn * (s.rotation.inverse() * Vec3::Z);
        let right = forward.cross(Vec3::Z).normalize_or_zero();
        Some(View {
            position: self.origin + turn * s.position,
            yaw: forward.y.atan2(forward.x),
            pitch: forward.z.atan2(forward.truncate().length()),
            roll: up.dot(right).atan2(up.dot(right.cross(forward))),
            fov: s.fov,
        })
    }
}

/// The body for a definition, from memory if anyone has used it this level.
pub fn rig_for(world: &mut World, assets: &mut Assets, path: &str) -> Option<Rc<Rig>> {
    let key = path.replace('\\', "/").to_ascii_lowercase();
    let key = if key.starts_with("models/") { key } else { format!("models/{key}") };
    if let Some(found) = world.rigs.get(&key) {
        return found.clone();
    }
    let loaded = match Rig::load(assets, &key) {
        Ok(None) => Rig::load_effect(assets, &key),
        other => other,
    };
    let rig = match loaded {
        Ok(rig) => rig.map(Rc::new),
        Err(error) => {
            println!("Model {key}: {error:#}");
            None
        }
    };
    world.rigs.insert(key, rig.clone());
    rig
}

/// Make an entity a character, wearing `rig`, and ask for what its definition says on spawning.
pub fn give_body(world: &mut World, assets: &mut Assets, id: usize, rig: Rc<Rig>, scale: f32, clip: Option<&str>) {
    // The size it was given, by the map or a script's `scale`, holds for whatever model it takes.
    let given = world.ents[id].key("scale").and_then(|s| s.trim().parse::<f32>().ok()).filter(|s| s.is_finite() && *s > 0.);
    let mut actor = Actor::new(rig.clone(), given.unwrap_or(scale));
    let rotation = world.ents[id].rotation;
    let forward = rotation * Vec3::X;
    actor.facing = forward.y.atan2(forward.x).to_degrees();
    for (command, args) in &rig.server {
        let number = args.first().and_then(|a| a.parse::<f32>().ok());
        match command.as_str() {
            "health" => {
                if let Some(v) = number {
                    actor.health = v;
                    actor.max_health = v;
                }
            }
            "maxhealth" => actor.max_health = number.unwrap_or(actor.max_health),
            "maxbosshealth" => actor.boss_health = number.unwrap_or(0.),
            "updatebosshealth" => {
                actor.set_flag("updatebosshealth", number.unwrap_or(1.) != 0.);
                actor.set_flag("forceupdatebosshealth", args.get(1).is_some_and(|f| f != "0"));
            }
            "immortal" => actor.immortal = number.unwrap_or(1.) != 0.,
            "actortype" => actor.actor_type = args.first().cloned().unwrap_or_default().to_ascii_lowercase(),
            "masterstatemap" | "statemap" => {
                actor.statemap = args.first().cloned().unwrap_or_default().replace('\\', "/").to_ascii_lowercase();
            }
            "settendency" => {
                if let (Some(name), Some(v)) = (args.first(), args.get(1).and_then(|a| a.parse().ok())) {
                    actor.tendencies.insert(name.to_ascii_lowercase(), v);
                }
            }
            "giveactorweapon" => actor.weapons.extend(args.first().cloned()),
            "useactorweapon" => actor.weapon = args.first().cloned().unwrap_or_default().to_ascii_lowercase(),
            "bloodmodel" if !world.restoring => {
                world.ents[id].keys.insert("bloodmodel".into(), args.first().cloned().unwrap_or_default());
            }
            "sethatemodifier" if !world.restoring => {
                world.ents[id].keys.insert(super::brain::HATE.into(), args.first().cloned().unwrap_or_default());
            }
            "settargettype" if !world.restoring => {
                world.ents[id].keys.insert(super::brain::TARGETS.into(), args.first().cloned().unwrap_or_default());
            }
            other => {
                actor.flag_command(other, args);
            }
        }
    }
    // The gameplay database's entry for the definition's `archetype` overrides the definition's
    // own figures, which are often stale (the Stalker's says 40 where its archetype says 1800).
    // Map keys and scripts still have the last word.
    let archetype = rig.server.iter().rev().find(|(c, _)| c == "archetype").and_then(|(_, a)| a.first()).and_then(|a| world.gameplay.object(a)).cloned();
    if let Some(health) = archetype.as_ref().and_then(|o| o.number("health")).filter(|h| *h > 0.) {
        actor.health = health;
        actor.max_health = health;
    }
    if let Some(armour) = world.rules.adaptive.filter(|a| (a.wears)(&actor)) {
        (armour.appeared)(world);
    }
    let rest = clip.map(str::to_owned).filter(|c| rig.clips.contains_key(&c.to_ascii_lowercase()));
    let rest = rest.or_else(|| actor.rest_clip());
    actor.hold = None;
    if let Some(clip) = rest {
        actor.play(assets, &clip, !rig.once());
        if rig.once() {
            world.ents[id].over_at = Some(world.time + actor.clip_length(assets, &clip).unwrap_or(0.));
        }
    }
    if rig.effect {
        // It is no body: nothing walks into it, and shots pass.
        actor.invulnerable = true;
        world.ents[id].class = "effect".into();
        world.ents[id].solid = false;
        super::fx::add_emitters(world, assets, &rig.emitters, super::fx::Owner::Ent(id));
    }
    if rig.is_gauge() {
        // Its bar shows while its AI runs, and scripts turn that off first (m5l2c).
        actor.ai = true;
        world.ents[id].solid = false;
    }
    // A character's model that the map puts up as a `script_model` is a prop its scripts pose: the
    // dead of missions 3 and 4, and the lurkers in m5l2b's tubes. The class the map names is what it
    // is, whatever its model's definition says.
    if rig.is_actor() && !world.ents[id].is_script_object() && !actor.statemap.is_empty() {
        actor.ai = true;
        actor.brain = Some(Box::new(super::brain::Brain::new()));
        for (command, args) in &rig.server {
            let number = args.first().and_then(|a| a.parse::<f32>().ok());
            let brain = actor.brain.as_mut().expect("just made");
            match (command.as_str(), number) {
                ("followrange", Some(v)) => brain.follow_range.0 = v,
                ("followrangemin", Some(v)) => brain.follow_range.1 = v,
                ("visiondistance", Some(v)) => brain.vision = v,
                ("fov", Some(v)) => brain.fov = v,
                ("painthreshold", Some(v)) => brain.pain.threshold = v,
                ("setminpaintime", Some(v)) => brain.pain.least = v,
                ("setdamagethreshold", Some(v)) => brain.threshold = super::brain::Threshold::new(v, args.get(1).and_then(|a| a.parse().ok()).unwrap_or(-1.)),
                _ => {}
            }
        }
        if let Some(v) = archetype.as_ref().and_then(|o| o.number("visiondistance")) {
            actor.brain.as_mut().expect("just made").vision = v;
        }
        actor.brain.as_mut().expect("just made").pain.chances = archetype.as_ref().and_then(|o| world.gameplay.inner(o, "painchance"));
        if let Some(v) = archetype.as_ref().and_then(|o| o.number("fov")) {
            actor.brain.as_mut().expect("just made").fov = v;
        }
    }
    actor.skin(None, 0., false);
    world.ents[id].actor = Some(Box::new(actor));
    super::talk::from_model(world, id, &rig.server);
    world.new_bodies.push(id);
    if !world.restoring {
        attach_parts(world, assets, id, &rig);
    }
}

/// `attachactor model name bone`: characters of their own that hang from this one's bones, as the
/// Klingon boss rig's two arms do (gamex86.dll `0x100c5198`).
fn attach_parts(world: &mut World, assets: &mut Assets, id: usize, rig: &Rig) {
    for (_, args) in rig.server.iter().filter(|(command, _)| command == "attachactor") {
        let [model, name, bone, ..] = args.as_slice() else { continue };
        let Some(part) = rig_for(world, assets, &super::fx::model_path(model)) else { continue };
        let e = &world.ents[id];
        let (origin, rotation, hidden) = (e.origin, e.rotation, e.hidden);
        let child = world.add_named(Ent {
            name: name.to_ascii_lowercase(),
            class: "actor".into(),
            origin,
            start_origin: origin,
            rotation,
            hidden,
            solid: true,
            bound: Some((id, Vec3::ZERO)),
            bound_bone: Some(bone.clone()),
            ..Default::default()
        });
        give_body(world, assets, child, part, 1., None);
    }
}

/// Put every part where its bone is now, and show, hide or remove it with the whole.
fn hang(world: &mut World) {
    for id in 0..world.ents.len() {
        let (Some(bone), Some((whole, _))) = (&world.ents[id].bound_bone, world.ents[id].bound) else { continue };
        let Some(e) = world.ents.get(whole) else { continue };
        let at = e.actor.as_ref().and_then(|a| a.bone(bone)).map(|b| (e.origin + e.rotation * b.translation, e.rotation * b.rotation));
        let (hidden, removed, alpha) = (e.hidden, e.removed, e.alpha);
        let part = &mut world.ents[id];
        part.hidden = hidden;
        part.removed |= removed;
        // The m7l1b crate creature is itself quite clear; its crates aren't.
        if part.class == "actor" {
            part.alpha = alpha;
        }
        if let Some((origin, rotation)) = at {
            (part.origin, part.rotation) = (origin, rotation);
        }
    }
}

/// A spoken line: the sound, how long the speaker is busy, and the mouth to go with it.
pub(super) fn say(world: &mut World, assets: &mut Assets, id: usize, actor: Option<&mut Actor>, line: &str) {
    // A line may go by the name `alias` gave it.
    let path = sound_path(&super::talk::path_of(world, id, line).unwrap_or_else(|| line.to_owned()));
    world.ents[id].speaking_until = world.time + line_length(assets, &path);
    let origin = world.ents[id].origin;
    world.events.push(Event::Dialog(path.clone(), origin));
    if let Some(actor) = actor {
        mouth(assets, actor, &path);
    }
}

/// A remark of a character's own, called out from where it stands: no script waits for it, and
/// it is heard from there, not as a line of the story.
pub(super) fn call_out(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, line: &str) {
    let path = sound_path(line);
    world.ents[id].remark_until = world.time + line_length(assets, &path);
    let origin = world.ents[id].origin;
    world.events.push(Event::Sound(path.clone(), origin));
    mouth(assets, actor, &path);
}

fn line_length(assets: &mut Assets, path: &str) -> f32 {
    assets.read(path).ok().and_then(|b| sound_length(&b)).unwrap_or(2.)
}

/// The mouth's movements for a sound, from the file beside it.
fn mouth(assets: &mut Assets, actor: &mut Actor, path: &str) {
    let stem = path.rsplit_once('.').map_or(path, |(s, _)| s);
    let lip = format!("{stem}.lip");
    let found = assets.contains(&lip).then(|| assets.read(&lip).ok()).flatten();
    actor.speak(found.map(|b| parse_lip(&String::from_utf8_lossy(&b))));
}

/// A line from something with no face, such as a computer or the player.
pub fn say_from(world: &mut World, assets: &mut Assets, id: usize, line: &str) {
    say(world, assets, id, None, line);
}

/// A clip's `loopsound` stops once the clip that started it is left or has ended.
fn end_clip_loop(world: &mut World, id: usize, actor: &mut Actor) {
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
fn apply_event(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, solid: Option<&Solid>, event: &ClipEvent) {
    let first = event.args.first().map(String::as_str).unwrap_or("");
    let number = |i: usize| event.args.get(i).and_then(|a| a.trim_end_matches(',').parse::<f32>().ok());
    match event.command.as_str() {
        "playdialog" => say(world, assets, id, Some(actor), first),
        "sound" => {
            let origin = world.ents[id].origin;
            super::fx::sound_event(world, &actor.rig.aliases, event, origin);
        }
        // A clip's loop keeps going at the entity for as long as the clip does (`tick_all`
        // ends it): the tricorder's scan hums while its `fire_idle` is held.
        "loopsound" => {
            if let (Some(path), Some(clip)) = (super::fx::event_sound(&actor.rig.aliases, event), actor.body.as_ref().map(|t| t.name.clone())) {
                world.clip_loops.insert(id, path.clone());
                actor.clip_loop = Some((clip, path));
            }
        }
        "shoot" => super::arsenal::shoot(world, assets, solid, event.args.first().map(String::as_str)),
        // The hands: `raise` says when the weapon can fire.
        "ready" if world.arsenal.view_ent == Some(id) => world.arsenal.ready_at = world.arsenal.ready_at.min(world.time),
        "changemode" if world.arsenal.view_ent == Some(id) => super::arsenal::change_view_mode(world),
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
            super::brain::fire(world, assets, solid, id, actor, target, None);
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
                let body = (feet + super::brain::TARGET_BOX.0, feet + super::brain::TARGET_BOX.1);
                let room = super::arsenal::swing_room(solid, from, ahead, length);
                if std::env::var_os("ARENAVM_TRACE_SWING").is_some() {
                    println!("swing {:7.2} #{id} {} {:?} from {from:.0} ahead {ahead:.2} room {room:.0} body {:.0} target {feet:.0}", world.time, world.ents[id].name, event.args, world.ents[id].origin);
                }
                if super::arsenal::swing_meets(from, ahead, room, width, height, body).is_some() {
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
            world.harms.push(super::quake::Harm {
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
                    world.bursts.push((super::fx::model_path(effect.trim_matches('"')), world.middle_of(target)));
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
            super::fx::clip_event(world, assets, solid, id, actor, event);
        }
    }
}

/// The way a tag points, or `body`, the way its body faces, if it points nowhere.
fn ahead_of(turned: Quat, body: Vec3) -> Vec3 {
    (turned * Vec3::X).try_normalize().unwrap_or(body)
}

/// What a clip can tell its own entity that a script could have said as well.
fn said_to_itself(command: &str) -> bool {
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
    let model = super::fx::model_path(model.trim_matches('"'));
    let Some(rig) = rig_for(world, assets, &model) else { return };
    let frame = super::fx::tag_frame(world, id, Some(actor), tag.trim_matches('"'));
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
        super::arsenal::launch_at(world, assets, path, from, ahead, id, speed);
    }
}

fn walk_to(actor: &mut Actor, assets: &mut Assets, goal: Vec3, clip: &str) {
    let clip = if clip.is_empty() { "walk" } else { clip };
    actor.play(assets, clip, true);
    actor.walk = Some(Walk { path: VecDeque::from([goal]), clip: clip.to_owned(), after: None, careful: false, faces_enemy: false, stalled: 0., failed: false });
    actor.turn = None;
}

pub fn busy(e: &Ent) -> bool {
    e.actor.as_ref().is_some_and(|a| a.walk.is_some() || a.turn.is_some())
}

/// One line for each character near a point: for reading what the AI is doing.
pub fn report(world: &World, near: Vec3) -> Vec<String> {
    let mut lines = Vec::new();
    for (id, e) in world.ents.iter().enumerate() {
        let Some(actor) = &e.actor else { continue };
        if e.removed || !actor.rig.is_actor() || e.origin.distance(near) > 2000. {
            continue;
        }
        let clip = actor.body.as_ref().map_or("-", |t| t.name.as_str());
        let torso = actor.torso.as_ref().map_or("-", |t| t.name.as_str());
        let enemy = actor.brain.as_ref().and_then(|b| b.enemy);
        let state = actor.brain.as_ref().map_or(String::new(), |b| {
            let name = |l: &Option<super::brain::Layer>| -> String {
                l.as_ref().map_or("-".into(), |l| l.map.states[l.state].name.clone())
            };
            format!("{}/{} {}", name(&b.master), name(&b.package), b.behavior_name())
        });
        lines.push(format!(
            "{id:>4} {:<20} {:<8} hp {:>4.0} {} ai {} {:>6.0} {:>6.0} {:>5.0} body {clip} torso {torso} state {state} enemy {:?} weapon {}{}",
            e.name,
            actor.actor_type,
            actor.health,
            if e.hidden { "hidden" } else { "shown " },
            actor.ai,
            e.origin.x,
            e.origin.y,
            e.origin.z,
            enemy,
            actor.weapon,
            if actor.walk.is_some() { " walking" } else { "" },
        ));
    }
    lines
}

/// A model whose definition makes it `ghost` or `notsolid` on spawning (effect emitters, most of
/// them) stops nothing: it gets no prop box.
fn ghost_model(assets: &mut Assets, path: &str) -> bool {
    let Ok(text) = crate::arena::models::expand(assets, path) else { return false };
    crate::arena::actors::rig::sections(&text).server.iter().any(|(command, _)| command.eq_ignore_ascii_case("ghost") || command.eq_ignore_ascii_case("notsolid"))
}

/// Everything the map places that lives by its skeleton gets a body before the scripts start.
pub fn place_cast(world: &mut World, assets: &mut Assets, map: &crate::bsp::Bsp) {
    let Ok(classes) = crate::arena::models::class_index(assets) else { return };
    let mut meshes = BTreeMap::<String, Option<Vec<[Vec3; 3]>>>::new();
    let mut dispensers = BTreeMap::<String, Option<super::arsenal::Dispenser>>::new();
    let mut pickups = BTreeMap::<String, Option<(super::arsenal::Pickup, String)>>::new();
    let mut ghosts = BTreeMap::<String, bool>::new();
    let mut explosives = BTreeMap::<String, Option<(super::quake::Explosive, f32)>>::new();
    let mut boneless = BTreeMap::<String, bool>::new();
    for (id, e) in map.entities.iter().enumerate() {
        if let Some(health) = e.get("health").and_then(|h| h.parse::<f32>().ok()) {
            if world.ents[id].model.is_some() {
                world.ents[id].durability = Some(health);
            }
        }
        // A trigger marked `destructible` or `triggerondamage` with no health goes at the first hit.
        let marked = |key: &str| e.iter().any(|(k, v)| k.eq_ignore_ascii_case(key) && v.trim() != "0");
        if world.ents[id].volume.is_some() && world.ents[id].durability.is_none() && (marked("destructible") || marked("triggerondamage")) {
            world.ents[id].durability = Some(f32::MIN_POSITIVE);
        }
        let Some(path) = crate::arena::models::entity_model(e, &classes) else { continue };
        world.ents[id].dispenser = dispensers.entry(path.clone()).or_insert_with(|| super::arsenal::dispenser_of(assets, &path)).clone();
        if !crate::arena::models::baked_into_map(e) {
            if let Some((explosive, health)) = explosives.entry(path.clone()).or_insert_with(|| super::quake::explosive_of(assets, &path)) {
                let mut explosive = explosive.clone();
                if let Some(damage) = e.get("dmg").and_then(|d| d.trim().parse().ok()) {
                    explosive.damage = damage;
                }
                let own = e.get("health").and_then(|h| h.trim().parse::<f32>().ok());
                world.ents[id].durability = Some(own.unwrap_or(*health));
                world.ents[id].explosive = Some(explosive);
            }
        }
        let pickup = pickups.entry(path.clone()).or_insert_with(|| super::arsenal::pickup_of(assets, &path)).clone();
        // Items, and collectibles under any classname (`secret_goldenstarship_*`).
        if crate::arena::models::is_item_class(e) || pickup.as_ref().is_some_and(|p| matches!(p.0, super::arsenal::Pickup::Secret)) {
            world.ents[id].pickup = pickup;
        } else if !crate::arena::models::baked_into_map(e) && !e.contains_key("notsolid") && !*ghosts.entry(path.clone()).or_insert_with(|| ghost_model(assets, &path)) {
            // A prop stops people as the box around what it looks like. The definitions' own `setsize`
            // boxes don't all match their meshes, or the heights the map's triggers expect. Shots, and what sees
            // along them, meet only what is drawn: they test the mesh unless a definition says `usebbox`, and none
            // does (gamex86.dll's own help). One wrecked hall section of m6-deck8 has an enemy standing in it.
            let mesh = meshes.entry(path.clone()).or_insert_with(|| crate::arena::models::vertex_mesh(assets, &path));
            if let Some(mesh) = mesh {
                let scale = e.get("scale").and_then(|s| s.parse::<f32>().ok()).filter(|s| *s > 0.).unwrap_or(1.);
                let turn = crate::decorations::rotation(e);
                let origin = world.ents[id].origin;
                let mesh = mesh.iter().map(|t| t.map(|p| origin + turn * (p * scale))).collect::<Vec<_>>();
                let Some((lo, hi)) = crate::arena::models::bounds_of(&mesh) else { continue };
                // Too thin or too tall to be something a person would be stopped by.
                if (hi - lo).min_element() >= 4. && (hi - lo).max_element() <= 512. {
                    world.ents[id].collider = Some(crate::collision::Collider::boxed_mesh(&mesh, lo, hi));
                    // Whether it is solid at the start was settled when it was made (spawn flag 1).
                    if std::env::var_os("ARENAVM_PROPS").is_some() {
                        println!("prop {id} {} {path}: {lo:.0} to {hi:.0}", world.ents[id].name);
                    }
                }
            }
        }
        if crate::arena::models::baked_into_map(e) || crate::arena::models::is_item_class(e) {
            continue;
        }
        // What the map places that lives: a body on a skeleton, or an effect (steam, sparks).
        let live = crate::arena::models::is_live(assets, &path, e);
        if !live && !*boneless.entry(path.clone()).or_insert_with(|| crate::arena::models::boneless(assets, &path)) {
            continue;
        }
        let Some(rig) = rig_for(world, assets, &path).filter(|r| live || r.effect || r.classname == "actor") else { continue };
        let scale = e.get("scale").and_then(|s| s.parse::<f32>().ok()).filter(|s| s.is_finite() && *s > 0. && *s <= 100.);
        world.ents[id].rotation = crate::decorations::rotation(e);
        give_body(world, assets, id, rig, scale.unwrap_or(1.), e.get("anim").map(String::as_str));
        // A map entity's keys may be commands to it, as if a script had said them on spawning.
        let on = |key: &str| e.iter().any(|(k, v)| k.eq_ignore_ascii_case(key) && v != "0");
        if on("hide") {
            world.ents[id].hidden = true;
        }
        if on("notsolid") {
            world.ents[id].solid = false;
        }
        if let Some(actor) = &mut world.ents[id].actor {
            if on("ai_off") {
                actor.ai = false;
            }
            for (key, value) in e {
                match key.to_ascii_lowercase().as_str() {
                    "health" => {
                        if let Ok(v) = value.parse() {
                            actor.health = v;
                            actor.max_health = v;
                        }
                    }
                    "actortype" => actor.actor_type = value.to_ascii_lowercase(),
                    "useactorweapon" => actor.weapon = value.to_ascii_lowercase(),
                    "statemap" | "masterstatemap" => actor.statemap = value.replace('\\', "/").to_ascii_lowercase(),
                    _ => {}
                }
            }
        }
    }
}

/// The player's own body, in the model the script gave them (`$player.model`), drawn while they
/// play through a scene camera: `run` while moving, else `idle`. Hidden otherwise. A level that
/// gave no model but forces the way they move (m4l1a's side-scroller) shows the stand-in, turned
/// the way they run (assumed).
pub fn tick_player_body(world: &mut World, assets: &mut Assets, show: bool, yaw: f32, velocity: Vec3) {
    let moving = velocity.truncate().length() > 20.;
    let forced = world.ents[world.player].key(super::world::MOVE_TYPE).map(str::to_owned);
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
fn run_spawners(world: &mut World, assets: &mut Assets, solid: Option<&Solid>) {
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
    let pickup = super::arsenal::pickup_of(assets, &model);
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

/// How a character keeps its `addcustomthread` threads, among its keys.
pub const CUSTOM_THREAD: &str = "customthread:";

/// How a spawner keeps the commands it will give what it spawns, among its keys.
pub const SPAWN_KEY: &str = "spawnkey:";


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

/// `model` given to a character: it wears the new body where it stands, keeping its name and
/// whether its AI is on. False when the model gives no character.
pub fn change_body(world: &mut World, assets: &mut Assets, id: usize, model: &str) -> bool {
    let Some(rig) = rig_for(world, assets, model) else { return false };
    let ai = world.ents[id].actor.as_ref().map(|a| a.ai);
    // The new body draws a weapon of its own; what the old one held goes with it.
    if let Some(held) = world.ents[id].actor.as_mut().and_then(|a| a.carried.take()) {
        world.ents[held].removed = true;
    }
    world.ents[id].keys.insert("model".into(), model.to_owned());
    give_body(world, assets, id, rig, 1., None);
    if let (Some(ai), Some(actor)) = (ai, &mut world.ents[id].actor) {
        actor.ai = ai;
    }
    true
}

/// A script's `spawn` of something with a model gets a body too.
pub fn spawned(world: &mut World, assets: &mut Assets, id: usize) {
    let Some(model) = world.ents[id].keys.get("model").cloned() else { return };
    if !model.to_ascii_lowercase().ends_with(".tik") {
        return;
    }
    match rig_for(world, assets, &model) {
        Some(rig) => {
            give_body(world, assets, id, rig, 1., None);
        }
        None => show_prop(world, id),
    }
}
/// A character spawned by its model file is a live one. One spawned as a `script_model` is only
/// its likeness, flown along a path by its script (`globalFlyin_SpawnLaunch`).
pub fn spawned_by_file(world: &mut World, id: usize) {
    if world.ents[id].actor.as_ref().is_some_and(|a| a.rig.is_actor()) {
        world.ents[id].class = "actor".into();
    }
}

/// A model with no skeleton, made in play, is drawn as the map's own props are, by the renderer.
pub fn show_prop(world: &mut World, id: usize) {
    if !world.ents[id].prop {
        world.ents[id].prop = true;
        world.new_props.push(id);
    }
}

/// Answer a command aimed at a character; `None` if it's not an actor's business.
pub fn command(binding: &mut Binding<'_>, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let world = &mut *binding.world;
    let assets = &mut *binding.assets;
    let mut actor = world.ents[id].actor.take()?;
    let reply = run(world, assets, id, &mut actor, name, args);
    world.ents[id].actor = Some(actor);
    // `suicide`: the character dies where it stands, as if killed (m4l1a's barricade Attrexian,
    // whose death lets the chewer turn on the player).
    if name == "suicide" {
        if let Some(actor) = &mut world.ents[id].actor {
            actor.immortal = false;
            actor.invulnerable = false;
            let health = actor.health.max(1.);
            world.hurt_at(id, health, None, "suicide", None);
        }
        return Some(Reply::Value(Value::Float(0.)));
    }
    reply
}

fn run(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Some(Reply::Value(Value::Float(0.)));
    let a = args.first();
    let place = |world: &World, value: Option<&Value>| -> Option<Vec3> {
        match value {
            Some(Value::Vector(v)) => Some(*v),
            other => world.entity_arg(other).map(|e| world.ents[e].origin),
        }
    };
    // Told by a script to move, turn or be quiet, it is no longer talking with the player. A
    // gesture doesn't end it: people in the Academy make them all the time.
    if matches!(name, "followpath" | "blindlyfollowpath" | "warpto" | "warp" | "headwatch" | "headwatchtarget" | "lookat" | "watch" | "resethead" | "stopdialog") || name.starts_with("turnto") || name.starts_with("walkto") || name.starts_with("runto") {
        if let Some(head) = world.ents[id].lines.as_mut().and_then(|l| l.break_off()) {
            actor.head_target = head;
        }
    }
    match name {
        "anim" | "animonce" | "animateonce" => {
            actor.walk = None;
            let clip = text(a);
            if actor.play(assets, &clip, name == "anim") {
                actor.scripted_until = world.time + actor.clip_length(assets, &clip).unwrap_or(0.);
            }
            done
        }
        // A boss's stage, which its state machine moves on (`gotonextstage`, `gotostage`).
        "getstage" => Some(Reply::Value(Value::Float(actor.brain.as_ref().map_or(1, |b| b.stage) as f32))),
        // gamex86.dll `0x10101650`, `0x101016e0`, `0x101016b0`: a level moves its boss on.
        "gotostage" | "gotonextstage" | "gotoprevstage" => {
            if let Some(brain) = &mut actor.brain {
                brain.stage = match name {
                    "gotostage" => float(a) as i32,
                    "gotonextstage" => brain.stage + 1,
                    _ => (brain.stage - 1).max(1),
                };
            }
            done
        }
        "setanim" => {
            actor.play(assets, &text(a), true);
            done
        }
        "walkto" | "runto" => {
            let clip = match args.get(1) {
                Some(c) => text(Some(c)),
                None if name == "runto" => "run".to_owned(),
                None => "walk".to_owned(),
            };
            if let Some(goal) = place(world, a) {
                walk_to(actor, assets, goal, &clip);
            } else {
                world.missing_targets += 1;
            }
            done
        }
        // A character runs a chain of nodes: `blindlyfollowpath(clip, flag, path)` or
        // `followpath(path)`. Waiting for the character waits for the end of the path.
        "blindlyfollowpath" | "followpath" if name != "followpath" || !world.ents[id].on_rails() => {
            let (clip, path) = match name {
                "blindlyfollowpath" => (text(a), args.get(2)),
                _ => (String::new(), a),
            };
            match world.entity_arg(path) {
                Some(first) => {
                    let nodes = world.chain_nodes(first).into_iter().map(|n| n.origin).collect::<VecDeque<_>>();
                    let clip = if clip.is_empty() { "walk".to_owned() } else { clip };
                    actor.play(assets, &clip, true);
                    actor.walk = Some(Walk { path: nodes, clip, after: None, careful: false, faces_enemy: false, stalled: 0., failed: false });
                }
                None if matches!(path, Some(Value::Entity(_) | Value::Str(_))) => world.missing_targets += 1,
                None => {}
            }
            done
        }
        "warpto" | "warp" => {
            if let Some(goal) = place(world, a) {
                world.ents[id].origin = goal;
                actor.walk = None;
            }
            // It takes the node's direction too, even one the map gave none (gamex86.dll
            // `0x100d2604`).
            if let Some(node) = world.entity_arg(a).filter(|node| world.ents[*node].class == "info_pathnode") {
                let ahead = super::world::map_angles(&world.ents[node].keys) * Vec3::X;
                actor.facing = ahead.y.atan2(ahead.x).to_degrees();
                actor.turn = None;
                world.ents[id].rotation = Quat::from_rotation_z(actor.facing.to_radians());
            }
            done
        }
        "turntowardsentity" | "lookat" if name == "turntowardsentity" => {
            if let Some(goal) = place(world, a) {
                let d = goal - world.ents[id].origin;
                actor.turn = Some(d.y.atan2(d.x).to_degrees());
            }
            done
        }
        "turntowardsplayer" => {
            let d = world.ents[world.player].origin - world.ents[id].origin;
            actor.turn = Some(d.y.atan2(d.x).to_degrees());
            done
        }
        "turntoangle" => {
            actor.turn = Some(float(a));
            done
        }
        "headwatch" | "headwatchtarget" | "lookat" | "watch" => {
            actor.head_target = world.entity_arg(a);
            done
        }
        "resethead" => {
            actor.head_target = None;
            done
        }
        "morph" => {
            actor.morph(&text(a), args.get(1).map(|v| float(Some(v)) / 100.));
            done
        }
        "unmorph" => {
            actor.unmorph(&text(a));
            done
        }
        "playdialog" | "simpleplaydialog" => {
            say(world, assets, id, Some(actor), &text(a));
            done
        }
        "stopdialog" => {
            actor.speak(None);
            world.ents[id].speaking_until = 0.;
            world.ents[id].remark_until = 0.;
            world.events.push(Event::StopVoices);
            done
        }
        "followrange" => {
            if let Some(brain) = &mut actor.brain {
                brain.follow_range.0 = float(a);
            }
            done
        }
        "followrangemin" => {
            if let Some(brain) = &mut actor.brain {
                brain.follow_range.1 = float(a);
            }
            done
        }
        "followcombatrange" | "followcombatrangemin" => {
            if let Some(brain) = &mut actor.brain {
                if name == "followcombatrange" {
                    brain.follow_combat_range.0 = float(a);
                } else {
                    brain.follow_combat_range.1 = float(a);
                }
            }
            done
        }
        "setactivationdelay" => {
            if let Some(brain) = &mut actor.brain {
                brain.activation.1 = float(a);
            }
            done
        }
        "startactivationtimer" => {
            if let Some(brain) = &mut actor.brain {
                brain.activation.0 = world.time;
            }
            done
        }
        "removeactorweapon" => {
            actor.weapon.clear();
            done
        }
        "attackplayer" => {
            if let Some(brain) = &mut actor.brain {
                brain.enemy = Some(world.player);
            }
            done
        }
        // `attack ( who [, force] )`: its enemy from now on, seen or not, until one of them dies or
        // its machine forgets it (gamex86.dll `0x100d30ec`). Without force, which no script asks
        // for, the game only draws its attention to them; that isn't done.
        "attack" => {
            let target = world.entity_arg(a).filter(|t| *t != id && !world.ents[*t].removed);
            if let (Some(target), Some(brain), true) = (target, &mut actor.brain, args.get(1).is_none_or(|v| float(Some(v)) != 0.)) {
                brain.ordered_against(target);
            }
            done
        }
        "setbehaviorpackage" => {
            if let Some(brain) = &mut actor.brain {
                brain.told_package = Some(text(a));
            }
            done
        }
        // What `CHECK_VAR` in its machine asks for (`0x100b9110`).
        "setvar" => {
            if let Some(brain) = &mut actor.brain {
                brain.words.insert(text(a).to_ascii_lowercase(), text(args.get(1)).to_ascii_lowercase());
            }
            done
        }
        "ai_on" => {
            actor.ai = true;
            done
        }
        "ai_off" => {
            actor.ai = false;
            // What it was in the middle of stops; the script takes over from here.
            if actor.walk.as_ref().is_some_and(|w| w.careful) {
                actor.walk = None;
                actor.rest(assets);
            }
            actor.torso = None;
            if let Some(brain) = &mut actor.brain {
                brain.master = None;
                brain.package = None;
            }
            done
        }
        "immortal" => {
            actor.set_flag("immortal", a.is_none_or(|v| float(Some(v)) != 0.));
            done
        }
        "nodamage" => {
            actor.invulnerable = a.is_none_or(|v| float(Some(v)) != 0.);
            done
        }
        "takedamage" => {
            actor.invulnerable = false;
            done
        }
        // `addcustomthread ( "damaged" , thread )`: run when it is hurt; an empty name clears it
        // (gamex86.dll `0x100bd470`); `meleehit` when a swing of its own lands.
        "addcustomthread" => {
            let kind = text(a).to_ascii_lowercase();
            let thread = text(args.get(1));
            let key = format!("{CUSTOM_THREAD}{kind}");
            if thread.is_empty() {
                world.ents[id].keys.remove(&key);
            } else {
                world.ents[id].keys.insert(key, thread);
            }
            done
        }
        "pushable" => {
            actor.pushable = a.is_none_or(|v| float(Some(v)) != 0.);
            done
        }
        "health" => {
            actor.health = float(a);
            actor.max_health = actor.max_health.max(actor.health);
            done
        }
        "gethealth" => Some(Reply::Value(Value::Float(actor.health))),
        "settendency" => {
            actor.tendencies.insert(text(a).to_ascii_lowercase(), args.get(1).map_or(1., |v| float(Some(v))));
            done
        }
        "giveactorweapon" => {
            actor.weapons.push(text(a));
            done
        }
        "ai_think" => done,
        "useactorweapon" => {
            actor.weapon = text(a).to_ascii_lowercase();
            done
        }
        "actortype" => {
            actor.actor_type = text(a).to_ascii_lowercase();
            done
        }
        "statemap" => {
            actor.statemap = text(a).replace('\\', "/").to_ascii_lowercase();
            done
        }
        // `setactorflag`, `disable`, `cripple`, `setturretmode`, `flags "+notarget"`...
        other => {
            let words: Vec<String> = args.iter().map(|v| text(Some(v))).collect();
            if actor.flag_command(other, &words) { done } else { None }
        }
    }
}

/// How long a script should wait for a clip to play out.
pub fn clip_wait(world: &World, assets: &mut Assets, value: Option<&Value>, clip: &str) -> Reply {
    let Some(id) = world.entity_arg(value) else { return Reply::Value(Value::Float(0.)) };
    let Some(actor) = &world.ents[id].actor else { return Reply::Value(Value::Float(0.)) };
    let name = clip.to_ascii_lowercase();
    let remaining = match &actor.body {
        Some(track) if track.name == name => track.animation.duration() - track.time.min(track.animation.duration()),
        _ => actor.clip_length(assets, &name).unwrap_or(0.),
    };
    Reply::Wait(Wake::Time(world.time + remaining))
}

/// Move, turn, animate and skin every character.
pub fn tick(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, camera: Vec3, dt: f32) {
    if let Some(solid) = solid {
        solid.bodies_off.set(true);
        solid.for_characters(true);
    }
    tick_all(world, assets, solid, camera, dt);
    if let Some(solid) = solid {
        solid.bodies_off.set(false);
        solid.for_characters(false);
    }
}

fn tick_all(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, camera: Vec3, dt: f32) {
    tick_cinematic(world, assets);
    for (effect, at) in std::mem::take(&mut world.bursts) {
        super::fx::burst(world, assets, &effect, at, Vec3::Z);
    }
    for shield in std::mem::take(&mut world.shields) {
        super::fx::shield(world, shield);
    }
    for (means, at, toward) in std::mem::take(&mut world.reflections) {
        let start = world.rules.files.reflection;
        let named = |kind: &str| start.and_then(|start| world.gameplay.object(&format!("{start}{kind}"))).and_then(|o| o.text("ModelName")).map(str::to_owned);
        if let Some(effect) = named(&means).or_else(|| named("default")) {
            super::fx::burst(world, assets, &effect, at, toward);
        }
    }
    run_spawners(world, assets, solid);
    super::arsenal::tick_flying(world, assets, solid, dt);
    world.hear_noises();
    super::arsenal::tick_pickups(world, assets);
    for (id, clip) in std::mem::take(&mut world.deaths) {
        let mut length = 0.;
        if let (Some(actor), Some(clip)) = (&mut world.ents[id].actor, clip) {
            actor.play(assets, &clip, false);
            length = actor.clip_length(assets, &clip).unwrap_or(0.);
        }
        super::remains::begin(world, assets, id, length);
    }
    let now = world.time;
    world.tracers.retain(|t| t.2 > now);
    let asked = world.remark_for_all.take();
    for id in 0..world.ents.len() {
        let Some(mut actor) = world.ents[id].actor.take() else { continue };
        if world.ents[id].removed {
            // What it held goes with it.
            if let Some(held) = actor.carried.take() {
                world.ents[held].removed = true;
            }
            actor.attached.clear();
            continue;
        }
        if let Some(context) = asked.filter(|_| actor.health > 0.) {
            super::talk::remark(world, assets, id, &mut actor, context);
        }
        super::talk::tick(world, assets, id, &mut actor);
        super::brain::think(world, assets, solid, id, &mut actor);
        let events = think(world, assets, solid, id, &mut actor, dt);
        for event in &events {
            apply_event(world, assets, id, &mut actor, solid, event);
        }
        if actor.stream.is_some() {
            super::brain::stream(world, assets, solid, id, &mut actor);
        }
        end_clip_loop(world, id, &mut actor);
        let e = &world.ents[id];
        let (origin, rotation, hidden) = (e.origin, e.rotation, e.hidden);
        let look = actor.head_target.and_then(|t| world.ents.get(t)).map(|target| {
            let raise = if target.class == "player" { crate::games::active().eye } else { 64. };
            rotation.inverse() * (target.origin + Vec3::Z * raise - origin)
        });
        let draw = !hidden && origin.distance(camera) < DRAW_DISTANCE;
        // ARENAVM_TRACE_FACE=<targetname>: print that character's face shapes as they change.
        if std::env::var("ARENAVM_TRACE_FACE").is_ok_and(|n| n.eq_ignore_ascii_case(&world.ents[id].name)) {
            println!("face {:7.2} {} at {:.0} draw {draw} {}", world.time, world.ents[id].name, world.ents[id].origin, actor.face_report());
            if std::env::var_os("ARENAVM_TRACE_SHAPES").is_some() {
                actor.shape_report().iter().for_each(|line| println!("shape {line}"));
            }
        }
        actor.skin(look, dt, draw);
        carry_weapon(world, assets, id, &mut actor, origin, rotation, hidden, draw);
        carry_attached(world, assets, id, &mut actor, hidden || !draw);
        world.ents[id].actor = Some(actor);
    }
    for (id, command, args) in std::mem::take(&mut world.clip_commands) {
        let args = args.iter().map(|a| a.trim_matches('"')).map(|a| a.parse().map_or_else(|_| Value::Str(a.to_owned()), Value::Float)).collect::<Vec<_>>();
        let _ = Binding { world, assets }.command(None, Some(id), &command, &args);
    }
    for (effect, at, toward, size) in std::mem::take(&mut world.spurts) {
        super::fx::burst_sized(world, assets, &effect, at, toward, size);
    }
    for e in world.ents.iter_mut().filter(|e| e.over_at.is_some_and(|t| t < world.time)) {
        e.removed = true;
    }
    super::remains::tick(world, assets);
    drop_loose(world);
    hang(world);
    push_aside(world, solid, dt);
    pushed_by_triggers(world, solid, dt);
    measure_beams(world, solid);
    super::fx::tick(world, solid, dt);
}

/// Measure the lines scripts ask about, and drop those they have stopped asking about.
fn measure_beams(world: &mut World, solid: Option<&Solid>) {
    let mut beams = std::mem::take(&mut world.beams);
    beams.retain(|(id, _), beam| world.time - beam.asked < 2. && !world.ents[*id].removed);
    for ((id, tag), beam) in &mut beams {
        let frame = super::fx::tag_frame(world, *id, world.ents[*id].actor.as_deref(), tag);
        let ahead = frame.axes * Vec3::X;
        beam.hits = super::arsenal::meets_first(world, solid, frame.at, ahead, beam.length, beam.target, *id);
    }
    world.beams = beams;
}

/// Characters in a push trigger go where it sends them (`World::push_at`): thrown, they fly
/// under the usual gravity until they land; blown, they slide along with it, and in the air keep
/// the speed it gave them (it sets their velocity: gamex86.dll `0x10318a39`). m4l1a's lurkers
/// wait in cubbies whose floors are pushers that throw them out into the bay.
fn pushed_by_triggers(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let Some(solid) = solid else { return };
    if dt <= 0. {
        return;
    }
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(actor) = &e.actor else { continue };
        if !actor.rig.is_actor() || actor.health <= 0. || e.hidden || e.removed || e.bound.is_some() || world.moved_by_script(id) {
            continue;
        }
        let origin = e.origin;
        let (center, half) = body_box(actor);
        let thrown = actor.thrown;
        let push = world.push_at(origin, center.z * 2., super::world::CHARACTERS);
        let velocity = match (thrown, push) {
            (_, Some(super::world::Push::Blow(v))) if solid.actor_footing(origin, center, half, 2.).is_none() => v,
            (Some(v), _) => v,
            (None, push) => match push {
                Some(super::world::Push::Throw(v)) => v,
                Some(super::world::Push::Blow(v)) => {
                    let to = origin + (v.truncate() * dt).extend(0.);
                    let trace = solid.sweep(origin + center, to + center, half);
                    if !trace.start_solid {
                        world.ents[id].origin = origin.lerp(to, trace.fraction);
                    }
                    continue;
                }
                None => continue,
            },
        };
        let velocity = velocity - Vec3::Z * crate::movement::GRAVITY * dt;
        let to = origin + velocity * dt;
        // It bumps into the player rather than coming down inside them.
        let velocity = if crowds(origin, to, world.stance(world.player)) { velocity.with_x(0.).with_y(0.) } else { velocity };
        let to = origin + velocity * dt;
        let trace = solid.sweep(origin + center, to + center, half);
        let mut next = Some(velocity);
        if trace.start_solid {
            next = None;
        } else {
            world.ents[id].origin = origin.lerp(to, trace.fraction);
            if trace.fraction < 1. {
                // Landed, or hit a wall and drops from there.
                next = if trace.normal.z > 0.7 { None } else { Some(Vec3::Z * velocity.z.min(0.)) };
            }
        }
        if let Some(actor) = &mut world.ents[id].actor {
            actor.thrown = next;
        }
    }
}

/// How far a character's body reaches to every side where it stops the player.
const BODY: f32 = 12.;

/// How near a character must be for the player to push it: touching, and a little more.
fn push_reach(half_width: f32) -> f32 {
    half_width + BODY + 7.
}

/// A character the player walks into gives way, as a body pushed would: it steps aside off the
/// player's line at the player's speed, or straight on when something stops that, if it is
/// `pushable` and not an enemy. Inferred from m3l2, where a teammate left with its AI off stands
/// in the only doorway the player has and the script makes it pushable again for that moment.
fn push_aside(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let push = world.player_push;
    if push.length_squared() < 0.01 || dt <= 0. {
        return;
    }
    let feet = world.ents[world.player].origin;
    // As fast as the player comes on, so they are not held to a walk behind it.
    let step = crate::games::active().run_speed * push.length() * dt;
    let reach = push_reach(crate::games::active().half_width);
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(actor) = &e.actor else { continue };
        if !actor.pushable || actor.actor_type == "enemy" || actor.health <= 0. || e.hidden || e.removed || !e.solid {
            continue;
        }
        let away = (e.origin - feet).truncate();
        // Touching: the bodies are boxes, so it is measured along each axis: by distance, one half stepped aside
        // (26 across, 27 ahead, 37 apart) still overlapped the player's box and held it up, with
        // nothing pushing it further (Chang in m1l1a's first corridor).
        if away.x.abs() > reach || away.y.abs() > reach || (e.origin.z - feet.z).abs() > 64. || away.normalize_or_zero().dot(push.normalize_or_zero()) < 0.3 {
            continue;
        }
        let origin = e.origin;
        let (center, half) = body_box(actor);
        let ahead = push.normalize_or_zero();
        let side = vec2(-ahead.y, ahead.x) * if ahead.perp_dot(away) >= 0. { 1. } else { -1. };
        // Out of the player's way first, to its own side; straight on only when that is blocked.
        // (Pushed straight on, a teammate in a corridor was driven ahead of the player all the
        // way along it, the player held up behind.)
        for dir in [side, (side + ahead).normalize(), ahead, -side] {
            let moved = origin + (dir * step).extend(0.);
            let clear = solid.is_none_or(|s| s.sweep(origin + center, moved + center, half).fraction >= 1.);
            if clear {
                world.ents[id].origin = moved;
                break;
            }
        }
    }
}

/// The weapon a character holds rides on its hand, and changes when it does.
#[allow(clippy::too_many_arguments)]
fn carry_weapon(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, origin: Vec3, rotation: Quat, hidden: bool, draw: bool) {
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
fn carry_attached(world: &mut World, assets: &mut Assets, id: usize, actor: &mut Actor, hidden: bool) {
    let (origin, rotation, alpha) = (world.ents[id].origin, world.ents[id].rotation, world.ents[id].alpha);
    let mut list = std::mem::take(&mut actor.attached);
    for a in &mut list {
        let shown = a.ent.filter(|e| world.ents[*e].class == ATTACHED && !world.ents[*e].removed);
        let ent = shown.unwrap_or_else(|| {
            let model = super::fx::model_path(&a.model);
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
fn drop_loose(world: &mut World) {
    let held: std::collections::BTreeSet<usize> = world.ents.iter().filter_map(|e| e.actor.as_ref()).flat_map(|a| a.attached.iter().filter_map(|a| a.ent)).collect();
    for (id, e) in world.ents.iter_mut().enumerate() {
        if e.class == ATTACHED && !held.contains(&id) {
            e.removed = true;
        }
    }
}

/// How near a character's own walk comes to the player: the two bodies' half widths (15 and 12)
/// and a little room, so neither can end up inside the other (assumed distance).
pub(super) const PERSONAL_SPACE: f32 = 40.;

/// Would a step from `from` to `to` take a body into the player's space at `player`? Only steps
/// that close in count, so one already too near can always step away.
pub(super) fn crowds(from: Vec3, to: Vec3, player: Vec3) -> bool {
    let before = from.truncate().distance(player.truncate());
    let after = to.truncate().distance(player.truncate());
    after < PERSONAL_SPACE && after < before && (to.z - player.z).abs() < 80.
}

fn think(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, actor: &mut Actor, dt: f32) -> Vec<ClipEvent> {
    // A hidden character's clips run on, or a machine waiting for one to end would wait for ever.
    // Of its events only those that say what becomes of it count, as a lurker blown apart hides at
    // once and is removed a frame on, and m9l2's scene shows a character its clip hid; what would be
    // seen or heard is dropped (assumed).
    let mut events = actor.advance(dt);
    if world.ents[id].hidden {
        events.retain(|e| said_to_itself(&e.command));
    }
    let origin = world.ents[id].origin;
    let (body_middle, body_half) = body_box(actor);
    let mut arrived = false;
    let speed = actor.body.as_ref().map_or(0., |t| actors::rig::travel_speed(&t.animation));
    if let Some(walk) = &mut actor.walk {
        let speed = if speed > 1. { speed } else { 90. };
        let step = speed * dt;
        let careful = walk.careful;
        while walk.path.front().is_some_and(|p| (*p - origin).truncate().length() <= step.max(4.)) {
            walk.path.pop_front();
        }
        match walk.path.front() {
            Some(next) => {
                let d = (*next - origin).truncate();
                let enemy = actor.brain.as_ref().and_then(|b| b.enemy).filter(|_| walk.faces_enemy);
                let ahead = enemy.map_or(d, |e| (world.stance(e) - origin).truncate());
                let want = ahead.y.atan2(ahead.x).to_degrees();
                actor.facing = actors::turn_towards(actor.facing, want, actors::turn_rate_for(actor.turn_speed) * dt);
                let mut moved = origin + (d.normalize_or_zero() * step).extend(0.);
                if careful {
                    // Doors take a moment to open, so stop and wait before calling it blocked.
                    let blocked = solid.is_some_and(|s| {
                        let (middle, half) = actors::nav::STEP_BODY;
                        s.sweep(origin + middle, moved + middle, half).fraction < 1.
                    });
                    // The player is a body in the way too: a character's own walk never takes it
                    // into the player. One walking to where the player stands (following, closing
                    // in, a node the player is on) is there; anyone else waits for the way to clear.
                    let player = world.ents[world.player].origin;
                    let crowding = crowds(origin, moved, player);
                    if crowding && walk.path.back().is_some_and(|end| end.truncate().distance(player.truncate()) < PERSONAL_SPACE * 2.) {
                        arrived = true;
                        moved = origin;
                    } else if blocked || crowding {
                        // ARENAVM_TRACE_WALK: print what holds a walker up, once it has for a second.
                        if walk.stalled < 1. && walk.stalled + dt >= 1. && std::env::var_os("ARENAVM_TRACE_WALK").is_some() {
                            let ahead = d.normalize_or_zero().extend(0.) * 16.;
                            let points = (24..80).step_by(8).flat_map(|z| [0., 1.].map(|n| origin + ahead * n + Vec3::Z * z as f32)).collect::<Vec<_>>();
                            let (middle, half) = actors::nav::STEP_BODY;
                            let inside = solid.is_some_and(|s| s.sweep(origin + middle, origin + middle, half).start_solid);
                            println!("walk {:7.2} #{id} {} held at {origin:.0} going to {next:.0}: {} in the way: {:?}", world.time, world.ents[id].name, if crowding { "the player" } else if inside { "something solid it stands in" } else { "something solid" }, world.solid_at(&points));
                        }
                        walk.stalled += dt;
                        walk.failed = walk.stalled > 2.;
                        moved = origin;
                    } else {
                        walk.stalled = 0.;
                    }
                }
                // Scripted walks are trusted to be clear; they only follow the floor.
                match solid.and_then(|s| s.actor_footing(moved, body_middle, body_half, 32.)) {
                    Some(feet) => moved = feet,
                    None => moved.z += (next.z - moved.z).clamp(-step, step),
                }
                world.ents[id].origin = moved;
            }
            None => arrived = true,
        }
    }
    if arrived {
        actor.walk = None;
        actor.rest(assets);
    }
    let held = world.ents[id].bound.is_some() || world.moved_by_script(id);
    if let (Some(drift), None, Some(track), false) = (actor.drift, &actor.walk, &actor.body, held) {
        let way = match drift {
            actors::Drift::Clip if track.done() && !track.looping => Vec2::ZERO,
            actors::Drift::Clip => Vec2::from_angle(actor.facing.to_radians()).rotate(actors::rig::travel(&track.animation).truncate()),
            actors::Drift::Heading(heading) => Vec2::from_angle(heading.to_radians()) * speed,
        };
        let to = origin + (way * dt).extend(0.);
        let (middle, half) = actors::nav::STEP_BODY;
        let blocked = solid.is_some_and(|s| s.sweep(origin + middle, to + middle, half).fraction < 1.) || crowds(origin, to, world.ents[world.player].origin);
        if !blocked {
            // Not off an edge: only where there is floor within a step.
            let feet = solid.map_or(Some(to), |s| s.actor_footing(to, body_middle, body_half, 32.));
            if let Some(feet) = feet {
                world.ents[id].origin = feet;
            }
        }
    }
    // A walker held up stands still rather than walking on the spot, and walks again when it can.
    if let Some(walk) = &actor.walk {
        let clip = walk.clip.to_ascii_lowercase();
        let walking = actor.body.as_ref().is_some_and(|t| t.name == clip);
        let waiting = walk.careful && walk.stalled > 0.;
        if waiting && walking {
            actor.rest(assets);
        } else if !waiting && !walking && walk.careful {
            let clip = walk.clip.clone();
            actor.play(assets, &clip, true);
        }
    }
    // A character left in the air with its AI on, as a flying creature that lands where its
    // flight ended (m4l1a's swarm), falls to the floor at FALL_SPEED (assumed); one a script
    // holds (bound, moving, walking) or with its AI off stays where it is put, and so does one that can `fly` (m11l3b's serpent).
    // One still standing where it started, on a brush that isn't solid, keeps that footing: see `held_since_the_start`.
    let e = &world.ents[id];
    if actor.ai && !actor.flag("fly") && actor.brain.is_some() && actor.walk.is_none() && actor.thrown.is_none() && e.bound.is_none() && !world.moved_by_script(id) && !e.hidden && actor.health > 0. {
        if let Some(solid) = solid {
            let drop = FALL_SPEED * dt;
            // Only towards a floor: with none below (a void, a test's open space) it stays.
            let floor = solid.sweep(origin + body_middle, origin + body_middle - Vec3::Z * 4096., body_half).fraction < 1.;
            if floor && solid.actor_footing(origin, body_middle, body_half, 2.).is_none() && !world.held_since_the_start(id) {
                let below = origin - Vec3::Z * drop;
                let trace = solid.sweep(origin + body_middle, below + body_middle, body_half);
                if !trace.start_solid {
                    world.ents[id].origin = origin.lerp(below, trace.fraction);
                }
            }
        }
    }
    if let Some(want) = actor.turn {
        actor.facing = actors::turn_towards(actor.facing, want, actors::turn_rate_for(actor.turn_speed) * dt);
        // Angles past 180 (`turntoangle 280`) are the same heading as their negative.
        let off = (actors::turn_towards(actor.facing, want, 1.) - want).rem_euclid(360.);
        if off.min(360. - off) < 0.5 {
            actor.facing = want;
            actor.turn = None;
        }
    }
    if actor.walk.is_some() || actor.turn.is_some() {
        world.ents[id].rotation = Quat::from_rotation_z(actor.facing.to_radians());
    }
    events
}

impl Ent {
    /// Whether a shot finds it although it isn't drawn. `hide` only stops a thing being drawn
    /// (gamex86.dll `0x101f1d00`); scripts say `notsolid` as well when it should be out of the way.
    /// The welds of mission 5's gas vents are hidden until the phaser has been over them. Hidden
    /// characters are left out of this: not all of those scripts hide were checked.
    pub(super) fn takes_shots_unseen(&self) -> bool {
        self.solid && self.actor.is_none() && self.bound_bone.is_none() && !self.on_damage.is_empty()
    }
    /// A living character scripts made `notsolid`: shots and swings go through them. The command
    /// clears the entity's solid type (gamex86.dll `0x101f1c00`); that shots go by it is assumed, as
    /// they are traced in the game's own program. The scripts count on it: m11l3b's serpent is made
    /// solid only while up, and m6-exterior's saboteurs, never quite dead, drift away without it.
    pub(super) fn lets_shots_by(&self) -> bool {
        !self.solid && self.actor.as_ref().is_some_and(|a| a.rig.is_actor() && a.health > 0.)
    }
    pub(super) fn damage_bounds(&self, world: &World) -> Option<(Vec3, Vec3)> {
        world.damage_bounds_of(self)
    }
}

/// Kept with a script object's keys: its `ondamage` has run since it was given.
pub(super) const WENT_OFF: &str = "went_off";
/// `allowattackfromotherscriptobjects ( 0 )`: other script objects and their explosions don't harm it
/// (gamex86.dll `0x102e5055`).
pub(super) const NO_SCRIPT_HARM: &str = "no_script_harm";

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
        self.spurts.push((super::fx::model_path(&effect), at, toward, size));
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
            if script_object {
                // Its scripts read what is left with `gethealth`, and change or remove it. That
                // the engine never removes it at no health is assumed.
                let e = &mut self.ents[target];
                if let Some(left) = e.durability.as_mut().filter(|_| e.handles_damage) {
                    *left -= amount;
                }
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
                    self.ents[target].removed = true;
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
        let foe = |id: usize, e: &Ent| e.solid && !spared.contains(&id) && e.actor.as_ref().is_some_and(|a| a.ai);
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
                let head = self.ents[id].actor.is_some().then_some(chest + Vec3::Z * 20.);
                // And one as large as a house has its chest elsewhere.
                let body = self.ents[id].actor.as_ref().and_then(|a| a.drawn_bounds()).map(|(lo, hi)| self.ents[id].origin + self.ents[id].rotation * ((lo + hi) * 0.5));
                let clear = |p: &Vec3| super::arsenal::trace(self, solid, eye, (*p - eye).normalize_or_zero(), reach, self.player).1 == Some(id);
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
        middle - super::brain::HEIGHT
    }
    /// The box a shot can hit on something that breaks or reacts.
    pub fn damage_bounds_of(&self, e: &Ent) -> Option<(Vec3, Vec3)> {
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
    /// Boxes for characters near a point. Only people stop a walker; props have their own hulls.
    pub fn body_colliders(&self, near: Vec3) -> Vec<crate::collision::Collider> {
        self.ents
            .iter()
            .filter(|e| e.solid && !e.hidden && !e.removed && e.origin.distance(near) < 256.)
            .filter(|e| e.actor.as_ref().is_some_and(|a| a.rig.is_actor() && a.health > 0.))
            // One the player is already inside (a script put it there, or it was pushed in) does
            // not hold the player: they can walk out of it rather than being stuck.
            .filter(|e| {
                let off = (e.origin - near).abs();
                let reach = BODY + crate::games::active().half_width;
                !(off.x < reach && off.y < reach && off.z < 80.)
            })
            .map(|e| crate::collision::Collider::box_bounds(e.origin + vec3(-BODY, -BODY, 0.), e.origin + vec3(BODY, BODY, 80.)))
            .collect()
    }
    /// Is anyone walking close by? Doors open for them too.
    pub fn walker_near(&self, min: Vec3, max: Vec3) -> bool {
        self.ents.iter().any(|e| {
            !e.removed
                && !e.hidden
                && e.actor.as_ref().is_some_and(|a| a.walk.is_some())
                && crate::arena::movers::near(e.origin, min, max, 96.)
        })
    }
    /// `createcinematic`: an object scripts hold on to, and the file behind it.
    pub fn create_cinematic(&mut self, assets: &mut Assets, name: &str) -> usize {
        let key = name.to_ascii_lowercase();
        let parsed = self.read_cinematic(assets, &key);
        self.add_named(Ent {
            name: format!("cinematic:{key}"),
            class: "cinematic".into(),
            cin: Some(Rc::new(parsed)),
            ..Default::default()
        })
    }
    /// The `.cin` file behind a cinematic object, read again for one restored from a save (a
    /// save holds only its name).
    pub fn read_cinematic(&mut self, assets: &mut Assets, key: &str) -> Cin {
        let file = self.rules.files.scenes.and_then(|folder| assets.read(&format!("{folder}{key}.cin")).ok());
        file.map(|b| cin::parse(&String::from_utf8_lossy(&b))).unwrap_or_else(|| {
            *self.unknown.entry(format!("missing cinematic {key}")).or_default() += 1;
            Cin::default()
        })
    }
    /// `beginCinematic`: the cast takes its marks and the cameras take over.
    pub fn begin_cinematic(&mut self, assets: &mut Assets, id: usize, origin: &str) {
        let Some(data) = self.ents[id].cin.clone() else { return };
        self.end_cinematic(false);
        let (place, yaw) = data
            .origins
            .iter()
            .find(|(n, ..)| *n == origin.to_ascii_lowercase())
            .or(data.origins.first())
            .map_or((Vec3::ZERO, 0.), |(_, p, y)| (*p, *y));
        let turn = Quat::from_rotation_z(yaw.to_radians());
        let mut length = 0f32;
        let mut cast = Vec::new();
        for member in &data.actors {
            let at = place + turn * member.origin;
            let facing = yaw + member.yaw;
            let existing = (!member.always_spawn).then(|| self.lookup_public(&member.name)).flatten();
            let who = match existing {
                Some(who) => who,
                None => {
                    let who = self.add_named(Ent {
                        name: member.name.clone(),
                        class: "actor".into(),
                        solid: false,
                        ..Default::default()
                    });
                    let Some(rig) = rig_for(self, assets, &member.tiki) else { continue };
                    give_body(self, assets, who, rig, 1., None);
                    who
                }
            };
            let e = &mut self.ents[who];
            e.origin = at;
            e.rotation = Quat::from_rotation_z(facing.to_radians());
            e.hidden = false;
            if let Some(mut actor) = e.actor.take() {
                actor.facing = facing;
                actor.walk = None;
                actor.ai = false;
                if actor.play(assets, &member.anim, false) {
                    length = length.max(actor.clip_length(assets, &member.anim).unwrap_or(0.));
                }
                self.ents[who].actor = Some(actor);
            }
            cast.push((who, member.remove_after));
        }
        let mut paths = BTreeMap::new();
        for (camera, file) in &data.cameras {
            let path = format!("cams/{file}.kfc");
            if let Ok(bytes) = assets.read(&path) {
                paths.insert(camera.clone(), Rc::new(cin::parse_kfc(&String::from_utf8_lossy(&bytes))));
            }
        }
        let mut cuts = Vec::new();
        let mut fades = Vec::new();
        for cut in &data.cuts {
            if let Some(path) = paths.get(&cut.camera) {
                cuts.push((cut.frame, path.clone()));
            }
            fades.push((cut.frame, cut.fade_out / CIN_RATE, cut.fade_in / CIN_RATE));
        }
        cuts.sort_by_key(|c| c.0);
        fades.sort_by_key(|c| c.0);
        length = cuts.iter().map(|(_, p)| p.len() as f32 / CIN_RATE).fold(length, f32::max);
        self.cin_run = Some(CinRun { ent: id, start: self.time, length, origin: place, yaw, cast, cuts, fades, next_fade: 0 });
    }
    /// The cinematic is over, by running out or by being told. Its cast leaves as written.
    pub fn end_cinematic(&mut self, run_thread: bool) {
        let Some(run) = self.cin_run.take() else { return };
        for (who, remove) in run.cast {
            if remove {
                self.ents[who].removed = true;
            }
        }
        if run_thread {
            let thread = self.ents[run.ent].on_end.clone();
            self.start_thread(&thread, None);
        }
    }
}

fn tick_cinematic(world: &mut World, _assets: &mut Assets) {
    let now = world.time;
    let Some(run) = &mut world.cin_run else { return };
    let frame = run.frame(now);
    if now - run.start >= run.length {
        world.end_cinematic(true);
        return;
    }
    let mut fade = None;
    while let Some(&(at, out, into)) = run.fades.get(run.next_fade) {
        if at as f32 > frame {
            break;
        }
        run.next_fade += 1;
        if into > 0. {
            fade = Some(Fade { from: 1., to: 0., start: now, time: into, colour: Vec3::ZERO });
        } else if out > 0. {
            fade = Some(Fade { from: 0., to: 1., start: now, time: out, colour: Vec3::ZERO });
        }
    }
    if fade.is_some() {
        world.set_fade(fade);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::actors::fsm::{expand, StateMap};

    fn world() -> (World, Assets) {
        let mut world = World::default();
        world.player_health = 100.;
        world.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        (world, Assets::fixture())
    }

    fn cast(world: &mut World, assets: &mut Assets, clips: &[(&str, usize)], actor_type: &str, map: Option<&str>) -> usize {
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

    fn run(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, seconds: f32) {
        for _ in 0..(seconds * 20.) as usize {
            world.time += 0.05;
            tick(world, assets, solid, Vec3::ZERO, 0.05);
        }
    }

    #[test]
    fn a_scripted_walk_ends_at_its_goal_and_waiters_are_released() {
        let (mut world, mut assets) = world();
        let id = cast(&mut world, &mut assets, &[("idle", 10), ("walk", 10)], "", None);
        let goal = vec3(100., 0., 0.);
        let mut actor = world.ents[id].actor.take().unwrap();
        walk_to(&mut actor, &mut assets, goal, "walk");
        world.ents[id].actor = Some(actor);
        assert!(world.busy(id), "scripts wait on a walker");
        run(&mut world, &mut assets, None, 5.);
        assert!(!world.busy(id));
        assert!(world.ents[id].origin.distance(goal) < 8., "{:?}", world.ents[id].origin);
        assert_eq!(world.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "idle", "rests on arrival");
    }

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
    fn a_script_sets_a_doors_stay_open_time_and_use_sound() {
        let (mut world, mut assets) = world();
        let door = world.add_named(Ent { name: "door".into(), class: "func_door".into(), model: Some(3), ..Default::default() });
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let _ = binding.command(None, Some(door), "wait", &[Value::Float(-1.)]);
        let _ = binding.command(None, Some(door), "noise", &[Value::Str("sound/doors/door_locked.wav".into())]);
        assert!(world.events.iter().any(|e| matches!(e, Event::DoorWait(3, w) if *w == -1.)));
        assert!(world.events.iter().any(|e| matches!(e, Event::DoorNoise(3, n) if n.ends_with("door_locked.wav"))));
    }

    #[test]
    fn get_next_entity_walks_the_entities_of_one_name() {
        let (mut world, mut assets) = world();
        let a = world.add_named(Ent { name: "door1open".into(), class: "trigger_use".into(), ..Default::default() });
        let _other = world.add_named(Ent { name: "door2open".into(), class: "trigger_use".into(), ..Default::default() });
        let b = world.add_named(Ent { name: "door1open".into(), class: "trigger_use".into(), ..Default::default() });
        let mut binding = Binding { world: &mut world, assets: &mut assets };
        let next = |binding: &mut Binding<'_>, e: usize| Some(binding.command(None, None, "getnextentity", &[Value::Entity(e)]));
        assert!(matches!(next(&mut binding, a), Some(Reply::Value(Value::Entity(x))) if x == b));
        assert!(matches!(next(&mut binding, b), Some(Reply::Value(Value::Null))));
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
    fn a_script_holds_a_body_on_one_frame_of_a_clip() {
        let (mut world, mut assets) = world();
        let actor = Actor::new(Rc::new(Rig::fixture(&[("idle", 4), ("death", 40)])), 1.);
        let id = world.add_named(Ent { name: "boss".into(), actor: Some(Box::new(actor)), ..Default::default() });
        let _ = Binding { world: &mut world, assets: &mut assets }.command(None, Some(id), "setframe", &[Value::Float(20.), Value::Str("death".into())]);
        let actor = world.ents[id].actor.as_mut().expect("still there");
        actor.advance(1.);
        let track = actor.body.as_ref().expect("in a clip");
        assert_eq!(track.name, "death");
        assert!((track.time - 20. * track.animation.frame_time).abs() < 1e-4 && actor.held());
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
    fn a_character_standing_on_a_lift_rides_it() {
        let (mut world, mut assets) = world();
        let id = cast(&mut world, &mut assets, &[("idle", 10)], "", None);
        let other = cast(&mut world, &mut assets, &[("idle", 10)], "", None);
        world.ents[other].origin = vec3(500., 0., 0.);
        let collider = crate::collision::Collider::fixture(vec3(-50., -50., -20.), vec3(50., 50., 0.));
        let lift = world.add_named(Ent { name: "lift".into(), class: "script_object".into(), solid: true, collider: Some(collider), ..Default::default() });
        world.ents[lift].pending = Some((vec3(0., 0., -200.), Vec3::ZERO));
        world.ents[lift].move_time = 2.;
        for _ in 0..40 {
            world.tick(0.1, vec3(1000., 0., 0.), false);
        }
        assert!((world.ents[lift].origin.z + 200.).abs() < 0.01);
        assert!((world.ents[id].origin.z + 200.).abs() < 0.5, "{:?}", world.ents[id].origin);
        assert_eq!(world.ents[other].origin, vec3(500., 0., 0.), "one standing elsewhere stays");
    }

    #[test]
    fn a_character_placed_a_little_over_a_lift_rides_it_in_small_steps() {
        // m1l1a's lift scene: Chang is warped 2 units over the floor with his AI off, and the
        // lift comes down in many short moves at the frame rate of a live window.
        let (mut world, mut assets) = world();
        let id = cast(&mut world, &mut assets, &[("idle", 10)], "", None);
        world.ents[id].actor.as_mut().unwrap().ai = false;
        world.ents[id].origin = vec3(0., 0., 406.);
        let collider = crate::collision::Collider::fixture(vec3(-50., -50., 384.), vec3(50., 50., 404.));
        let lift = world.add_named(Ent { name: "lift".into(), class: "script_object".into(), solid: true, collider: Some(collider), ..Default::default() });
        let mut frame = 0;
        for step in 0..40 {
            world.ents[lift].pending = Some((vec3(0., 0., -0.37 - step as f32 * 0.113), Vec3::ZERO));
            world.ents[lift].move_time = 0.05;
            for _ in 0..7 {
                frame += 1;
                world.tick(0.0071 + (frame % 3) as f32 * 0.0013, vec3(1000., 0., 0.), false);
            }
        }
        assert!(world.ents[lift].origin.z < -100., "{:?}", world.ents[lift].origin);
        assert!((world.ents[id].origin.z - (406. + world.ents[lift].origin.z)).abs() < 0.5, "lift {:?} rider {:?}", world.ents[lift].origin, world.ents[id].origin);
    }

    #[test]
    fn a_walker_goes_at_the_speed_its_clip_travels() {
        let (mut world, mut assets) = world();
        let id = cast(&mut world, &mut assets, &[("walk", 10)], "", None);
        let mut actor = world.ents[id].actor.take().unwrap();
        walk_to(&mut actor, &mut assets, vec3(1000., 0., 0.), "walk");
        world.ents[id].actor = Some(actor);
        run(&mut world, &mut assets, None, 1.);
        // The fixture's frames each travel 5 units, 20 frames a second.
        assert!((world.ents[id].origin.x - 100.).abs() < 6., "{:?}", world.ents[id].origin);
    }

    #[test]
    fn the_skin_follows_the_character_scale() {
        let rig = Rc::new(Rig::fixture(&[("idle", 4)]));
        let mut actor = Actor::new(rig, 2.);
        let handle = Rc::new(std::cell::RefCell::new(actors::LiveSurface { positions: vec![], min: Vec3::ZERO, max: Vec3::ZERO }));
        actor.live = vec![handle.clone()];
        actor.skin(None, 0., true);
        let surface = handle.borrow();
        assert_eq!(surface.positions, [vec3(0., 0., 2.), vec3(2., 0., 2.), vec3(4., 0., 2.)]);
        assert_eq!((surface.min, surface.max), (vec3(0., 0., 2.), vec3(4., 0., 2.)));
    }

    const MACHINE: &str = "state START\n{\n states\n {\n FIGHT : HAVE_ENEMY\n WAIT : default\n }\n}\nstate WAIT\n{\n states\n {\n FIGHT : HAVE_ENEMY\n }\n}\nstate FIGHT\n{\n states\n {\n WAIT : !HAVE_ENEMY\n }\n}\n";

    fn master_state(world: &World, id: usize) -> String {
        let brain = world.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap();
        let layer = brain.master.as_ref().unwrap();
        layer.map.states[layer.state].name.clone()
    }

    #[test]
    fn an_enemy_notices_the_player_only_when_it_can_see_them() {
        let open = Solid::fixture(&[]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
        w.ents[0].origin = vec3(500., 0., 0.);
        run(&mut w, &mut assets, Some(&open), 1.);
        assert_eq!(master_state(&w, id), "FIGHT");
        assert_eq!(w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy, Some(0));

        let wall = Solid::fixture(&[(vec3(200., -500., -100.), vec3(220., 500., 500.))]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
        w.ents[0].origin = vec3(500., 0., 0.);
        run(&mut w, &mut assets, Some(&wall), 1.);
        assert_eq!(master_state(&w, id), "WAIT", "the wall hides the player");

        // It sees 75 degrees either side of the way it faces, and 1536 units (gamex86.dll
        // `0x10119edc`): not behind it, and not past that.
        for (at, why) in [(vec3(-500., 0., 0.), "behind it"), (vec3(100., -500., 0.), "off to the side, 79 degrees out"), (vec3(1600., 0., 0.), "too far")] {
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
            w.ents[0].origin = at;
            run(&mut w, &mut assets, Some(&open), 1.);
            assert_eq!(master_state(&w, id), "WAIT", "{why}");
        }
    }

    #[test]
    fn ranges_are_strict_and_height_bands_go_flat() {
        let open = Solid::fixture(&[]);
        let machine = |cond: &str| format!("state START\n{{\n states\n {{\n NEAR : {cond}\n }}\n}}\nstate NEAR\n{{\n states\n {{\n }}\n}}\n");
        let near = |cond: &str, player: Vec3| {
            let (mut w, mut assets) = world();
            let m = machine(cond);
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(Box::leak(m.into_boxed_str())));
            w.ents[0].origin = player;
            run(&mut w, &mut assets, Some(&open), 0.5);
            master_state(&w, id) == "NEAR"
        };
        assert!(!near("PLAYER_RANGE ( 100 )", vec3(100., 0., 0.)), "strictly nearer");
        assert!(near("PLAYER_RANGE ( 100 )", vec3(99., 0., 0.)));
        assert!(!near("PLAYER_RANGE ( 100 , 32 )", vec3(50., 0., 40.)), "above the band");
        assert!(near("PLAYER_RANGE ( 100 , 32 )", vec3(99., 0., 30.)), "within the band, measured flat");
    }

    #[test]
    fn a_tripwire_sees_the_player_only_in_its_line_and_before_a_wall() {
        let (mut w, mut assets) = world();
        let wire = w.add_named(super::super::world::Ent { name: "wire".into(), rotation: Quat::IDENTITY, origin: vec3(0., 0., 40.), ..Default::default() });
        let wall = Solid::fixture(&[(vec3(50., -100., -100.), vec3(60., 100., 200.))]);
        let open = Solid::fixture(&[]);
        for (solid, at, seen) in [(&open, vec3(100., 0., 0.), 1.), (&open, vec3(100., 60., 0.), 0.), (&wall, vec3(100., 0., 0.), 0.), (&open, vec3(400., 0., 0.), 0.)] {
            let player = w.player;
            w.ents[player].origin = at;
            let mut ask = |w: &mut World| Binding { world: w, assets: &mut assets }.command(None, Some(wire), "tracehitsentity", &[Value::Str("tag_horizontal".into()), Value::Float(300.), Value::Entity(player)]);
            ask(&mut w);
            measure_beams(&mut w, Some(solid));
            let Reply::Value(Value::Float(hit)) = ask(&mut w) else { panic!("no answer") };
            assert_eq!(hit, seen, "player at {at}");
        }
    }

    #[test]
    fn the_player_is_turned_by_so_much_and_a_class_is_killed_but_for_one() {
        let (mut w, mut assets) = world();
        let (a, b) = (cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None), cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None));
        w.arsenal.forward = Vec3::Y;
        let player = w.player;
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        let Reply::Value(Value::Vector(angles)) = binding.command(None, Some(player), "getangles", &[]) else { panic!("no angles") };
        assert!((angles.y - 90.).abs() < 0.01);
        binding.command(None, Some(player), "turn", &[Value::Float(-90.), Value::Float(0.)]);
        binding.command(None, None, "killclass", &[Value::Str("Actor".into()), Value::Entity(b)]);
        let (pitch, yaw) = w.player_turn.unwrap();
        assert!(pitch.abs() < 0.01 && yaw.abs() < 0.01, "{pitch} {yaw}");
        let health = |id: usize| w.ents[id].actor.as_ref().unwrap().health;
        assert!(health(a) <= 0. && health(b) > 0.);
    }

    #[test]
    fn rotate_to_entity_turns_at_its_speed_until_it_faces_the_target() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n Behavior RotateToEntity ( 15 , \"idle\" , \"player\" )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(machine));
        w.ents[0].origin = vec3(0., 500., 0.);
        // A quarter turn at 15 (90 degrees a second here) takes about a second, not 15.
        run(&mut w, &mut assets, Some(&open), 0.5);
        assert_eq!(master_state(&w, id), "START", "still turning");
        run(&mut w, &mut assets, Some(&open), 1.5);
        assert_eq!(master_state(&w, id), "DONE");
        let facing = w.ents[id].actor.as_ref().unwrap().facing;
        assert!((facing - 90.).abs() < 1.5, "{facing}");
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
    fn a_side_is_clear_with_room_and_floor_there() {
        // A wall 40 units to its left; floor everywhere.
        let solid = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.)), (vec3(-100., 40., 0.), vec3(100., 60., 200.))]);
        let machine = |cond: &str| format!("state START\n{{\n states\n {{\n YES : {cond}\n }}\n}}\nstate YES\n{{\n states\n {{\n }}\n}}\n");
        let clear = |cond: &str| {
            let (mut w, mut assets) = world();
            let m = machine(cond);
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(Box::leak(m.into_boxed_str())));
            w.ents[0].origin = vec3(-1000., 0., 0.);
            run(&mut w, &mut assets, Some(&solid), 0.3);
            master_state(&w, id) == "YES"
        };
        assert!(!clear("LEFT_CLEAR ( 64 )"), "the wall");
        assert!(clear("RIGHT_CLEAR ( 64 )"));
        assert!(clear("REAR_CLEAR ( 64 )"));
    }

    #[test]
    fn a_watch_told_to_ends_with_its_clip() {
        let open = Solid::fixture(&[]);
        let state = |once: u8| {
            let machine = format!("state START\n{{\n behavior WatchEntity ( 100 , 20 , \"wave\" , {once} , \"wave\" )\n states\n {{\n OVER : BEHAVIOR_SUCCESS\n }}\n}}\nstate OVER\n{{\n states\n {{\n }}\n}}\n");
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4), ("wave", 8)], "enemy", Some(&machine));
            w.ents[0].origin = vec3(500., 0., 0.);
            run(&mut w, &mut assets, Some(&open), 4.);
            master_state(&w, id)
        };
        assert_eq!(state(1), "OVER");
        assert_eq!(state(0), "START", "without it, its time counts");
    }
    #[test]
    fn scripts_can_ask_whether_a_character_is_alive() {
        let (mut w, mut assets) = world();
        let cast = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let actor = w.ents[cast].actor.take();
        let id = w.add_named(Ent { name: "patrol6".into(), actor, ..Default::default() });
        let alive = |w: &mut World, assets: &mut Assets, name: &str| {
            let reply = Binding { world: w, assets }.command(None, None, "isactoralive", &[Value::Str(name.into())]);
            matches!(reply, Reply::Value(Value::Float(yes)) if yes == 1.)
        };
        assert!(alive(&mut w, &mut assets, "Patrol6"));
        assert!(!alive(&mut w, &mut assets, "patrol7"), "never there");
        w.ents[id].actor.as_mut().unwrap().health = 0.;
        assert!(!alive(&mut w, &mut assets, "patrol6"));
    }

    #[test]
    fn a_characters_likeness_is_a_prop_and_one_spawned_by_file_is_live() {
        let (mut w, mut assets) = world();
        let mut rig = Rig::fixture(&[("idle", 4)]);
        rig.classname = "actor".into();
        w.rigs.insert("models/char/lurker.tik".into(), Some(Rc::new(rig)));
        let mut spawn = |words: &[&str]| {
            let words = words.iter().map(|word| Value::Str((*word).into())).collect::<Vec<_>>();
            let Reply::Value(Value::Entity(id)) = (Binding { world: &mut w, assets: &mut assets }).command(None, None, "spawn", &words) else { panic!("an entity") };
            (w.ents[id].class.clone(), w.ents[id].on_rails())
        };
        assert_eq!(spawn(&["script_model", "model", "char/lurker.tik"]), ("script_model".to_owned(), true));
        assert_eq!(spawn(&["char/lurker.tik"]), ("actor".to_owned(), false));
    }
    #[test]
    fn a_model_can_be_spawned_by_its_file() {
        let (mut w, mut assets) = world();
        w.rigs.insert("models/char/snake.tik".into(), Some(Rc::new(Rig::fixture(&[("idle", 4)]))));
        let words = ["char/Snake.tik", "origin", "10 20 30", "angles", "0 90 0", "scale", "1.7"].map(|word| Value::Str(word.into()));
        let reply = Binding { world: &mut w, assets: &mut assets }.command(None, None, "spawn", &words);
        let Reply::Value(Value::Entity(id)) = reply else { panic!("an entity") };
        let e = &w.ents[id];
        assert_eq!(e.origin, vec3(10., 20., 30.));
        let actor = e.actor.as_ref().expect("a body");
        assert!((actor.facing - 90.).abs() < 0.01);
        assert_eq!(e.key("scale"), Some("1.7"));
        // Scripts stand an empty model where something can be scanned (`globalArchetype_Setup`).
        let mut thing = Rig::fixture(&[("idle", 1)]);
        thing.classname = "script_model".into();
        w.rigs.insert("models/fx/fx-dummy.tik".into(), Some(Rc::new(thing)));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        let Reply::Value(Value::Entity(id)) = binding.command(None, None, "spawn", &[Value::Str("fx/fx-dummy.tik".into())]) else { panic!("an entity") };
        binding.command(None, Some(id), "archetype", &[Value::Str("DoorPanel".into())]);
        assert_eq!(w.ents[id].key("archetype"), Some("DoorPanel"));
    }
    #[test]
    fn a_kind_of_character_is_removed_by_its_definitions_name() {
        let (mut w, mut assets) = world();
        let ids = ["crab", "crab", "lurker"].map(|kind| {
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
            w.ents[id].actor.as_mut().unwrap().type_name = kind.into();
            id
        });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, None, "removeactorsnamed", &[Value::Str("Crab".into())]);
        assert_eq!(ids.map(|id| w.ents[id].removed), [true, true, false]);
    }
    #[test]
    fn a_hidden_character_goes_on_thinking() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n states\n {\n UP : default\n }\n}\nstate UP\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(machine));
        w.ents[id].hidden = true;
        w.ents[0].origin = vec3(500., 0., 0.);
        run(&mut w, &mut assets, Some(&open), 1.);
        assert_eq!(master_state(&w, id), "UP");
    }
    #[test]
    fn a_chance_rolled_once_a_state_is_false_after_its_roll() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n states\n {\n HIT : CHANCE ( 0.05 , 1 )\n }\n}\nstate HIT\n{\n states\n {\n }\n}\n";
        let mut hits = 0;
        for _ in 0..40 {
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(machine));
            w.ents[0].origin = vec3(500., 0., 0.);
            run(&mut w, &mut assets, Some(&open), 3.);
            hits += (master_state(&w, id) == "HIT") as u32;
        }
        // Rolled every think for 3 s, a 5% chance would all but always come up; once, rarely.
        assert!(hits < 12, "{hits} of 40");
    }

    #[test]
    fn a_character_left_in_the_air_falls_to_the_floor() {
        let floor = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.))]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
        w.ents[id].origin = vec3(0., 0., 300.);
        run(&mut w, &mut assets, Some(&floor), 1.);
        assert!(w.ents[id].origin.z.abs() < 1., "{:?}", w.ents[id].origin);
    }

    #[test]
    fn a_character_keeps_the_footing_it_started_with() {
        // m11l1a's snipers stand on towers that aren't solid by the time anybody looks.
        let floor = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.))]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
        (w.ents[id].origin, w.ents[id].start_origin) = (vec3(0., 0., 300.), vec3(0., 0., 300.));
        let tower = crate::collision::Collider::fixture(vec3(-50., -50., 280.), vec3(50., 50., 300.));
        w.add_named(Ent { class: "script_object".into(), collider: Some(tower), solid: false, hidden: true, ..Default::default() });
        run(&mut w, &mut assets, Some(&floor), 1.);
        assert_eq!(w.ents[id].origin.z, 300.);
        w.ents[id].origin.x = 20.;
        run(&mut w, &mut assets, Some(&floor), 1.);
        assert!(w.ents[id].origin.z.abs() < 1., "it moved: {:?}", w.ents[id].origin);
    }

    #[test]
    fn a_character_blown_off_a_ledge_flies_on() {
        // m5l2c's second basher, blown out of its hole in the wall, lands past the edge of a trench.
        let solid = Solid::fixture(&[(vec3(-100., -500., -100.), vec3(500., 500., 0.)), (vec3(-5000., -500., -900.), vec3(500., 500., -800.))]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
        let keys = [("angles", "0 180 0"), ("speed", "750"), ("spawnflags", "20")].map(|(k, v)| (k.to_string(), v.to_string()));
        let push = w.add_named(Ent { class: "trigger_pushany".into(), volume: Some((vec3(-160., -100., 0.), vec3(100., 100., 100.))), keys: keys.into_iter().collect(), triggerable: true, ..Default::default() });
        run(&mut w, &mut assets, Some(&solid), 2.);
        // Clear of the push 175 out, it falls 800 in 1.41 s and goes 1,060 on meanwhile.
        let at = w.ents[id].origin;
        assert!((at.z + 800.).abs() < 3. && (-1400. ..-1100.).contains(&at.x), "{at:?}");
        assert!(w.ents[id].actor.as_ref().unwrap().thrown.is_none());
        // On the floor it only slides while it is pushed.
        w.ents[push].volume = Some((vec3(200., -100., 0.), vec3(300., 100., 100.)));
        w.ents[id].origin = vec3(250., 0., 0.);
        run(&mut w, &mut assets, Some(&solid), 2.);
        let at = w.ents[id].origin;
        assert!((150. ..200.).contains(&at.x) && at.z.abs() < 3., "{at:?}");
    }

    #[test]
    fn a_low_character_falls_where_a_person_would_not_fit() {
        // m7l1a's duct: a lurker starts 80 above its floor with 57 of headroom.
        let duct = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.)), (vec3(-500., -500., 137.), vec3(500., 500., 200.))]);
        for (height, lands) in [(Some(48.), true), (None, false)] {
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(MACHINE));
            w.ents[id].origin = vec3(0., 0., 80.);
            w.ents[id].actor.as_mut().unwrap().height = height;
            run(&mut w, &mut assets, Some(&duct), 1.);
            // Characters stand up to 2 into the floor: their box starts that far above their feet.
            assert_eq!(w.ents[id].origin.z.abs() <= 2., lands, "{height:?}: {:?}", w.ents[id].origin);
        }
    }

    #[test]
    fn a_character_in_the_players_way_steps_aside() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n states\n {\n MOVE : IN_THE_WAY\n }\n}\nstate MOVE\n{\n Behavior MoveFromConeOfFire ( \"walk\" )\n states\n {\n }\n}\n";
        let armed = || {
            let mut rifle = super::super::arsenal::PlayerWeapon::default();
            rifle.modes[0].bullet = true;
            Rc::new(rifle)
        };
        // (where the player is, how they move, armed?, in the way?)
        let cases = [
            (vec3(-60., 5., 0.), Vec3::ZERO, true, false),
            (vec3(-60., 5., 0.), vec3(150., 0., 0.), true, true),
            (vec3(-60., 5., 0.), vec3(150., 0., 0.), false, false),
            (vec3(-30., 5., 0.), vec3(100., 0., 0.), false, true),
        ];
        for (at, velocity, with_weapon, expected) in cases {
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "teammate", Some(machine));
            w.ents[0].origin = at;
            w.arsenal.forward = Vec3::X;
            w.player_velocity = velocity;
            if with_weapon {
                w.arsenal.weapons.push(armed());
                w.arsenal.current = Some(0);
            }
            run(&mut w, &mut assets, Some(&open), 2.);
            let moved = master_state(&w, id) == "MOVE";
            assert_eq!(moved, expected, "player at {at}, moving {velocity}, armed {with_weapon}");
            if expected {
                assert!(w.ents[id].origin.y < -40., "stepped to the side away from the player's line: {}", w.ents[id].origin);
            }
        }
    }

    #[test]
    fn a_friend_does_not_fight_the_player() {
        let open = Solid::fixture(&[]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(MACHINE));
        w.ents[0].origin = vec3(100., 0., 0.);
        run(&mut w, &mut assets, Some(&open), 1.);
        assert_eq!(master_state(&w, id), "WAIT");
    }

    #[test]
    fn a_character_with_ai_off_keeps_the_clip_a_script_gave_it() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n legs\n {\n idle : default\n }\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("sit", 4)], "friend", Some(machine));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        command(&mut binding, id, "ai_off", &[]);
        command(&mut binding, id, "anim", &[Value::Str("sit".into())]);
        run(&mut w, &mut assets, Some(&open), 1.);
        assert_eq!(w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "sit");
    }

    #[test]
    fn a_machine_taken_up_again_goes_where_its_ai_off_state_sends_it() {
        // The Klingon boss rig's: START adds armour, and must do so only once.
        let machine = "state START\n{\n entrycommands\n {\n addtomyarmor 250\n }\n states\n {\n AUTO : default\n }\n}\n\
            state AI_OFF\n{\n states\n {\n STAGE_4 : STAGE ( 4 )\n AUTO : IN_AI_MODE\n }\n}\n\
            state AUTO\n{\n states\n {\n }\n}\nstate STAGE_4\n{\n states\n {\n }\n}\n";
        let open = Solid::fixture(&[]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(machine));
        w.ents[id].actor.as_mut().unwrap().guard = Some(crate::arena::actors::Guard { amount: 0., up: true, multiplier: 0., cover: None, open_to: Vec::new() });
        let armour = |w: &World| w.ents[id].actor.as_ref().unwrap().guard.as_ref().unwrap().amount;
        run(&mut w, &mut assets, Some(&open), 0.5);
        assert_eq!((master_state(&w, id).as_str(), armour(&w)), ("AUTO", 250.));
        for (stage, expect) in [(1, "AUTO"), (4, "STAGE_4")] {
            w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().stage = stage;
            let mut binding = Binding { world: &mut w, assets: &mut assets };
            command(&mut binding, id, "ai_off", &[]);
            command(&mut binding, id, "ai_on", &[]);
            run(&mut w, &mut assets, Some(&open), 0.5);
            assert_eq!((master_state(&w, id).as_str(), armour(&w)), (expect, 250.));
        }
    }

    #[test]
    fn a_script_clip_holds_off_a_working_machine_until_it_has_played() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n legs\n {\n idle : default\n }\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("wave", 40)], "friend", Some(machine));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        command(&mut binding, id, "anim", &[Value::Str("wave".into())]);
        run(&mut w, &mut assets, Some(&open), 1.);
        assert_eq!(w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "wave", "1 s into a 2 s clip");
        run(&mut w, &mut assets, Some(&open), 1.5);
        assert_eq!(w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "idle", "the machine resumes");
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
    fn a_script_sets_death_threads_and_the_last_of_a_group_runs_the_groups() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let a = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let b = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        w.ents[a].name = "a".into();
        w.ents[b].name = "b".into();
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        for id in [a, b] {
            binding.command(None, Some(id), "setgroupid", &[Value::Float(123.)]);
            binding.command(None, Some(id), "groupdeaththread", &[Value::Str("allGone".into())]);
        }
        binding.command(None, Some(a), "killthread", &[Value::Str("aDied".into())]);
        w.hurt(a, 500., Some(0));
        assert_eq!(w.take_threads(), [("aDied".to_owned(), Some(a))], "one left alive: no group thread");
        w.hurt(a, 500., Some(0));
        assert!(w.take_threads().is_empty(), "the dead don't die twice");
        w.hurt(b, 500., Some(0));
        assert_eq!(w.take_threads(), [("allGone".to_owned(), Some(b))]);
    }

    #[test]
    fn a_group_s_thread_stays_with_the_group() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let a = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let b = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        // Both leave a group that had a thread for another, whose thread only one is told.
        for id in [a, b] {
            binding.command(None, Some(id), "setgroupid", &[Value::Float(999.)]);
            binding.command(None, Some(id), "groupdeaththread", &[Value::Str("oldGroup".into())]);
            binding.command(None, Some(id), "setgroupid", &[Value::Float(123.)]);
        }
        binding.command(None, Some(a), "groupdeaththread", &[Value::Str("allGone".into())]);
        w.hurt(a, 500., Some(0));
        // Its body is gone by the time the other falls.
        w.ents[a].removed = true;
        w.ents[a].actor = None;
        assert!(w.take_threads().is_empty());
        w.hurt(b, 500., Some(0));
        assert_eq!(w.take_threads(), [("allGone".to_owned(), Some(b))]);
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
    fn a_part_hangs_from_its_bone_and_one_bodys_shots_pass_its_parts() {
        let mut w = World::default();
        let mut assets = crate::assets::Assets::fixture();
        let boss = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let other = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
        let bone = w.ents[boss].actor.as_ref().unwrap().rig.skeleton.bones[0].name.clone();
        let arms = ["left_arm", "right_arm"].map(|name| {
            let arm = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
            let e = &mut w.ents[arm];
            (e.name, e.bound, e.bound_bone) = (name.into(), Some((boss, Vec3::ZERO)), Some(bone.clone()));
            arm
        });
        w.ents[boss].origin = vec3(100., 20., 0.);
        w.ents[boss].hidden = true;
        hang(&mut w);
        let there = w.ents[boss].actor.as_ref().unwrap().bone(&bone).unwrap().translation;
        assert!(w.ents[arms[0]].origin.distance(vec3(100., 20., 0.) + w.ents[boss].rotation * there) < 0.01);
        assert!(w.ents[arms[0]].hidden, "unseen while the whole is");
        assert_eq!((w.part_of(boss, "Left_Arm"), w.part_of(boss, "right_arm"), w.part_of(other, "left_arm")), (Some(arms[0]), Some(arms[1]), None));
        assert!(w.one_body(boss, arms[0]) && w.one_body(arms[0], arms[1]) && !w.one_body(other, arms[0]) && !w.one_body(other, boss));
        w.ents[boss].removed = true;
        hang(&mut w);
        assert!(w.ents[arms[1]].removed);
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
    fn a_group_order_reaches_its_group_and_no_one_else() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let ids = [1., 1., 2., -1.].map(|group| {
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", None);
            w.ents[id].name = format!("e{id}");
            let mut binding = Binding { world: &mut w, assets: &mut assets };
            binding.command(None, Some(id), "groupnumber", &[Value::Float(group)]);
            id
        });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(ids[0]), "sendeventtogroup", &[Value::Str("hide".into())]);
        assert_eq!(ids.map(|id| w.ents[id].hidden), [true, true, false, false]);
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(ids[3]), "sendeventtogroup", &[Value::Str("hide".into())]);
        assert_eq!(ids.map(|id| w.ents[id].hidden), [true, true, false, true], "one with no group is alone");
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(ids[1]), "groupactortype", &[Value::Str("Friend".into())]);
        assert_eq!(ids.map(|id| w.ents[id].actor.as_ref().unwrap().actor_type.clone()), ["friend", "friend", "enemy", "enemy"]);
    }

    #[test]
    fn one_whose_machine_changes_sides_takes_its_group_along() {
        // As mission 10's snow guards do once the player has attacked one.
        let machine = "state START\n{\n entrycommands\n {\n groupactortype \"enemy\"\n }\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let ids = [(1, Some(machine)), (1, None), (2, None)].map(|(group, machine)| {
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "civilian", machine);
            w.ents[id].name = format!("e{id}");
            w.ents[id].keys.insert("setgroupid".into(), group.to_string());
            id
        });
        run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 0.5);
        assert_eq!(ids.map(|id| w.ents[id].actor.as_ref().unwrap().actor_type.clone()), ["enemy", "enemy", "civilian"]);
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

    #[test]
    fn a_command_to_a_shared_name_reaches_the_whole_group() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let a = w.add_named(Ent { name: "pipes".into(), ..Default::default() });
        let b = w.add_named(Ent { name: "pipes".into(), ..Default::default() });
        let other = w.add_named(Ent { name: "else".into(), ..Default::default() });
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(a), "alpha", &[Value::Float(0.)]);
        assert_eq!(w.ents[a].alpha, Some(0.));
        assert_eq!(w.ents[b].alpha, Some(0.), "the rest of the group too");
        assert_eq!(w.ents[other].alpha, None);
    }

    #[test]
    fn something_faded_out_stops_blocking_the_way_and_back_again() {
        let (mut w, _) = world();
        let box_ = crate::collision::Collider::box_bounds(Vec3::ZERO, Vec3::ONE);
        let id = w.add_named(Ent { solid: true, collider: Some(box_), ..Default::default() });
        assert_eq!(w.colliders().len(), 1);
        w.ents[id].alpha = Some(0.);
        assert_eq!(w.colliders().len(), 0);
        w.ents[id].alpha_fade = Some((0., 1., 0., 1.));
        w.tick(2., Vec3::Z * 500., false);
        assert_eq!(w.colliders().len(), 1);
        assert!(w.collision_dirty, "the player's collision is told");
    }

    #[test]
    fn a_trigger_notices_the_whole_body_not_just_its_middle() {
        let (mut w, _) = world();
        let id = w.add_named(Ent { class: "trigger_multiple".into(), thread: "hit".into(), triggerable: true, volume: Some((vec3(-10., -10., 100.), vec3(10., 10., 120.))), ..Default::default() });
        w.tick(0.1, vec3(0., 0., 0.), false);
        assert!(w.take_threads().is_empty(), "head well below it");
        w.ents[id].next_fire = 0.;
        w.tick(0.1, vec3(0., 0., 110. - crate::games::active().body), false);
        assert_eq!(w.take_threads().len(), 1, "head inside it");
    }

    #[test]
    fn a_ladder_is_found_only_when_the_body_is_against_it() {
        let mut w = World::default();
        w.add_named(Ent { class: "trigger_ladder".into(), volume: Some((vec3(0., 0., 0.), vec3(10., 40., 300.))), ..Default::default() });
        assert!(w.on_ladder(vec3(-15., 20., 0.), 72.), "within reach");
        assert!(!w.on_ladder(vec3(-40., 20., 0.), 72.), "too far off");
        assert!(!w.on_ladder(vec3(-15., 20., 400.), 72.), "above its top");
    }

    #[test]
    fn a_low_gap_fits_a_crouched_body_and_not_a_standing_one() {
        let bar = Solid::fixture(&[(vec3(-100., -100., 60.), vec3(100., 100., 80.))]);
        assert!(bar.room_for(Vec3::ZERO, 48.));
        assert!(!bar.room_for(Vec3::ZERO, 72.));
    }

    #[test]
    fn a_script_fade_hides_a_thing_once_it_has_gone() {
        let mut w = World::default();
        w.add_named(Ent { name: "player".into(), class: "player".into(), ..Default::default() });
        let id = w.add_named(Ent { map_index: Some(1), name: "wall".into(), alpha: Some(1.), alpha_fade: Some((1., 0., 0., 2.)), ..Default::default() });
        let shown = |w: &World| w.transforms(&|_| Vec3::ZERO).iter().any(|t| t.0 == crate::arena::script::world::PLACED_BASE + id);
        assert!(shown(&w));
        w.tick(1., Vec3::ZERO, false);
        assert!(shown(&w), "half way");
        w.tick(1.5, Vec3::ZERO, false);
        assert!(!shown(&w), "gone");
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
    fn a_cinematic_camera_cuts_on_its_frames_and_looks_the_stored_way() {
        // Camera 1 looks along +X; camera 2's stored turn is a quarter round, so it looks to -Y.
        let still = |p: Vec3, r: Quat| Rc::new(vec![cin::Sample { position: p, rotation: r, fov: 40. }; 100]);
        let run = CinRun {
            ent: 0,
            start: 0.,
            length: 5.,
            origin: vec3(1000., 0., 0.),
            yaw: 0.,
            cast: Vec::new(),
            cuts: vec![(0, still(Vec3::X, Quat::IDENTITY)), (20, still(Vec3::Y, Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)))],
            fades: Vec::new(),
            next_fade: 0,
        };
        let first = run.view(0.5).unwrap();
        assert_eq!(first.position, vec3(1001., 0., 0.));
        assert!(first.yaw.abs() < 0.001);
        let second = run.view(2.).unwrap();
        assert_eq!(second.position, vec3(1000., 1., 0.));
        assert!((second.yaw + std::f32::consts::FRAC_PI_2).abs() < 0.001, "{}", second.yaw);
    }

    fn body_clip(world: &World, id: usize) -> String {
        world.ents[id].actor.as_ref().unwrap().body.as_ref().map_or(String::new(), |t| t.name.clone())
    }

    #[test]
    fn a_follower_stops_at_the_player_rather_than_walking_into_them() {
        let open = Solid::fixture(&[]);
        // Closing in to no distance at all: only the player's body can stop it.
        let machine = "state START\n{\n Behavior CloseInOnPlayer ( \"walk\" , 0 )\n states\n {\n THERE : BEHAVIOR_SUCCESS\n }\n}\nstate THERE\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "teammate", Some(machine));
        w.ents[0].origin = vec3(200., 0., 0.);
        run(&mut w, &mut assets, Some(&open), 4.);
        let gap = w.ents[id].origin.truncate().distance(w.ents[0].origin.truncate());
        assert!(gap >= 27., "outside the player's body: {gap}");
        assert_eq!(master_state(&w, id), "THERE", "being next to the player is arriving");
        assert_eq!(body_clip(&w, id), "idle", "and it stands there");
    }

    #[test]
    fn a_walker_held_up_stands_instead_of_walking_on_the_spot() {
        let wall = Solid::fixture(&[(vec3(40., -200., -10.), vec3(60., 200., 200.))]);
        let (mut w, mut assets) = world();
        w.ents[0].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "", None);
        let actor = w.ents[id].actor.as_mut().unwrap();
        actor.play(&mut assets, "walk", true);
        actor.walk = Some(Walk { path: VecDeque::from([vec3(200., 0., 0.)]), clip: "walk".into(), after: None, careful: true, faces_enemy: false, stalled: 0., failed: false });
        run(&mut w, &mut assets, Some(&wall), 1.);
        let x = w.ents[id].origin.x;
        assert!(x < 40., "stopped by the wall: {x}");
        assert_eq!(body_clip(&w, id), "idle", "no walking clip without walking");
        // The way clears: it walks again, in its walking clip.
        run(&mut w, &mut assets, None, 0.2);
        assert_eq!(body_clip(&w, id), "walk");
        assert!(w.ents[id].origin.x > x);
    }

    #[test]
    fn a_character_sets_off_a_trigger_only_as_it_moves() {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "", None);
        w.ents[id].origin = vec3(500., 0., 0.);
        let mut trigger = Ent { class: "trigger_once".into(), thread: "scene".into(), volume: Some((vec3(400., -100., -10.), vec3(600., 100., 100.))), ..Default::default() };
        trigger.keys.insert("spawnflags".into(), "8".into());
        let trigger = w.add_named(trigger);
        w.ents[trigger].triggerable = false;
        let away = vec3(-1000., 0., 0.);
        w.tick(0.1, away, false);
        w.ents[trigger].triggerable = true;
        w.tick(0.1, away, false);
        assert!(w.start_threads.is_empty(), "it stood there all along");
        w.ents[id].origin.x += 1.;
        w.tick(0.1, away, false);
        assert_eq!(w.start_threads.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["scene"]);
    }

    #[test]
    fn random_walks_keep_to_their_side_and_repeat_only_when_told() {
        let machine = |call: &str| format!("state START\n{{\n Behavior {call}\n states\n {{\n DONE : BEHAVIOR_SUCCESS\n FAILED : BEHAVIOR_FAILED\n }}\n}}\nstate DONE\n{{\n states\n {{\n }}\n}}\nstate FAILED\n{{\n states\n {{\n }}\n}}\n");
        let clips: &[(&str, usize)] = &[("idle", 4), ("walk", 10)];
        let start = |call: &str| {
            let (mut w, mut assets) = world();
            w.ents[0].origin = vec3(-1000., 0., 0.);
            let id = cast(&mut w, &mut assets, clips, "", Some(&machine(call)));
            (w, assets, id)
        };
        let open = Solid::fixture(&[]);
        for _ in 0..8 {
            // Mode 2 goes behind it (it faces along x), the 60 units in the open but 16, and is done.
            let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 60 , 30 , 2 )");
            run(&mut w, &mut assets, Some(&open), 3.);
            let at = w.ents[id].origin.truncate();
            assert_eq!(master_state(&w, id), "DONE", "{at}");
            assert!(at.x < 0. && at.y.abs() <= at.x.abs() + 8. && at.length() > 38., "{at}");
        }
        // With the repeat flag it walks on, and never finishes.
        let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 60 , 30 , 0 , 1 )");
        run(&mut w, &mut assets, Some(&open), 12.);
        assert_eq!(master_state(&w, id), "START");
        // A room with no way as long as the least: it fails, or waits there if it repeats.
        let room = Solid::fixture(&[(vec3(40., -90., -10.), vec3(60., 90., 200.)), (vec3(-60., -90., -10.), vec3(-40., 90., 200.)), (vec3(-60., 40., -10.), vec3(60., 60., 200.)), (vec3(-60., -60., -10.), vec3(60., -40., 200.))]);
        let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 128 , 96 )");
        run(&mut w, &mut assets, Some(&room), 1.);
        assert_eq!(master_state(&w, id), "FAILED");
        let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 128 , 96 , 0 , 1 )");
        run(&mut w, &mut assets, Some(&room), 2.);
        assert_eq!(master_state(&w, id), "START");
        assert_eq!(body_clip(&w, id), "idle");
        // A walk only partly clear is taken as far as it goes.
        let (mut w, mut assets, id) = start("MoveRandomDirection ( \"walk\" , 128 , 20 )");
        run(&mut w, &mut assets, Some(&room), 4.);
        assert_eq!(master_state(&w, id), "DONE");
    }

    #[test]
    fn a_fighter_told_to_walks_facing_its_enemy_in_the_clip_for_its_way() {
        let machine = "state START\n{\n Behavior MoveRandomDirection ( \"walk\" , 60 , 30 , 2 , 1 , 1 )\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        w.ents[0].origin = vec3(0., 400., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "enemy", Some(machine));
        let player = w.player;
        w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().ordered_against(player);
        // It sets off along x, away from where it faces, and turns to the player beside it.
        run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 1.5);
        let actor = w.ents[id].actor.as_ref().unwrap();
        let to = w.ents[player].origin - w.ents[id].origin;
        let off = (actor.facing - to.y.atan2(to.x).to_degrees() + 180.).rem_euclid(360.) - 180.;
        assert!(off.abs() < 5., "faces its enemy: {off}");
        assert!(w.ents[id].origin.length() > 10., "and moves: {}", w.ents[id].origin);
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

    #[test]
    fn a_dodge_goes_the_way_its_clip_does_and_fails_where_there_is_no_room() {
        let dodge = |side: i32, walls: &[(Vec3, Vec3)]| {
            let floor = (vec3(-500., -500., -20.), vec3(500., 500., 0.));
            let solid = Solid::fixture(&[&[floor], walls].concat());
            let (mut w, mut assets) = world();
            w.ents[w.player].origin = vec3(-1000., 0., 0.);
            let map = format!("state START\n{{\n Behavior Strafe ( {side} )\n states\n {{\n GOOD : BEHAVIOR_SUCCESS\n BAD : BEHAVIOR_FAILED\n }}\n}}\nstate GOOD\n{{\n states\n {{\n }}\n}}\nstate BAD\n{{\n states\n {{\n }}\n}}\n");
            // The clips carry a number, as the lurker's do, and travel 5 units a frame.
            let id = cast(&mut w, &mut assets, &[("idle", 4), ("strafe_left2", 16), ("strafe_right2", 16)], "enemy", Some(&map));
            run(&mut w, &mut assets, Some(&solid), 2.);
            (master_state(&w, id).to_owned(), w.ents[id].origin)
        };
        let (state, at) = dodge(0, &[]);
        assert!(state == "GOOD" && (60. ..90.).contains(&at.y) && at.x.abs() < 1., "{state} {at}");
        let (state, at) = dodge(1, &[]);
        assert!(state == "GOOD" && (-90. ..-60.).contains(&at.y), "{state} {at}");
        let left = (vec3(-200., 40., -10.), vec3(200., 60., 200.));
        let right = (vec3(-200., -60., -10.), vec3(200., -40., 200.));
        let (state, at) = dodge(0, &[left]);
        assert!(state == "BAD" && at.y.abs() < 1., "{state} {at}");
        for _ in 0..8 {
            let (state, at) = dodge(2, &[left]);
            assert!(state == "GOOD" && at.y < -60., "either side takes the clear one: {state} {at}");
        }
        assert_eq!(dodge(2, &[left, right]).0, "BAD");
    }

    #[test]
    fn a_state_finds_a_numbered_clip_which_moves_the_body_until_it_says() {
        use actors::rig::{ClipEvent, When};
        let floor = Solid::fixture(&[(vec3(-900., -900., -20.), vec3(900., 900., 0.))]);
        let map = "state START\n{\n legs\n {\n sidestep_left : default\n }\n states\n {\n AGAIN : ANIM_DONE\n }\n}\nstate AGAIN\n{\n legs\n {\n sidestep_left : default\n }\n states\n {\n STAND : ANIM_DONE\n }\n}\nstate STAND\n{\n legs\n {\n idle : default\n }\n states\n {\n }\n}\n";
        let step = |moves: bool| {
            let (mut w, mut assets) = world();
            w.ents[w.player].origin = vec3(-1000., 0., 0.);
            let id = cast(&mut w, &mut assets, &[("idle1", 4), ("sidestep_left2", 10)], "enemy", Some(map));
            let actor = w.ents[id].actor.as_mut().unwrap();
            if moves {
                let mode = |when, to: &str| ClipEvent { when, command: "movementmode".into(), args: vec![to.into()], block: None };
                let rig = Rc::get_mut(&mut actor.rig).expect("its own");
                rig.clips.get_mut("sidestep_left2").unwrap().events = vec![mode(When::First, "anim"), mode(When::Last, "normal")];
            }
            run(&mut w, &mut assets, Some(&floor), 3.);
            assert_eq!(master_state(&w, id), "STAND");
            w.ents[id].origin
        };
        let at = step(true);
        // Two steps of 50 units, and what it covers before its next thought.
        assert!((85. ..130.).contains(&at.y) && at.x.abs() < 1., "{at}");
        assert!(step(false).y.abs() < 1., "a clip that doesn't say so leaves it where it is");
    }

    #[test]
    fn a_character_holding_position_fidgets_and_lets_its_arms_go_after() {
        let map = "state START\n{\n Behavior HoldPosition\n states\n {\n AWAY : HAVE_ENEMY\n }\n}\nstate AWAY\n{\n Behavior Watch ( 360 )\n states\n {\n }\n}\n";
        let seen = |armed: bool| {
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 10), ("twitch", 10), ("rifle_calm", 10), ("rifle_twitch", 10)], "", Some(map));
            if armed {
                let hold = crate::arena::script::brain::Hold { calm_idle: "rifle_calm".into(), calm_twitch: "rifle_twitch".into(), ..Default::default() };
                let gun = Weapon { name: "rifle".into(), hold, ..crate::arena::script::brain::default_weapon() };
                w.weapons.insert("models/rifle.tik".into(), Some(Rc::new(gun)));
                let actor = w.ents[id].actor.as_mut().unwrap();
                (actor.weapons, actor.weapon) = (vec!["models/rifle.tik".into()], "rifle".into());
            }
            let mut seen = std::collections::BTreeSet::new();
            for _ in 0..220 {
                run(&mut w, &mut assets, None, 0.05);
                let actor = w.ents[id].actor.as_ref().unwrap();
                let name = |t: &Option<actors::Track>| t.as_ref().map_or("-".to_owned(), |t| t.name.clone());
                seen.insert(format!("{} {}", name(&actor.body), name(&actor.torso)));
            }
            let player = w.player;
            w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = Some(player);
            run(&mut w, &mut assets, None, 0.3);
            assert_eq!(master_state(&w, id), "AWAY");
            seen.insert(format!("then {}", w.ents[id].actor.as_ref().unwrap().torso.is_some()));
            seen.into_iter().collect::<Vec<_>>().join(", ")
        };
        assert_eq!(seen(false), "idle -, then false, twitch -");
        assert_eq!(seen(true), "idle rifle_calm, rifle_twitch -, then false");
    }

    #[test]
    fn a_state_with_no_behaviour_counts_it_as_done() {
        let (mut w, mut assets) = world();
        let map = "state START\n{\n legs\n {\n idle : default\n }\n states\n {\n DONE : BEHAVIOR_DONE\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
        let id = cast(&mut w, &mut assets, &[("idle", 10)], "enemy", Some(map));
        run(&mut w, &mut assets, None, 0.3);
        let brain = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap();
        let layer = brain.master.as_ref().unwrap();
        assert_eq!(layer.map.states[layer.state].name, "DONE");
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
    fn a_circler_goes_round_its_enemy_and_fails_when_held() {
        let circle = |side: i32, clip: &str, walls: &[(Vec3, Vec3)], seconds: f32| {
            let floor = (vec3(-500., -500., -20.), vec3(500., 500., 0.));
            let solid = Solid::fixture(&[&[floor], walls].concat());
            let (mut w, mut assets) = world();
            let player = w.player;
            w.player_health = 100.;
            w.ents[player].origin = vec3(300., 0., 0.);
            let map = format!("state START\n{{\n Behavior CircleStrafeEntity ( \"enemy\" , \"{clip}\" , 64.0 , {side} )\n states\n {{\n BAD : BEHAVIOR_FAILED\n }}\n}}\nstate BAD\n{{\n states\n {{\n }}\n}}\n");
            let id = cast(&mut w, &mut assets, &[("idle", 4), ("run", 10), ("step_left", 10)], "enemy", Some(&map));
            w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = Some(player);
            run(&mut w, &mut assets, Some(&solid), seconds);
            (master_state(&w, id).to_owned(), w.ents[id].origin, w.ents[id].actor.as_ref().unwrap().facing)
        };
        let (state, at, facing) = circle(1, "run", &[], 1.);
        assert!(state == "START" && at.x > 30. && at.y > 40., "left and closer: {state} {at}");
        assert!(facing > 20., "a run faces the way it goes: {facing}");
        let (_, at, _) = circle(0, "run", &[], 1.);
        assert!(at.x > 30. && at.y < -40., "{at}");
        let (_, at, facing) = circle(1, "step_left", &[], 1.);
        assert!(at.y > 40. && facing.abs() < 40., "a side step faces its enemy: {at} {facing}");
        let pen = [
            (vec3(-60., 20., -10.), vec3(60., 40., 200.)),
            (vec3(-60., -40., -10.), vec3(60., -20., 200.)),
            (vec3(20., -60., -10.), vec3(40., 60., 200.)),
            (vec3(-40., -60., -10.), vec3(-20., 60., 200.)),
        ];
        assert_eq!(circle(1, "run", &pen, 2.).0, "BAD");
    }

    #[test]
    fn a_sniper_holds_its_aim_before_the_shot_and_misses_when_told() {
        let open = Solid::fixture(&[]);
        // Where one shot passes the player's distance, with the player stepping aside at `step`.
        let shot = |args: &str, step: f32| {
            let (mut w, mut assets) = world();
            w.player_health = 100.;
            w.ents[w.player].origin = vec3(500., 0., 0.);
            w.rounds.insert("models/projectile/bolt.tik".into(), Some(super::super::arsenal::Round { speed: 100., ..Default::default() }));
            let rifle = Weapon { name: "rifle".into(), projectile: "models/projectile/bolt.tik".into(), range: 4000., ..Default::default() };
            w.weapons.insert("models/weapons/rifle.tik".into(), Some(Rc::new(rifle)));
            let snipe = format!("state START\n{{\n TorsoBehavior SnipeEnemy ( {args} )\n states\n {{\n DONE : TORSO_BEHAVIOR_DONE\n }}\n}}\nstate DONE\n{{\n states\n {{\n }}\n}}\n");
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(&snipe));
            let player = w.player;
            let actor = w.ents[id].actor.as_mut().unwrap();
            actor.weapons = vec!["weapons/rifle.tik".into()];
            actor.weapon = "rifle".into();
            actor.brain.as_mut().unwrap().enemy = Some(player);
            let mut stepped = false;
            for _ in 0..60 {
                if !stepped && w.time >= step {
                    w.ents[player].origin.y = 100.;
                    stepped = true;
                }
                w.time += 0.05;
                tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
                if let Some(round) = w.flying.first() {
                    assert!(w.time > 1.9, "it aims first");
                    let v = round.velocity;
                    return vec3(0., 0., 56.) + v * (500. / v.x);
                }
            }
            panic!("no shot");
        };
        assert!(shot("2.0 , 1.0 , 0 , 0 , 0", 0.5).distance(vec3(500., 100., 56.)) < 1., "followed until the hold");
        assert!(shot("2.0 , 1.0 , 0 , 0 , 0", 1.5).distance(vec3(500., 0., 56.)) < 1., "then held where it was");
        for _ in 0..20 {
            let aside = shot("2.0 , 1.0 , 0 , 20 , 20", 9.) - vec3(500., 0., 56.);
            assert!((-0.5..40.5).contains(&aside.y) && (-0.5..40.5).contains(&aside.z), "{aside}");
        }
        assert!((0..20).any(|_| shot("2.0 , 1.0 , 0 , 20 , 20", 9.).y > 16.), "some go wide of the body");
    }

    #[test]
    fn a_patroller_stops_at_a_node_that_asks_it_to_and_walks_on() {
        let open = Solid::fixture(&[]);
        let node = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect::<std::collections::BTreeMap<_, _>>();
        let chain = |middle: &[(&str, &str)]| {
            let at = [("classname", "info_helpernode"), ("origin", "150 0 0"), ("spawnflags", "16"), ("targetname", "b"), ("target", "c")];
            [
                node(&[("classname", "info_helpernode"), ("origin", "60 0 0"), ("spawnflags", "16"), ("targetname", "a"), ("target", "b")]),
                node(&[&at[..], middle].concat()),
                node(&[("classname", "info_helpernode"), ("origin", "240 0 0"), ("spawnflags", "16"), ("targetname", "c")]),
            ]
        };
        let patrol = "state START\n{\n Behavior Patrol ( \"walk\" )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
        // Starting on a node, it still walks the chain: arriving there is no reason to end.
        let (mut w, mut assets) = world();
        w.nav = crate::arena::actors::nav::Nav::from_entities(&chain(&[]));
        w.ents[0].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "", Some(patrol));
        w.ents[id].origin = vec3(58., 0., 0.);
        run(&mut w, &mut assets, Some(&open), 8.);
        assert_eq!(master_state(&w, id), "DONE");
        assert!(w.ents[id].origin.distance(vec3(240., 0., 0.)) < 9., "{}", w.ents[id].origin);
        // How long it stood at the middle node, and in which clip.
        let stand = |middle: &[(&str, &str)]| {
            let (mut w, mut assets) = world();
            w.nav = crate::arena::actors::nav::Nav::from_entities(&chain(middle));
            w.ents[0].origin = vec3(-1000., 0., 0.);
            let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10), ("look", 20)], "", Some(patrol));
            let (mut stood, mut clips) = (0., std::collections::BTreeSet::new());
            for _ in 0..400 {
                w.time += 0.05;
                tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
                if w.ents[id].origin.distance(vec3(150., 0., 0.)) < 9. && body_clip(&w, id) != "walk" {
                    stood += 0.05;
                    clips.insert(body_clip(&w, id).to_owned());
                }
            }
            assert_eq!(master_state(&w, id), "DONE", "{} stood {stood}", w.ents[id].origin);
            assert!(w.ents[id].origin.distance(vec3(240., 0., 0.)) < 9., "went on to the end");
            (stood, clips.into_iter().collect::<Vec<_>>())
        };
        let (stood, clips) = stand(&[("wait", "3")]);
        assert!((2.8..3.5).contains(&stood) && clips == ["idle"], "{stood} {clips:?}");
        let (stood, clips) = stand(&[("wait", "3"), ("setnodeanim", "look")]);
        assert!((2.8..3.5).contains(&stood) && clips.contains(&"look".to_owned()), "{stood} {clips:?}");
        let (stood, clips) = stand(&[("waitforanim", "1"), ("setnodeanim", "look")]);
        assert!(stood > 0.3 && stood < 2.5 && clips.contains(&"look".to_owned()), "{stood} {clips:?}");
        let (stood, _) = stand(&[("setnodeanim", "look")]);
        assert!(stood < 0.1, "a clip alone doesn't stop it: {stood}");
    }

    #[test]
    fn a_walker_fits_wherever_its_route_does() {
        // A gap 26 wide: the route search passes it, so the walk must too.
        let gap = Solid::fixture(&[(vec3(50., 13., -10.), vec3(80., 300., 200.)), (vec3(50., -300., -10.), vec3(80., -13., 200.))]);
        let goal = vec3(200., 0., 0.);
        assert!(crate::arena::actors::nav::Nav::clear(&gap, Vec3::ZERO, goal));
        let (mut w, mut assets) = world();
        w.ents[0].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "", None);
        let actor = w.ents[id].actor.as_mut().unwrap();
        actor.play(&mut assets, "walk", true);
        actor.walk = Some(Walk { path: VecDeque::from([goal]), clip: "walk".into(), after: None, careful: true, faces_enemy: false, stalled: 0., failed: false });
        run(&mut w, &mut assets, Some(&gap), 5.);
        assert!(w.ents[id].origin.distance(goal) < 8., "{}", w.ents[id].origin);
    }

    #[test]
    fn a_worker_plays_its_nodes_clip_there_and_a_patroller_does_not_stop_at_each_node() {
        let open = Solid::fixture(&[]);
        let node = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect::<std::collections::BTreeMap<_, _>>();
        let nodes = [
            node(&[("classname", "info_helpernode"), ("origin", "60 0 0"), ("setnodeanim", "working_idle"), ("wait", "3"), ("spawnflags", "2")]),
            node(&[("classname", "info_helpernode"), ("origin", "0 300 0"), ("spawnflags", "16"), ("targetname", "a"), ("target", "b")]),
            node(&[("classname", "info_helpernode"), ("origin", "200 300 0"), ("spawnflags", "16"), ("targetname", "b"), ("target", "c")]),
            node(&[("classname", "info_helpernode"), ("origin", "400 300 0"), ("spawnflags", "16"), ("targetname", "c")]),
        ];
        let work = "state START\n{\n Behavior Work ( \"walk\" )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        w.nav = crate::arena::actors::nav::Nav::from_entities(&nodes);
        w.ents[0].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10), ("working_idle", 4)], "", Some(work));
        run(&mut w, &mut assets, Some(&open), 2.);
        assert_eq!(body_clip(&w, id), "working_idle", "at the node: {}", w.ents[id].origin);
        assert_eq!(master_state(&w, id), "START", "working for the node's wait");
        run(&mut w, &mut assets, Some(&open), 2.5);
        assert_eq!(master_state(&w, id), "DONE");

        // A node with no wait is worked for ever (gamex86.dll `0x1005b0c4`).
        let forever = [node(&[("classname", "info_helpernode"), ("origin", "60 0 0"), ("setnodeanim", "working_idle"), ("spawnflags", "2")])];
        let (mut w, mut assets) = world();
        w.nav = crate::arena::actors::nav::Nav::from_entities(&forever);
        w.ents[0].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10), ("working_idle", 4)], "", Some(work));
        run(&mut w, &mut assets, Some(&open), 30.);
        assert_eq!(body_clip(&w, id), "working_idle");
        assert_eq!(master_state(&w, id), "START", "still working");

        // One that waits for its clip is done when the clip ends once, and runs its threads.
        let once = [node(&[("classname", "info_helpernode"), ("origin", "60 0 0"), ("setnodeanim", "working_idle"), ("waitforanim", "1"), ("setnodeentrythread", "arrived"), ("setnodeexitthread", "leaving"), ("spawnflags", "2")])];
        let (mut w, mut assets) = world();
        w.nav = crate::arena::actors::nav::Nav::from_entities(&once);
        w.ents[0].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10), ("working_idle", 4)], "", Some(work));
        let mut threads = Vec::new();
        for _ in 0..100 {
            w.time += 0.05;
            tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
            threads.extend(w.start_threads.drain(..).map(|(t, _)| t));
            if master_state(&w, id) == "DONE" {
                break;
            }
        }
        assert_eq!(master_state(&w, id), "DONE", "done when the clip ended");
        assert_eq!(threads, ["arrived", "leaving"]);

        let patrol = "state START\n{\n Behavior Patrol ( \"walk\" )\n states\n {\n DONE : BEHAVIOR_SUCCESS\n }\n}\nstate DONE\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        w.nav = crate::arena::actors::nav::Nav::from_entities(&nodes);
        w.ents[0].origin = vec3(-1000., 0., 0.);
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "", Some(patrol));
        w.ents[id].origin = vec3(0., 290., 0.);
        let mut stops = 0;
        for _ in 0..200 {
            w.time += 0.05;
            tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
            let at_end = w.ents[id].origin.distance(vec3(400., 300., 0.)) < 8.;
            if master_state(&w, id) == "START" && w.time > 0.3 && !at_end && body_clip(&w, id) != "walk" {
                stops += 1;
            }
        }
        assert_eq!(stops, 0, "walked a to c without stopping");
        assert_eq!(master_state(&w, id), "DONE", "the chain's end ends the patrol: {}", w.ents[id].origin);
        assert!(w.ents[id].origin.distance(vec3(400., 300., 0.)) < 8.);
    }

    #[test]
    fn a_character_warped_to_a_node_faces_its_way_and_a_new_body_leaves_no_old_gun() {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "", None);
        let rotation = Quat::from_rotation_z(135f32.to_radians());
        // As a map gives it: the direction is only a key.
        let mark = w.add_named(Ent { name: "mark".into(), class: "info_pathnode".into(), origin: vec3(28., 1488., 0.), ..Default::default() });
        w.ents[mark].keys.insert("angle".into(), "135".into());
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "warpto", &[Value::Str("mark".into())]);
        run(&mut w, &mut assets, None, 0.2);
        assert!((w.ents[id].actor.as_ref().unwrap().facing - 135.).abs() < 0.1);
        assert!((w.ents[id].rotation * Vec3::X).distance(rotation * Vec3::X) < 0.01);
        assert_eq!(w.ents[id].origin.truncate(), glam::vec2(28., 1488.));

        let held = w.add_named(Ent { name: "gun".into(), class: "weapon".into(), ..Default::default() });
        w.ents[id].actor.as_mut().unwrap().carried = Some(held);
        let other = Rc::new(Rig::fixture(&[("idle", 4)]));
        w.rigs.insert("models/other.tik".into(), Some(other));
        assert!(change_body(&mut w, &mut assets, id, "other.tik"));
        assert!(w.ents[held].removed);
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

    #[test]
    fn a_character_the_player_walks_into_steps_off_the_players_line() {
        let open = Solid::fixture(&[]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
        w.ents[id].origin = vec3(30., 2., 0.);
        w.player_push = vec2(1., 0.);
        for _ in 0..6 {
            w.time += 0.05;
            tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
            w.ents[0].origin.x += 300. * 0.05;
            let p = w.ents[0].origin;
            if w.ents[id].origin.truncate().distance(p.truncate()) > 34. {
                break;
            }
        }
        let moved = w.ents[id].origin - vec3(30., 2., 0.);
        assert!(moved.y > 20. && moved.x.abs() < moved.y, "aside, not driven on ahead: {moved}");
    }

    #[test]
    fn a_character_that_stops_the_player_is_near_enough_to_push() {
        for half_width in [15., 16., 22.] {
            // Where the two bodies meet, and the hair's breadth collision leaves between them.
            assert!(push_reach(half_width) > half_width + BODY + 1., "{half_width}");
        }
    }

    #[test]
    fn a_character_half_out_of_the_players_way_steps_clear_of_it() {
        // Half aside, diagonally ahead, it still overlaps the held-up player's box across the
        // line: it goes on stepping until the player can pass.
        let open = Solid::fixture(&[]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
        w.ents[id].origin = vec3(27., 26., 0.);
        w.player_push = vec2(1., 0.);
        for _ in 0..10 {
            w.time += 0.05;
            tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
        }
        let across = w.ents[id].origin.y;
        assert!(across >= BODY + crate::games::active().half_width, "still in the player's way: {across}");
    }

    const STAGED: &str = "state START\n{\n states\n {\n SECOND : STAGE ( 2 )\n }\n}\nstate SECOND\n{\n states\n {\n }\n}\n";

    #[test]
    fn a_boss_starts_at_stage_one_and_a_level_moves_it_on() {
        use super::super::vm::Host;
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(STAGED));
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        let stage = |b: &mut Binding<'_>| match b.command(None, Some(id), "getstage", &[]) {
            Reply::Value(Value::Float(n)) => n,
            _ => panic!("no stage"),
        };
        assert_eq!(stage(&mut binding), 1.);
        binding.command(None, Some(id), "gotonextstage", &[]);
        assert_eq!(stage(&mut binding), 2.);
        binding.command(None, Some(id), "gotostage", &[Value::Float(4.)]);
        assert_eq!(stage(&mut binding), 4.);
        for _ in 0..6 {
            binding.command(None, Some(id), "gotoprevstage", &[]);
        }
        assert_eq!(stage(&mut binding), 1., "never below the first");
    }

    #[test]
    fn a_teleport_goes_to_a_named_place_or_beside_the_player() {
        for (behavior, near) in [
            ("AnimatedTeleportToPosition ( \"spot\" , 2 , \"gone\" , \"back\" )", false),
            ("AnimatedTeleportToPlayer ( \"gone\" , \"back\" )", true),
            ("TeleportToPlayer", true),
        ] {
            let map = format!("state START\n{{\n behavior {behavior}\n states\n {{\n DONE : BEHAVIOR_SUCCESS\n }}\n}}\nstate DONE\n{{\n states\n {{\n }}\n}}\n");
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4), ("gone", 4), ("back", 4)], "enemy", Some(&map));
            w.ents[id].origin = vec3(900., 0., 0.);
            for (name, y) in [("spot1", 400.), ("spot2", 500.)] {
                w.add_named(Ent { name: name.into(), class: "info_pathnode".into(), origin: vec3(0., y, 0.), ..Default::default() });
            }
            for _ in 0..80 {
                w.time += 0.05;
                tick(&mut w, &mut assets, None, Vec3::ZERO, 0.05);
            }
            let at = w.ents[id].origin;
            if near {
                assert!((at.distance(w.ents[w.player].origin) - 75.).abs() < 1., "{behavior}: {at:?}");
            } else {
                assert!(at.x == 0. && (at.y == 400. || at.y == 500.), "{behavior}: {at:?}");
            }
            let brain = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap();
            assert!(brain.master.as_ref().is_some_and(|l| l.map.states[l.state].name.eq_ignore_ascii_case("done")), "{behavior}: not done");
        }
    }

    /// m9l2's boss folds up for its scan, then goes back to its own machine by itself.
    #[test]
    fn a_script_sets_a_characters_machine_aside_for_a_package() {
        let (mut w, mut assets) = world();
        let master = "state START\n{\n states\n {\n FIGHT : default\n }\n}\nstate FIGHT\n{\n entrycommands\n {\n usebehaviorpackage ( \"fight\" )\n }\n}\nstate SCRIPTED\n{\n}\n";
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(master));
        let mut none = |_: &str| None;
        w.library.insert("fight.st", StateMap::parse(&expand("state START\n{\n}\n", &mut none, 0)));
        w.library.insert("scan.st", StateMap::parse(&expand("state START\n{\n time ( 1 )\n states\n {\n OVER : TIME_DONE\n }\n exitcommands\n {\n setmasterstate \"FIGHT\"\n }\n}\nstate OVER\n{\n}\n", &mut none, 0)));
        w.library.packages = Some([("fight".to_owned(), "fight.st".to_owned()), ("scan".to_owned(), "scan.st".to_owned())].into());
        let solid = Solid::fixture(&[]);
        run(&mut w, &mut assets, Some(&solid), 0.5);
        assert_eq!(master_state(&w, id), "FIGHT");
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "setbehaviorpackage", &[Value::Str("scan".into())]);
        run(&mut w, &mut assets, Some(&solid), 0.5);
        assert_eq!(master_state(&w, id), "SCRIPTED");
        run(&mut w, &mut assets, Some(&solid), 1.);
        assert_eq!(master_state(&w, id), "FIGHT");
    }

    /// The small bugs of m5 stood still for good: their machine has no START, and its first state no way out.
    #[test]
    fn a_machine_without_a_start_begins_at_idle() {
        let (mut w, mut assets) = world();
        let map = "state SCRIPTED\n{\n}\nstate IDLE\n{\n states\n {\n FIGHT : default\n }\n}\nstate FIGHT\n{\n}\n";
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(map));
        let solid = Solid::fixture(&[]);
        run(&mut w, &mut assets, Some(&solid), 0.5);
        assert_eq!(master_state(&w, id), "FIGHT");
    }

    /// m5's small bugs jump at the player, come down beside them, and are done once down.
    #[test]
    fn a_character_leaps_at_its_enemy_and_lands_short_of_the_player() {
        let (mut w, mut assets) = world();
        let map = "state IDLE\n{\n behavior LeapToEnemy ( 65 )\n states\n {\n DONE : BEHAVIOR_DONE\n }\n}\nstate DONE\n{\n}\n";
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(map));
        w.ents[w.player].origin = w.ents[id].origin + vec3(120., 0., 0.);
        let player = w.player;
        w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = Some(player);
        let solid = Solid::fixture(&[(vec3(-500., -500., -100.), vec3(500., 500., 0.))]);
        let start = w.ents[id].origin;
        let mut top = start.z;
        for _ in 0..60 {
            run(&mut w, &mut assets, Some(&solid), 0.051);
            top = top.max(w.ents[id].origin.z);
        }
        let end = w.ents[id].origin;
        assert!(top > start.z + 30., "never left the ground: {top}");
        assert!(end.x > start.x + 60., "went nowhere: {end:?}");
        assert!(end.distance(w.ents[player].origin) > 20., "came down in the player: {end:?}");
        assert_eq!(master_state(&w, id), "DONE");
    }

    #[test]
    fn the_more_hated_enemy_is_chosen_though_further() {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some("state START\n{\n}\n"));
        let near = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
        let far = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
        let player = w.player;
        w.ents[player].origin = vec3(-500., 0., 10.);
        for other in [near, far] {
            w.ents[other].actor.as_mut().unwrap().health = 100.;
        }
        // A command to a name is to all who share it.
        w.ents[near].name = "near".into();
        w.ents[far].name = "far".into();
        w.ents[near].origin = vec3(200., 0., 10.);
        w.ents[far].origin = vec3(300., 60., 10.);
        let solid = Solid::fixture(&[]);
        let enemy = |w: &World| w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy;
        run(&mut w, &mut assets, Some(&solid), 0.5);
        assert_eq!(enemy(&w), Some(near));
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(far), "sethatemodifier", &[Value::Float(3.)]);
        run(&mut w, &mut assets, Some(&solid), 0.5);
        assert_eq!(enemy(&w), Some(far), "chosen again at once");
        for other in [far, near] {
            Binding { world: &mut w, assets: &mut assets }.command(None, Some(other), "sethatemodifier", &[Value::Float(0.)]);
        }
        w.ents[id].actor.as_mut().unwrap().brain.as_mut().unwrap().enemy = None;
        run(&mut w, &mut assets, Some(&solid), 0.5);
        assert_eq!(enemy(&w), None);
    }

    /// m11's rebel snipers go for the player and leave the teammates alone.
    #[test]
    fn a_target_type_limits_whom_a_character_takes_on() {
        for (kind, expect) in [(0., "friend"), (1., "player"), (2., "friend"), (4., "nobody")] {
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some("state START\n{\n}\n"));
            let friend = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
            let player = w.player;
            w.ents[player].origin = vec3(300., 60., 10.);
            w.ents[friend].origin = vec3(200., 0., 10.);
            w.ents[friend].actor.as_mut().unwrap().health = 100.;
            w.ents[friend].name = "friend".into();
            Binding { world: &mut w, assets: &mut assets }.command(None, Some(id), "settargettype", &[Value::Float(kind)]);
            run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 0.5);
            let enemy = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy;
            let who = if enemy == Some(player) { "player" } else if enemy == Some(friend) { "friend" } else { "nobody" };
            assert_eq!(who, expect, "type {kind}");
        }
    }

    #[test]
    fn a_global_state_comes_first_unless_ignored() {
        for (ignore, expect) in [("", "ouch"), ("ignoreglobalstate", "rest")] {
            let map = format!("globalstate GLOBAL_MAIN\n{{\n states\n {{\n OUCH : SHOW_PAIN\n }}\n}}\nstate START\n{{\n {ignore}\n states\n {{\n REST : SMALL_PAIN\n }}\n}}\nstate REST\n{{\n}}\nstate OUCH\n{{\n ignoreglobalstate\n}}\n");
            let (mut w, mut assets) = world();
            let master = "state START\n{\n entrycommands\n {\n usebehaviorpackage ( \"p\" )\n }\n}\n";
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(master));
            let mut none = |_: &str| None;
            w.library.insert("p.st", StateMap::parse(&expand(&map, &mut none, 0)));
            w.library.packages = Some([("p".to_owned(), "p.st".to_owned())].into());
            for n in 0..20 {
                w.time += 0.1;
                if n == 5 {
                    w.hurt(id, 1., Some(0));
                }
                tick(&mut w, &mut assets, None, Vec3::ZERO, 0.1);
            }
            let brain = w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap();
            let layer = brain.package.as_ref().expect("a package");
            assert!(layer.map.states[layer.state].name.eq_ignore_ascii_case(expect), "{}", layer.map.states[layer.state].name);
        }
    }

    /// A machine that does one thing in ONE and then rests in DONE, or in FAILED.
    fn errand(behavior: &str) -> String {
        format!("state START\n{{\n Behavior {behavior}\n states\n {{\n DONE : BEHAVIOR_SUCCESS\n FAILED : BEHAVIOR_FAILED\n }}\n}}\nstate DONE\n{{\n states\n {{\n }}\n}}\nstate FAILED\n{{\n states\n {{\n }}\n}}\n")
    }
    fn custom_node(kind: &str, origin: &str) -> std::collections::BTreeMap<String, String> {
        [("classname", "info_helpernode"), ("setcustomtype", kind), ("origin", origin), ("spawnflags", "64"), ("setnodeanim", "pull"), ("angle", "90")]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .into()
    }

    #[test]
    fn a_variable_holds_the_word_it_was_set_to() {
        let machine = "state START\n{\n states\n {\n WRONG : CHECK_VAR ( \"pulled\" , \"true\" )\n SET : default\n }\n}\nstate SET\n{\n entrycommands\n {\n setvar ( \"pulled\" , \"true\" )\n }\n states\n {\n RIGHT : CHECK_VAR ( \"Pulled\" , \"true\" )\n }\n}\nstate RIGHT\n{\n states\n {\n }\n}\nstate WRONG\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(machine));
        run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 1.);
        assert_eq!(master_state(&w, id), "RIGHT");
    }

    #[test]
    fn a_shot_out_of_sight_is_heard_and_brings_an_enemy() {
        let machine = "state START\n{\n states\n {\n FIGHT : HAVE_ENEMY NOISE_HEARD\n }\n}\nstate FIGHT\n{\n states\n {\n }\n}\n";
        for (away, expect) in [(900., "FIGHT"), (1600., "START")] {
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4)], "enemy", Some(machine));
            // Behind its back.
            w.ents[id].origin = vec3(away, 0., 0.);
            w.ents[0].origin = Vec3::ZERO;
            w.nav = crate::arena::actors::nav::Nav::from_entities(&[]);
            let open = Solid::fixture(&[]);
            run(&mut w, &mut assets, Some(&open), 0.5);
            assert_eq!(master_state(&w, id), "START");
            let player = w.player;
            w.make_noise(w.ents[player].origin, Some(player));
            run(&mut w, &mut assets, Some(&open), 0.5);
            assert_eq!(master_state(&w, id), expect, "{away} away");
        }
    }

    #[test]
    fn investigating_goes_to_the_noise_and_searches_there() {
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 8), ("search", 4)], "civilian", Some(&errand("Investigate ( \"walk\" , 5 , 0 , \"search\" , 1 )")));
        w.ents[id].origin = Vec3::ZERO;
        w.make_noise(vec3(60., 0., 0.), None);
        w.hear_noises();
        let open = Solid::fixture(&[]);
        run(&mut w, &mut assets, Some(&open), 0.5);
        let actor = |w: &World| (w.ents[id].actor.as_ref().unwrap().flag("noiseheard"), w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name.clone());
        assert_eq!(actor(&w), (true, "search".to_owned()));
        run(&mut w, &mut assets, Some(&open), 1.5);
        assert_eq!(master_state(&w, id), "DONE");
        assert!(!actor(&w).0, "it has looked into it");
    }

    #[test]
    fn an_alarm_and_an_alcove_are_nodes_of_their_own_kinds() {
        for (behavior, kind, expect) in [("UseAlarm ( \"run\" )", "alarm", "DONE"), ("UseAlarm ( \"run\" )", "lift", "FAILED"), ("Hibernate ( \"walk\" )", "hibernate", "DONE")] {
            let (mut w, mut assets) = world();
            let clips = [("idle", 4), ("run", 8), ("walk", 8), ("pull", 4), ("alcove_deactivate", 4), ("alcove_idle", 4), ("alcove_activate", 4)];
            let id = cast(&mut w, &mut assets, &clips, "civilian", Some(&errand(behavior)));
            w.ents[id].origin = Vec3::ZERO;
            w.nav = crate::arena::actors::nav::Nav::from_entities(&[custom_node(kind, "4 0 0")]);
            w.ents[id].actor.as_mut().unwrap().tendencies.insert("hibernate".into(), 1.);
            let open = Solid::fixture(&[]);
            run(&mut w, &mut assets, Some(&open), 4.);
            if kind == "hibernate" {
                assert_eq!(w.ents[id].actor.as_ref().unwrap().body.as_ref().unwrap().name, "alcove_idle");
                w.ents[id].actor.as_mut().unwrap().tendencies.insert("hibernate".into(), 0.);
                run(&mut w, &mut assets, Some(&open), 2.);
            }
            assert_eq!(master_state(&w, id), expect, "{behavior} at {kind}");
        }
    }

    #[test]
    fn a_script_sets_one_character_on_another() {
        let machine = "state START\n{\n states\n {\n FIGHT : HAVE_ENEMY CHECK_VAR ( \"manual_state\" , \"combat\" )\n }\n}\nstate FIGHT\n{\n states\n {\n }\n}\n";
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", Some(machine));
        let thing = w.add_named(Ent { name: "crate".into(), class: "trigger_once".into(), model: Some(0), durability: Some(5.), ..Default::default() });
        w.model_bounds = std::sync::Arc::new(vec![(vec3(8990., -10., 0.), vec3(9010., 10., 20.))]);
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(id), "attack", &[Value::Entity(thing)]);
        binding.command(None, Some(id), "setvar", &[Value::Str("manual_state".into()), Value::Str("combat".into())]);
        run(&mut w, &mut assets, Some(&Solid::fixture(&[])), 1.);
        assert_eq!(master_state(&w, id), "FIGHT");
        assert_eq!(w.ents[id].actor.as_ref().unwrap().brain.as_ref().unwrap().enemy, Some(thing), "kept, however far and unseen");
        assert_eq!(w.stance(thing) + super::super::brain::HEIGHT, vec3(9000., 0., 10.));
    }
}
