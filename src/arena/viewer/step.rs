//! Stepping the world: Use and the tricorder, the weapons, the scripts and characters, lifts and doors.
use crate::arena::approach::Visitor;
use crate::arena::movers::State;
use crate::arena::script::riding;
use crate::arena::teleports;
use super::level::{apply_collision, dress_new_bodies};
use super::{Frame, Game, Lean};
use crate::arena::drive::Controls;
use crate::arena::movers::near;
use crate::arena::script::world::View;
use crate::collision::{player_slice, PLAYER_CENTER, PLAYER_HALF};
use macroquad::prelude::*;

impl Game {
    /// How long the world's step is, where the player stands and whether Use was pressed.
    pub(super) fn use_and_traces(&mut self, frame: &Frame, driven: &Controls) -> (f32, Vec3, bool) {
        let Frame { dt, paused, .. } = *frame;
        // Holding Return hurries a scene along: it runs the script and the world faster.
        let speed = if is_key_down(KeyCode::Enter) && self.developer { 8. } else { 1. };
        let world_dt = dt * speed;
        self.level.world.arsenal.flash = (self.level.world.arsenal.flash - dt).max(0.);
        let feet = self.level.player.as_ref().map_or(self.camera.position, |p| p.feet);
        // ARENAVM_USE="seconds": press Use once at that time, for checks with no hands on the keys.
        let scripted_use = self.checks.use_at.is_some_and(|at| self.level.world.time >= at);
        if scripted_use {
            self.checks.use_at = None;
        }
        let using = !paused && (self.ui.bindings.pressed(&self.hands.input, "+use") || scripted_use || driven.use_pressed);
        if using && self.may_begin_again() {
            self.travel.again = true;
        }
        self.checks.trace(&self.level, feet);
        (world_dt, feet, using)
    }

    /// What holding Use works: the tricorder, its puzzles and dispensers.
    pub(super) fn use_held(&mut self, frame: &Frame, driven: &Controls, world_dt: f32, feet: Vec3, using: bool) {
        let Frame { paused, .. } = *frame;
        let holding = !paused && (self.ui.bindings.held(&self.hands.input, "+use") || driven.use_held);
        self.level.world.set_skill(self.ui.settings.number("skill"));
        self.level.world.plays_puzzles = self.checks.play_puzzles.unwrap_or_else(|| self.ui.settings.on("arenavm_puzzles"));
        self.level.world.player_grounded = !self.flying && self.level.player.as_ref().is_some_and(|p| p.grounded);
        self.level.world.player_look = self.camera.forward();
        // The tricorder's scan: what it is on solves puzzles held long enough, and shows captions.
        self.level.world.scanned = if paused { None } else { crate::arena::script::arsenal::scan_target(&self.level.world, Some(&self.level.scene.world)) };
        crate::arena::script::display::tick(&mut self.level.world, Some(&self.level.scene.world), world_dt);
        let scanned = self.level.world.scanned;
        self.level.world.tick_puzzle(world_dt, feet, using, holding, scanned);
        if !paused {
            crate::arena::script::arsenal::work_puzzle(&mut self.level.world, &mut self.assets, Some(&self.level.scene.world), holding);
        }
        crate::arena::script::arsenal::tick_dispensers(&mut self.level.world, using, holding, world_dt);
        if let Some(arms) = self.level.world.rules.arms.filter(|_| !paused) {
            self.level.world.arms.zoom.held = !self.flying && (self.ui.bindings.held(&self.hands.input, "+zoom") || self.checks.hooks.held("+zoom"));
            (arms.tick)(&mut self.level.world, &mut self.assets, &crate::arena::script::arms::Moment { feet, using, dt: world_dt });
        }
        if let Some(&(at, to)) = self.checks.teleports.last() {
            if self.level.world.time >= at {
                self.checks.teleports.pop();
                if let Some(player) = &mut self.level.player {
                    player.feet = to;
                    player.velocity = Vec3::ZERO;
                }
            }
        }
    }

