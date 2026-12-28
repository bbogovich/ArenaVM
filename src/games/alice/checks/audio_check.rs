//! Checks of Alice's sounds using the user's mounted assets and the production mixer.
use crate::audio::{events, level_spec, music_cues, world, Audio, LoopCue, Settings};
use crate::games::alice::sounds::{EFFECTS, EXTRA_EFFECTS, WORLD_EFFECTS};
use crate::{assets::Assets, bsp::Bsp, collision::World};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::{vec3, Vec3};
use rodio::{Decoder, Source};
use std::{collections::BTreeSet, io::Cursor, path::PathBuf, sync::atomic::Ordering, time::Duration};

pub fn check(assets: &mut Assets) -> Result<()> {
    let model = events::Model::load(assets, "models/alice.tik")?;
    let def = crate::skeletal::Definition::alice(assets)?;
    for file in crate::games::alice::character::CLIPS {
        let alias = crate::games::alice::character::sound_alias(file);
        ensure!(
            def.animations
                .get(alias)
                .is_some_and(|f| f == &format!("{file}.ska")),
            "Incorrect audio alias for {file}: {alias}"
        );
    }
    let span = events::Span {
        start: 0.,
        end: 1.,
        duration: 1.,
        frame_time: 0.05,
        looping: false,
        entered: true,
    };
    for alias in ["run_nowep", "run_smallwep", "run_bigwep"] {
        let cues = model.between(alias, span);
        ensure!(
            cues.len() == 2 && cues.iter().all(|c| c.path.contains("/footstep")),
            "Running contains a non-footstep cue: {alias}: {cues:?}"
        );
    }
    ensure!(
        model
            .between("run_jump", span)
            .iter()
            .any(|c| c.path.ends_with("/jump2.wav")),
        "Running-jump cry was lost"
    );
    for alias in [
        "death_falling1",
        "death_drown1",
        "climb_48",
        "swim_forward_frog",
    ] {
        ensure!(
            !model.between(alias, span).is_empty(),
            "Alias {alias} lost its audio"
        );
    }
    let map = Bsp::parse(&assets.read("maps/gvillage.bsp")?)?;
    let spec = level_spec(assets, "gvillage", &map)?;
    let portals: Vec<_> = spec
        .speakers
        .iter()
        .filter(|s| s.path.ends_with("/ambience_forcefield.wav"))
        .collect();
    ensure!(
        portals.len() == 1 && portals[0].origin.distance(vec3(-4150.15, 6147.33, 311.70)) < 0.1,
        "Village portal is duplicated or lost its sound-manager position"
    );
    ensure!(
        spec.speakers.len() == 20,
        "Unrelated village ambience changed"
    );
    println!("PASS original running/jump aliases, swimming/climbing/death cues, one village portal and 19 other ambient sources");
    Ok(())
}

