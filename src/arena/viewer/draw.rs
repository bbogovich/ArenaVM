//! Drawing the world: what it is seen through, then the level, its effects and the hands.
use super::{Camera, Frame, Game, Lean};
use crate::arena::script::world::View;
use macroquad::prelude::*;

/// What the frame is seen through: the player's eyes, or a camera a script has cued.
pub(super) struct Shot {
    /// The script's camera, if one has taken over.
    pub(super) scene_view: Option<View>,
    eye: Vec3,
    /// Vertical field of view in radians.
    fovy: f32,
    /// The weapon's zoom, a field of view in degrees; 0 when not zoomed.
    pub(super) zoom: f32,
    pub(super) view: Camera3D,
}

/// The vertical field of view, in radians, that shows `fov` degrees across a screen of this shape.
fn horizontal_fov(fov: f32, aspect: f32) -> f32 {
    2. * ((fov.to_radians() * 0.5).tan() / aspect).atan()
}

impl Game {
    /// Choose the camera and its field of view.
    pub(super) fn shot(&mut self, frame: &Frame, lean: Lean, shake: Vec3) -> Shot {
        let (lean_offset, lean_roll) = (lean.offset, lean.roll);
        let Frame { real_dt, .. } = *frame;
        // A cued scene camera takes over, unless the tester chose to fly free.
        let scene_view = if self.flying { None } else { self.level.world.view() };
        if std::env::var_os("ARENAVM_TRACE_VIEW").is_some() {
            if let Some(v) = &scene_view {
                println!("view {:.2} at {:.1} yaw {:.1} pitch {:.1} roll {:.1} fov {:.1}", self.level.world.time, v.position, v.yaw.to_degrees(), v.pitch.to_degrees(), v.roll.to_degrees(), v.fov);
            }
        }
        let (eye, facing, fov) = match scene_view {
            Some(v) => {
                // As far as the player's own view would (assumed).
                let shake = if self.level.world.camera_shakes { shake } else { Vec3::ZERO };
                let shown = Camera { position: v.position, yaw: v.yaw + shake.y, pitch: v.pitch - shake.x };
                (v.position, shown.forward(), v.fov.clamp(10., 150.))
            }
            None => {
                let shaken = Camera { position: self.camera.position, yaw: self.camera.yaw + shake.y, pitch: self.camera.pitch - shake.x };
                (self.camera.position + lean_offset, shaken.forward(), self.screen.view_fov)
            }
        };
        // Script field of view is horizontal across the original games' 4:3 screen; macroquad's
        // is vertical. A wider window keeps the 4:3 height and shows more at the sides, so a scene
        // is framed top to bottom as it was made, letterbox included.
        let aspect = (screen_width() / screen_height().max(1.)).min(4. / 3.);
        let horizontal = |fov: f32| horizontal_fov(fov, aspect);
        // A weapon's zoom narrows the player's view over its `setzoomtime` (0.2 s if it gives
        // none, assumed); its field of view is horizontal across 4:3, as a scene camera's.
        let zoom = self.level.world.arsenal.zoom_fov();
        let zoom_time = self.level.world.arsenal.weapon().map_or(0., |w| w.zoom_time);
        let wanted = if zoom > 0. { horizontal(zoom) } else { fov.to_radians() };
        let rate = (self.screen.view_fov.to_radians() - horizontal(10.)).abs() / if zoom_time > 0. { zoom_time } else { 0.2 };
        // A zoom the game works itself brings the view in as it goes.
        let rate = if self.level.world.arsenal.sight > 0. { f32::MAX } else { rate };
        self.screen.player_fovy += (wanted - self.screen.player_fovy).clamp(-rate * real_dt, rate * real_dt);
        let fovy = if scene_view.is_some() { horizontal(fov) } else { self.screen.player_fovy };
        let roll = scene_view.map_or(lean_roll + shake.z, |v| if self.level.world.camera_shakes { v.roll + shake.z } else { v.roll });
        let up = Quat::from_axis_angle(facing, roll) * Vec3::Z;
        let view = Camera3D {
            position: eye,
            target: eye + facing,
            up,
            fovy,
            z_near: 2.,
            z_far: 60000.,
            ..Default::default()
        };
        Shot { scene_view, eye, fovy, zoom, view }
    }

