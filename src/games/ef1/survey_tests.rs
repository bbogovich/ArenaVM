//! How far each script of the player's own copy of the game gets, with every trigger of a level set
//! off one after another. Not a check by itself: two runs, one before a change and one after, are
//! compared. Ignored unless asked for, as it needs the game's data:
//!
//! `ARENAVM_SURVEY=<data folder> ARENAVM_SURVEY_OUT=<file> cargo test --release survey_of_scripts -- --ignored`
//!
//! `ARENAVM_SURVEY_MAPS` names some of the maps only, `ARENAVM_SURVEY_SEED` another roll of the dice, and
//! `ARENAVM_SURVEY_SAVES` has the level saved and read back every so many seconds. `ARENAVM_SURVEY_APART` gives the
//! seconds between one trigger and the next, for scenes that would otherwise cut into each other.
//! `ARENAVM_SURVEY_TWINS` has a copy, saved and read back every so many seconds, played beside the level, and writes
//! down where the two first differ. The dice are thrown anew each step, so that one more throw changes nothing later.
use super::*;
use crate::arena::script::{acting, savestate, start_level};
use crate::bsp::Bsp;
use std::cell::RefCell;
use std::io::Write;

const STEP: f32 = 0.05;
/// Seconds between one trigger and the next, and what the level is given after the last.
const APART: f32 = 8.;
const AFTER: f32 = 240.;

thread_local! {
    /// The commands run, by where they are kept: how often, and first and last when.
    static RUN: RefCell<BTreeMap<usize, (usize, f32, f32)>> = const { RefCell::new(BTreeMap::new()) };
}
/// A command is run.
pub(super) fn seen(op: &Op, now: f32) {
    RUN.with(|run| {
        let mut run = run.borrow_mut();
        let one = run.entry(op as *const Op as usize).or_insert((0, now, now));
        (one.0, one.2) = (one.0 + 1, now);
    });
}

type Found = BTreeMap<(String, usize), (usize, f32, f32, String)>;

/// Take what has been run since the last time out of the list, by script and number.
fn collect(world: &World, found: &mut Found) {
    let level = world.stage.state.as_ref().unwrap().downcast_ref::<Level>().unwrap();
    let run = RUN.with(|run| std::mem::take(&mut *run.borrow_mut()));
    for (path, script) in &level.scripts {
        for (at, op) in script.iter().flat_map(|s| s.ops.iter().enumerate()) {
            if let Some((count, first, last)) = run.get(&(op as *const Op as usize)) {
                let one = found.entry((path.clone(), at)).or_insert_with(|| (0, *first, *last, format!("{op:?}")));
                (one.0, one.2) = (one.0 + count, *last);
            }
        }
    }
}

/// The dice of one step, the same whatever came before it.
fn throw(seed: u64, nth: u64) {
    macroquad::rand::srand((seed << 32 | nth).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    macroquad::rand::rand();
}

/// The level read back from a save of it as it is now.
fn read_back(world: &World, assets: &mut Assets, map: &Bsp, name: &str, feet: Vec3) -> World {
    let save = serde_json::to_string(&savestate::capture(world, None, name, feet, 0., 0., Vec::new())).unwrap();
    let (mut fresh, _) = start_level(assets, map, name);
    savestate::apply(&serde_json::from_str(&save).unwrap(), &mut fresh, None, assets);
    fresh
}

fn step(world: &mut World, assets: &mut Assets, solid: Option<&crate::collision::World>, feet: Vec3) {
    for unseen in world.watched.values_mut() {
        *unseen = false;
    }
    tick(world, assets, None, STEP);
    world.tick(STEP, feet, false);
    acting::tick(world, assets, solid, feet, STEP);
    world.new_bodies.clear();
    world.new_props.clear();
    world.events.clear();
    world.collision_dirty = false;
    world.next_level = None;
    world.stage.film = None;
    world.player_health = 100.;
}

/// What a level and the same read back do differently, from one save to the next.
struct Twin {
    world: World,
    since: f32,
    ran: [Found; 2],
}
impl Twin {
    fn tell(self, name: &str, world: &World, out: &mut impl Write) {
        let [was, now] = &self.ran;
        let mut told = Vec::new();
        for (what, a, b) in [("LOST", was, now), ("NEW", now, was)] {
            for ((path, at), one) in a {
                let other = b.get(&(path.clone(), *at));
                if other.is_none_or(|o| o.0 < one.0 || what == "LOST" && (o.1 - one.1).abs() > 0.5) {
                    told.push((one.1, format!("{what}\t{path}\t{at}\t{}x@{:.2}\t{}\t{}", one.0, one.1, other.map_or("never".into(), |o| format!("{}x@{:.2}", o.0, o.1)), one.3)));
                }
            }
        }
        told.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, line) in &told {
            writeln!(out, "{name}\t{:.2}\t{line}", self.since).unwrap();
        }
        for line in savestate::differences((world, None), (&self.world, None)).unwrap() {
            writeln!(out, "{name}\t{:.2}\tSTATE\t{line}", self.since).unwrap();
        }
    }
}

