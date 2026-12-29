//! A film a level's script shows: the game stands still, and goes on where it was after it.
use super::Game;
use crate::cinema::{Pictures, Showing};
use anyhow::Result;
use macroquad::prelude::*;

/// Seconds that a film takes to come from black, on its first picture, or to go to it, on its last.
const FADE: f32 = 1.;
/// A film can't be skipped sooner than this, in seconds.
const WATCHED: f32 = 1.2;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Rising(f32),
    Playing,
    Falling(f32),
}

/// How far a film has got, with its fades.
struct Course {
    part: Part,
    falls: bool,
    seconds: f32,
}

impl Course {
    fn new([rises, falls]: [bool; 2]) -> Self {
        Self { part: if rises { Part::Rising(0.) } else { Part::Playing }, falls, seconds: 0. }
    }
    /// The pictures and the sound go on.
    fn plays(&self) -> bool {
        self.part == Part::Playing
    }
    fn may_skip(&self) -> bool {
        self.seconds >= WATCHED
    }
    fn light(&self) -> f32 {
        match self.part {
            Part::Rising(for_) => (for_ / FADE).min(1.),
            Part::Playing => 1.,
            Part::Falling(for_) => (1. - for_ / FADE).max(0.),
        }
    }
    /// So many seconds more, `more` saying whether there are pictures left; false at the end.
    fn go_on(&mut self, dt: f32, more: bool) -> bool {
        self.seconds += dt;
        match &mut self.part {
            Part::Rising(for_) | Part::Falling(for_) => *for_ += dt,
            Part::Playing if more => {}
            Part::Playing if self.falls => self.part = Part::Falling(0.),
            Part::Playing => return false,
        }
        match self.part {
            Part::Rising(for_) if for_ >= FADE => self.part = Part::Playing,
            Part::Falling(for_) if for_ >= FADE => return false,
            _ => {}
        }
        true
    }
}

impl Game {
    /// The film a script has asked for, if it has. One that can't be shown is passed over.
    pub(super) async fn show_film(&mut self) {
        let Some(path) = self.level.world.stage.film.take() else { return };
        println!("Film {path}");
        if let Err(error) = self.play_film(&path).await {
            println!("Film {path} can't be shown: {error:#}");
        }
        self.hands.input.suppress();
    }

    async fn play_film(&mut self, path: &str) -> Result<()> {
        let pictures = Pictures::open(self.assets.read(path)?)?;
        let sound = pictures.sound().unwrap_or_else(|error| {
            println!("Film {path} has no sound that can be played: {error:#}");
            None
        });
        let sound = sound.and_then(|sound| self.audio.film_sound(sound));
        let mut film = Showing::new(pictures, sound)?;
        let mut course = Course::new(self.level.world.stage.film_fades);
        self.audio.update(0., Vec3::ZERO, 0., true, true);
        self.hands.look.release();
        self.hands.input.suppress();
        let mut paced = None;
        let result = loop {
            crate::background::pace(&mut paced);
            next_frame().await;
            let dt = get_frame_time().clamp(0., 0.1);
            self.hands.input.update(&self.hands.prefs, crate::platform::window_focused());
            self.checks.hooks.advance(dt);
            self.hands.input.script(self.checks.hooks.now());
            let skip = self.hands.input.escape() || self.hands.input.pad_pressed("Start");
            if skip && course.may_skip() {
                println!("Film skipped at {:.1} s", course.seconds);
                break Ok(());
            }
            let more = match film.go_on(course.plays(), dt) {
                Ok(more) => more,
                Err(error) => break Err(error),
            };
            if !course.go_on(dt, more) {
                println!("Film over at {:.1} s", course.seconds);
                break Ok(());
            }
            film.draw(course.light());
            if self.film_drawn()? {
                break Ok(());
            }
        };
        // The key that skipped it is not the game's.
        next_frame().await;
        result
    }

    /// Counts and captures a film's frame as the game's; true when the run is to end.
    fn film_drawn(&mut self) -> Result<bool> {
        self.frames_drawn += 1;
        self.capture_now_and_then()?;
        Ok(self.args.frames.is_some_and(|limit| self.frames_drawn >= limit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A film of two seconds, twenty frames a second: how long it plays, and how it is lit.
    fn watch(fades: [bool; 2]) -> (f32, f32, Vec<f32>) {
        let (mut course, mut played, mut lights) = (Course::new(fades), 0., Vec::new());
        loop {
            played += if course.plays() { 0.05 } else { 0. };
            if !course.go_on(0.05, played < 2.) {
                return (course.seconds, played, lights);
            }
            lights.push(course.light());
        }
    }

    /// TC-14 (R-EF-004.C22): the fades are a second each, before the film's pictures move and
    /// after they have, and take nothing of it away.
    #[test]
    fn a_film_fades_on_its_first_and_last_picture() {
        let (seconds, played, lights) = watch([false, false]);
        assert!((seconds - 2.).abs() < 0.11 && lights.iter().all(|&light| light == 1.));
        let (longer, same, lights) = watch([true, true]);
        assert!((longer - seconds - 2.).abs() < 0.11 && (played - same).abs() < 0.06);
        assert!(lights[0] < 0.1 && (lights[9] - 0.5).abs() < 0.06 && lights[lights.len() / 2] == 1.);
        assert!(lights.last().is_some_and(|&light| light < 0.1));
    }

    /// TC-14 (R-EF-004.C23): not in its first moments, so that a key pressed before it is no skip.
    #[test]
    fn a_film_is_skipped_only_after_a_moment() {
        let mut course = Course::new([true, false]);
        assert!(!course.may_skip());
        course.go_on(1.1, true);
        assert!(!course.may_skip());
        course.go_on(0.15, true);
        assert!(course.may_skip());
    }
}
