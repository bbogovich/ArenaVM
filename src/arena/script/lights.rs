//! Named groups of lights baked into the map (`bsp::LightGroups`), which scripts turn up and down
//! or make flicker (`light_lightstyle`, `light_intensity`, `light_fade`), as gamex86.dll has them.
use serde::{Deserialize, Serialize};

/// A style moves on one letter each server frame (`0x10360bc8`).
const STEP: f32 = 0.05;

/// One group: how bright it is, and what changes that.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    /// 1 is full strength, as the map was lit; groups start there (`0x1035d162`).
    pub level: f32,
    /// A fade under way: from, to, seconds it takes, when it began.
    fade: Option<(f32, f32, f32, f32)>,
    /// `a` is dark and `z` full strength.
    style: String,
    at: usize,
    /// It stops at the style's last letter instead of going round.
    stops: bool,
}

/// Every group of the level.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Lights {
    pub groups: Vec<Group>,
    due: f32,
}

impl Lights {
    pub fn new(names: &[String]) -> Self {
        let group = |name: &String| Group { name: name.clone(), level: 1., fade: None, style: String::new(), at: 0, stops: false };
        Self { groups: names.iter().map(group).collect(), due: 0. }
    }
    fn named<'a>(&'a mut self, name: &'a str) -> impl Iterator<Item = &'a mut Group> {
        self.groups.iter_mut().filter(move |g| g.name.eq_ignore_ascii_case(name))
    }
    pub fn set_style(&mut self, name: &str, style: &str, stops: bool) {
        for g in self.named(name) {
            (g.style, g.at, g.stops) = (style.to_owned(), 0, stops);
        }
    }
    /// A steady level, which ends a fade and a style (`0x1035ece4`).
    pub fn set_level(&mut self, name: &str, level: f32) {
        for g in self.named(name) {
            g.level = level;
            g.fade = None;
            g.style.clear();
        }
    }
    pub fn fade(&mut self, name: &str, to: f32, seconds: f32, now: f32) {
        for g in self.named(name) {
            g.fade = Some((g.level, to, seconds, now));
        }
    }
    pub fn tick(&mut self, now: f32) {
        // Behind by more than a moment (a level's first frame, a load), it starts from here.
        if now - self.due > 1. || self.due - now > STEP * 2. {
            self.due = now;
        }
        while self.due <= now {
            self.due += STEP;
            for g in &mut self.groups {
                // A fade holds the style back until it is over.
                if let Some((from, to, seconds, start)) = g.fade {
                    let share = if seconds > 0. { ((now - start) / seconds).clamp(0., 1.) } else { 1. };
                    g.level = from + (to - from) * share;
                    if share >= 1. {
                        g.fade = None;
                    }
                    continue;
                }
                let Some(letter) = g.style.as_bytes().get(g.at) else { continue };
                g.level = (letter.to_ascii_lowercase() as f32 - b'a' as f32).max(0.) * 0.04;
                g.at += 1;
                if g.at >= g.style.len() {
                    g.at = 0;
                    if g.stops {
                        g.style.clear();
                    }
                }
            }
        }
    }
    pub fn levels(&self) -> Vec<f32> {
        self.groups.iter().map(|g| g.level).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_style_goes_round_a_letter_each_server_frame_or_stops_at_its_end() {
        let mut l = Lights::new(&["Hall".into(), "door".into()]);
        assert_eq!(l.levels(), [1., 1.], "as the map was lit");
        l.set_style("hall", "az", false);
        l.set_style("door", "za", true);
        l.tick(10.);
        assert_eq!(l.levels(), [0., 1.]);
        l.tick(10.06);
        assert_eq!(l.levels(), [1., 0.]);
        l.tick(10.11);
        assert_eq!(l.levels(), [0., 0.], "one goes round, the other stays dark");
    }
    #[test]
    fn a_level_ends_a_style_and_a_fade_takes_its_time() {
        let mut l = Lights::new(&["lift".into()]);
        l.set_style("lift", "a", false);
        l.set_level("lift", 0.5);
        l.tick(1.);
        assert_eq!(l.levels(), [0.5]);
        l.fade("lift", 1.5, 1., 1.);
        l.tick(1.51);
        assert!((l.levels()[0] - 1.01).abs() < 0.02, "{:?}", l.levels());
        l.tick(2.1);
        assert_eq!(l.levels(), [1.5]);
    }
}