fn survey(assets: &mut Assets, name: &str, seed: u64, (saves, apart, twins): (Option<f32>, f32, Option<f32>), out: &mut impl Write) {
    throw(seed, 0);
    RUN.with(|run| run.borrow_mut().clear());
    let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp")).unwrap()).unwrap();
    let (mut world, _) = start_level(assets, &map, name);
    let solid = crate::collision::World::from_bsp(&map).ok();
    let (feet, _) = world.arrive("").unwrap_or_else(|| map.spawn());
    let triggers: Vec<usize> = (0..world.ents.len())
        .filter(|&id| !world.ents[id].removed && (world.ents[id].class.starts_with("trigger_") && !world.ents[id].class.contains("hurt") || world.ents[id].class == "target_scriptrunner"))
        .collect();
    let (mut next, mut found) = (0, Found::new());
    let end = 5. + apart * triggers.len() as f32 + AFTER;
    let (mut saved, mut twinned) = (saves, twins);
    let (mut nth, mut twin) = (0, None::<Twin>);
    while world.time < end {
        nth += 1;
        if saved.is_some_and(|at| world.time >= at) {
            saved = saves.map(|every| world.time + every);
            collect(&world, &mut found);
            throw(seed, 0);
            world = read_back(&world, assets, &map, name, feet);
        }
        if twinned.is_some_and(|at| world.time >= at) {
            twinned = twins.map(|every| world.time + every);
            if let Some(twin) = twin.take() {
                twin.tell(name, &world, out);
            }
            throw(seed, 0);
            RUN.with(|run| run.borrow_mut().clear());
            twin = Some(Twin { world: read_back(&world, assets, &map, name, feet), since: world.time, ran: Default::default() });
        }
        let due = triggers.get(next).copied().filter(|_| world.time >= 5. + apart * next as f32);
        next += due.is_some() as usize;
        let mut play = |world: &mut World| {
            throw(seed, nth);
            if let Some(trigger) = due {
                world.set_off_by(trigger, world.player);
            }
            step(world, assets, solid.as_ref(), feet);
        };
        play(&mut world);
        if let Some(twin) = &mut twin {
            collect(&world, &mut twin.ran[0]);
            play(&mut twin.world);
            collect(&twin.world, &mut twin.ran[1]);
        }
    }
    if let Some(twin) = twin.take() {
        twin.tell(name, &world, out);
        return;
    }
    collect(&world, &mut found);
    for ((path, at), (count, first, last, op)) in &found {
        writeln!(out, "{name}\t{path}\t{at}\t{count}\t{first:.2}\t{last:.2}\t{op}").unwrap();
    }
    let level = world.stage.state.as_ref().unwrap().downcast_ref::<Level>().unwrap();
    for (id, script, at, wait) in level.kept.machine.waiting() {
        let e = &world.ents[id];
        let how = if e.removed { "removed" } else if e.figure.as_ref().is_some_and(|f| f.state.dead) { "dead" } else { "there" };
        writeln!(out, "{name}\tWAITS\t{script}\t{at}\t{wait}\t{} {how}", e.name).unwrap();
    }
    for (what, count) in &world.deferred {
        writeln!(out, "{name}\tUNDONE\t{count}\t{what}").unwrap();
    }
    writeln!(out, "{name}\tEND\t{}\t{:.0}", triggers.len(), world.time).unwrap();
    out.flush().unwrap();
}

#[test]
#[ignore]
fn survey_of_scripts() {
    let var = |name: &str| std::env::var(name).ok();
    let mut assets = Assets::open(std::path::Path::new(&var("ARENAVM_SURVEY").expect("ARENAVM_SURVEY names the data"))).unwrap();
    crate::games::activate(crate::games::detect(&mut assets).unwrap());
    let mut out = std::fs::File::create(var("ARENAVM_SURVEY_OUT").expect("ARENAVM_SURVEY_OUT names a file")).unwrap();
    let wanted = var("ARENAVM_SURVEY_MAPS");
    let seed = var("ARENAVM_SURVEY_SEED").and_then(|s| s.parse().ok()).unwrap_or(1);
    let saves = var("ARENAVM_SURVEY_SAVES").and_then(|s| s.parse().ok());
    let twins = var("ARENAVM_SURVEY_TWINS").and_then(|s| s.parse().ok());
    let apart = var("ARENAVM_SURVEY_APART").and_then(|s| s.parse().ok()).unwrap_or(APART);
    for name in crate::arena::maps(&assets) {
        if wanted.as_ref().is_none_or(|w| w.split(',').any(|w| w.eq_ignore_ascii_case(&name))) {
            let began = std::time::Instant::now();
            survey(&mut assets, &name, seed, (saves, apart, twins), &mut out);
            eprintln!("{name} {:.0} s", began.elapsed().as_secs_f32());
        }
    }
}
