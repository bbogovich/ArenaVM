//! The player's own body for a frame: a drive's steps, walking and flying, ladders and leaning.
use super::{Frame, Game};
use crate::arena::script::world::{Push, World};
use crate::assets::Assets;
use crate::movement::{Controls, Player};
use macroquad::prelude::*;

/// Units a second up a ladder.
const LADDER_SPEED: f32 = 150.;
/// How far the eye moves and the view rolls at full lean, and how long it takes to get there.
/// The data names lean commands but gives none of these (assumed).
const LEAN_DISTANCE: f32 = 24.;
const LEAN_ANGLE: f32 = 12.;
const LEAN_TIME: f32 = 0.2;

/// How the eye and the view are off to one side while leaning.
#[derive(Clone, Copy)]
pub(super) struct Lean {
    pub(super) offset: Vec3,
    pub(super) roll: f32,
}

/// The lean (-1 left to 1 right) a frame on, on its way to where it is wanted.
fn lean_step(lean: f32, wanted: f32, dt: f32) -> f32 {
    let step = dt / LEAN_TIME;
    lean + (wanted - lean).clamp(-step, step)
}

/// Flying is this many times the running speed: unhurried, and hurried with the speed-up key.
const FLY: f32 = 1.5;
const FLY_FAST: f32 = 5.;

/// The velocity of a flying camera, from the way the keys point it.
fn flight(run_speed: f32, heading: Vec3, fast: bool) -> Vec3 {
    heading.clamp_length_max(1.) * run_speed * if fast { FLY_FAST } else { FLY }
}

/// The player's sounds by alias, from their model's definition, reloaded if the model changes.
#[derive(Default)]
pub(super) struct PlayerVoice {
    model: String,
    aliases: std::collections::BTreeMap<String, Vec<String>>,
    pub(super) last_health: f32,
    pub(super) quiet_until: f32,
}
impl PlayerVoice {
    pub(super) fn say(&mut self, assets: &mut Assets, world: &mut World, alias: &str, at: Vec3) {
        if self.model != world.player_model {
            self.model = world.player_model.clone();
            let path = self.model.trim_start_matches("models/").to_owned();
            self.aliases = crate::arena::models::expand(assets, &path)
                .or_else(|_| crate::arena::models::expand(assets, &self.model))
                .map(|text| crate::arena::actors::rig::sections(&text).aliases)
                .unwrap_or_default();
        }
        if let Some(path) = self.aliases.get(alias).and_then(|list| list.first()) {
            world.events.push(crate::arena::script::world::Event::Sound(crate::arena::script::world::sound_path(path), at));
        }
    }
}

impl Game {
    /// What `ARENAVM_DRIVE` does this frame.
    pub(super) fn drive_step(&mut self, frame: &Frame) -> crate::arena::drive::Controls {
        let Frame { dt, paused, .. } = *frame;
        let driven = match self.checks.drive.as_mut().filter(|_| !paused) {
            Some(script) => {
                let seen = crate::arena::drive::Seen {
                    map: &self.maps[self.index],
                    eye: self.camera.position,
                    feet: self.level.player.as_ref().filter(|_| !self.flying).map(|p| p.feet),
                    grounded: self.level.player.as_ref().is_some_and(|p| p.grounded),
                    speed: self.level.player.as_ref().map_or(Vec2::ZERO, |p| p.velocity.truncate()),
                    frozen: self.level.world.frozen || self.level.world.arsenal.immobile || self.level.world.view().is_some(),
                    world: &self.level.world,
                    solid: Some(&self.level.scene.world),
                };
                let driven = script.tick(dt, &seen);
                if let Some((yaw, pitch)) = driven.face {
                    self.camera.yaw = yaw;
                    self.camera.pitch = pitch;
                }
                if driven.skip {
                    self.level.world.skip_scene();
                }
                if driven.save.is_some() {
                    self.travel.drive_save.clone_from(&driven.save);
                }
                if let Some(name) = &driven.thread {
                    self.level.world.start_thread_public(name, None);
                }
                if let Some(name) = &driven.press {
                    println!("press {name}: {}", if self.ui.press_named(name) { "done" } else { "no such button" });
                }
                if let (Some(to), Some(player)) = (driven.teleport, &mut self.level.player) {
                    player.feet = to;
                    player.velocity = Vec3::ZERO;
                }
                if let Some(slot) = driven.weapon.filter(|s| *s < self.level.world.arsenal.weapons.len()) {
                    self.level.world.arsenal.choose(slot);
                }
                if script.finished() && self.checks.drive_done_at.is_none() {
                    self.checks.drive_done_at = Some(self.time);
                }
                driven
            }
            None => crate::arena::drive::Controls::default(),
        };
        driven
    }

