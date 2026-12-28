//! Audio follows the same mover clocks used by collision and saves.
use macroquad::prelude::Vec3;
use std::collections::BTreeMap;

pub struct Clock {
    pub key: &'static str,
    pub time: f32,
    pub period: Option<f32>,
    pub origin: Vec3,
    pub cues: &'static [(f32, &'static str)],
}
#[derive(Default)]
pub struct State {
    clocks: BTreeMap<&'static str, f32>,
    seeded: bool,
}
impl State {
    pub fn update(&mut self, clocks: Vec<Clock>) -> Vec<(&'static str, Vec3)> {
        let mut out = Vec::new();
        let mut next = BTreeMap::new();
        for clock in clocks {
            let previous = self.clocks.get(clock.key).copied();
            // Load/skip seeks reconstruct loops but never replay historical one-shots.
            let start = previous.unwrap_or(if self.seeded && clock.time < 0.25 {
                -0.001
            } else {
                clock.time
            });
            if clock.time > start {
                for &(at, path) in clock.cues {
                    let crossed = if let Some(period) = clock.period {
                        let cycle = ((start - at) / period).floor() + 1.;
                        let when = at + cycle.max(0.) * period;
                        when > start && when <= clock.time
                    } else {
                        at > start && at <= clock.time
                    };
                    if crossed {
                        out.push((path, clock.origin));
                    }
                }
            }
            next.insert(clock.key, clock.time);
        }
        self.clocks = next;
        self.seeded = true;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clock(time: f32) -> Clock {
        Clock {
            key: "roller",
            time,
            period: Some(7.7),
            origin: Vec3::ZERO,
            cues: &[(0., "sound/roll1.wav"), (4.7, "sound/roll2.wav")],
        }
    }
    #[test]
    fn mover_sounds_follow_saved_clock_without_pause_or_restart_replay() {
        let mut state = State::default();
        assert!(state.update(vec![clock(4.8)]).is_empty());
        assert!(state.update(vec![clock(4.8)]).is_empty());
        assert_eq!(state.update(vec![clock(7.8)]).len(), 1);
        assert!(state.update(vec![clock(7.8)]).is_empty());
        assert_eq!(state.update(vec![clock(12.5)]).len(), 1);
        let mut restored = State::default();
        assert!(restored.update(vec![clock(12.5)]).is_empty());
        restored.update(Vec::new());
        assert_eq!(restored.update(vec![clock(0.1)]).len(), 1);
    }
}
