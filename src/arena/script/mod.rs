//! Running a game's own level scripts.
pub mod acting;
pub mod brain;
pub mod lang;
pub mod vm;
pub mod world;
use crate::assets::Assets;
use crate::bsp::Bsp;
use anyhow::Result;
use std::collections::BTreeMap;
use vm::Vm;
use world::{Binding, World};

fn reader(assets: &mut Assets) -> impl FnMut(&str) -> Option<String> + '_ {
    |path: &str| {
        if !assets.contains(path) {
            return None;
        }
        assets.read(path).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
    }
}

pub fn compile_script(assets: &mut Assets, path: &str) -> Result<lang::Program> {
    let mut read = reader(assets);
    lang::compile(path, &mut read)
}

/// A level's script, ready to run: global values set and `main` started.
pub fn start_level(assets: &mut Assets, map: &Bsp, name: &str) -> (World, Option<Vm>) {
    let mut world = World::new(map);
    acting::place_cast(&mut world, assets, map);
    let path = format!("maps/{name}.scr");
    let vm = if assets.contains(&path) {
        match compile_script(assets, &path) {
            Ok(program) => {
                for error in &program.errors {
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
    let (mut good, mut functions, mut failures) = (0, 0, Vec::new());
    for name in &names {
        match compile_script(assets, name) {
            Ok(program) => {
                good += 1;
                functions += program.functions.len();
                failures.extend(program.errors.iter().map(|e| format!("{name}: {e}")));
            }
            Err(error) => failures.push(format!("{error:#}")),
        }
    }
    println!("{good} of {} scripts compile, {functions} functions", names.len());
    for failure in failures.iter().take(12) {
        println!("  {failure}");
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
        let (feet, _) = map.spawn();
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
