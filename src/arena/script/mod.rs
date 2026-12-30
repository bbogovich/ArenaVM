//! Running a game's own level scripts.
pub mod adaption;
pub mod acting;
pub mod arms;
pub mod arsenal;
pub mod cover;
pub mod display;
mod driven;
pub mod unseen;
pub mod fighters;
pub mod figures;
pub mod fixtures;
pub mod flare;
pub mod following;
pub mod healing;
pub mod stepping_back;
pub mod fx;
pub mod homing;
pub mod ground;
pub mod leaving;
pub mod lights;
pub mod looking;
pub mod noise;
pub mod notices;
pub mod objectives;
pub mod platforms;
pub mod quake;
pub mod remains;
pub mod riding;
pub mod savestate;
pub mod shot_look;
pub mod spreading;
pub mod stage;
pub mod talk;
pub mod targeted;
pub mod turrets;
pub mod brain;
mod commands;
mod keys;
pub mod lang;
pub mod vm;
pub mod weapon_bar;
pub mod vehicle;
pub mod weather;
pub mod pushes;
pub mod usables;
pub mod world;
pub mod yielding;
use crate::assets::Assets;
use crate::bsp::Bsp;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use macroquad::prelude::{vec3, Quat, Vec3};
use vm::Vm;
use world::{Binding, World};

fn reader(assets: &mut Assets) -> impl FnMut(&str) -> Option<String> + '_ {
    |path: &str| {
        if !assets.contains(path) {
            return None;
        }
        assets.read(path).ok().map(|b| crate::arena::ui::game_text(&b))
    }
}

pub fn compile_script(assets: &mut Assets, path: &str) -> Result<lang::Program> {
    let mut read = reader(assets);
    lang::compile(path, &mut read)
}

/// A level's script, ready to run: global values set and `main` started.
pub fn start_level(assets: &mut Assets, map: &Bsp, name: &str) -> (World, Option<Vm>) {
    let mut world = World::new(map);
    world.map_name = name.to_ascii_lowercase();
    // Checks with no player body stand it on the ground; the game loop says where it really is.
    world.player_grounded = true;
    // The one the map was loaded for; a game that asks before each level says again later.
    world.skill = map.difficulty.skill();
    world.gameplay = std::rc::Rc::new(crate::arena::gameplay::Gameplay::load(assets));
    if let Some(Ok(bytes)) = world.rules.files.view_modes.map(|file| assets.read(file)) {
        world.view_mode_defs = std::rc::Rc::new(world::parse_view_modes(&crate::arena::ui::game_text(&bytes)));
    }
    acting::place_cast(&mut world, assets, map);
    let path = format!("maps/{name}.scr");
    let vm = if assets.contains(&path) {
        match compile_script(assets, &path) {
            Ok(program) => {
                for error in program.errors.iter().chain(&program.skipped) {
                    println!("Script {name}: {error}");
                }
                let mut vm = Vm::new(program);
                if let Some(init) = vm.program.init {
                    let name = vm.program.functions[init].name.clone();
                    vm.start(&name, None);
                }
                vm.start("main", None);
                Some(vm)
            }
            Err(error) => {
                println!("Script {name}: {error:#}");
                None
            }
        }
    } else {
        None
    };
    if let Some(scripts) = world.rules.level_scripts {
        (scripts.start)(&mut world, assets);
    }
    (world, vm)
}

/// One script step: run what is ready, with the data at hand.
pub fn step(vm: &mut Vm, world: &mut World, assets: &mut Assets, dt: f32) {
    let mut binding = Binding { world, assets };
    vm.step(dt, &mut binding);
}