    /// Walk, or fly, from the keys, the stick and the drive.
    pub(super) fn move_player(&mut self, frame: &Frame, driven: &crate::arena::drive::Controls) {
        let Frame { dt, paused, .. } = *frame;
        crate::background::show_pointer(!self.hands.captured);
        let forward = self.camera.forward();
        let right = forward.cross(Vec3::Z).normalize_or_zero();
        let axis = |plus, minus| is_key_down(plus) as i32 as f32 - is_key_down(minus) as i32 as f32;
        // (A scene run fast takes many steps in a frame, and the key would count in each.)
        if is_key_pressed(KeyCode::V) && !self.level.world.hurrying {
            self.flying = !self.flying;
            if !self.flying {
                // Land where the camera is, if there is room; otherwise stay in the air.
                let eye = self.camera.position - Vec3::Z * crate::games::active().eye
                    + Vec3::Z * crate::movement::EYE_HEIGHT;
                match Player::spawn(&self.level.scene.world, eye) {
                    Some(player) => self.level.player = Some(player),
                    None => {
                        self.flying = true;
                        self.status = "No room to stand here".into();
                    }
                }
            }
        }
        if self.flying {
            let heading = forward * axis(KeyCode::W, KeyCode::S)
                + right * axis(KeyCode::D, KeyCode::A)
                + Vec3::Z * axis(KeyCode::E, KeyCode::Q);
            let run = crate::games::active().run_speed;
            self.camera.position += flight(run, heading, is_key_down(KeyCode::LeftShift)) * dt;
        } else if let (Some(player), false) = (&mut self.level.player, paused) {
            let flat = vec2(self.camera.yaw.cos(), self.camera.yaw.sin());
            let side = vec2(flat.y, -flat.x);
            let before = player.feet;
            let (was_grounded, jumps, landings) = (player.grounded, player.jumps, player.landings);
            // A scene holds the player still by leaving out every movement input.
            let frozen = self.level.world.frozen || self.level.world.arsenal.immobile || self.level.world.player_health <= 0. || !self.ui.played.is_empty();
            let wish = if frozen {
                Vec2::ZERO
            } else {
                let stick = self.hands.input.movement();
                let walking = self.checks.walk_hook.as_ref().and_then(|w| w.first()).is_some_and(|t| self.level.world.time >= *t);
                let keys = flat * (self.ui.bindings.axis(&self.hands.input, "+forward", "+back") + if walking { 1. } else { 0. }) + side * self.ui.bindings.axis(&self.hands.input, "+moveright", "+moveleft");
                keys + flat * stick.y + side * stick.x + driven.wish
            };
            // Crouch: legs come up under the body in the air, knees bend on the ground. Rising
            // again waits for headroom.
            let profile = crate::games::active();
            let ducking = !frozen && (self.ui.bindings.held(&self.hands.input, "+movedown") || driven.crouch);
            let solid = &self.level.scene.world;
            if ducking && !self.stance.crouched {
                self.stance.crouched = profile.crouched_body < profile.body;
                if self.stance.crouched && !player.grounded {
                    let lift = Vec3::Z * (profile.body - profile.crouched_body);
                    if solid.room_for(player.feet + lift, profile.crouched_body) {
                        player.feet += lift;
                    }
                }
            } else if !ducking && self.stance.crouched {
                let feet = if player.grounded { player.feet } else { player.feet - Vec3::Z * (profile.body - profile.crouched_body) };
                if solid.room_for(feet, profile.body) {
                    self.stance.crouched = false;
                    player.feet = feet;
                }
            }
            solid.set_body_height(if self.stance.crouched { profile.crouched_body } else { profile.body });
            // Against a ladder, pushing forward climbs the way the player is looking.
            let height = if self.stance.crouched { profile.crouched_body } else { profile.body };
            // Letting go holds the player where they are; jumping lets go of the ladder for a moment.
            let push = self.hands.input.movement().y + self.ui.bindings.axis(&self.hands.input, "+forward", "+back") + driven.wish.dot(flat);
            let jumping = self.ui.bindings.pressed(&self.hands.input, "+moveup") || driven.jump;
            if jumping && player.ladder.is_some() {
                self.stance.ladder_release = 0.4;
                player.velocity = (-flat * 120.).extend(80.);
            }
            self.stance.ladder_release = (self.stance.ladder_release - dt).max(0.);
            player.ladder = if !frozen && self.stance.ladder_release <= 0. && (self.level.world.on_ladder(player.feet, height) || solid.on_ladder(player.feet, height)) {
                let up = if self.camera.pitch > -0.35 { push.signum() } else { -push.signum() };
                Some(if push.abs() > 0.2 { up * LADDER_SPEED } else { 0. })
            } else {
                None
            };
            // In a turret the player doesn't walk; Use gets out unless the script locked it.
            let wish = if self.level.world.vehicle.is_some() { Vec2::ZERO } else { wish };
            if self.level.world.vehicle.as_ref().is_some_and(|v| !v.locked) && self.ui.bindings.pressed(&self.hands.input, "+use") {
                self.level.world.leave_vehicle();
            }
            // Which way the player is walking, for pushing characters aside.
            self.level.world.player_push = wish.clamp_length_max(1.);
            let controls = Controls {
                wish,
                jump: !frozen && jumping,
                // Always Run (the game's `cl_run`, on unless changed) makes Shift walk; off, Shift runs.
                run: self.ui.settings.on("cl_run") != self.ui.bindings.held(&self.hands.input, "+speed") && !self.stance.crouched,
                swim: forward * self.ui.bindings.axis(&self.hands.input, "+forward", "+back") + right * self.ui.bindings.axis(&self.hands.input, "+moveright", "+moveleft") + driven.wish.extend(0.),
                rise: self.ui.bindings.axis(&self.hands.input, "+moveup", "+movedown") + f32::from(driven.jump),
                use_pressed: self.ui.bindings.pressed(&self.hands.input, "+use"),
            };
            player.gravity = self.level.world.gravity;
            // A push trigger throws the player toward its target, or carries them along.
            match self.level.world.push_at(player.feet, height, crate::arena::script::world::PLAYERS) {
                Some(Push::Throw(v)) if self.level.world.vehicle.is_none() => player.knockback(v - player.velocity),
                Some(Push::Blow(v)) if self.level.world.vehicle.is_none() => {
                    let along = v.normalize_or_zero();
                    let short = v.length() - player.velocity.dot(along);
                    // Added to how they move, not instead of it, so walking still steers.
                    if short > 0. {
                        player.velocity += along * short;
                    }
                }
                _ => {}
            }
            player.drawn = false;
            if self.level.world.vehicle.is_none() {
                let paths = self.level.world.gravity_paths(|at| self.level.scene.world.liquid_at(at) & 0x20 != 0);
                player.drawn_along(&self.level.scene.world, &paths, dt);
            }
            self.stance.clock.advance(dt as f64, &self.level.scene.world, player, controls);
            // In a turret the player stands where it is, looking out from its origin.
            if let Some(origin) = self.level.world.vehicle.as_ref().and_then(|v| self.level.world.ents.get(v.ent)).map(|e| e.origin) {
                player.feet = origin - Vec3::Z * crate::games::active().eye;
                player.velocity = Vec3::ZERO;
            }
            if player.landings != landings && !frozen {
                if let Some(&(_, damage)) = profile.hard_landing.iter().find(|(speed, _)| player.landing_speed > *speed) {
                    let me = self.level.world.player;
                    self.level.world.hurt_at(me, damage, None, "falling", None);
                    if let Some(land) = self.level.world.rules.clips.land {
                        self.stance.voice.say(&mut self.assets, &mut self.level.world, land, player.feet);
                    }
                }
            }
            self.audio.movement(
                (player.feet - before).truncate().length(),
                player.grounded && was_grounded,
                player.jumps != jumps,
                player.landings != landings,
            );
            // The view comes down with the body, over a moment rather than a jump.
            let wanted = if self.stance.crouched { profile.eye - profile.crouched_eye } else { 0. };
            self.stance.eye_drop += (wanted - self.stance.eye_drop) * (dt * 12.).min(1.);
            self.camera.position = player.feet + Vec3::Z * (profile.eye - self.stance.eye_drop);
        }
    }

