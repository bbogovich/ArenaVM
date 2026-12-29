//! TC-15 (R-EF-004.C22): a film is decoded whole, and one that is damaged is refused.
use super::{made, Film};

#[test]
fn a_film_is_decoded_to_its_last_bit() {
    let mut film = Film::new(made::film(7)).unwrap();
    assert_eq!((film.width, film.height, film.fps, film.frames), (16, 16, 15., 7));
    while film.next().unwrap() {
        assert_eq!(film.unread, [0, 0], "picture {}", film.decoded);
        assert!(film.pixels().iter().all(|&value| value == 255), "picture {}", film.decoded);
    }
    assert_eq!(film.decoded, 7);
    // Seven pictures' time of both sides, all at one height.
    let sound = film.sound(0).unwrap();
    assert_eq!(sound.len(), 7 * 2940 * 2);
    assert!(sound.iter().all(|value| (31..=32).contains(value)));
}

/// Everything a player of films asks of one.
fn watch(data: Vec<u8>) {
    let Ok(mut film) = Film::new(data) else { return };
    for track in 0..=film.tracks.len() {
        if let Ok(sound) = film.sound(track) {
            assert!(sound.len() <= 4 * 48000 * super::LONGEST);
        }
    }
    while let Ok(true) = film.next() {}
}

#[test]
fn a_film_cut_anywhere_is_no_harm() {
    let whole = made::film(4);
    for end in 0..whole.len() {
        assert!(Film::new(whole[..end].to_vec()).is_err(), "{end}");
        // Cut, though its table says it is not.
        let mut film = whole[..end].to_vec();
        film.resize(whole.len(), 0);
        watch(film);
    }
}

#[test]
fn a_damaged_film_is_no_harm() {
    let whole = made::film(4);
    let mut seed = 1_u64;
    let mut random = move |below: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 16) as usize % below
    };
    for turn in 0..3000 {
        let mut film = whole.clone();
        // Half of the time the header is left whole, so that more is read.
        let first = if turn % 2 == 0 { 0 } else { 76 };
        for _ in 0..1 + random(12) {
            film[first + random(whole.len() - first)] = random(256) as u8;
        }
        watch(film);
    }
}

#[test]
fn a_film_cannot_ask_for_too_much() {
    for (word, value) in [(2, 0), (2, u32::MAX), (5, 0), (5, 4096), (6, u32::MAX), (7, 0), (8, 0), (8, u32::MAX), (10, u32::MAX)] {
        let mut film = made::film(4);
        film[4 * word..4 * word + 4].copy_from_slice(&u32::to_le_bytes(value));
        assert!(Film::new(film).is_err(), "{word} {value}");
    }
}