/// Compile and run every level's script with no window, for `--arena-script-check`. What it
/// prints is the worklist: which commands the game's scripts use that do nothing yet.
pub fn check(assets: &mut Assets) -> Result<()> {
    let names = assets
        .names()
        .filter(|n| n.starts_with("maps/") && n.ends_with(".scr") && !n.contains("synopsis") && !n.ends_with("_precache.scr"))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let (mut good, mut functions, mut failures, mut skipped) = (0, 0, Vec::new(), Vec::new());
    for name in &names {
        match compile_script(assets, name) {
            Ok(program) => {
                good += 1;
                functions += program.functions.len();
                failures.extend(program.errors.iter().map(|e| format!("{name}: {e}")));
                skipped.extend(program.skipped.iter().map(|e| format!("{name}: {e}")));
            }
            Err(error) => failures.push(format!("{error:#}")),
        }
    }
    println!("{good} of {} scripts compile, {functions} functions", names.len());
    for failure in failures.iter().take(12) {
        println!("  {failure}");
    }
    println!("{} statements left out where a function could still be read", skipped.len());
    for one in skipped.iter().take(12) {
        println!("  {one}");
    }
    let (mut ran, mut cameras, mut alive, mut runaway, mut missing) = (0, 0, 0, 0, 0);
    let (mut actors, mut minds, mut fighting, mut hurt, mut cinematics) = (0, 0, 0, 0f32, 0);
    let mut unknown = BTreeMap::<String, (u32, u32)>::new();
    let mut deferred = BTreeMap::<String, u32>::new();
    let mut spinners = BTreeMap::<String, u32>::new();
    let maps = super::maps(assets);
    // ARENAVM_TRACE=<map> runs one level and says what its characters are up to.
    let trace = std::env::var("ARENAVM_TRACE").ok();
    for name in maps.iter().filter(|n| trace.as_ref().is_none_or(|t| t == *n)) {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let (mut world, vm) = start_level(assets, &map, name);
        let Some(mut vm) = vm else { continue };
        ran += 1;
        let (feet, _) = world.arrive("").unwrap_or_else(|| map.spawn());
        let mut saw_camera = false;
        let mut saw_cinematic = false;
        let mut first_cinematic = 0f32;
        let solid = crate::collision::World::from_bsp(&map).ok();
        // Ninety seconds at 20 steps a second, with the player standing at the start.
        for tick in 0..1800 {
            if trace.is_some() && tick % 100 == 0 {
                println!("--- {} s, player health {:.0}", tick / 20, world.player_health);
                for line in acting::report(&world, feet) {
                    println!("{line}");
                }
            }
            step(&mut vm, &mut world, assets, 0.05);
            world.tick(0.05, feet, false);
            acting::tick(&mut world, assets, solid.as_ref(), feet, 0.05);
            world.new_bodies.clear();
            world.new_props.clear();
            world.events.clear();
            world.collision_dirty = false;
            saw_camera |= world.view().is_some();
            if world.cin_run.is_some() && !saw_cinematic {
                saw_cinematic = true;
                first_cinematic = world.time;
            }
            if saw_cinematic && trace.is_some() && tick % 100 == 0 {
                println!("cinematic at {} of {:.0} s", tick / 20, world.cin_run.as_ref().map_or(0., |r| r.length));
            }
            if world.next_level.is_some() {
                break;
            }
        }
        cameras += saw_camera as u32;
        cinematics += saw_cinematic as u32;
        if saw_cinematic {
            println!("  {name}: played a cinematic, first at {first_cinematic:.0} s");
        }
        actors += world.ents.iter().filter(|e| e.actor.is_some()).count() as u32;
        minds += world.ents.iter().filter(|e| e.actor.as_ref().is_some_and(|a| a.brain.is_some())).count() as u32;
        fighting += world.ents.iter().filter(|e| e.actor.as_ref().and_then(|a| a.brain.as_ref()).is_some_and(|b| b.enemy.is_some())).count() as u32;
        hurt += world.damage_taken;
        if world.damage_taken > 0. {
            println!("  {name}: the standing player took {:.0} damage", world.damage_taken);
        }
        alive += vm.threads.len();
        runaway += vm.runaway;
        for (function, count) in &vm.spinners {
            *spinners.entry(format!("{name}: {function}")).or_default() += count;
        }
        missing += world.missing_targets;
        for (command, count) in &world.unknown {
            let slot = unknown.entry(command.clone()).or_default();
            slot.0 += count;
            slot.1 += 1;
        }
        for (command, count) in &world.deferred {
            *deferred.entry(command.clone()).or_default() += count;
        }
    }
    println!(
        "{ran} of {} levels ran 90 s: {cameras} cued a camera, {alive} threads still waiting, {runaway} cut short for spinning, {missing} commands aimed at absent entities",
        maps.len()
    );
    println!("{actors} characters and animated props, {minds} with state machines, {fighting} fighting at the end, {cinematics} levels played a cinematic; the standing player took {hurt:.0} damage");
    for (function, count) in spinners.iter().take(12) {
        println!("  spinning {count:>6}  {function}");
    }
    let mut list = unknown.into_iter().collect::<Vec<_>>();
    list.sort_by_key(|(_, (count, _))| std::cmp::Reverse(*count));
    println!("{} commands not implemented, most used first:", list.len());
    for (command, (count, levels)) in list.iter().take(40) {
        println!("  {count:>6} in {levels:>3} levels  {command}");
    }
    let total: u32 = deferred.values().sum();
    let mut later = deferred.into_iter().collect::<Vec<_>>();
    later.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    println!("{} commands left for later phases, {total} calls; most used:", later.len());
    for (command, count) in later.iter().take(14) {
        println!("  {count:>8}  {command}");
    }
    Ok(())
}

