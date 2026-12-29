//! What a script waits for when it sets a character's animation inside a task it then waits for.
//!
//! Read in `efgamex86.dll` without running it: a clip is waited for once through, one that goes
//! round too; a hold ends the clip's own wait and is waited for in its place, a negative one until
//! something else is played; and whatever puts another clip on the track, death among it, ends the
//! wait for the one before. A clip the model lacks is over at once.
//!
//! Whether a wait is over is always asked of the figure as it is, never told by whoever changes
//! it, so nobody who is dead, gone or given something else to do holds a script up.
use crate::arena::script::figures::{Body, Figure, Playing};
use crate::arena::script::world::World;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A figure without a body can't tell how long its clip is. It has one again within a tick; if it
/// doesn't, its script goes on after this many seconds (assumed).
const BODILESS: f32 = 1.;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Ends {
    /// Once the clip has been gone through.
    Clip,
    At(f32),
    /// When something else is played.
    Replaced,
}
/// What a script asked of one track.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Asked {
    id: u32,
    /// The clip on the track and when it began, none if it was only told to wait.
    playing: Option<(String, f32)>,
    ends: Ends,
}
impl Asked {
    fn on(&self, track: Option<&Playing>, body: Option<&Body>, now: f32) -> bool {
        let same = match (&self.playing, track) {
            (Some((clip, start)), Some(p)) => p.clip == *clip && p.start == *start,
            (None, None) => true,
            _ => false,
        };
        same && match (self.ends, &self.playing) {
            (Ends::At(end), _) => now < end,
            (Ends::Replaced, playing) => playing.is_some(),
            (Ends::Clip, Some((clip, start))) => now < start + body.map_or(BODILESS, |b| b.once_through(clip).unwrap_or(0.)),
            (Ends::Clip, None) => false,
        }
    }
}

/// The last thing scripts asked of each character's legs and torso, which a saved game keeps.
#[derive(Default, Serialize, Deserialize)]
pub struct Poses {
    last: u32,
    of: BTreeMap<usize, [Option<Asked>; 2]>,
}
impl Poses {
    /// A script has just set this key on somebody: what to wait for, if it is an animation's and
    /// there is anything to wait for.
    pub fn asked(&mut self, world: &World, who: usize, key: &str, value: f32) -> Option<u32> {
        let (hold, track) = match key.strip_prefix("SET_ANIM_")? {
            track @ ("BOTH" | "UPPER" | "LOWER") => (false, track),
            held => (true, held.strip_prefix("HOLDTIME_")?),
        };
        let now = world.time;
        let figure = world.ents[who].figure.as_ref().filter(|f| !f.state.dead)?;
        let ends = match value {
            _ if !hold => Ends::Clip,
            ms if ms < 0. => Ends::Replaced,
            ms => Ends::At(now + ms / 1000.),
        };
        self.last = self.last.wrapping_add(1);
        let id = self.last;
        let of = self.of.entry(who).or_default();
        for (at, name) in ["LOWER", "UPPER"].into_iter().enumerate() {
            if track != "BOTH" && track != name {
                continue;
            }
            // What was asked of both at once is over as soon as one of them is asked for more.
            if let Some(before) = of[at].take() {
                if of[1 - at].as_ref().is_some_and(|other| other.id == before.id) {
                    of[1 - at] = None;
                }
            }
            of[at] = Some(Asked { id, playing: tracks(figure)[at].map(|p| (p.clip.clone(), p.start)), ends });
        }
        self.waits(world, who, id).then_some(id)
    }

    /// Whether what a script asked for is still to be waited for.
    pub fn waits(&self, world: &World, who: usize, id: u32) -> bool {
        let e = &world.ents[who];
        let Some(figure) = e.figure.as_ref().filter(|f| !e.removed && !f.state.dead) else { return false };
        let asked = self.of.get(&who).into_iter().flatten();
        asked.zip(tracks(figure)).any(|(asked, track)| asked.as_ref().is_some_and(|a| a.id == id && a.on(track, figure.body.as_ref(), world.time)))
    }
}
fn tracks(figure: &Figure) -> [Option<&Playing>; 2] {
    [figure.state.legs.as_ref(), figure.state.torso.as_ref()]
}