    /// Settle where the view points, and give the arsenal the eye. Returns the script's camera,
    /// what `ARENAVM_AIM` has in its sights and how an earthquake shakes the view.
    pub(super) fn aim_view(&mut self, driven: &Controls, feet: Vec3, lean: Lean) -> (Option<View>, Option<Vec3>, Vec3) {
        let (lean_offset, lean_roll) = (lean.offset, lean.roll);
        let view_position = self.level.world.view();
        let in_sights = self.level.world.aim_point(Some(&self.level.scene.world), self.camera.position, 4096.).filter(|_| self.checks.auto_aim && !driven.holds_view);
        if let Some(at) = in_sights {
            let to = at - self.camera.position;
            self.camera.yaw = to.y.atan2(to.x);
            self.camera.pitch = to.z.atan2(to.truncate().length());
        }
        if let Some(at) = self.checks.look_at.as_deref().and_then(|n| self.level.world.origin_of(n)) {
            let to = at + Vec3::Z * crate::games::active().eye - self.camera.position;
            self.camera.yaw = to.y.atan2(to.x);
            self.camera.pitch = to.z.atan2(to.truncate().length());
        }
        // In a turret the view turns only as far as it does.
        // and its model turns with it.
        if let Some(vehicle) = &self.level.world.vehicle {
            (self.camera.yaw, self.camera.pitch) = vehicle.clamp_view(self.camera.yaw, self.camera.pitch);
            let ent = vehicle.ent;
            if let Some(e) = self.level.world.ents.get_mut(ent) {
                e.rotation = crate::arena::script::vehicle::Vehicle::turned(self.camera.yaw, self.camera.pitch);
            }
        }
        self.level.world.arsenal.eye = self.camera.position + lean_offset;
        // Earthquakes shake what the player sees and the hands with it, not where they aim. A flying
        // camera is no one's eyes.
        let shake = if self.flying { Vec3::ZERO } else { self.level.world.view_shake(feet) } * (std::f32::consts::PI / 180.);
        self.level.world.arsenal.forward = self.camera.forward();
        self.level.world.arsenal.rotation = Quat::from_rotation_z(self.camera.yaw + shake.y) * Quat::from_rotation_y(-self.camera.pitch + shake.x) * Quat::from_rotation_x(lean_roll + shake.z);
        (view_position, in_sights, shake)
    }

    /// Firing, switching, reloading and night vision, and the weapon in the hands.
    pub(super) fn work_weapons(&mut self, frame: &Frame, driven: &Controls, view_position: Option<View>, in_sights: Option<Vec3>, world_dt: f32) {
        let Frame { paused, .. } = *frame;
        // Played through a cued camera, the player still fights and is drawn in their model.
        let played = self.level.world.played_through_camera() && !self.flying;
        let velocity = self.level.player.as_ref().map_or(Vec3::ZERO, |p| p.velocity);
        crate::arena::script::acting::tick_player_body(&mut self.level.world, &mut self.assets, played, self.camera.yaw, velocity);
        let fighting = (view_position.is_none() || played) && !self.flying && !paused && self.level.world.player_health > 0.;
        let held = self.checks.hold_fire.filter(|_| self.level.world.time >= self.checks.fire_at);
        // A drive aiming with ARENAVM_AIM pulls the trigger only with something in its sights, as
        // a player saving ammunition would.
        let driven_fire = driven.fire.filter(|_| !self.checks.auto_aim || driven.fire_blind || in_sights.is_some());
        // It lets go of a charged shot as soon as it is drawn, as a tap would, or it would never leave.
        let driven_fire = driven_fire.filter(|_| self.level.world.arsenal.charging.is_none());
        // In scenes too, where a battle may go on round the player.
        if self.checks.god && self.level.world.player_health > 0. {
            self.level.world.player_health = 100.;
        }
        let arms = self.level.world.rules.arms;
        let [first, second] = arms.map_or(["+attackleft", "+attackright"], |arms| arms.trigger);
        if fighting {
            for command in arms.map_or(&[][..], |arms| arms.commands) {
                if self.ui.bindings.pressed(&self.hands.input, command) {
                    (arms.unwrap().command)(&mut self.level.world, command);
                }
            }
            if !self.ui.played.is_empty() {
                // The clicks are the puzzle's.
            } else if self.ui.bindings.held(&self.hands.input, first) || held == Some(0) || driven_fire == Some(0) {
                crate::arena::script::arsenal::pull_trigger(&mut self.level.world, &mut self.assets, Some(&self.level.scene.world), 0);
            } else if self.ui.bindings.held(&self.hands.input, second) || held == Some(1) || driven_fire == Some(1) {
                crate::arena::script::arsenal::pull_trigger(&mut self.level.world, &mut self.assets, Some(&self.level.scene.world), 1);
            }
            if self.checks.switch_at.is_some_and(|t| self.level.world.time >= t) {
                self.checks.switch_at = None;
                self.level.world.arsenal.cycle(1);
            }
            if self.ui.bindings.pressed(&self.hands.input, "nextinv") || self.checks.hooks.pressed("nextinv") {
                self.level.world.player_switch_weapon(1, None);
            }
            if self.ui.bindings.pressed(&self.hands.input, "previnv") || self.checks.hooks.pressed("previnv") {
                self.level.world.player_switch_weapon(-1, None);
            }
            for slot in 0..6 {
                if self.ui.bindings.pressed(&self.hands.input, &format!("warpinv {}", slot + 1)) {
                    self.level.world.player_switch_weapon(0, Some(slot));
                }
            }
            if self.ui.bindings.pressed(&self.hands.input, "+reload") {
                crate::arena::script::arsenal::reload_view(&mut self.level.world, &mut self.assets);
            }
            if self.ui.bindings.pressed(&self.hands.input, "+holster") || self.checks.hooks.pressed("+holster") {
                self.level.world.arsenal.toggle_holster();
            }
        }
        self.level.world.arsenal.aiming = fighting && (self.ui.bindings.held(&self.hands.input, "+aim") || self.checks.hooks.held("+aim"));
        let night_vision_hook = self.checks.night_vision_at.is_some_and(|t| self.level.world.time >= t);
        if night_vision_hook {
            self.checks.night_vision_at = None;
        }
        if !paused && (self.level.world.rules.clips.night_vision.is_some_and(|action| self.ui.bindings.pressed(&self.hands.input, action)) || night_vision_hook) {
            self.level.world.toggle_night_vision();
        }
        crate::arena::script::arsenal::tick_view(&mut self.level.world, &mut self.assets, world_dt, view_position.is_none() && !self.flying);
    }