/// With no window: save and restore every level part way through its script, and carry on. A
/// restored level should neither fail nor lose what it had; an error when one does.
pub fn save_check(assets: &mut Assets) -> Result<()> {
    let maps = super::maps(assets);
    let (mut good, mut bad, mut bytes) = (0, 0, 0usize);
    for name in &maps {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let (mut world, mut vm) = start_level(assets, &map, name);
        if vm.is_none() && world.rules.level_scripts.is_none() {
            continue;
        }
        let solid = crate::collision::World::from_bsp(&map).ok();
        let (feet, _) = world.arrive("").unwrap_or_else(|| map.spawn());
        let run = |vm: &mut Option<Vm>, world: &mut World, assets: &mut Assets, steps: usize| {
            for _ in 0..steps {
                if let Some(vm) = vm {
                    step(vm, world, assets, 0.05);
                }
                if let Some(scripts) = world.rules.level_scripts {
                    (scripts.tick)(world, assets, solid.as_ref(), 0.05);
                }
                world.tick(0.05, feet, false);
                acting::tick(world, assets, solid.as_ref(), feet, 0.05);
                world.new_bodies.clear();
                world.new_props.clear();
                world.events.clear();
                world.collision_dirty = false;
                world.next_level = None;
            }
        };
        run(&mut vm, &mut world, assets, 400);
        let save = savestate::capture(&world, vm.as_ref(), name, feet, 0., 0., Vec::new());
        let text = serde_json::to_string(&save)?;
        bytes = bytes.max(text.len());
        let back: savestate::Save = serde_json::from_str(&text).map_err(|e| {
            let at = e.column().saturating_sub(120);
            anyhow::anyhow!("{name}: {e}: {}", &text[at..(at + 160).min(text.len())])
        })?;
        let (mut fresh, mut fresh_vm) = start_level(assets, &map, name);
        savestate::apply(&back, &mut fresh, fresh_vm.as_mut(), assets);
        let mut lost = savestate::differences((&world, vm.as_ref()), (&fresh, fresh_vm.as_ref()))?;
        run(&mut fresh_vm, &mut fresh, assets, 1);
        lost.extend(savestate::empty_hands(&world, &fresh));
        if lost.is_empty() {
            good += 1;
        } else {
            bad += 1;
            println!("  {name}: {} differences after restoring", lost.len());
            for line in lost.iter().take(20) {
                println!("    {line}");
            }
        }
        run(&mut fresh_vm, &mut fresh, assets, 199);
    }
    println!("{good} levels saved and restored; {bad} differ; largest save {} KB", bytes / 1024);
    anyhow::ensure!(bad == 0, "{bad} levels are not restored as they were saved");
    Ok(())
}

