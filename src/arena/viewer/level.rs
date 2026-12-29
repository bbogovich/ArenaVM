//! Loading a level and changing to another, and what is true of the one being played.
use super::newgame::{HANDICAP, SKILL};
use super::saves::{capture, return_to, write_save};
use super::{Camera, Game};
use crate::arena::movers::Movers;
use crate::arena::script::vm::Vm;
use crate::arena::script::world::World;
use crate::assets::Assets;
use crate::movement::{FixedClock, Player};
use crate::render::Scene;
use anyhow::{Context, Result};
use macroquad::prelude::*;

/// The camera where the player arrives.
pub(super) fn arrival_camera(level: &Level) -> Camera {
    let (position, yaw) = level.arrival;
    Camera { position, yaw, pitch: 0. }
}

/// The map as played on this skill, in a game that asks for one.
fn load(assets: &mut Assets, name: &str, skill: f32) -> Result<Scene> {
    let asked = crate::games::active().rules.new_game.is_some();
    let difficulty = if asked { crate::bsp::Difficulty::for_skill(skill) } else { Default::default() };
    let mut scene = Scene::load_for(assets, name, difficulty).with_context(|| format!("Loading map {name}"))?;
    crate::arena::script::pushes::take_push_triggers(&mut scene.world);
    Ok(scene)
}

/// What is true of the map being played, replaced whole on a level change.
pub(super) struct Level {
    pub(super) scene: Scene,
    pub(super) movers: Movers,
    pub(super) world: World,
    pub(super) vm: Option<Vm>,
    pub(super) player: Option<Player>,
    /// Where the player arrived: eye position and facing.
    pub(super) arrival: (Vec3, f32),
    pub(super) hand: Option<super::hand::Hand>,
    pub(super) figures: super::figures::Figures,
}

pub(super) fn apply_collision(level: &mut Level) {
    let mut colliders = level.world.colliders();
    colliders.extend(level.movers.colliders(|model| level.world.door(model).is_none_or(|e| e.solid && !e.removed)));
    level.scene.world.set_dynamic(colliders);
    level.scene.world.set_obstacles(level.world.obstacles());
    level.world.collision_dirty = false;
}

/// Characters who appeared since last time get their surfaces in the scene.
pub(super) fn dress_new_bodies(level: &mut Level, assets: &mut Assets) {
    for id in std::mem::take(&mut level.world.new_bodies) {
        let Some(rig) = level.world.ents[id].actor.as_ref().map(|a| a.rig.clone()) else { continue };
        let handles = level.scene.add_live(assets, id, &rig);
        if level.world.ents[id].class == "viewmodel" {
            level.scene.set_overlay(id);
        }
        if let Some(actor) = &mut level.world.ents[id].actor {
            actor.live = handles;
        }
    }
    for id in std::mem::take(&mut level.world.new_props) {
        let e = &level.world.ents[id];
        let Some(path) = e.key("model").map(str::to_owned) else { continue };
        let scale = e.key("scale").and_then(|s| s.parse::<f32>().ok()).filter(|s| *s > 0.).unwrap_or(1.);
        let (origin, rotation) = (e.start_origin, e.rotation);
        let Some(placement) = crate::decorations::Placement::spawned(assets, &path, id, origin, rotation, scale) else { continue };
        level.scene.add_prop(assets, &placement);
    }
}

/// Show the level's loading screen for a frame, while it loads.
pub(super) async fn show_loading(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, map: &str) {
    if let Some(screen) = ui.loading_screen(assets, map) {
        show_screen(ui, assets, &screen).await;
    }
}

/// Show a screen alone for a frame, before something that takes a while.
async fn show_screen(ui: &mut crate::arena::ui::Ui, assets: &mut Assets, screen: &crate::arena::ui::Menu) {
    clear_background(BLACK);
    ui.draw_screen(assets, screen);
    next_frame().await;
}

/// Seed the random numbers afresh, for scripts and all else. The original does so at each level's
/// start, with a number its engine passes in (gamex86.dll `InitGame`, `0x10209986`); that the number
/// comes from the clock, and that loading a saved game counts as a start, are assumed.
/// `ARENAVM_SEED=<number>` gives the same one each time, for checks.
pub(super) fn seed_random(level: &mut Level) {
    let given = std::env::var("ARENAVM_SEED").ok().and_then(|s| s.trim().parse::<u32>().ok());
    let clock = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.as_nanos() as u32);
    let seed = given.unwrap_or_else(clock);
    macroquad::rand::srand(seed.into());
    if let Some(vm) = &mut level.vm {
        vm.seed(seed);
    }
}

