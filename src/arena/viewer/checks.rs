//! The `ARENAVM_*` hooks, for checks with no hands on the controls, and what they print.
use super::level::Level;
use crate::arena::drive::Drive;
use macroquad::prelude::*;

/// What the environment asks of this run.
pub(super) struct Checks {
    /// `ARENAVM_CRASH_AT=<seconds>` panics then, to check the crash report.
    pub(super) crash_at: Option<f32>,
    /// `ARENAVM_GOD`: the player takes no harm, so a check can keep firing.
    pub(super) god: bool,
    /// `ARENAVM_TRACE_SOUND`: print sounds as they are played.
    pub(super) trace_sound: bool,
    /// `ARENAVM_SWITCH=<seconds>`: change to the next weapon at that time of play.
    pub(super) switch_at: Option<f32>,
    /// `ARENAVM_FIRE=1` holds the trigger, `=2` the alternate fire.
    pub(super) hold_fire: Option<usize>,
    /// `ARENAVM_FIRE_AT=<seconds>`: hold it only from that time of play.
    pub(super) fire_at: f32,
    /// `ARENAVM_NIGHTVISION=<seconds>`: switch night vision on at that time of play.
    pub(super) night_vision_at: Option<f32>,
    /// `ARENAVM_AIM`: turn to face the nearest enemy or target, as a steady hand would.
    pub(super) auto_aim: bool,
    /// `ARENAVM_PUZZLES=1` or `0`: play the tricorder's puzzles, or solve them by holding Use,
    /// whatever the setting says. A drive holds, unless told to play.
    pub(super) play_puzzles: Option<bool>,
    /// `ARENAVM_WALK="seconds [turn]"`: hold forward from then, turning so many degrees a second.
    pub(super) walk_hook: Option<Vec<f32>>,
    /// `ARENAVM_USE=<seconds>`: press Use once at that time of play.
    pub(super) use_at: Option<f32>,
    /// `ARENAVM_LOOK=<targetname>`: keep the view on that entity's face.
    pub(super) look_at: Option<String>,
    /// `ARENAVM_CHOICE=<n>[,<n>…]`: answer conversation choices with option n, counting from 1: the
    /// first with the first number and so on, and the rest with the last.
    pub(super) choices: std::collections::VecDeque<usize>,
    /// `ARENAVM_CAPTURE_EVERY=<frames>`: save a capture that often.
    pub(super) capture_every: Option<usize>,
    /// `ARENAVM_TRACE_FEET`: print where the player stands every frame.
    pub(super) trace_feet: bool,
    /// `ARENAVM_TRACE_ACTORS=<seconds>`: print every character near the player that often (what
    /// `acting::report` says: place, clip, state and behaviour).
    trace_actors: Option<f32>,
    traced_actors_at: f32,
    /// `ARENAVM_TRACE_THINGS=<start of a name>`: print where everything so named is, ten times a
    /// second.
    trace_things: Option<String>,
    traced_things_at: f32,
    /// `ARENAVM_TELEPORT="seconds x y z"`, repeated: put the player places at set times, to look
    /// at later stages. The next one is last.
    pub(super) teleports: Vec<(f32, Vec3)>,
    /// `ARENAVM_PRESS`.
    pub(super) hooks: Presses,
    /// `ARENAVM_DRIVE`: play the level through these steps, as a player would (see drive.rs).
    pub(super) drive: Option<Drive>,
    /// The time of play the drive finished at.
    pub(super) drive_done_at: Option<f32>,
    /// `ARENAVM_TRACE_FRAME`: print each frame's time split into simulation, world drawing and the
    /// interface, with what the world pass drew.
    pub(super) trace_frame: bool,
}

/// The numbers in a hook's text, leaving out what isn't one.
fn numbers(text: &str) -> Vec<f32> {
    text.split_whitespace().filter_map(|n| n.parse().ok()).collect()
}

/// `"seconds x y z"`, repeated, in reverse: the next one is last.
fn teleports(text: &str) -> Vec<(f32, Vec3)> {
    numbers(text).chunks_exact(4).rev().map(|c| (c[0], vec3(c[1], c[2], c[3]))).collect()
}

