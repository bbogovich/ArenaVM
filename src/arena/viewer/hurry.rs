//! A scene the player skips in a game whose scripts have no way to end one early: it is run fast,
//! as often a frame as there is time for, till it gives the camera back. Whatever happens in it
//! happens all the same, so everyone and everything ends where the scene would have left them.
use super::player::Lean;
use super::{Frame, Game};
use crate::arena::drive::Controls;

/// The seconds of each step: a server's frame in this family of engines.
const STEP: f32 = 0.05;
/// No faster than this many times (the figure the original sets its clock to).
const FASTEST: f32 = 100.;
/// The most time a drawn frame gives to it, in seconds, so that the game goes on answering.
const SHARE: f32 = 0.025;

/// How many steps a frame of so many seconds may take.
fn steps(real_dt: f32) -> usize {
    ((real_dt * FASTEST / STEP) as usize).max(1)
}

impl Game {
    /// More steps of the scene that is being hurried, if one is.
    pub(super) fn hurry_scene(&mut self, frame: &Frame, driven: &Controls, lean: Lean) {
        let began = std::time::Instant::now();
        let step = Frame { dt: STEP, real_dt: STEP, ..*frame };
        // What the drive asks for it asks once a frame.
        let still = Controls { holds_view: driven.holds_view, ..Controls::default() };
        for _ in 0..steps(frame.real_dt) {
            let over = began.elapsed().as_secs_f32() >= SHARE;
            if over || frame.paused || !self.level.world.hurrying || self.travel.pending.is_some() {
                return;
            }
            self.time += STEP;
            self.move_player(&step, &still);
            let feet = self.level.player.as_ref().map_or(self.camera.position, |p| p.feet);
            self.use_held(&step, &still, STEP, feet, false);
            let (view_position, in_sights, _) = self.aim_view(&still, feet, lean);
            self.work_weapons(&step, &still, view_position, in_sights, STEP);
            self.tick_world(&step, feet, false, STEP);
            self.handle_events();
            self.follow_scripts();
            let (body, _) = self.work_doors(&step, false);
            self.touch_triggers(body);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TC-12 (R-EF-004.C18): a hundred times as fast as play at most, whatever the frame rate, and
    /// always on.
    #[test]
    fn a_hurried_scene_goes_at_most_a_hundred_times_as_fast() {
        for frame in [1. / 120., 1. / 60., 0.1] {
            let speed = steps(frame) as f32 * STEP / frame;
            assert!((90. ..=100.1).contains(&speed), "{speed}");
        }
        assert_eq!(steps(0.), 1);
    }
}
