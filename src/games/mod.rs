//! Game profiles: the differences between Quake 3 family games that the engine has to know.
//! A profile says what a game *is*, never what happens in it. Levels, story and characters
//! come only from the player's data.
pub mod alice;
use crate::assets::Assets;
use anyhow::{bail, Result};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameId {
    /// Alice runs on the game code Looking Glass already has.
    Alice,
    EliteForce2,
    /// Any other stock-format map set: viewable, not yet playable.
    Quake3Family,
}

#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub id: GameId,
    /// Short name for folders and bundle names.
    pub slug: &'static str,
    /// Generic label shown to the player. Not a game's trademark.
    pub label: &'static str,
    /// Walking speed in units per second.
    pub walk_speed: f32,
    pub run_speed: f32,
    pub jump_speed: f32,
    /// Extra lift when jumping from a crouch.
    pub crouch_jump: f32,
    /// How high the player steps up onto something in the way, each height tried in turn.
    pub steps: &'static [f32],
    /// Height of the player's body standing and crouched. Equal means no crouching.
    pub body: f32,
    pub crouched_body: f32,
    /// Height of the eye above the feet when walking in first person.
    pub eye: f32,
    /// The same, crouched.
    pub crouched_eye: f32,
    /// Whether the player catches a ledge in the air and hangs from it, as Alice does. EF2's player
    /// has no such states or clips.
    pub grabs_ledges: bool,
    /// Whether a surface shows only the side its material's `cull` says, as the original draws it:
    /// m8l1a's scene films Korban from behind a wall console. Not tried with Alice's data.
    pub one_sided: bool,
    /// Falling damage: landing speeds and what each costs, hardest first. Empty means none here.
    pub hard_landing: &'static [(f32, f32)],
}

static ACTIVE: OnceLock<Profile> = OnceLock::new();

const ALICE: Profile = Profile { id: GameId::Alice, slug: "alice", label: "Alice data", walk_speed: crate::movement::WALK_SPEED, run_speed: 320., jump_speed: crate::movement::GRAVITY * 0.5, crouch_jump: 0., steps: &[18.], body: 56., crouched_body: 56., eye: crate::movement::EYE_HEIGHT, crouched_eye: crate::movement::EYE_HEIGHT, grabs_ledges: true, one_sided: false, hard_landing: &[] };
/// Quake 3 hurts a landing whose speed squared over 10,000 passes 60 or 40. Elite Force II's
/// data has no setting for it, so it is assumed to keep these.
const QUAKE3_LANDING: &[(f32, f32)] = &[(775., 10.), (633., 5.)];
/// gamex86.dll's step code (`0x101879d0`) tries 33 units, then 16.5, and keeps what gets farther.
pub const EF2_STEPS: &[f32] = &[33., 16.5];
const EF2: Profile = Profile { id: GameId::EliteForce2, slug: "ef2", label: "EF2 data", walk_speed: 160., run_speed: 300., jump_speed: 325., crouch_jump: 45., steps: EF2_STEPS, body: 96., crouched_body: 49., eye: 85., crouched_eye: 43., grabs_ledges: false, one_sided: true, hard_landing: QUAKE3_LANDING };
const Q3: Profile = Profile { id: GameId::Quake3Family, slug: "q3", label: "Quake 3 family data", walk_speed: 160., run_speed: 320., jump_speed: 270., crouch_jump: 0., steps: &[18.], body: 56., crouched_body: 56., eye: 56., crouched_eye: 56., grabs_ledges: false, one_sided: false, hard_landing: QUAKE3_LANDING };

/// The first map in the data decides the profile, from the map format alone.
pub fn detect(assets: &mut Assets) -> Result<Profile> {
    let Some(name) = assets
        .names()
        .find(|n| n.starts_with("maps/") && n.ends_with(".bsp"))
        .map(str::to_owned)
    else {
        bail!("The game data contains no maps");
    };
    let bytes = assets.read(&name)?;
    Ok(match bytes.get(..4) {
        Some(b"FAKK") => ALICE,
        Some(b"EF2!") => EF2,
        Some(b"IBSP") => Q3,
        _ => bail!("{name} is not a map format this engine knows"),
    })
}

pub fn activate(profile: Profile) {
    let _ = ACTIVE.set(profile);
}

/// The running game. Alice unless a command said otherwise, so the Alice paths are untouched.
pub fn active() -> Profile {
    ACTIVE.get().copied().unwrap_or(ALICE)
}