/// With no window: hand the player a real weapon and fire on the nearest enemy of a level, to see
/// that the whole chain from trigger to death holds together.
pub fn fight_check(assets: &mut Assets, name: &str, weapon: &str) -> Result<()> {
    let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
    let (mut world, vm) = start_level(assets, &map, name);
    let mut vm = vm.context("no script")?;
    let solid = crate::collision::World::from_bsp(&map).ok();
    let (feet, _) = map.spawn();
    arsenal::give_weapon(&mut world, assets, weapon);
    world.arsenal.current = Some(0);
    let mut seen = None;
    for tick in 0..2400 {
        step(&mut vm, &mut world, assets, 0.05);
        world.tick(0.05, feet, false);
        let target = world.ents.iter().position(|e| {
            !e.removed && !e.hidden && e.actor.as_ref().is_some_and(|a| a.actor_type == "enemy" && a.health > 0. && !a.invulnerable)
        });
        if let Some(target) = target {
            if seen != Some(target) {
                println!("{:.1} s: firing on entity {target}", tick as f32 * 0.05);
                seen = Some(target);
            }
            // Stands beside it for the test: this is about the chain, not the marksmanship.
            // It comes round from each side in turn, in case a wall is in the way of one.
            let side = Quat::from_rotation_z((tick / 20) as f32 * std::f32::consts::FRAC_PI_2);
            let chest = world.ents[target].origin + vec3(0., 0., 48.);
            let eye = chest + side * vec3(-80., 0., 8.);
            world.arsenal.eye = eye;
            world.arsenal.forward = (chest - eye).normalize();
            world.arsenal.rotation = side;
            arsenal::pull_trigger(&mut world, assets, None, 0);
        }
        arsenal::tick_view(&mut world, assets, 0.05, true);
        acting::tick(&mut world, assets, solid.as_ref(), feet, 0.05);
        world.new_bodies.clear();
        world.new_props.clear();
        world.events.clear();
        if let Some(next) = world.next_level.take() {
            println!("{:.1} s: level ends: {next}", tick as f32 * 0.05);
            break;
        }
    }
    let a = &world.arsenal;
    let dead = world.ents.iter().filter(|e| e.actor.as_ref().is_some_and(|x| x.actor_type == "enemy" && x.health <= 0.)).count();
    println!("{name}: {} shots, {} hits, {dead} enemies dead, {} rounds left in clip, player health {:.0}", a.shots, a.hits, a.loaded(), world.player_health);
    Ok(())
}

/// With no window: walk a player into each trigger of a level, nearest first, pressing use, as far
/// as the level allows. Says what it reached, and what's left, to show where a level gets stuck.
/// `name` may end in `$spot`, a player start to arrive at. With `ARENAVM_VISIT_LEVELS=n` it follows
/// the next n level changes too, carrying the game's variables as a real level change does.
pub fn visit_check(assets: &mut Assets, name: &str) -> Result<()> {
    let follow = std::env::var("ARENAVM_VISIT_LEVELS").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let mut next = Some(name.to_owned());
    let mut game_vars = BTreeMap::new();
    for _ in 0..=follow {
        let Some(name) = next.take() else { break };
        let (ended, vars) = visit_level(assets, &name, game_vars)?;
        game_vars = vars;
        next = ended;
    }
    Ok(())
}

