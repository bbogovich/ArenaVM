//! Checks that walk whole levels: every map's view for `--sweep`, and the walking check.
use super::level::{arrival_camera, load_level};
use crate::collision::PLAYER_HALF;
use crate::arena::movers::Movers;
use crate::arena::script::world::World;
use crate::movement::{Controls, FixedClock, Player, EYE_HEIGHT};
use crate::assets::Assets;
use anyhow::Result;
use macroquad::prelude::*;

/// Every map through the real GPU path. Reports each failure and carries on, so one bad map
/// does not hide the rest.
pub(super) async fn sweep(assets: &mut Assets, folder: &std::path::Path) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let mut maps = crate::arena::maps(assets);
    // `ARENAVM_SWEEP_PART=2/4`: every fourth map from the second, to share the work out.
    if let Some((part, of)) = std::env::var("ARENAVM_SWEEP_PART").ok().and_then(|v| {
        let (part, of) = v.split_once('/')?;
        Some((part.parse::<usize>().ok()?.checked_sub(1)?, of.parse::<usize>().ok().filter(|n| *n > 0)?))
    }) {
        maps = maps.into_iter().skip(part).step_by(of).collect();
    }
    let mut failed = Vec::new();
    for name in &maps {
        let mut level = match load_level(assets, name, 1., 100.) {
            Ok(level) => level,
            Err(error) => {
                println!("FAIL {name}: {error:#}");
                failed.push(name.clone());
                continue;
            }
        };
        // Let the level script set the stage, as a player would see it.
        if let Some(vm) = &mut level.vm {
            for _ in 0..20 {
                crate::arena::script::step(vm, &mut level.world, assets, 0.05);
                level.world.tick(0.05, level.player.as_ref().map_or(Vec3::ZERO, |p| p.feet), false);
                level.world.events.clear();
            }
        }
        let movers = &level.movers;
        let transforms = level.world.transforms(&|model| movers.slide(model));
        let camera = arrival_camera(&level);
        let scene = &mut level.scene;
        let target = camera.position + camera.forward();
        let view = Camera3D {
            position: camera.position,
            target,
            up: Vec3::Z,
            fovy: 75f32.to_radians(),
            z_near: 2.,
            z_far: 60000.,
            ..Default::default()
        };
        for _ in 0..3 {
            clear_background(BLACK);
            set_camera(&view);
            crate::lighting::select(Vec::new(), camera.position, &scene.world);
            crate::render_fx::begin_view(&view, 1., &scene.atmosphere, false);
            scene.draw(camera.position, 1., false, false, &transforms);
            scene.draw(camera.position, 1., false, true, &transforms);
            crate::render_fx::finish();
            set_default_camera();
            next_frame().await;
        }
        clear_background(BLACK);
        set_camera(&view);
        crate::lighting::select(Vec::new(), camera.position, &scene.world);
        crate::render_fx::begin_view(&view, 1., &scene.atmosphere, false);
        scene.draw(camera.position, 1., false, false, &transforms);
        scene.draw(camera.position, 1., false, true, &transforms);
        crate::render_fx::finish();
        set_default_camera();
        crate::render::save_capture(&folder.join(format!("{}.png", name.replace('/', "-"))))?;
        next_frame().await;
        println!("OK {name}");
    }
    println!("{} maps drawn, {} failed", maps.len() - failed.len(), failed.len());
    anyhow::ensure!(failed.is_empty(), "{} maps failed: {}", failed.len(), failed.join(", "));
    Ok(())
}

/// The class of a brush entity whose shape a player who dropped from `from` to `to` passed through,
/// when the drop was more than a step or two.
fn fallen_through(map: &crate::bsp::Bsp, from: Vec3, to: Vec3) -> Option<String> {
    if from.z - to.z <= 64. {
        return None;
    }
    let (above, below) = (from + Vec3::Z * 24., to + Vec3::Z * 2.);
    map.entities.iter().find_map(|e| {
        // A trigger is there to be passed through.
        if e.get("classname").is_some_and(|c| c.starts_with("trigger_")) {
            return None;
        }
        let index = e.get("model")?.strip_prefix('*')?.parse().ok().filter(|&i: &usize| i < map.models.len())?;
        let shape = crate::collision::Collider::model_and_patches(map, index).ok()?;
        let rules = crate::games::active().rules;
        if crate::arena::script::usables::starts_away(rules.classes, e) {
            return None;
        }
        // Where a game's brushes stay about their origin, that is where this one stands.
        let at = e.get("origin").filter(|_| rules.drawing.brushes_about_origin).and_then(|o| crate::bsp::vector(o)).unwrap_or(Vec3::ZERO);
        (shape.translated(at).trace(above, below, vec3(15., 15., 1.)).fraction < 1.).then(|| e.get("classname").cloned().unwrap_or_default())
    })
}