impl Checks {
    pub(super) fn from_env(crash_at: Option<f32>, hooks: Presses) -> Self {
        let text = |name: &str| std::env::var(name).ok();
        let set = |name: &str| std::env::var_os(name).is_some();
        let seconds = |name: &str| text(name).and_then(|s| s.trim().parse::<f32>().ok());
        Checks {
            crash_at,
            god: set("ARENAVM_GOD"),
            trace_sound: set("ARENAVM_TRACE_SOUND"),
            switch_at: seconds("ARENAVM_SWITCH"),
            hold_fire: text("ARENAVM_FIRE").map(|v| if v.trim() == "2" { 1 } else { 0 }),
            fire_at: seconds("ARENAVM_FIRE_AT").unwrap_or(0.),
            night_vision_at: seconds("ARENAVM_NIGHTVISION"),
            auto_aim: set("ARENAVM_AIM"),
            play_puzzles: text("ARENAVM_PUZZLES").map(|v| v != "0").or_else(|| std::env::var_os("ARENAVM_DRIVE").map(|_| false)),
            walk_hook: text("ARENAVM_WALK").map(|s| numbers(&s)),
            use_at: seconds("ARENAVM_USE"),
            look_at: text("ARENAVM_LOOK"),
            choices: crate::arena::script::choices(),
            capture_every: text("ARENAVM_CAPTURE_EVERY").and_then(|s| s.trim().parse::<usize>().ok()).filter(|n| *n > 0),
            trace_feet: set("ARENAVM_TRACE_FEET"),
            trace_actors: seconds("ARENAVM_TRACE_ACTORS"),
            traced_actors_at: f32::MIN,
            trace_things: text("ARENAVM_TRACE_THINGS").map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()),
            traced_things_at: f32::MIN,
            teleports: text("ARENAVM_TELEPORT").map_or_else(Vec::new, |t| teleports(&t)),
            hooks,
            drive: Drive::from_env(),
            drive_done_at: None,
            trace_frame: set("ARENAVM_TRACE_FRAME"),
        }
    }

    /// Print what the tracing hooks ask for, about the step to come.
    pub(super) fn trace(&mut self, level: &Level, feet: Vec3) {
        if self.trace_actors.is_some_and(|every| level.world.time - self.traced_actors_at >= every) {
            self.traced_actors_at = level.world.time;
            println!("actors {:.2} player {:.0}", level.world.time, feet);
            for line in crate::arena::script::acting::report(&level.world, feet) {
                println!("actor {:.2} {line}", level.world.time);
            }
        }
        if let Some(start) = self.trace_things.as_ref().filter(|_| level.world.time < self.traced_things_at || level.world.time - self.traced_things_at >= 0.1) {
            self.traced_things_at = level.world.time;
            for e in level.world.ents.iter().filter(|e| !e.removed && e.name.starts_with(start.as_str())) {
                let facing = (e.rotation * Vec3::X).truncate().to_angle().to_degrees();
                println!("thing {:.2} {} {:.0} {:.0} {:.0} facing {facing:.0}{}", level.world.time, e.name, e.origin.x, e.origin.y, e.origin.z, if e.hidden { " hidden" } else { "" });
            }
        }
        if self.trace_feet {
            if let Some(p) = &level.player {
                let held = if level.world.frozen { " frozen" } else if level.world.arsenal.immobile { " immobile" } else { "" };
                println!("feet {:.2} {:.1} {:.1} {:.1} vz {:.0} {}{held}", level.world.time, p.feet.x, p.feet.y, p.feet.z, p.velocity.z, if p.grounded { "ground" } else { "air" });
            }
        }
    }
}

/// Commands pressed by `ARENAVM_PRESS` at set times of the run, for checks with no hands on the
/// keys: `"2 +aim 3, 6 pause"` holds aim from 2 s for 3 s, and presses pause at 6 s. The menus' keys
/// go by name, in the main menu too, where the clock starts: `Up`, `Down`, `Left`, `Right`, `Enter`,
/// `Escape`, and the controller's `PadA` and `PadB`. `capture` in the main menu saves a picture
/// beside `--capture`'s, with the time in its name.
#[derive(Default)]
pub(super) struct Presses {
    clock: f32,
    list: Vec<(f32, String, f32)>,
    pressed: Vec<String>,
}
impl Presses {
    pub(super) fn from_env() -> Self {
        Self::parse(&std::env::var("ARENAVM_PRESS").unwrap_or_default())
    }
    fn parse(text: &str) -> Self {
        let list = text
            .split(',')
            .filter_map(|item| {
                let mut words = item.split_whitespace();
                let at = words.next()?.parse::<f32>().ok()?;
                let command = words.next()?.to_owned();
                let hold = words.next().and_then(|h| h.parse::<f32>().ok()).unwrap_or(0.);
                Some((at, command, hold))
            })
            .collect();
        Presses { list, ..Default::default() }
    }
    pub(super) fn advance(&mut self, dt: f32) {
        let before = self.clock;
        self.clock += dt;
        let now = self.clock;
        self.pressed = self.list.iter().filter(|(at, _, _)| *at > before && *at <= now).map(|(_, c, _)| c.clone()).collect();
    }
    /// Everything pressed this frame.
    pub(super) fn now(&self) -> &[String] {
        &self.pressed
    }
    pub(super) fn clock(&self) -> f32 {
        self.clock
    }
    pub(super) fn pressed(&self, command: &str) -> bool {
        self.pressed.iter().any(|c| c == command)
    }
    pub(super) fn held(&self, command: &str) -> bool {
        self.list.iter().any(|(at, c, hold)| c == command && self.clock >= *at && self.clock < at + hold.max(0.001))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_is_pressed_once_and_held_as_long_as_asked() {
        let mut presses = Presses::parse("2 +aim 3, 6 pause, nonsense");
        presses.advance(1.);
        assert!(!presses.pressed("+aim") && !presses.held("+aim"));
        presses.advance(1.);
        assert!(presses.pressed("+aim") && presses.held("+aim"));
        presses.advance(1.);
        assert!(!presses.pressed("+aim") && presses.held("+aim"));
        presses.advance(2.);
        assert!(!presses.held("+aim"));
        presses.advance(1.);
        assert!(presses.pressed("pause"));
    }

    #[test]
    fn teleports_are_taken_in_the_order_written() {
        let mut list = teleports("1 10 20 30 5 0 0 8 9");
        assert_eq!(list.pop(), Some((1., vec3(10., 20., 30.))));
        assert_eq!(list.pop(), Some((5., vec3(0., 0., 8.))));
        assert_eq!(list.pop(), None);
    }
}