/// One level of `visit_check`. Gives the level it ended into, if any, and the game's variables.
/// The answers `ARENAVM_CHOICE` lists for the conversation choices of a check, counting from 1.
pub fn choices() -> std::collections::VecDeque<usize> {
    std::env::var("ARENAVM_CHOICE").map(|s| s.split(',').filter_map(|n| n.trim().parse().ok()).collect()).unwrap_or_default()
}
/// The answer to the next choice; the last one serves for all that follow.
pub fn next_choice(answers: &mut std::collections::VecDeque<usize>) -> Option<usize> {
    if answers.len() > 1 { answers.pop_front() } else { answers.front().copied() }
}
fn visit_level(assets: &mut Assets, full: &str, game_vars: BTreeMap<String, lang::Value>) -> Result<(Option<String>, BTreeMap<String, lang::Value>)> {
    let (name, spot) = full.split_once('$').unwrap_or((full, ""));
    let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
    let (mut world, vm) = start_level(assets, &map, name);
    world.game_vars = game_vars;
    let mut vm = vm.context("no script")?;
    let solid = crate::collision::World::from_bsp(&map).ok();
    let (mut feet, _) = world.arrive(spot).unwrap_or_else(|| map.spawn());
    let mut shown = Vec::new();
    let mut idle = 0;
    let mut tick = 0;
    let mut answers = choices();
    let mut hold = 0;
    let mut last = String::new();
    let mut visited = Vec::new();
    let fight = std::env::var_os("ARENAVM_VISIT_FIGHT").is_some();
    let mut struck = Vec::new();
    // Visits in a row that found no trigger left to walk into.
    let mut spent = 0;
    // When the fight hook last hit something: the exits wait while it still finds targets.
    let mut last_kill = 0;
    // Scenes hold the player for long fixed waits, so a running scene gets longer before giving up.
    let patience = |world: &World| if world.view().is_some() || world.cin_run.is_some() || world.cinematic { 20 * 240 } else { 20 * 45 };
    while tick < 20 * 900 && idle < patience(&world) {
        let using = tick % 40 == 0;
        step(&mut vm, &mut world, assets, 0.05);
        world.tick(0.05, feet, using);
        world.tick_puzzle(0.05, feet, using, true, None);
        arsenal::tick_view(&mut world, assets, 0.05, false);
        acting::tick(&mut world, assets, solid.as_ref(), feet, 0.05);
        world.new_bodies.clear();
        world.new_props.clear();
        world.events.clear();
        world.collision_dirty = false;
        world.player_health = 100.;
        tick += 1;
        idle += 1;
        // A conversation choice is answered with ARENAVM_CHOICE's option, or the first.
        if let Some(name) = world.branch.as_ref().map(|b| b.name.clone()) {
            let n = next_choice(&mut answers).unwrap_or(1);
            if let Some(thread) = world.choose(n) {
                println!("{:>6.1} s  chooses {n} of {name}: {thread}", tick as f32 * 0.05);
                idle = 0;
            }
        }
        // Console commands the script sends: a level change or a return to the menu ends the level.
        for command in std::mem::take(&mut world.ui_commands) {
            // A script still sending commands, such as the credits' pages, is making progress.
            idle = 0;
            let words = command.split_whitespace().collect::<Vec<_>>();
            match words.first().map(|w| w.to_ascii_lowercase()).as_deref() {
                Some("map") | Some("gamemap") if words.len() > 1 => world.next_level = Some(words[1].to_owned()),
                Some("disconnect") => {
                    println!("{:>6.1} s  disconnects to the menu", tick as f32 * 0.05);
                    println!("{name}: reached its exit");
                    return Ok((None, world.game_vars));
                }
                _ => {}
            }
        }
        for o in &world.objectives.list {
            let state = format!("{} {}{}", o.name, if o.complete { "done" } else if o.shown { "shown" } else { "" }, if o.failed { " failed" } else { "" });
            if (o.shown || o.complete) && !shown.contains(&state) {
                println!("{:>6.1} s  objective {state}", tick as f32 * 0.05);
                shown.push(state);
                idle = 0;
            }
        }
        if let Some(next) = world.next_level.take() {
            println!("{:>6.1} s  level ends: {next}", tick as f32 * 0.05);
            println!("{name}: reached its exit");
            return Ok((Some(next), world.game_vars));
        }
        // With ARENAVM_VISIT_FIGHT, the nearest enemy or target in reach is hit once a second, by the player.
        if fight && tick % 20 == 0 && !world.frozen {
            let foe = world
                .ents
                .iter()
                .enumerate()
                // Once the triggers run out, targets further off are sought too.
                .filter(|(_, e)| !e.removed && !e.hidden && e.origin.distance(feet) < if spent > 0 { 6000. } else { 2000. })
                // Enemies, and targets: things a script waits to see damaged.
                .filter(|(_, e)| match &e.actor {
                    Some(a) => a.actor_type == "enemy" && a.health > 0. && !a.invulnerable,
                    None => !e.on_damage.is_empty() || e.triggers_on_death(),
                })
                // A target is shot once; it answers then or not at all.
                .filter(|(id, e)| e.actor.is_some() || !struck.contains(id))
                .min_by(|a, b| a.1.origin.distance_squared(feet).total_cmp(&b.1.origin.distance_squared(feet)))
                .map(|(id, e)| (id, e.name.clone()));
            if let Some((id, label)) = foe {
                println!("{:>6.1} s  kills {}", tick as f32 * 0.05, if label.is_empty() { format!("#{id}") } else { label });
                let player = world.player;
                if world.ents[id].actor.is_none() {
                    struck.push(id);
                }
                world.hurt(id, 100_000., Some(player));
                idle = 0;
                last_kill = tick;
            }
        }
        // One trigger at a time, once the player can move and nothing is holding the scene.
        hold -= 1;
        if hold <= 0 && !world.arsenal.immobile && !world.frozen {
            let spots = world.trigger_spots();
            let fresh = spots.iter().filter(|s| !visited.contains(&s.0)).collect::<Vec<_>>();
            // Once every trigger has been visited, and nothing new has opened for 30 s (scenes
            // and fights open more), the level's own exits are tried too.
            spent = if fresh.is_empty() { spent + 1 } else { 0 };
            let exits = world.exit_spots();
            let fighting = fight && tick - last_kill < 100;
            let fresh = if fresh.is_empty() && spent > 30 && !fighting { exits.iter().filter(|s| !visited.contains(&s.0)).collect() } else { fresh };
            let pool = if fresh.is_empty() { spots.iter().collect() } else { fresh };
            if let Some((id, at, thread)) = pool.into_iter().min_by(|a, b| a.1.distance_squared(feet).total_cmp(&b.1.distance_squared(feet))) {
                visited.push(*id);
                feet = *at - vec3(0., 0., 28.);
                let label = if thread.is_empty() { format!("#{id}") } else { thread.clone() };
                if label != last {
                    println!("{:>6.1} s  walks into {label}", tick as f32 * 0.05);
                    last = label;
                    idle = 0;
                }
                hold = 20;
            }
        }
    }
    println!("{name}: stopped at {:.0} s; {} triggers left, {} threads still waiting", tick as f32 * 0.05, world.trigger_spots().len(), vm.threads.len());
    for thread in vm.threads.iter().take(8) {
        println!("  waiting: {}", vm.describe(thread));
    }
    Ok((None, world.game_vars))
}