/// Load a level for the player to arrive in. `name` may end in `$spot`, the player start to
/// arrive at. `skill` and the health limit `handicap` count in a game that asks for one.
pub(super) fn load_level(assets: &mut Assets, name: &str, skill: f32, handicap: f32) -> Result<Level> {
    let (name, spot) = name.split_once('$').unwrap_or((name, ""));
    let scene = load(assets, name, skill)?;
    let mut movers = Movers::load(&scene.map)?;
    if let Some(scripts) = crate::games::active().rules.level_scripts {
        (scripts.movers)(&scene.map, &mut movers, assets);
    }
    let (mut world, vm) = crate::arena::script::start_level(assets, &scene.map, name);
    world.handicap = handicap;
    world.areas = crate::arena::script::noise::Areas::new(&scene.map, movers.doors.iter().map(|d| (d.min, d.max)));
    let arrival = world.arrive(spot).unwrap_or_else(|| scene.map.spawn());
    let mut level = Level { scene, movers, world, vm, player: None, arrival, hand: None, figures: Default::default() };
    apply_collision(&mut level);
    // A game that says where a map opened from the list begins is asked, unless a start was named.
    if let Some(starts) = crate::games::active().rules.starts.filter(|_| spot.is_empty()) {
        let places = starts(assets, &level.scene.map);
        level.arrival = crate::games::with_room(&places, |feet| level.scene.world.body_clear(feet)).unwrap_or(arrival);
    }
    let (eye, _) = level.arrival;
    level.player = Player::spawn(&level.scene.world, eye);
    if let Some(arms) = level.world.rules.arms {
        (arms.start)(&mut level.world, assets, &level.scene.world);
    }
    seed_random(&mut level);
    dress_new_bodies(&mut level, assets);
    // Stood up for the first picture, but with no thoughts yet: the level's script says who is a
    // friend and whose AI is off in its first step, which is still to come.
    let held = std::mem::replace(&mut level.world.ai_held, true);
    crate::arena::script::acting::tick(&mut level.world, assets, Some(&level.scene.world), eye, 0.);
    level.world.ai_held = held;
    Ok(level)
}

/// What travels with the player from one level to the next.
pub(super) struct Carry {
    health: f32,
    armor: f32,
    weapons: Vec<std::rc::Rc<crate::arena::script::arsenal::PlayerWeapon>>,
    current: Option<usize>,
    ammo: std::collections::BTreeMap<String, i32>,
    clips: std::collections::BTreeMap<String, i32>,
    game_vars: std::collections::BTreeMap<String, crate::arena::script::lang::Value>,
    secrets: std::collections::BTreeSet<String>,
}

impl Carry {
    pub(super) fn from(world: &World) -> Self {
        let a = &world.arsenal;
        Self { health: world.player_health, armor: a.armor, weapons: a.weapons.clone(), current: a.current, ammo: a.ammo.clone(), clips: a.clips.clone(), game_vars: world.game_vars.clone(), secrets: world.secrets.clone() }
    }
    pub(super) fn apply(self, world: &mut World) {
        world.player_health = self.health.max(1.);
        world.arsenal.armor = self.armor;
        // What a game gives one who brings nothing isn't for one who brings something.
        if world.rules.arms.is_some() {
            world.arsenal.weapons.clear();
            world.arsenal.ammo.clear();
        }
        // What the new level's script already gave stays, on top of what's carried.
        let given = std::mem::replace(&mut world.arsenal.weapons, self.weapons);
        for weapon in given {
            world.arsenal.give(weapon);
        }
        world.arsenal.current = self.current;
        for (name, amount) in self.ammo {
            *world.arsenal.ammo.entry(name).or_default() += amount;
        }
        world.arsenal.clips.extend(self.clips);
        world.game_vars = self.game_vars;
        world.secrets = self.secrets;
    }
}

impl Game {
    /// Go to the level waiting to be gone to, if there is one.
    pub(super) async fn change_level(&mut self) -> Result<()> {
        if let Some(next) = self.travel.pending.take() {
            // A level the scripts leave is kept, to be come back to as it was left, unless the
            // change ends the set of joined levels. Any other change of map (the menu, a
            // developer key) starts afresh.
            if std::mem::take(&mut self.travel.keep_left) && !self.level.world.no_intermission {
                if !crate::arena::script::savestate::blocked(&self.level.world) {
                    self.travel.kept.insert(self.maps[self.index].clone(), capture(&self.level, &self.maps[self.index], &self.camera, self.flying));
                }
            } else {
                self.travel.kept.clear();
            }
            let within = self.within_level(self.index, next);
            self.index = next;
            let held = self.travel.carry.take();
            // A film's fades last until the scripts ask otherwise, over a change of level too.
            let fades = self.level.world.stage.film_fades;
            let spot = std::mem::take(&mut self.travel.arrive_at);
            match within.and_then(|name| self.ui.menu(&mut self.assets, name)) {
                Some(screen) => show_screen(&mut self.ui, &mut self.assets, &screen).await,
                None => show_loading(&mut self.ui, &mut self.assets, &self.maps[self.index]).await,
            }
            self.level = load_level(&mut self.assets, &if spot.is_empty() { self.maps[self.index].clone() } else { format!("{}${spot}", self.maps[self.index]) }, self.ui.settings.number(SKILL), self.ui.settings.number(HANDICAP))?;
            if let Some(save) = self.travel.kept.remove(&self.maps[self.index]) {
                return_to(&mut self.level, &mut self.assets, &save, &mut self.camera);
                println!("Back to {} as it was left", self.maps[self.index]);
            }
            if let Some(held) = held {
                held.apply(&mut self.level.world);
            }
            self.level.world.stage.film_fades = fades;
            self.audio.load(&mut self.assets, &self.maps[self.index], &self.level.scene.map);
            self.camera = arrival_camera(&self.level);
            self.flying = self.level.player.is_none();
            self.stance.clock = FixedClock::default();
            self.travel.dead_since = None;
            if write_save(&self.level, &self.maps[self.index], &self.camera, self.flying, &self.travel.kept, "auto").is_ok() {
                self.travel.last_save = "auto".to_owned();
            }
        }
        Ok(())
    }
}