/// Deliberately stages hazardous-water feedback without changing saves/settings.
/// Captures only this application's output stream, never a microphone/loopback.
pub fn output(assets: &mut Assets) -> Result<()> {
    check(assets)?;
    let map = Bsp::parse(&assets.read("maps/gvillage.bsp")?)?;
    let world = World::from_bsp(&map)?;
    let model = events::Model::load(assets, "models/alice.tik")?;
    let eye = vec3(-4144., 6120., 280.);
    let mut audio = Audio::new(false, Some("private/audio-regression-output.wav".into()));
    ensure!(audio.playback.is_some(), "No usable Windows output device");
    audio.settings = Settings::default();
    // Start with isolated player feedback so silence/pause and repetition are measurable.
    audio.player_state(assets, 100., false, false, false);
    let mut sanity = 100.;
    let mut marks = vec![];
    let mut starts = vec![];
    let mut max_ordinary = 0;
    for tick in 0..360 {
        let label = match tick {
            0 => Some("continuous-liquid"),
            80 => Some("pause"),
            100 => Some("drowning"),
            140 => Some("surface"),
            180 => Some("death"),
            230 => Some("village-entrance"),
            300 => Some("running"),
            _ => None,
        };
        if let Some(label) = label {
            marks.push((
                label,
                audio.monitor.count.load(Ordering::Relaxed) as usize / 2,
            ));
        }
        let paused = (80..100).contains(&tick);
        if tick < 80 || (100..140).contains(&tick) {
            sanity -= 0.2;
            // Reproduce both feedback producers, including the old animation restart flood.
            audio.animation(events::Cue {
                path: "sound/character/alice/pain1.wav".into(),
                volume: 0.7,
            });
            if tick >= 100 && tick % 10 == 0 {
                audio.world_effect("sound/character/alice/choke1.wav");
            }
            audio.player_state(assets, sanity, false, true, tick >= 100);
        }
        if tick == 140 {
            audio.water(0.05, 3, 2, 0.);
            audio.player_state(assets, sanity, false, false, false);
        }
        if tick == 180 {
            audio.world_effect("sound/character/alice/death_faint.wav");
            audio.player_state(assets, 0., false, false, false);
        }
        if tick == 230 {
            audio.load(assets, "gvillage", &map);
            ensure!(
                audio.reaction.is_none(),
                "Map load retained an old reaction"
            );
            audio.music = None;
        }
        if tick == 300 {
            audio.emitters.clear();
        }
        if tick >= 300 {
            let time = (tick - 300) as f32 * 0.05;
            for cue in model.between(
                "run_nowep",
                events::Span {
                    start: time % 0.6,
                    end: time % 0.6 + 0.05,
                    duration: 0.6,
                    frame_time: 0.05,
                    looping: true,
                    entered: tick == 300,
                },
            ) {
                audio.animation(cue);
            }
        }
        let before = audio.resolved;
        audio.prepare(
            assets,
            &world,
            eye,
            tick < 140,
            if paused { 0. } else { 0.05 },
        );
        if audio.resolved != before && tick < 230 {
            starts.push((tick, audio.resolved - before));
        }
        max_ordinary = max_ordinary.max(if tick < 230 { audio.effects.len() } else { 0 });
        audio.update(0.05, eye, 0., paused, false);
        std::thread::sleep(Duration::from_millis(50));
    }
    marks.push((
        "end",
        audio.monitor.count.load(Ordering::Relaxed) as usize / 2,
    ));
    ensure!(
        max_ordinary == 0,
        "Player reactions escaped their exclusive voice: {max_ordinary}"
    );
    let pain: Vec<_> = starts.iter().filter(|(tick, _)| *tick < 80).collect();
    ensure!(
        (3..=4).contains(&pain.len()) && pain.windows(2).all(|p| p[1].0 - p[0].0 >= 24),
        "Liquid voices restarted too rapidly: {pain:?}"
    );
    ensure!(
        starts.iter().all(|(_, count)| *count == 1),
        "Simultaneous reactions: {starts:?}"
    );
    let choking: Vec<_> = starts
        .iter()
        .filter(|(tick, _)| (100..140).contains(tick))
        .collect();
    ensure!(
        choking.len() == 2 && choking[1].0 - choking[0].0 >= 24,
        "Drowning interleaved a pain cry: {choking:?}"
    );
    ensure!(
        audio.missing.is_empty(),
        "Missing requested audio: {:?}",
        audio.missing
    );
    audio.finish()?;
    let samples = audio.monitor.samples.lock().unwrap();
    let mut report = vec![];
    for pair in marks.windows(2) {
        let begin = (pair[0].1 + 11025).min(samples.len() / 2);
        let end = pair[1].1.saturating_sub(2205).min(samples.len() / 2);
        ensure!(end > begin, "Empty output interval");
        let slice = &samples[begin * 2..end * 2];
        let rms = (slice.iter().map(|s| s * s).sum::<f32>() / slice.len() as f32).sqrt();
        let peak = slice.iter().fold(0f32, |p, s| p.max(s.abs()));
        ensure!(
            if pair[0].0 == "pause" {
                peak < 0.00001
            } else {
                rms > 0.00001
            },
            "Unexpected {} playback: rms={rms} peak={peak}",
            pair[0].0
        );
        ensure!(peak < 0.99, "Clipped {} mix", pair[0].0);
        report.push(serde_json::json!({"phase":pair[0].0,"rms":rms,"peak":peak}));
    }
    std::fs::write(
        "private/audio-regression-mixing.json",
        serde_json::to_string_pretty(
            &serde_json::json!({"reaction_starts_at_20hz":starts,"intervals":report}),
        )?,
    )?;
    println!("PASS liquid/choking voice separation, pause, surfacing, death, map reset, village ambience and running playback: {} intervals, {} resolved sounds", report.len(), audio.resolved);
    Ok(())
}

