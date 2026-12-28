//! What the mixer is told about Alice's sounds, and what her levels ask of it each frame.
use super::{combat, interaction, sounds::{EFFECTS, EXTRA_EFFECTS, WORLD_EFFECTS}};
use crate::assets::Assets;
use crate::audio::{self, world::Clock, Audio, LoopCue};
use anyhow::Result;

pub const SOUNDS: audio::Sounds = audio::Sounds {
    soundtrack_in_script: false,
    // tower3 explicitly reuses hedge1 in the authored map soundtrack command.
    shared_soundtracks: &[("tower3", "hedge1")],
    moved: &[
        ("sound/050800transfer/ambience/ambience_airelement.wav", "sound/ambience/background/ambience_airelement.wav"),
        ("sound/050800transfer/ambience/ambience_forcefield.wav", "sound/ambience/background/ambience_forcefield.wav"),
    ],
    preload: Some(preload),
    body: Some(&BODY),
    levels: &[
        ("sound/weapon/jackbomb/jackbomb_music.wav", 0.1),
        ("sound/weapon/jackbomb/jackbomb_pop.wav", 0.2),
        ("sound/weapon/jackbomb/jackbomb_explode.wav", 0.8),
        ("sound/weapon/jackbomb/jackbomb_toss.wav", 0.3),
        ("sound/weapon/blunderbuss/bb_fire.wav", 0.3),
        ("sound/weapon/staff/charge_off.wav", 0.6),
        ("sound/weapon/staff/liftoff.wav", 0.5),
        ("sound/weapon/staff/explode1.wav", 0.5),
    ],
    loop_levels: &[
        ("sound/weapon/staff/beam_loop.wav", 0.8),
        ("sound/weapon/blunderbuss/bb_loop.wav", 0.5),
        ("sound/weapon/jackbomb/jackbomb_breath.wav", 0.5),
    ],
};

const BODY: audio::Body = audio::Body {
    effects: &EFFECTS,
    left: EFFECTS[0],
    right: EFFECTS[1],
    jump: EFFECTS[2],
    land: EFFECTS[3],
    splash: EFFECTS[17],
    leave_water: EFFECTS[18],
    submerge: "sound/character/alice/submerge.wav",
    surface: "sound/character/alice/gasp1.wav",
    voice: "sound/character/alice/",
    pain: "sound/character/alice/pain1.wav",
    strong_pain: "sound/character/alice/pain_strong1.wav",
    water_pain: "sound/character/alice/pain_water1.wav",
    swimming: "sound/character/alice/swimloop.wav",
};

/// Her effects, the body's first: they are the ones the level's log counts.
fn preload(assets: &mut Assets) -> Result<Vec<String>> {
    let mut model = audio::events::Model::load(assets, "models/alice.tik")?;
    model.retain(&super::character::CLIPS.map(super::character::sound_alias));
    Ok(EFFECTS
        .iter()
        .copied()
        .chain(model.paths())
        .chain(EXTRA_EFFECTS.iter().copied())
        .chain(WORLD_EFFECTS.iter().copied())
        .chain(super::dice::SOUNDS.iter().copied())
        .chain(super::beyond::SOUNDS.iter().copied())
        .chain(super::ladybug::SOUNDS.iter().copied())
        .map(str::to_owned)
        .collect())
}

/// What a fight sounded like this tick.
pub fn feedback(audio: &mut Audio, feedback: &combat::Feedback) {
    for (path, origin) in &feedback.cue_sounds {
        audio.world_effect_at(path, *origin);
    }
    for path in &feedback.sounds {
        audio.world_effect(path);
    }
    for (path, origin) in &feedback.spatial_sounds {
        audio.world_effect_at(path, *origin);
    }
}

/// The level's loops, its mover clocks' one-shots and its scene music.
pub fn world(audio: &mut Audio, assets: &mut Assets, interactions: &interaction::Interactions, mut loops: Vec<LoopCue>) {
    let clocks = collect(interactions, &mut loops);
    if let Some(mood) = interactions.levels.iter().find_map(|s| s.ctl.music_mood()) {
        if let Err(e) = audio.mood(assets, mood) {
            eprintln!("Scene music unavailable: {e:#}");
        }
    }
    for (path, origin) in audio.clock_cues(clocks) {
        // The village introduction declares this cry level-wide. Its camera
        // is high above the playable landing, outside ordinary falloff.
        if path == "sound/character/alice/death_fall.wav" {
            audio.world_effect(path);
        } else {
            audio.world_effect_at(path, origin);
        }
    }
    audio.loops(assets, loops);
}

fn collect(
    interactions: &super::interaction::Interactions,
    loops: &mut Vec<LoopCue>,
) -> Vec<Clock> {
    let mut clocks = Vec::new();
    if let Some(f) = &interactions.fortress {
        f.cinema.sound_state(&f.state.cinema, loops, &mut clocks);
    }
    if let Some(p) = &interactions.pandemonium {
        p.sound_state(loops, &mut clocks);
    }
    if let Some(s) = &interactions.school {
        s.sound_state(loops, &mut clocks);
    }
    if let Some(s) = &interactions.school2 {
        s.potion_sound(loops);
    }
    if let Some(v) = &interactions.village {
        v.sound_state(&mut clocks);
    }
    for s in &interactions.levels {
        s.ctl.sound_state(loops, &mut clocks);
    }
    clocks
}
