//! The player presses Use on a character (`efgamex86.dll` `0x2009a320`, `0x2009a240`, `0x2009a100` and
//! `0x2009a030`, read without running it). To one of his own side he says a line first, and what the
//! character's `usescript` has it do comes half a second later, or once he has done talking.
//! Anybody else, or one who is talking, answers at once; and so does everyone a script or a trigger uses.
use super::{fighting, named, Later, Scene};

/// How long a press goes unheeded after one that was answered with a line, in seconds.
const HEEDLESS: f32 = 1.;
/// How long until the character answers, and how often it looks whether the player has done.
const ANSWERS: f32 = 0.5;

/// The key a script puts on one whom the player isn't to talk to (`0x200a89e0`).
pub(in crate::games::ef1) const SILENT: &str = "$silent";

const ANYBODY: [&str; 4] = ["hey1", "hey2", "excuseme1", "excuseme2"];
/// What the player calls those he knows.
const KNOWN: [(&str, &str); 25] = [
    ("foster", "sir"),
    ("telsia", "telsia"),
    ("biessman", "rick"),
    ("chang", "austin"),
    ("chell", "chell"),
    ("jurot", "jurot"),
    ("laird", "liz"),
    ("kenn", "kenn"),
    ("oviedo", "oviedo"),
    ("odell", "tom"),
    ("nelson", "jeff"),
    ("jaworski", "michael"),
    ("csatlos", "mitch"),
    ("janeway", "captain"),
    ("chakotay", "commander"),
    ("tuvok", "tuvok"),
    ("tuvokhaz", "tuvok"),
    ("torres", "torres"),
    ("paris", "tom"),
    ("kim", "harry"),
    ("doctor", "doctor"),
    ("seven", "seven"),
    ("sevenhazard", "seven"),
    ("neelix", "neelix"),
    ("pelletier", "brian"),
];

/// Which line he says to one of a kind and a rank, by three rolls from 0 to 1: whether it is one
/// for anybody, whether the rank counts, and which of those for anybody.
fn line(kind: &str, rank: &str, rolls: [f32; 3]) -> &'static str {
    let anybody = ANYBODY[((rolls[2] * 4.) as usize).min(3)];
    if rolls[0] < 0.25 {
        return anybody;
    }
    if let Some((_, called)) = KNOWN.iter().find(|(known, _)| known.eq_ignore_ascii_case(kind)) {
        return called;
    }
    if rolls[1] < 0.5 {
        return anybody;
    }
    match rank.to_ascii_lowercase().as_str() {
        "crewman" | "ensign" => "crewman",
        "ltjg" | "lt" => "lt",
        "ltcomm" | "commander" => "commander",
        "captain" => "captain",
        _ => anybody,
    }
}

impl Scene<'_> {
    fn speaks(&self, id: usize) -> bool {
        self.level.kept.voices.get(&id).is_some_and(|&until| until > self.world.time)
    }

    /// The player's hand is on a character.
    pub(super) fn hail(&mut self, id: usize) {
        let (now, player) = (self.world.time, self.world.player);
        let e = &self.world.ents[id];
        let Some(state) = e.figure.as_ref().map(|f| &f.state).filter(|s| !s.dead && !e.removed) else { return };
        let (kind, ours, fights) = (state.kind.clone(), state.team == fighting::PLAYERS, state.fight.as_ref().is_some_and(|f| f.mind.enemy.is_some()));
        let answers = named(self.world, id, "usescript").is_some();
        if ours && self.level.kept.hailed.get(&id).is_some_and(|&until| until > now) {
            return;
        }
        if !ours || self.speaks(id) || self.speaks(player) {
            if answers {
                self.world.set_off_by(id, player);
            }
            return;
        }
        // One with something to do when used answers all the same.
        if !answers && (fights || named(self.world, id, SILENT).is_some()) {
            return;
        }
        let rank = self.level.cast.rank(self.assets, &kind);
        let rolls = [(); 3].map(|()| macroquad::rand::gen_range(0., 1.));
        self.sound(player, "CHAN_VOICE", &format!("sound/voice/munro/misc/{}.mp3", line(&kind, &rank, rolls)));
        self.level.kept.hailed.insert(id, now + HEEDLESS);
        if answers {
            self.level.kept.later.push((now + ANSWERS, Later::Answer(id)));
        }
    }

    /// The one he spoke to answers, unless he is still talking.
    pub(super) fn answer(&mut self, id: usize) {
        let (now, player) = (self.world.time, self.world.player);
        let e = &self.world.ents[id];
        if e.removed || e.figure.as_ref().is_none_or(|f| f.state.dead) {
            return;
        }
        if self.speaks(player) {
            self.level.kept.hailed.insert(id, now + HEEDLESS);
            self.level.kept.later.push((now + ANSWERS, Later::Answer(id)));
            return;
        }
        self.level.kept.hailed.remove(&id);
        self.world.set_off_by(id, player);
    }
}

#[cfg(test)]
#[path = "greeting_tests.rs"]
mod tests;