/// Archive-backed check of actual level clocks, including save restoration.
fn clocks(assets: &mut Assets) -> Result<()> {
    use crate::movement::Player;
    use world::State;
    let map = Bsp::parse(&assets.read("maps/skool1.bsp")?)?;
    let mut world = World::from_bsp(&map)?;
    let mut player = Player::new(map.spawn().0);
    let mut school = crate::games::alice::school::School::load(&map, false)?;
    let mut observer = State::default();
    observer.update(Vec::new());
    school.event("push_bookshelf1");
    let mut emitted = Vec::new();
    for _ in 0..180 {
        school.advance(1. / 60., &map, &mut world, &mut player, &[])?;
        let mut clocks = Vec::new();
        school.sound_state(&mut Vec::new(), &mut clocks);
        emitted.extend(observer.update(clocks));
    }
    ensure!(
        emitted.len() == 2
            && emitted[0].0.ends_with("fall_1.wav")
            && emitted[1].0.ends_with("fall_2.wav"),
        "Bookcase sound sequence missing/duplicated"
    );
    school.event("Skool1_Lift_Up");
    for _ in 0..120 {
        school.advance(1. / 60., &map, &mut world, &mut player, &[])?;
    }
    let mut loops = Vec::new();
    school.sound_state(&mut loops, &mut Vec::new());
    loops.retain(|l| l.id == 1001);
    ensure!(loops.len() == 1, "Moving school lift is silent");
    let saved = school.snapshot();
    let mut restored = crate::games::alice::school::School::load(&map, false)?;
    restored.restore(&saved, &map)?;
    let mut after = Vec::new();
    let mut clocks = Vec::new();
    restored.sound_state(&mut after, &mut clocks);
    after.retain(|l| l.id == 1001);
    ensure!(
        after.len() == 1 && after[0].clock == loops[0].clock && after[0].origin == loops[0].origin,
        "Restored lift audio lost its phase/position"
    );
    ensure!(
        State::default().update(clocks).is_empty(),
        "Loading replayed a bookcase impact"
    );

    let map = Bsp::parse(&assets.read("maps/pandemonium.bsp")?)?;
    let mut world = World::from_bsp(&map)?;
    let mut cart = crate::games::alice::pandemonium::Pandemonium::load(assets, &map)?;
    for (phase, expected) in [
        ("pand-cart", Some("mine_lift1.wav")),
        ("pand-rail", Some("mine_lift3.wav")),
        ("pand-landing", None),
    ] {
        cart.fixture(phase, &map, &mut world, &mut player)?;
        let mut loops = Vec::new();
        let mut clocks = Vec::new();
        cart.sound_state(&mut loops, &mut clocks);
        ensure!(
            loops.first().map(|l| l.path.rsplit('/').next().unwrap()) == expected,
            "Incorrect {phase} sound loop"
        );
        ensure!(
            State::default().update(clocks).is_empty(),
            "Cart load replayed a past cue"
        );
        let saved = cart.snapshot();
        cart.restore(&saved, &map)?;
        let mut after = Vec::new();
        cart.sound_state(&mut after, &mut Vec::new());
        ensure!(
            after.len() == loops.len()
                && after
                    .iter()
                    .zip(loops)
                    .all(|(a, b)| a.path == b.path && a.clock == b.clock && a.origin == b.origin),
            "Cart audio differs after restore"
        );
    }
    cart.state.cart = crate::games::alice::pandemonium::Cart::Rail;
    cart.state.cinema.beat = None;
    let mut observer = State::default();
    observer.update(Vec::new());
    let mut effects = Vec::new();
    for tick in 0..18000 {
        cart.state.time = tick as f32 / 60.;
        let mut clocks = Vec::new();
        cart.sound_state(&mut Vec::new(), &mut clocks);
        effects.extend(observer.update(clocks));
    }
    for name in ["mine_lift7.wav", "mine_lift4.wav", "mine_lift5.wav"] {
        ensure!(
            effects.iter().filter(|(p, _)| p.ends_with(name)).count() == 2,
            "Each track collapse must emit its {name} cue once"
        );
    }
    let map = Bsp::parse(&assets.read("maps/gvillage.bsp")?)?;
    let mut cinema = crate::games::alice::village::cinema::Cinema::load(assets, &map)?;
    cinema.state.beat = Some(crate::games::alice::village::cinema::Beat::Fall);
    let mut observer = State::default();
    observer.update(Vec::new());
    let mut cues = Vec::new();
    for tick in 0..600 {
        cinema.state.time = tick as f32 / 60.;
        let mut clocks = Vec::new();
        cinema.sound_state(&mut clocks);
        cues.extend(observer.update(clocks));
    }
    ensure!(
        cues.len() == 2
            && cues[0].0.ends_with("death_fall.wav")
            && cues[1].0.ends_with("pain_knockdown.wav"),
        "Village fall/landing sound timing differs"
    );
    let mut clocks = Vec::new();
    cinema.sound_state(&mut clocks);
    ensure!(
        State::default().update(clocks).is_empty(),
        "Loading village fall replayed impact"
    );
    for (path, _) in effects.iter().chain(&cues) {
        let bytes = assets.read(path)?;
        let mut wav = hound::WavReader::new(std::io::Cursor::new(bytes))?;
        ensure!(
            wav.duration() > 0 && wav.samples::<i16>().any(|s| s.is_ok_and(|s| s != 0)),
            "Silent or invalid cinematic recording: {path}"
        );
    }
    println!("Audio world check: bookcase/lift/cart loops, both track-collapse cue sequences, village fall/landing recordings, and saved phase restoration passed");
    Ok(())
}

