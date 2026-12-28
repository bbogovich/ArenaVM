//! Alice's two movies, the opening and the ending: how they play, and their check.
use crate::{assets::Assets, audio::Audio, input::Input, movie::Video, preferences::Preferences};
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
    let mut video = Video::new(assets.read(&format!("video/{name}.roq"))?)?;
    video.next()?;
    let texture = Texture2D::from_rgba8(video.width, video.height, video.pixels());
    texture.set_filter(FilterMode::Linear);
    audio.update(0., Vec3::ZERO, 0., true, true);
    let soundtrack = audio.movie_sound(assets, &format!("video/{name}.mp3"))?;
    let mut elapsed = 0_f64;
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
            if let Some(s) = &soundtrack {
                s.stop();
            }
            return Ok(false);
        }
        if focused && (input.ui(KeyCode::P) || input.pad_pressed("Start")) {
            paused = !paused;
        }
        let active = focused && !paused;
        if let Some(s) = &soundtrack {
            if active {
                s.play();
            } else {
                s.pause();
            }
        }
        let dt = get_frame_time().clamp(0., 0.1);
        if skip.update(
            Some("story-movie"),
            active,
            input.key(preferences, KeyCode::Enter, false) || input.pad_held("A"),
            dt,
        ) {
            break;
        }
        if active {
            elapsed += dt as f64;
            if let Some(s) = soundtrack.as_ref().filter(|s| !s.empty()) {
                elapsed = s.get_pos().as_secs_f64();
            }
            let wanted = (elapsed * video.fps as f64) as usize + 1;
            if wanted > video.frames {
                break;
            }
            let before = video.decoded;
            while video.decoded < wanted {
                video.next()?;
            }
            if video.decoded != before {
                texture.update_from_bytes(video.width as u32, video.height as u32, video.pixels());
            }
        }
        clear_background(BLACK);
        gl_use_default_material();
        set_default_camera();
        let scale =
            (screen_width() / video.width as f32).min(screen_height() / video.height as f32);
        let size = vec2(video.width as f32, video.height as f32) * scale;
        draw_texture_ex(
            &texture,
            (screen_width() - size.x) * 0.5,
            (screen_height() - size.y) * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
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
    if let Some(s) = &soundtrack {
        s.stop();
    }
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
