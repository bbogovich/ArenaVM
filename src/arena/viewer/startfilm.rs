//! The film a game shows as it starts, before its menu or list of maps.
use super::checks::Presses;
use super::films::Viewing;
use super::report::capture_every;
use crate::arena::Args;
use crate::assets::Assets;
use crate::audio::Audio;
use anyhow::Result;
use macroquad::prelude::next_frame;

/// Show the game's start film, if it has one and this start wants it; one that can't be shown is
/// passed over. The frames of a counted run that it took, or `None` when the run ended in it.
pub(super) async fn show(assets: &mut Assets, audio: &mut Audio, hooks: &mut Presses, args: &Args, loaded: bool) -> Result<Option<u64>> {
    let Some(path) = crate::games::active().rules.start_film else { return Ok(Some(0)) };
    // `ARENAVM_FILMS=1` shows it in a counted run or one sent to a map, for checks.
    let asked = std::env::var_os("ARENAVM_FILMS").is_some_and(|v| v == "1");
    if !wanted(asked, args.frames, args.map.is_some(), loaded) {
        return Ok(Some(0));
    }
    println!("Film {path}");
    let mut viewing = match Viewing::open(assets, audio, path, [false; 2]) {
        Ok(viewing) => viewing,
        Err(error) => {
            println!("Film {path} can't be shown: {error:#}");
            return Ok(Some(0));
        }
    };
    let every = std::env::var("ARENAVM_CAPTURE_EVERY").ok().and_then(|s| s.trim().parse::<usize>().ok()).filter(|n| *n > 0);
    let prefs = Default::default();
    let mut input = crate::input::Input::default();
    input.suppress();
    let mut drawn = 0;
    loop {
        match viewing.next(&mut input, &prefs, hooks).await {
            Ok(true) => {}
            Ok(false) => break,
            Err(error) => {
                println!("Film {path} can't be shown: {error:#}");
                break;
            }
        }
        drawn += 1;
        capture_every(every, args.capture.as_deref(), drawn)?;
        if args.frames.is_some_and(|limit| drawn >= limit) {
            if let Some(capture) = &args.capture {
                crate::render::save_capture(capture)?;
            }
            return Ok(None);
        }
    }
    // The key that skipped it is not the menu's.
    next_frame().await;
    Ok(Some(drawn))
}

/// A player's start shows it. One sent straight to a map or a saved game doesn't, nor does a
/// counted run, unless films are asked for.
fn wanted(asked: bool, frames: Option<u64>, map: bool, loaded: bool) -> bool {
    asked || (frames.is_none() && !map && !loaded)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TC-16 (R-EF-004.C25): at a player's start only, or when asked for.
    #[test]
    fn the_start_film_shows_at_a_players_start_or_when_asked() {
        assert!(wanted(false, None, false, false));
        assert!(!wanted(false, Some(60), false, false));
        assert!(!wanted(false, None, true, false));
        assert!(!wanted(false, None, false, true));
        assert!(wanted(true, Some(60), true, true));
    }
}
