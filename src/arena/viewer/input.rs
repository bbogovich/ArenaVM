//! The frame's start: the clock, the controls, pausing, and turning the view.
use super::menus::menu_pad;
use super::{Frame, Game};
use macroquad::prelude::*;

/// Full stick turns this many radians a second.
const PAD_YAW: f32 = 3.2;
const PAD_PITCH: f32 = 2.2;

impl Game {
    /// Time the frame, read the controls and see what pauses the game.
    pub(super) fn begin_frame(&mut self) -> Frame {
        let frame_start = std::time::Instant::now();
        // Macroquad times frames by the wall clock, which can step back (a clock correction), so
        // a frame can come out negative; it is taken as no time, or every rate built on it (turns,
        // leaning, zoom) would clamp with its bounds crossed.
        let real_dt = get_frame_time().clamp(0., 0.1);
        let raw_ms = get_frame_time().max(0.) * 1000.;
        self.screen.frame_ms = if self.screen.frame_ms == 0. { raw_ms } else { self.screen.frame_ms * 0.9 + raw_ms * 0.1 };
        self.hands.input.update(&self.hands.prefs, crate::platform::window_focused());
        if self.hands.input.connected() != self.hands.had_pad {
            self.hands.had_pad = self.hands.input.connected();
            self.notice = Some((if self.hands.had_pad { "Controller connected" } else { "Controller disconnected" }.to_owned(), self.level.world.time + 3.));
        }
        // Screens the player opens pause the game. Ones the level's script shows, as the credits'
        // pages, don't, or the script that shows the next one would never run.
        self.checks.hooks.advance(real_dt);
        self.hands.input.script(self.checks.hooks.now());
        // The pause command stops the game where it is until pressed again, with the HUD's pause
        // sign; it isn't taken while a menu is open.
        if !self.ui.open() && (self.ui.bindings.pressed(&self.hands.input, "pause") || self.checks.hooks.pressed("pause")) {
            self.hands.game_paused = !self.hands.game_paused;
        }
        let screens = self.level.world.rules.screens;
        self.ui.huds.retain(|h| screens.pause != Some(h.as_str()));
        if self.hands.game_paused {
            self.ui.huds.extend(screens.pause.map(str::to_owned));
        }
        let paused = self.hands.game_paused || self.ui.stack.iter().any(|m| screens.level_exit != Some(m.name.as_str()) && !self.ui.scripted.contains(&m.name));
        let pointer = self.ui.stack.iter().any(|m| screens.level_exit != Some(m.name.as_str()));
        // Slow motion (`time_scale`) slows everything, the player too.
        let dt = if paused { 0. } else { real_dt * self.level.world.time_scale.unwrap_or(1.) };
        self.time += dt;
        // Choosing a key on the controls screen takes every press until it's chosen.
        let grabbing = self.ui.capture(&self.hands.input);
        Frame { start: frame_start, raw_ms, real_dt, dt, paused, pointer, grabbing }
    }

    /// Escape, the controller's menu buttons and who has the pointer.
    pub(super) fn menu_keys(&mut self, frame: &Frame) {
        let Frame { grabbing, pointer, .. } = *frame;
        let back = !grabbing && (self.hands.input.escape() || self.hands.input.pad_pressed("Start"));
        if (back || (!grabbing && self.ui.open() && self.hands.input.pad_pressed("B"))) && self.args.frames.is_none() {
            if self.ui.open() {
                if !self.ui.stack.last().is_some_and(|m| m.no_escape) {
                    self.ui.stack.pop();
                    self.ui.clear_focus();
                }
            } else if self.level.world.skip_scene() {
                // Esc in a scene that can be skipped skips it (assumed: the original's key isn't
                // in the data; one game of the family takes its use button).
            } else if !self.level.world.rules.screens.pause_menu.is_some_and(|menu| self.ui.push(&mut self.assets, menu)) {
                self.hands.captured = !self.hands.captured;
            }
            self.hands.look.release();
        }
        if self.ui.open() && !grabbing {
            menu_pad(&mut self.ui, &self.hands.input);
        }
        // The button that closed a menu shouldn't also act in the game.
        if self.hands.was_open && !self.ui.open() {
            self.hands.input.suppress();
        }
        self.hands.was_open = self.ui.open();
        if !pointer && self.args.frames.is_none() {
            self.hands.captured = true;
        } else if pointer {
            self.hands.captured = false;
        }
    }

    /// Turn and look, with the mouse, the right stick and the keys.
    pub(super) fn turn_view(&mut self, frame: &Frame) {
        let Frame { dt, paused, .. } = *frame;
        // The game's own settings: Invert Mouse (or ArenaVM's Invert Look) turns looking up and
        // down around for the mouse and the right stick alike; 5 is the game's usual sensitivity.
        let invert = self.ui.settings.on("m_invert_pitch");
        self.hands.look.inverted = invert;
        self.hands.look.sensitivity = (self.ui.settings.number("sensitivity") / 5.).max(0.05);
        // Zoomed by the game's own scope, looking slows with the field of view, as the program's
        // does: all of it at 75 degrees.
        let near = if self.level.world.arsenal.sight > 0. { (self.screen.player_fovy.to_degrees() / 75.).min(1.) } else { 1. };
        self.hands.look.sensitivity *= near;
        let held_view = (self.camera.yaw, self.camera.pitch);
        self.hands.look.update(self.hands.captured, &mut self.camera.yaw, &mut self.camera.pitch);
        if self.hands.game_paused {
            (self.camera.yaw, self.camera.pitch) = held_view;
        }
        if !paused {
            // Radians a second at full stick; the player's sensitivity scales it.
            let turn = self.hands.input.look(&self.hands.prefs) * near * dt * vec2(1., if invert { -1. } else { 1. });
            self.camera.yaw -= turn.x * PAD_YAW;
            self.camera.pitch = (self.camera.pitch + turn.y * PAD_PITCH).clamp(-1.5, 1.5);
            // Turning and looking from the keyboard, at the stick's full speed.
            self.camera.yaw -= self.ui.bindings.axis(&self.hands.input, "+right", "+left") * PAD_YAW * dt;
            if let Some([at, turn, ..]) = self.checks.walk_hook.as_deref().filter(|w| w.len() > 1) {
                if self.level.world.time >= *at {
                    self.camera.yaw += turn.to_radians() * dt;
                }
            }
            self.camera.pitch = (self.camera.pitch + self.ui.bindings.axis(&self.hands.input, "+lookup", "+lookdown") * PAD_PITCH * dt).clamp(-1.5, 1.5);
            if self.ui.bindings.pressed(&self.hands.input, "centerview") {
                self.camera.pitch = 0.;
            }
        }
    }
}