    /// Run the scripts, the world and the characters.
    pub(super) fn tick_world(&mut self, frame: &Frame, feet: Vec3, using: bool, world_dt: f32) {
        let Frame { paused, .. } = *frame;
        if !paused {
            let places = self.level.world.solid_places();
            if let Some(vm) = &mut self.level.vm {
                crate::arena::script::step(vm, &mut self.level.world, &mut self.assets, world_dt);
            }
            if let Some(scripts) = self.level.world.rules.level_scripts {
                (scripts.tick)(&mut self.level.world, &mut self.assets, Some(&self.level.scene.world), world_dt);
            }
            self.level.world.tick(world_dt, feet, using);
            // Any harm, from a fall or a shot, gets a cry of pain, but not one on every hit.
            if let Some(player) = &self.level.player {
                if self.level.world.player_health < self.stance.voice.last_health - 0.5 && self.level.world.player_health > 0. && self.level.world.time > self.stance.voice.quiet_until {
                    let cries = self.level.world.rules.clips.pain;
                    if let Some(which) = cries.get((self.level.world.time * 10.) as usize % cries.len().max(1)) {
                        self.stance.voice.say(&mut self.assets, &mut self.level.world, which, player.feet);
                    }
                    self.stance.voice.quiet_until = self.level.world.time + 0.6;
                }
            }
            self.stance.voice.last_health = self.level.world.player_health;
            // A lift or platform the script moved takes whoever stands on it along.
            if let Some(player) = self.level.player.as_mut().filter(|_| !self.flying) {
                let body = if self.stance.crouched { crate::games::active().crouched_body } else { crate::games::active().body };
                if let Some(turn) = self.level.world.tipped_under(&places, player.feet).filter(|_| player.grounded) {
                    player.velocity = turn * player.velocity;
                }
                let carried = self.level.world.carried(&places, player.feet);
                let carried = self.level.scene.world.carried_by(player.feet, body, carried);
                if carried != Vec3::ZERO {
                    // One just landing on it goes on falling the last little way: stopped short of it,
                    // they would ride in the air, unable to walk or jump, till it did.
                    player.feet += carried;
                }
            }
            // Characters too: told before the solid world catches up, carried after.
            let riders = riding::on_movers(&self.level.world, &self.level.scene.world, &places);
            dress_new_bodies(&mut self.level, &mut self.assets);
            let viewer = self.level.world.view().map_or(self.camera.position, |v| v.position);
            // Characters find their footing on where things stand now: a lift that moved this
            // frame, under one riding it, is where it has moved to.
            if self.level.world.collision_dirty {
                apply_collision(&mut self.level);
                let body = if self.stance.crouched { crate::games::active().crouched_body } else { crate::games::active().body };
                let solid = &self.level.scene.world;
                let caught = |at: Vec3| solid.held_at(at, body) || self.level.world.curve_moved_into(&places, at, body);
                if let Some(player) = self.level.player.as_mut().filter(|p| !self.flying && caught(p.feet)) {
                    if let Some(to) = self.level.world.pushed_out(player.feet, |at| !caught(at)) {
                        if self.checks.trace_feet {
                            println!("feet {:.2} pushed out from {:.1} to {to:.1}", self.level.world.time, player.feet);
                        }
                        player.feet = to;
                    }
                }
            }
            riding::carry(&mut self.level.world, &self.level.scene.world, &riders);
            let cluster = self.level.scene.map.visibility.cluster(viewer, &self.level.scene.map.planes);
            crate::arena::script::fx::look(&mut self.level.world, |min, max| self.level.scene.map.visibility.bounds(cluster, min, max));
            crate::arena::script::acting::tick(&mut self.level.world, &mut self.assets, Some(&self.level.scene.world), viewer, world_dt);
        }
        let bodies = self.level.world.body_colliders(feet);
        self.level.scene.world.set_bodies(bodies);
    }