    /// Draw the level. Returns when the simulation's share of the frame ended and the world's did.
    pub(super) fn draw_world(&mut self, frame: &Frame, shot: Shot) -> (std::time::Instant, std::time::Instant) {
        let Frame { real_dt, .. } = *frame;
        let Shot { scene_view, eye, fovy, mut view, .. } = shot;
        let sim_done = std::time::Instant::now();
        // The level's distance fog; beyond it, its colour.
        let (far, far_color) = self.level.world.farplane;
        // Alice's comes with the map, so a distance of 0 there only means no script has set one.
        if far > 0. || !crate::games::active().rules.fog_in_map {
            self.level.scene.atmosphere.distance = far_color.extend(far);
        }
        clear_background(if far > 0. { Color::new(far_color.x, far_color.y, far_color.z, 1.) } else { BLACK });
        set_camera(&view);
        let movers = &self.level.movers;
        let mut transforms = self.level.world.transforms(&|model| movers.slide(model));
        self.level.show_figures(&mut self.assets, &view);
        let hand = if scene_view.is_none() { self.level.show_hand(&mut self.assets, &view) } else { None };
        let in_hand = hand.is_some();
        hand.into_iter().for_each(|hand| super::hand::among(&mut transforms, hand));
        self.level.scene.fades = self.level.world.fades();
        self.level.scene.light_groups(&self.level.world.lights.levels());
        let beams = self.level.world.beams();
        for beam in &beams {
            self.level.scene.prepare_beam(&mut self.assets, &beam.3);
        }
        self.level.scene.beams = beams;
        // The script's sky camera; until it names one, the one found when the map loaded.
        if let Some((origin, marker)) = self.level.world.sky_view() {
            self.level.scene.set_sky_view(Some(origin), marker);
        }
        // A view mode with `useFullBright` (night vision) draws the world without its lighting.
        let fullbright = self.screen.fullbright || self.level.world.full_bright();
        // Viewscreens show what the camera they are linked to sees.
        self.level.scene.link_camera_portals(&self.level.world.portal_links());
        self.level.scene.prepare_camera_portals(&view, self.time, fullbright, &transforms);
        crate::lighting::select(crate::arena::script::fx::lights(&self.level.world), eye, &self.level.scene.world);
        crate::render_fx::begin_view(&view, self.time, &self.level.scene.atmosphere, fullbright);
        self.level.scene.draw(eye, self.time, fullbright, false, &transforms);
        self.level.scene.draw(eye, self.time, fullbright, true, &transforms);
        // Weapon effects, from the definitions' own sprites and beams, sorted with the rest. Shots
        // are drawn as lines only when nothing else shows them: characters' instant shots.
        crate::arena::script::weather::tick(&mut self.level.world, &mut self.assets, Some(&self.level.scene.world), eye);
        let (mut effects, over_hands) = crate::arena::script::fx::draws(&self.level.world);
        let facing = (view.target - view.position).normalize_or_zero();
        let tall = (fovy * 0.5).tan();
        let lens = crate::arena::script::flare::Lens { eye, forward: facing, up: view.up, half: vec2(tall * screen_width() / screen_height().max(1.), tall) };
        effects.extend(crate::arena::script::fx::flares(&mut self.level.world, Some(&self.level.scene.world), &lens, real_dt));
        crate::arena::script::shot_look::lights(&self.level.world, &mut effects);
        for shot in &self.level.world.flying {
            crate::arena::script::shot_look::draw(shot.round.look, shot.at, shot.velocity, &mut effects);
        }
        let solid = &self.level.scene.world;
        crate::arena::script::fx::beaming::eyes(&self.level.world, |from, to| solid.shot_sweep(from, to, Vec3::ZERO).fraction, &mut effects);
        self.level.scene.draw_effects(&mut self.assets, eye, facing, self.time, &effects);
        // Transparent surfaces queue up during the pass and are drawn, sorted, here.
        crate::render_fx::finish();
        gl_use_default_material();
        // Weapon effects, from the definitions' own sprites and beams. Shots are drawn as lines
        // only when nothing else shows them: characters' instant shots.
        for (from, to, _) in &self.level.world.tracers {
            draw_line_3d(*from, *to, Color::new(1., 0.8, 0.4, 1.));
        }
        for shot in self.level.world.flying.iter().filter(|s| !s.shown && s.round.look.is_empty()) {
            draw_sphere(shot.at, 3., None, Color::new(1., 0.7, 0.3, 1.));
        }
        // A view mode (night vision, or the tricorder's) covers the whole view with its `hud/`
        // shader: the longest `hud/<name>` that starts the mode's name (`hud/structural` for
        // structuralintegrity), just beyond the near plane, which the sorted queue clips to.
        let hands = (in_hand || self.level.world.arsenal.view_ent.is_some()) && scene_view.is_none();
        let mut over_hands = if hands { over_hands } else { Vec::new() };
        let mode = self.level.world.shown_view_mode().to_owned();
        if !mode.is_empty() && scene_view.is_none() {
            let shader = (4..=mode.len()).rev().filter(|n| mode.is_char_boundary(*n)).map(|n| format!("hud/{}", &mode[..n])).find(|s| self.level.scene.has_shader(s));
            if let Some(shader) = shader {
                let (distance, up) = (3., Vec3::Z);
                let side = facing.cross(up).normalize_or_zero();
                let top = side.cross(facing).normalize_or_zero();
                let half_h = distance * (fovy * 0.5).tan() * 1.02;
                let half_w = half_h * screen_width() / screen_height().max(1.);
                let (r, u, c) = (side * half_w, top * half_h, eye + facing * distance);
                over_hands.push(crate::arena::script::fx::Draw {
                    shader,
                    shape: crate::arena::script::fx::Shape::Quad { corners: [c - r + u, c + r + u, c + r - u, c - r - u] },
                    color: [255; 4],
                });
            }
        }
        // Hands get a nearer near plane and a clean depth buffer, so walls can't cut through them.
        if hands || !over_hands.is_empty() {
            view.z_near = 0.5;
            set_camera(&view);
            if hands {
                self.level.scene.draw_overlay(eye, self.time, fullbright, &transforms);
            }
            self.level.scene.draw_effects(&mut self.assets, eye, facing, self.time, &over_hands);
            crate::render_fx::finish();
        }
        let world_done = std::time::Instant::now();
        (sim_done, world_done)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_of_view_across_a_square_screen_is_the_same_up_it() {
        assert!((horizontal_fov(90., 1.) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
        // Across 4:3, the original's screen, 90 degrees is about 73.7 up and down.
        assert!((horizontal_fov(90., 4. / 3.).to_degrees() - 73.74).abs() < 0.01);
    }
}