/// With no window: a map of the floor's height over an area, to plan a drive's route. Takes a
/// map, the area's corners, the cell size and the height to look down from.
pub fn floor_map(assets: &mut Assets, spec: &str) -> Result<()> {
    let words = spec.split_whitespace().collect::<Vec<_>>();
    anyhow::ensure!(words.len() >= 7, "map x0 y0 x1 y1 step ztop");
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.);
    let map = Bsp::parse(&assets.read(&format!("maps/{}.bsp", words[0]))?)?;
    let mut solid = crate::collision::World::from_bsp(&map)?;
    // The level's script runs its first five seconds, which often removes or adds clips.
    let (mut world, vm) = start_level(assets, &map, words[0]);
    if let Some(mut vm) = vm {
        let feet = map.spawn().0;
        for _ in 0..100 {
            step(&mut vm, &mut world, assets, 0.05);
            world.tick(0.05, feet, false);
        }
    }
    let mut colliders = world.colliders();
    colliders.extend(crate::arena::movers::Movers::load(&map)?.colliders(|_| true));
    solid.set_dynamic(colliders);
    let (x0, y0, x1, y1, step, top) = (number(1), number(2), number(3), number(4), number(5).max(8.), number(6));
    // Each cell: the floor below `top`, in steps of 32 units down (0-9, then a-z), '#' where `top`
    // itself is inside something, '.' where there is nothing within 1200 units.
    println!("floor below z {top}, {step} units a cell; rows from y {y1} down to {y0}, columns from x {x0} to {x1}");
    let mut y = y1;
    while y >= y0 {
        let mut row = String::new();
        let mut x = x0;
        while x <= x1 {
            let from = vec3(x, y, top);
            let hit = solid.sweep(from, from - Vec3::Z * 1200., vec3(8., 8., 1.));
            row.push(if hit.start_solid {
                '#'
            } else if hit.fraction >= 1. {
                '.'
            } else {
                let band = (hit.fraction * 1200. / 32.) as u32;
                char::from_digit(band.min(35), 36).unwrap_or('?')
            });
            x += step;
        }
        println!("{y:6.0} {row}");
        y -= step;
    }
    Ok(())
}

/// With no window: the way a character would walk between two points over the map's path nodes,
/// as `go` steps for a drive; where the nodes don't join them, the way over the ground itself.
/// Takes a map, the two points and, for the ground, the size of a cell (32).
pub fn route_check(assets: &mut Assets, spec: &str) -> Result<()> {
    let words = spec.split_whitespace().collect::<Vec<_>>();
    anyhow::ensure!(words.len() >= 7, "map x0 y0 z0 x1 y1 z1");
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.);
    let map = Bsp::parse(&assets.read(&format!("maps/{}.bsp", words[0]))?)?;
    let mut solid = crate::collision::World::from_bsp(&map)?;
    let (mut world, vm) = start_level(assets, &map, words[0]);
    if let Some(mut vm) = vm {
        let feet = map.spawn().0;
        for _ in 0..100 {
            step(&mut vm, &mut world, assets, 0.05);
            world.tick(0.05, feet, false);
        }
    }
    let mut colliders = world.colliders();
    colliders.extend(crate::arena::movers::Movers::load(&map)?.colliders(|_| true));
    solid.set_dynamic(colliders);
    solid.set_obstacles(world.obstacles());
    let (from, to) = (vec3(number(1), number(2), number(3)), vec3(number(4), number(5), number(6)));
    match world.nav.route(&solid, from, to) {
        Some(path) => {
            println!("route from {from} to {to}, {} steps:", path.len());
            for p in path {
                println!("go {:.0} {:.0}  (z {:.0})", p.x, p.y, p.z);
            }
        }
        None => {
            println!("no route from {from} to {to} over the path nodes");
            let (way, there) = ground::route(&solid, from, to, if words.len() > 7 { number(7).max(16.) } else { 32. });
            println!("over the ground{}, {} steps:", if there { "" } else { ", only to the nearest place reached" }, way.len());
            for (p, jump) in way {
                println!("go {:.0} {:.0}{}  (z {:.0})", p.x, p.y, if jump { " jump" } else { "" }, p.z);
            }
        }
    }
    Ok(())
}

