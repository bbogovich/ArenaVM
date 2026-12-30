//! What the world asks for: sounds, dialogue, music and doors, and what its scripts want of the player.
use super::level::Carry;
use super::{Frame, Game};
use crate::arena::script::world::Event;
use macroquad::prelude::*;

/// Loop voices for clips' own loops are numbered from here, apart from scripts' (1000 + entity).
const CLIP_LOOP_IDS: usize = 1_000_000;
/// And a door's on its way.
const DOOR_LOOP_IDS: usize = 2_000_000;

impl Game {
    /// Play the sounds and dialogue and do what else the last step asked.
    pub(super) fn handle_events(&mut self) {
        let mut fired_doors = Vec::new();
        // What is run fast to its end is neither heard nor captioned, not even a line begun before.
        let hurrying = self.level.world.hurrying;
        if hurrying && !self.audio.hushed {
            self.audio.stop_over();
            self.screen.subtitles.clear();
        }
        self.audio.hushed = hurrying;
        for event in std::mem::take(&mut self.level.world.events) {
            match event {
                Event::Sound(..) | Event::Dialog(..) if hurrying => {}
                Event::Sound(path, origin) => {
                    // ARENAVM_TRACE_SOUND: print each sound effect as it is played.
                    if self.checks.trace_sound {
                        println!("sound {:7.2} {path} at {:.0} {:.0} {:.0}", self.level.world.time, origin.x, origin.y, origin.z);
                    }
                    self.audio.world_effect_at(&path, origin)
                }
                Event::Dialog(path, origin) => {
                    if self.checks.trace_sound {
                        println!("dialog  {:7.2} {path} at {:.0} {:.0} {:.0}", self.level.world.time, origin.x, origin.y, origin.z);
                    }
                    let speaker = self.notice_screens().and_then(|_| crate::arena::script::notices::speaker_at(&self.level.world, origin));
                    self.screen.subtitles.show(&mut self.assets, &path, self.level.world.time, speaker);
                    // Scripts often say a line twice, for the face and for the sound.
                    if self.sounds.last_voice.0 != path || self.level.world.time - self.sounds.last_voice.1 > 0.25 {
                        self.audio.speak_over(&mut self.assets, &path);
                    }
                    self.sounds.last_voice = (path, self.level.world.time);
                }
                Event::StopVoices => {
                    self.audio.stop_over();
                    self.screen.subtitles.clear();
                }
                Event::VertexClip(id, clip, repeats) => {
                    self.level.scene.play_vertex_clip(&mut self.assets, id, &clip, self.time, repeats);
                }
                Event::Replay(id) => self.level.scene.replay(id - crate::arena::script::world::PLACED_BASE, self.time),
                Event::Frame(id, from, to) => self.level.scene.hold_frame(id - crate::arena::script::world::PLACED_BASE, from, to, self.time),
                Event::Music(mood) => {
                    if let Err(error) = self.audio.mood(&mut self.assets, &mood) {
                        println!("Music {mood}: {error:#}");
                    }
                }
                Event::OpenDoor(model) => self.level.movers.open(model),
                Event::FireDoor(model) => {
                    if std::env::var_os("ARENAVM_TRACE_FIRES").is_some() {
                        let state = self.level.movers.door_mut(model).map_or(0, |d| d.state_code());
                        println!("fires {:.2} door *{model}, {}", self.level.world.time, ["shut", "opening", "open", "closing"][state as usize]);
                    }
                    self.level.movers.fire(model, &mut fired_doors)
                }
                Event::MoveDoor(model, to, seconds) => {
                    let mut start = None;
                    if let Some(door) = self.level.movers.door_mut(model) {
                        door.shift(to, seconds);
                        start = door.sound_move.clone().filter(|_| door.moving()).map(|s| (s, (door.min + door.max) * 0.5 + door.offset()));
                    }
                    if let Some((sound, at)) = start {
                        self.audio.world_effect_at(&sound, at);
                    }
                    self.level.world.collision_dirty = true;
                }
                Event::CloseDoor(model) => self.level.movers.close(model),
                Event::LockDoor(model, locked) => {
                    if let Some(door) = self.level.movers.door_mut(model) {
                        door.locked = locked;
                    }
                }
                Event::DoorWait(model, wait) => {
                    if let Some(door) = self.level.movers.door_mut(model) {
                        door.wait = wait;
                    }
                }
                Event::DoorNoise(model, sound) => {
                    if let Some(door) = self.level.movers.door_mut(model) {
                        door.noise = Some(sound).filter(|s| !s.is_empty());
                    }
                }
            }
        }
    }