/// With no window: stand a player on every map and let them settle. A player who falls for
/// seconds, or can't fit at the start, means the map's collision was not read correctly.
pub fn walk_check(assets: &mut Assets) -> Result<()> {
    use crate::bsp::Bsp;
    let names = crate::arena::maps(assets);
    let (mut good, mut problems) = (0, Vec::new());
    let (mut doors_tested, mut doors_good) = (0, 0);
    for name in &names {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let mut world = crate::collision::World::from_bsp(&map)?;
        let movers = Movers::load(&map)?;
        let mut colliders = World::new(&map).colliders();
        colliders.extend(movers.colliders(|_| true));
        world.set_dynamic(colliders);
        let starts = map.entities.iter().filter(|e| e.get("classname").is_some_and(|c| {
            c == "info_player_start" || c == "info_player_deathmatch"
        })).count();
        // Where the player is put, as when the map is opened from the list.
        let places = crate::games::active().rules.starts.map(|starts| starts(assets, &map));
        if places.as_ref().is_some_and(Vec::is_empty) {
            problems.push(format!("{name}: has no start"));
            continue;
        }
        let chosen = places.as_ref().and_then(|p| crate::games::with_room(p, |feet| world.body_clear(feet)));
        let starts = places.as_ref().map_or(starts, Vec::len);
        let (eye, _) = chosen.unwrap_or_else(|| map.spawn());
        let Some(mut player) = Player::spawn(&world, eye) else {
            problems.push(format!("{name}: no room to stand at {eye:.0} ({starts} starts)"));
            continue;
        };
        let mut clock = FixedClock::default();
        for _ in 0..240 {
            clock.advance(1. / 60., &world, &mut player, Controls::default());
        }
        let start_feet = player.feet;
        if !player.grounded {
            problems.push(format!("{name}: still in the air after 4 s at {:.0}", player.feet));
            continue;
        }
        // Falling is straight down, so one who has come to rest aside was never at the place.
        if places.is_some() && player.feet.truncate().distance(eye.truncate()) > 64. {
            problems.push(format!("{name}: not at its start: {eye:.0} gives {:.0}", player.feet));
            continue;
        }
        // A long drop is the map's own, unless it was through a part of the map that isn't solid.
        if places.is_some() {
            if let Some(class) = fallen_through(&map, eye - Vec3::Z * EYE_HEIGHT, player.feet) {
                problems.push(format!("{name}: not at its start: fell through a {class} from {eye:.0} to {:.0}", player.feet));
                continue;
            }
        }
        // A short walk must move them, and the ground must hold.
        for _ in 0..120 {
            let wish = vec2(1., 0.);
            clock.advance(1. / 60., &world, &mut player, Controls { wish, ..Default::default() });
        }
        // Walking off a real ledge is fine: they land. Falling out of the map is not.
        for _ in 0..600 {
            clock.advance(1. / 60., &world, &mut player, Controls::default());
        }
        if !player.grounded && !player.swimming {
            problems.push(format!(
                "{name}: left the map walking: start {:.0}, now {:.0}",
                start_feet, player.feet
            ));
            continue;
        }
        // An open door must stop blocking the doorway, and a closed one must block it.
        for door in movers.doors.iter().filter(|d| d.travel > 16.) {
            let center = (door.min + door.max) * 0.5;
            doors_tested += 1;
            let closed = door.collider.touches(center, center, PLAYER_HALF * 0.25);
            let open = door.collider.translated(door.direction * door.travel).touches(center, center, PLAYER_HALF * 0.25);
            if closed && !open {
                doors_good += 1;
            }
        }
        good += 1;
    }
    println!("{doors_good} of {doors_tested} doors block when closed and clear when open");
    for problem in &problems {
        println!("  {problem}");
    }
    // Last, for the gate to read.
    println!("{good} of {} maps: player stands and walks", names.len());
    Ok(())
}