/// With no window: every place within a radius where the player can stand, standing or crouched,
/// with a clear shot at a point (or any of the corners of a box around it), nearest first. Takes a
/// map, the point, the radius, then optionally the box's half size and the cell size.
pub fn sight_check(assets: &mut Assets, spec: &str) -> Result<()> {
    let words = spec.split_whitespace().collect::<Vec<_>>();
    anyhow::ensure!(words.len() >= 5, "map x y z radius [hx hy hz] [cell]");
    let number = |i: usize, or: f32| words.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(or);
    let map = Bsp::parse(&assets.read(&format!("maps/{}.bsp", words[0]))?)?;
    let mut solid = crate::collision::World::from_bsp(&map)?;
    let (mut world, vm) = start_level(assets, &map, words[0]);
    if let Some(mut vm) = vm {
        let feet = map.spawn().0;
        for _ in 0..100 {
            step(&mut vm, &mut world, assets, 0.05);
            world.tick(0.05, feet, false);
        }
    }
    let mut colliders = world.colliders();
    colliders.extend(crate::arena::movers::Movers::load(&map)?.colliders(|_| true));
    solid.set_dynamic(colliders);
    let target = vec3(number(1, 0.), number(2, 0.), number(3, 0.));
    let radius = number(4, 512.);
    let half = vec3(number(5, 0.), number(6, 0.), number(7, 0.));
    let cell = number(8, 16.).max(4.);
    let mut aims = vec![target];
    for corner in 0..8 {
        let sign = |bit: i32| if corner & bit != 0 { 0.8 } else { -0.8 };
        aims.push(target + half * vec3(sign(1), sign(2), sign(4)));
    }
    let profile = crate::games::active();
    let crouched_eye = profile.eye - (profile.body - profile.crouched_body);
    let mut found = Vec::new();
    let mut floors = 0;
    let mut y = target.y - radius;
    while y <= target.y + radius {
        let mut x = target.x - radius;
        while x <= target.x + radius {
            // Each floor in this column, from the top down.
            let mut z = target.z + radius;
            while z > target.z - radius {
                let from = vec3(x, y, z);
                solid.set_body_height(profile.crouched_body);
                if !solid.body_clear(from) {
                    z -= 8.;
                    continue;
                }
                let hit = solid.body_trace(from, from - Vec3::Z * (z - (target.z - radius)));
                if hit.fraction >= 1. {
                    break;
                }
                let feet = from - Vec3::Z * ((z - (target.z - radius)) * hit.fraction);
                if hit.normal.z > 0.7 {
                    solid.set_body_height(profile.body);
                    let standing = solid.body_clear(feet);
                    let eye = feet + Vec3::Z * if standing { profile.eye } else { crouched_eye };
                    floors += 1;
                    // A shot that ends inside the box reaches it, though a model there stops it.
                    let reaches = |aim: Vec3| {
                        let end = eye.lerp(aim, solid.shot_sweep(eye, aim, Vec3::ZERO).fraction);
                        ((end - target).abs() - half).max_element() <= 8.
                    };
                    if eye.distance(target) <= radius && aims.iter().any(|&aim| reaches(aim)) {
                        found.push((eye.distance(target), feet, standing));
                    }
                }
                z = feet.z - 8.;
            }
            x += cell;
        }
        y += cell;
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("{} of {floors} places to stand have a clear shot at {target:.0} within {radius}", found.len());
    for (distance, feet, standing) in found.iter().take(std::env::var("ARENAVM_SIGHT_LIST").ok().and_then(|v| v.parse().ok()).unwrap_or(40)) {
        println!("  {:.0} {:.0} {:.0}  {:.0} away{}", feet.x, feet.y, feet.z, distance, if *standing { "" } else { ", crouched" });
    }
    Ok(())
}

/// With no window: run the real player along a line and say how far it got. Takes a map, a start,
/// a direction, then `walk`, `crouch` or `jump` with where along the line to jump.
pub fn path_check(assets: &mut Assets, spec: &str) -> Result<()> {
    let words = spec.split_whitespace().collect::<Vec<_>>();
    anyhow::ensure!(words.len() >= 7, "map x y z dx dy walk|crouch|jump [distance]");
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok()).unwrap_or(0.);
    let map = Bsp::parse(&assets.read(&format!("maps/{}.bsp", words[0]))?)?;
    let (mut world, vm) = start_level(assets, &map, words[0]);
    drop(vm);
    for e in &mut world.ents {
        e.clear_alpha();
    }
    let mut solid = crate::collision::World::from_bsp(&map)?;
    let mut colliders = world.colliders();
    colliders.extend(crate::arena::movers::Movers::load(&map)?.colliders(|_| true));
    solid.set_dynamic(colliders);
    let profile = crate::games::active();
    let start = vec3(number(1), number(2), number(3));
    let way = macroquad::prelude::vec2(number(4), number(5)).normalize_or_zero();
    let crouching = words[6] == "crouch";
    solid.set_body_height(if crouching { profile.crouched_body } else { profile.body });
    let mut player = crate::movement::Player::new(start);
    let mut clock = crate::movement::FixedClock::default();
    let mut jumped = false;
    let mut top = start.z;
    // `climb` pushes forward for the given seconds, on a ladder climbing, then lets go for two.
    let climbing = words[6] == "climb";
    let pushing = if climbing { (number(7) * 60.) as usize } else { 240 };
    let mut let_go = None;
    let (mut hardest, mut landings) = (0f32, player.landings);
    // `ARENAVM_TRACE=volumes` lists ladders and triggers with their threads, to choose a start.
    if std::env::var("ARENAVM_TRACE").is_ok_and(|v| v == "volumes") {
        for e in world.ents.iter().filter(|e| e.volume.is_some()) {
            let (min, max) = e.volume.unwrap();
            println!("{} {} {:.0} .. {:.0}", e.class, e.thread, min, max);
        }
        for e in world.ents.iter().filter(|e| e.dispenser.is_some()) {
            println!("{} at {:.0}: {:?}", e.class, e.origin, e.dispenser.as_ref().unwrap());
        }
    }
    for frame in 0..pushing + if climbing { 120 } else { 0 } {
        let along = (player.feet - start).truncate().dot(way);
        let jump = words[6] == "jump" && !jumped && along >= number(7);
        jumped |= jump;
        let push = frame < pushing;
        if climbing {
            player.ladder = (world.on_ladder(player.feet, profile.body) || solid.on_ladder(player.feet, profile.body)).then_some(if push { 150. } else { 0. });
            if !push && let_go.is_none() {
                let_go = Some(player.feet.z);
            }
        }
        let wish = if push { way } else { macroquad::prelude::Vec2::ZERO };
        let controls = crate::movement::Controls { wish, jump, run: !crouching, use_pressed: false, swim: Vec3::ZERO, rise: 0. };
        clock.advance(1. / 60., &solid, &mut player, controls);
        top = top.max(player.feet.z);
        hardest = hardest.max(if player.landings != landings { player.landing_speed } else { 0. });
        landings = player.landings;
    }
    let cost = profile.hard_landing.iter().find(|(speed, _)| hardest > *speed).map_or(0., |&(_, d)| d);
    println!("hardest landing {hardest:.0} units a second: {cost:.0} damage");
    if let Some(z) = let_go {
        println!("let go of the ladder at {z:.0}; two seconds later at {:.0}", player.feet.z);
    }
    println!("{spec}: went {:.0} along, ended at {:.0}, highest feet {top:.0}", (player.feet - start).truncate().dot(way), player.feet);
    Ok(())
}

#[cfg(test)]
mod choice_tests {
    #[test]
    fn listed_answers_are_given_in_turn_and_the_last_repeats() {
        let mut answers = [2, 1].into();
        assert_eq!([0; 3].map(|_| super::next_choice(&mut answers)), [Some(2), Some(1), Some(1)]);
        assert_eq!(super::next_choice(&mut Default::default()), None);
    }
}