    /// Doors answer and move. Returns where the player stands, if walking, and where they
    /// listen from.
    pub(super) fn work_doors(&mut self, frame: &Frame, using: bool) -> (Option<Vec3>, Vec3) {
        let Frame { dt, .. } = *frame;
        // Doors answer whoever is near them, unless locked or waiting to be told.
        let body = self.level.player.as_ref().filter(|_| !self.flying).map(|p| p.feet);
        let listener = self.camera.position;
        let mut changed = false;
        // How far the floor under the player goes this frame, to take them with it.
        let mut ride = Vec3::ZERO;
        // Characters aboard whatever moves, and doors it has to go back from.
        let mut rides = vec![];
        let mut stopped = vec![];
        // A door with a volume of its own answers whoever touches it: the player and characters.
        let mut visitors = vec![];
        let mut struck = vec![];
        if self.level.movers.doors.iter().any(|d| d.manner.is_some()) {
            visitors = self.level.world.visitors();
            visitors.push(match self.level.player.as_ref().filter(|_| !self.flying) {
                Some(player) => {
                    let wide = vec3(crate::games::active().half_width, crate::games::active().half_width, 0.);
                    let (low, high) = (player.feet - wide, player.feet + wide + Vec3::Z * crate::games::active().body);
                    Visitor { who: Some(self.level.world.player), low, high, origin: player.feet + Vec3::Z * 24., velocity: Some(player.velocity) }
                }
                None => Visitor { who: None, low: listener, high: listener, origin: listener, velocity: None },
            });
        }
        // Whoever comes to one door of a team comes to all of it.
        let approached: Vec<String> = self.level.movers.doors.iter().filter(|d| d.team.is_some() && (near(listener, d.min, d.max, 96.) || self.level.world.walker_near(d.min, d.max))).filter_map(|d| d.team.clone()).collect();
        let reach = listener + self.camera.forward() * 96.;
        let doors = &self.level.movers.doors;
        let faced = if using { self.level.movers.faced_with(&doors.iter().map(|d| d.shape().touches(listener, reach, Vec3::ZERO)).collect::<Vec<_>>()) } else { vec![false; doors.len()] };
        for (slot, door) in self.level.movers.doors.iter_mut().enumerate() {
            if let Some(e) = self.level.world.door(door.model) {
                if e.removed {
                    self.level.world.areas.set_open(slot, true);
                    continue;
                }
                changed |= door.turn_to(e.start_origin, e.rotation);
            }
            let center = (door.min + door.max) * 0.5;
            let close = near(listener, door.min, door.max, 96.) || self.level.world.walker_near(door.min, door.max) || door.team.as_ref().is_some_and(|t| approached.contains(t));
            if using && (close || faced[slot]) {
                if let Some(noise) = door.noise.as_ref().filter(|_| close) {
                    self.audio.world_effect_at(noise, center);
                }
                if door.used(faced[slot]) == crate::arena::movers::Used::Shut && door.noise.is_none() {
                    if let Some(sound) = crate::games::active().rules.door_shut_sound {
                        self.audio.world_effect_at(sound, center);
                    }
                }
            }
            door.called(&visitors);
            let wanted = door.requested || (door.manner.is_none() && door.auto && !door.locked && close);
            if door.requested && door.position >= door.travel {
                door.requested = false;
            }
            let blocked = body.is_some_and(|feet| {
                door.shape()
                    .touches(feet + PLAYER_CENTER, feet + PLAYER_CENTER, player_slice(PLAYER_HALF.z))
            });
            let blocked = match door.meet(dt, &visitors) {
                Some((held, harmed)) => {
                    struck.extend(harmed);
                    held
                }
                None => blocked,
            };
            let was = door.offset();
            let under = door.carries && body.is_some_and(|feet| door.under(feet, crate::games::active().half_width));
            let moving = door.carries && door.moving();
            let riders = if moving { riding::aboard(&self.level.world, &self.level.scene.world, |feet, half| door.under(feet, half)) } else { vec![] };
            let (at, shape) = (door.position, moving.then(|| door.shape()));
            if let Some(sound) = door.tick(dt, wanted, blocked).map(str::to_owned) {
                self.audio.world_effect_at(&sound, center);
            }
            let done = door.take();
            if done != 0 {
                self.level.world.stage.doors.push((door.model, done));
            }
            self.level.world.areas.set_open(slot, door.offset() != Vec3::ZERO || door.turned());
            changed |= door.offset() != was;
            let by = door.offset() - was;
            if under && ride == Vec3::ZERO {
                ride = by;
            }
            if let Some(shape) = shape.filter(|_| by != Vec3::ZERO) {
                // Shutting on someone is `meet`'s, which harms them too.
                if by.z < 0. && door.state == State::Opening && riding::comes_down_on(&self.level.world, &shape, &door.shape(), &riders) {
                    stopped.push((slot, at));
                }
                if !riders.is_empty() {
                    rides.push((slot, at, by, riders));
                }
            }
        }
        for (who, amount) in struck {
            self.level.world.hurt_at(who, amount, None, "crush", None);
        }
        if changed || self.level.world.collision_dirty {
            apply_collision(&mut self.level);
        }
        // One aboard two leaves of a lift goes once.
        let mut taken = vec![];
        for (slot, at, by, mut riders) in rides {
            riders.retain(|r| !taken.contains(&r.id()));
            taken.extend(riders.iter().map(riding::Rider::id));
            riders.iter_mut().for_each(|r| r.by = by);
            if riding::carry(&mut self.level.world, &self.level.scene.world, &riders) {
                stopped.push((slot, at));
            }
        }
        if !stopped.is_empty() {
            for (slot, at) in stopped {
                self.level.movers.doors[slot].back_off(at);
            }
            apply_collision(&mut self.level);
        }
        let mut carried = body;
        if ride != Vec3::ZERO {
            let tall = if self.stance.crouched { crate::games::active().crouched_body } else { crate::games::active().body };
            let solid = &self.level.scene.world;
            if let Some(player) = self.level.player.as_mut().filter(|p| !solid.held_at(p.feet + ride, tall)) {
                player.feet += ride;
                carried = Some(player.feet);
            }
        }
        (carried, listener)
    }

    /// The map's own teleporters and level exits.
    pub(super) fn touch_triggers(&mut self, body: Option<Vec3>) {
        if let Some(feet) = body {
            if let Some((to, yaw)) = teleports::taken(&self.level.movers.teleports, &self.level.world, feet) {
                if let Some(player) = &mut self.level.player {
                    player.feet = to;
                    player.velocity = Vec3::ZERO;
                }
                if let Some(yaw) = yaw {
                    self.level.world.player_turn = Some((0., yaw));
                }
            }
            let exit = self.level
                .movers
                .level_exits
                .iter()
                .find(|(min, max, _)| near(feet + Vec3::Z * 28., *min, *max, 0.))
                .map(|(_, _, next)| next.split('$').next().unwrap_or(next).to_ascii_lowercase());
            if let Some(next) = exit.and_then(|next| self.maps.iter().position(|m| *m == next)) {
                self.travel.pending = Some(next);
            }
        }
    }
}