    /// Warps, turns, the next level, death and conversation choices. Returns whether the player
    /// has lost.
    pub(super) fn follow_scripts(&mut self) -> bool {
        if let (Some(goal), Some(player)) = (self.level.world.player_warp.take(), &mut self.level.player) {
            player.feet = goal + Vec3::Z;
            player.velocity = Vec3::ZERO;
            if !self.flying {
                self.camera.position = player.feet + Vec3::Z * crate::games::active().eye;
            }
        }
        if let Some((pitch, yaw)) = self.level.world.player_turn.take().filter(|_| !self.flying) {
            // Angles look down as they grow, and either way round.
            let level_pitch = (pitch + 180.).rem_euclid(360.) - 180.;
            (self.camera.yaw, self.camera.pitch) = (yaw.to_radians(), -level_pitch.to_radians());
        }
        if let Some(next) = self.level.world.next_level.take() {
            let (map, spot) = next.split_once('$').unwrap_or((&next, ""));
            let map = map.to_ascii_lowercase();
            match self.maps.iter().position(|m| *m == map) {
                Some(found) => {
                    self.travel.carry = Some(Carry::from(&self.level.world));
                    self.travel.pending = Some(found);
                    self.travel.keep_left = true;
                    self.travel.arrive_at = spot.to_owned();
                }
                None => self.status = format!("The script asked for a map that isn't there: {next}"),
            }
        }
        // Death and failure end the same way, once the moment has had time to land.
        let lost = self.level.world.player_health <= 0. || self.level.world.mission_failed;
        if lost && self.travel.dead_since.is_none() {
            self.travel.dead_since = Some(self.level.world.time);
            let thread = self.level.world.death_thread.clone();
            if !thread.is_empty() && self.level.world.player_health <= 0. {
                self.level.world.run_thread(&thread);
            }
        }
        if let Some(since) = self.travel.dead_since {
            if self.level.world.time - since > 2. && !self.ui.open() {
                if let Some(menu) = self.level.world.rules.screens.failure {
                    self.ui.push(&mut self.assets, menu);
                } else if self.may_begin_again() {
                    self.notice = Some(("Use: go back to the last saved game".to_owned(), self.level.world.time + 1.));
                }
            }
        }
        // A conversation choice: ARENAVM_CHOICE makes it for checks, otherwise the player does.
        if let Some(branch) = self.level.world.branch.clone() {
            if let Some(n) = crate::arena::script::next_choice(&mut self.checks.choices) {
                if let Some(thread) = self.level.world.choose(n) {
                    println!("Choice {n} of {}: {thread}", branch.name);
                }
            } else if !self.ui.stack.iter().any(|m| self.level.world.rules.screens.choice.is_some_and(|[screen, ..]| m.name.eq_ignore_ascii_case(screen))) {
                if self.ui.push_choice(&mut self.assets, &branch.question, &branch.options) {
                    self.ui.clear_focus();
                } else {
                    self.level.world.choose(1);
                }
            }
        }
        lost
    }

    /// Keep the looping sounds and the listener up to date.
    pub(super) fn loop_sounds(&mut self, frame: &Frame, listener: Vec3) {
        let Frame { dt, .. } = *frame;
        // Sounds entities loop keep going at the entity until the script stops them.
        let mut cues = Vec::new();
        // A clip's own loop is a second voice at the entity, beside any loop its script set going.
        let script_loops = self.level.world.loops.iter().map(|(&id, path)| (1000 + id, id, path));
        let clip_loops = self.level.world.clip_loops.iter().map(|(&id, path)| (CLIP_LOOP_IDS + id, id, path));
        let at = |id: usize| self.level.world.ents.get(id).filter(|e| !e.removed).map(|e| if self.level.world.rules.level_scripts.is_some() { self.level.world.sounds_from(id) } else { e.origin });
        let entity_loops = script_loops.chain(clip_loops).filter_map(|(cue_id, id, path)| Some((cue_id, at(id)?, path)));
        // A door on its way sounds where it has got to.
        let door_loops = self.level.movers.doors.iter().enumerate().filter(|(_, d)| d.moving()).filter_map(|(slot, d)| Some((DOOR_LOOP_IDS + slot, (d.min + d.max) * 0.5 + d.offset(), d.sound_loop.as_ref()?)));
        for (cue_id, origin, path) in entity_loops.chain(door_loops) {
            let name = *self.sounds.loop_names.entry(path.clone()).or_insert_with(|| Box::leak(path.clone().into_boxed_str()));
            // ARENAVM_TRACE_SOUND: print each loop as it starts and ends.
            if self.checks.trace_sound && !self.sounds.looping.iter().any(|(i, p)| *i == cue_id && *p == name) {
                println!("loop  {:7.2} {path} at {:.0} {:.0} {:.0}", self.level.world.time, origin.x, origin.y, origin.z);
            }
            cues.push(crate::audio::LoopCue { clock: None, id: cue_id, path: name, origin });
        }
        if self.checks.trace_sound {
            for (_, path) in self.sounds.looping.iter().filter(|(i, p)| !cues.iter().any(|c| c.id == *i && c.path == *p)) {
                println!("loop end {:7.2} {path}", self.level.world.time);
            }
            self.sounds.looping = cues.iter().map(|c| (c.id, c.path)).collect();
        }
        self.audio.loops(&mut self.assets, cues);
        self.audio.prepare(&mut self.assets, &self.level.scene.world, listener, false, dt);
        self.audio.update(dt, listener, self.camera.yaw, false, false);
    }
}