    /// Lean to the side as far as the walls let it.
    pub(super) fn lean(&mut self, frame: &Frame) -> Lean {
        let Frame { dt, paused, .. } = *frame;
        // Leaning: the eye moves to the side and the view rolls with it, over a moment, as far as
        // the walls let it. Neither distance nor angle is in the data (assumed).
        let leaning = if self.flying || paused || self.level.world.frozen || self.level.world.view().is_some() {
            0.
        } else {
            (self.ui.bindings.held(&self.hands.input, "+leanright") || self.checks.hooks.held("+leanright")) as i32 as f32
                - (self.ui.bindings.held(&self.hands.input, "+leanleft") || self.checks.hooks.held("+leanleft")) as i32 as f32
        };
        self.stance.lean = lean_step(self.stance.lean, leaning, dt);
        let lean_offset = if self.stance.lean != 0. && self.level.player.is_some() {
            let side = self.camera.forward().cross(Vec3::Z).normalize_or_zero() * self.stance.lean * LEAN_DISTANCE;
            let reach = self.level.scene.world.shot_sweep(self.camera.position, self.camera.position + side, Vec3::splat(4.)).fraction;
            side * reach
        } else {
            Vec3::ZERO
        };
        let lean_roll = self.stance.lean * LEAN_ANGLE.to_radians();
        Lean { offset: lean_offset, roll: lean_roll }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lean_takes_a_fifth_of_a_second_and_stops_where_wanted() {
        assert_eq!(lean_step(0., 1., 0.1), 0.5);
        assert_eq!(lean_step(0.5, 1., 1.), 1.);
        assert_eq!(lean_step(0.5, -1., 0.1), 0.);
        assert_eq!(lean_step(0.5, 0., 0.), 0.5);
    }

    /// TC-2 (R-EF-005.C3): no more than twice the run, in any direction, unless hurried.
    #[test]
    fn flying_is_no_more_than_twice_the_run_unless_hurried() {
        // Every running speed a profile has.
        for run in [250., 300., 320.] {
            for heading in [Vec3::X, vec3(1., 1., 0.), vec3(1., -1., 1.)] {
                let slow = flight(run, heading, false).length();
                assert!(slow > run && slow <= 2. * run, "run {run}: {slow}");
                assert!(flight(run, heading, true).length() > 2. * run);
            }
            assert_eq!(flight(run, Vec3::ZERO, true), Vec3::ZERO);
        }
    }
}