/// The whole audio check: the cues, the clocks, then every sound the game refers to.
pub fn all(assets: &mut Assets) -> Result<()> {
    check(assets)?;
    clocks(assets)?;
    let mut refs = BTreeSet::new();
    let mut speakers = 0;
    let mut tracks = 0;
    for name in assets.maps() {
        let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
        let spec =
            level_spec(assets, &name, &map).with_context(|| format!("Audio metadata in {name}"))?;
        for m in spec.music.into_values() {
            ensure!(assets.contains(&m.path), "Missing track {}", m.path);
            refs.insert(m.path);
            tracks += 1;
        }
        for s in spec.speakers {
            refs.insert(s.path);
            speakers += 1;
        }
    }
    refs.extend(EFFECTS.map(String::from));
    refs.extend(
        events::Model::load(assets, "models/alice.tik")?
            .paths()
            .map(String::from),
    );
    refs.extend(EXTRA_EFFECTS.iter().map(|s| s.to_string()));
    refs.extend(crate::games::alice::beyond::SOUNDS.map(String::from));
    refs.extend(WORLD_EFFECTS.iter().map(|s| s.to_string()));
    refs.extend(crate::games::alice::dice::SOUNDS.map(String::from));
    refs.extend(crate::games::alice::ladybug::SOUNDS.map(String::from));
    let mut missing = Vec::new();
    let mut decoded = 0;
    for path in refs {
        if !assets.contains(&path) {
            missing.push(path);
            continue;
        }
        let d = Decoder::new(Cursor::new(assets.read(&path)?)).with_context(|| path.clone())?;
        let rate = d.sample_rate() as usize;
        let channels = d.channels() as usize;
        let limit = rate * channels * 600;
        let mut count = 0;
        let mut peak = 0f32;
        for sample in d.convert_samples::<f32>().take(limit + 1) {
            ensure!(sample.is_finite(), "Invalid sample in {path}");
            count += 1;
            peak = peak.max(sample.abs());
        }
        ensure!(
            count > 0 && count <= limit && peak > 0.,
            "Empty, silent or oversized audio: {path}"
        );
        decoded += 1;
    }
    for path in &missing {
        println!("Missing original sound reference: {path}");
    }
    println!("Audio check: {tracks} level music cues, {speakers} ambient emitters, {decoded} unique referenced files fully decoded, {} missing original references",missing.len());
    Ok(())
}

