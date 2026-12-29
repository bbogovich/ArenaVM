//! Alice's two movies, the opening and the ending: how they play, and their check.
use crate::{assets::Assets, audio::Audio, cinema::{Pictures, Showing}, input::Input, movie::Video, preferences::Preferences};
use super::ui::Ui;
use anyhow::{ensure, Result};
use macroquad::prelude::*;

/// Returns false when the window was closed; true when watched or deliberately skipped.
pub async fn play(
    assets: &mut Assets,
    audio: &mut Audio,
    ui: &Ui,
    input: &mut Input,
    preferences: &Preferences,
    name: &str,
) -> Result<bool> {
    ensure!(matches!(name, "opening" | "ending"), "Unknown story movie");
    let pictures = Pictures::open(assets.read(&format!("video/{name}.roq"))?)?;
    audio.update(0., Vec3::ZERO, 0., true, true);
    let soundtrack = audio.movie_sound(assets, &format!("video/{name}.mp3"))?;
    let mut film = Showing::new(pictures, soundtrack)?;
    let mut paused = false;
    let mut skip = super::cinematic::Skip::default();
    input.suppress();
    // Clear the menu confirmation press before arming the movie's skip control.
    next_frame().await;
    loop {
        let focused = crate::look::window_focused();
        input.update(preferences, focused);
        if !focused {
            paused = true;
        }
        if is_quit_requested() {
            return Ok(false);
        }
        if focused && (input.ui(KeyCode::P) || input.pad_pressed("Start")) {
            paused = !paused;
        }
        let active = focused && !paused;
        let dt = get_frame_time().clamp(0., 0.1);
        if skip.update(
            Some("story-movie"),
            active,
            input.key(preferences, KeyCode::Enter, false) || input.pad_held("A"),
            dt,
        ) {
            break;
        }
        if !film.go_on(active, dt)? {
            break;
        }
        film.draw(1.);
        skip.draw(ui, if input.using_pad { "A" } else { "Enter" });
        if !active {
            ui.paused(if input.using_pad {
                "Start to resume film"
            } else {
                "P to resume film"
            });
        }
        next_frame().await;
    }
    drop(film);
    input.suppress();
    next_frame().await;
    Ok(true)
}

pub fn check(assets: &mut Assets) -> Result<()> {
    use rodio::Source;
    for name in ["opening", "ending"] {
        let mut video = Video::new(assets.read(&format!("video/{name}.roq"))?)?;
        while video.next()? {
            if [1, 301, 901].contains(&video.decoded) {
                image::save_buffer(
                    format!("private/movie-{name}-{}.png", video.decoded),
                    video.pixels(),
                    video.width as u32,
                    video.height as u32,
                    image::ColorType::Rgba8,
                )?;
            }
        }
        ensure!(video.decoded == video.frames, "Incomplete movie decode");
        let sound = rodio::Decoder::new(std::io::Cursor::new(
            assets.read(&format!("video/{name}.mp3"))?,
        ))?;
        let rate = sound.sample_rate();
        let channels = sound.channels();
        let samples = sound.count();
        let duration = samples as f32 / rate as f32 / channels as f32;
        ensure!(
            (duration - video.frames as f32 / video.fps as f32).abs() < 10.,
            "Movie audio/video length mismatch: audio {duration}, video {}",
            video.frames as f32 / video.fps as f32
        );
        println!(
            "PASS {name}: {} frames, {}x{}, {}fps; original soundtrack decoded ({duration:.2}s including padding)",
            video.frames, video.width, video.height, video.fps
        );
    }
    Ok(())
}