/// Short audio-only output test: no window, microphone, or system audio capture.
pub fn test_output(assets: &mut Assets, name: &str) -> Result<()> {
    let map = Bsp::parse(&assets.read(&format!("maps/{name}.bsp"))?)?;
    let mut audio = Audio::new(false, Some(PathBuf::from("private/audio-output-check.wav")));
    ensure!(
        audio.playback.is_some(),
        "This session has no usable audio output device"
    );
    audio.settings = Settings::default(); // Does not save/alter the user's preferences.
    audio.load(assets, name, &map);
    let (eye, yaw) = map.spawn();
    let world = World::from_bsp(&map)?;
    let model = events::Model::load(assets, "models/alice.tik")?;
    let mut marks = Vec::<(&str, usize)>::new();
    for tick in 0..440 {
        let mark = match tick {
            0 => Some("level"),
            20 => Some("movement"),
            56 => Some("combat"),
            80 => Some("mute"),
            100 => Some("resume"),
            120 => Some("pause"),
            140 => Some("dialogue"),
            160 => Some("crossfade"),
            200 => Some("underwater"),
            240 => Some("climb-death"),
            280 => Some("alternate-music"),
            320 => Some("normal-music"),
            360 => Some("loud-combat"),
            400 => Some("release"),
            _ => None,
        };
        if let Some(label) = mark {
            let frame = audio.monitor.count.load(Ordering::Relaxed) as usize / 2;
            marks.push((label, frame));
            println!("Audio probe {label} at frame {frame}");
        }
        if tick == 60 {
            audio.world_effect("sound/world/mover/bookcase_fall_2.wav");
        }
        if tick == 56 {
            audio.world_effect("sound/world/mover/bookcase_fall_1.wav");
            audio.world_effect("sound/world/mover/roll_1.wav");
            for (i, path) in [
                "sound/weapon/knife/knife_swing1.wav",
                "sound/weapon/cards/cards_hit_flesh1.wav",
                "sound/weapon/mallet/mallet_hit_flesh1.wav",
                "sound/character/boojum/attack.wav",
                "sound/character/duchess/attack_1.wav",
            ]
            .into_iter()
            .enumerate()
            {
                audio.world_effect_at(
                    path,
                    eye + vec3(0., if i % 2 == 0 { -100. } else { 100. }, 0.),
                );
            }
        }
        if tick == 100 {
            audio.loops(
                assets,
                vec![LoopCue {
                    id: 1000,
                    clock: None,
                    path: "sound/world/machine/mine_lift1.wav",
                    origin: eye,
                }],
            );
        }
        if tick == 140 {
            audio.loops(assets, Vec::new());
            audio.speak_from(assets, "sound/character/cheshire_cat/vo/cat001.wav", 0.);
        }
        if tick == 200 {
            audio.water(0.05, 0, 3, 100.);
            audio.player_state(assets, 100., true, true, false);
            audio.loops(
                assets,
                vec![LoopCue {
                    id: 0,
                    clock: None,
                    path: "sound/weapon/mallet/mallet_ball_loop.wav",
                    origin: eye + Vec3::Y * 100.,
                }],
            );
        }
        if tick == 220 {
            audio.player_state(assets, 80., true, true, false);
        }
        if tick == 240 {
            audio.water(0.05, 3, 0, 0.);
            audio.player_state(assets, 80., false, false, false);
            audio.loops(assets, Vec::new());
            for cue in model.between(
                "climb_48",
                events::Span {
                    start: 0.,
                    end: 2.,
                    duration: 2.,
                    frame_time: 0.05,
                    looping: false,
                    entered: true,
                },
            ) {
                audio.animation(cue);
            }
        }
        if tick == 260 {
            for cue in model.between(
                "death_faint",
                events::Span {
                    start: 0.,
                    end: 0.1,
                    duration: 2.,
                    frame_time: 0.05,
                    looping: false,
                    entered: true,
                },
            ) {
                audio.animation(cue);
            }
        }
        if tick == 280 {
            audio.cues = music_cues(std::str::from_utf8(
                &assets.read("sound/music/funhouse.mus")?,
            )?)?;
            audio.mood(assets, "suspense")?;
            ensure!(
                !audio.retiring.is_empty(),
                "No outgoing track during crossfade"
            );
        }
        if tick == 320 {
            audio.mood(assets, "normal")?;
        }
        if (360..380).contains(&tick) && tick % 4 == 0 {
            for _ in 0..12 {
                audio.world_effect("sound/weapon/mallet/mallet_hit_world1.wav");
            }
        }

        if (20..40).contains(&tick) {
            audio.movement(8., true, false, false);
        }
        if tick == 40 {
            audio.movement(0., false, true, false);
        }
        if tick == 52 {
            audio.movement(0., true, false, true);
        }
        if tick == 80 || tick == 100 {
            audio.settings.muted = tick == 80;
            println!(
                "Output test mute={} at frame {}",
                audio.settings.muted,
                audio.monitor.count.load(Ordering::Relaxed) / 2
            );
        }
        if tick == 120 || tick == 140 {
            println!(
                "Output test pause={} at frame {}",
                tick == 120,
                audio.monitor.count.load(Ordering::Relaxed) / 2
            );
        }
        if tick == 160 && name == "skool1" {
            let next = Bsp::parse(&assets.read("maps/skool2.bsp")?)?;
            audio.load(assets, "skool2", &next);
        }
        audio.prepare(assets, &world, eye, (200..240).contains(&tick), 0.05);
        audio.update(0.05, eye, yaw, (120..140).contains(&tick), false);
        std::thread::sleep(Duration::from_millis(50));
    }
    marks.push((
        "end",
        audio.monitor.count.load(Ordering::Relaxed) as usize / 2,
    ));
    audio.finish()?;
    let samples = audio.monitor.samples.lock().unwrap();
    let mut report = Vec::new();
    for pair in marks.windows(2) {
        let start = (pair[0].1 + 11025).min(samples.len() / 2);
        let end = pair[1].1.saturating_sub(2205).min(samples.len() / 2);
        ensure!(end > start, "Empty capture interval {}", pair[0].0);
        let slice = &samples[start * 2..end * 2];
        let rms = (slice.iter().map(|s| s * s).sum::<f32>() / slice.len() as f32).sqrt();
        let peak = slice.iter().fold(0f32, |p, s| p.max(s.abs()));
        let silent = matches!(pair[0].0, "mute" | "pause");
        ensure!(
            if silent {
                peak < 0.00001
            } else {
                rms > 0.00001
            },
            "Unexpected output in {}: rms={rms} peak={peak}",
            pair[0].0
        );
        ensure!(peak < 0.99, "Clipped mix in {}", pair[0].0);
        report.push(serde_json::json!({"phase": pair[0].0, "start_frame": start, "end_frame": end, "rms": rms, "peak": peak}));
    }
    std::fs::write(
        "private/gameplay-audio-mixing.json",
        serde_json::to_string_pretty(&report)?,
    )?;
    ensure!(
        audio.missing.is_empty(),
        "Some gameplay requests were silent: {:?}",
        audio.missing
    );
    ensure!(
        audio.resolved >= 70,
        "Too few combat/animation events resolved: {}",
        audio.resolved
    );
    println!(
        "Gameplay audio: {} sound requests resolved; {} measured playback intervals passed",
        audio.resolved,
        report.len()
    );
    ensure!(
        audio.steps == 2 && audio.jumps == 1 && audio.landings == 1,
        "Movement sound events did not fire"
    );
    ensure!(
        audio.monitor.count.load(Ordering::Relaxed) > 88200
            && audio.monitor.peak.load(Ordering::Relaxed) > 0,
        "No audible samples consumed by output device"
    );
    Ok(())
}
