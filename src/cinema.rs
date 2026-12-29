//! A film on the screen, whatever its format and whichever game's: its pictures kept in step with
//! its sound. Who plays it says when it may be skipped, held or faded.
use crate::{bink::Film, movie::Video};
use anyhow::Result;
use macroquad::prelude::*;
use rodio::{buffer::SamplesBuffer, Sink};

/// A film's file, as its first bytes tell its format.
pub enum Pictures {
    Roq(Box<Video>),
    Bink(Box<Film>),
}

impl Pictures {
    pub fn open(data: Vec<u8>) -> Result<Self> {
        Ok(if data.starts_with(b"BIK") {
            Self::Bink(Box::new(Film::new(data)?))
        } else {
            Self::Roq(Box::new(Video::new(data)?))
        })
    }
    /// The sound in the film's own file, of its first track.
    pub fn sound(&self) -> Result<Option<SamplesBuffer<i16>>> {
        let Self::Bink(film) = self else { return Ok(None) };
        let Some(track) = film.tracks.first() else { return Ok(None) };
        Ok(Some(SamplesBuffer::new(track.channels, track.rate, film.sound(0)?)))
    }
    fn size(&self) -> (u16, u16) {
        match self {
            Self::Roq(film) => (film.width, film.height),
            Self::Bink(film) => (film.width as u16, film.height as u16),
        }
    }
    fn rate(&self) -> f64 {
        match self {
            Self::Roq(film) => film.fps as f64,
            Self::Bink(film) => film.fps as f64,
        }
    }
    fn count(&self) -> usize {
        match self {
            Self::Roq(film) => film.frames,
            Self::Bink(film) => film.frames,
        }
    }
    fn decoded(&self) -> usize {
        match self {
            Self::Roq(film) => film.decoded,
            Self::Bink(film) => film.decoded,
        }
    }
    fn next(&mut self) -> Result<bool> {
        match self {
            Self::Roq(film) => film.next(),
            Self::Bink(film) => film.next(),
        }
    }
    fn pixels(&self) -> &[u8] {
        match self {
            Self::Roq(film) => film.pixels(),
            Self::Bink(film) => film.pixels(),
        }
    }
    /// Goes on to the picture for that time in seconds; false when the film is over by then.
    fn seek(&mut self, seconds: f64) -> Result<bool> {
        let wanted = (seconds * self.rate()) as usize + 1;
        if wanted > self.count() {
            return Ok(false);
        }
        while self.decoded() < wanted && self.next()? {}
        Ok(true)
    }
}

/// A film being shown. Its sound stops when this is dropped.
pub struct Showing {
    pictures: Pictures,
    texture: Texture2D,
    sound: Option<Sink>,
    elapsed: f64,
}

impl Showing {
    /// At its first picture, its sound not begun.
    pub fn new(mut pictures: Pictures, sound: Option<Sink>) -> Result<Self> {
        pictures.next()?;
        let (width, height) = pictures.size();
        let texture = Texture2D::from_rgba8(width, height, pictures.pixels());
        texture.set_filter(FilterMode::Linear);
        Ok(Self { pictures, texture, sound, elapsed: 0. })
    }

    /// Plays for so many seconds more, or is held; false when the film is over.
    pub fn go_on(&mut self, playing: bool, dt: f32) -> Result<bool> {
        if !playing {
            if let Some(sound) = &self.sound {
                sound.pause();
            }
            return Ok(true);
        }
        self.elapsed += dt as f64;
        if let Some(sound) = &self.sound {
            sound.play();
            if !sound.empty() {
                self.elapsed = sound.get_pos().as_secs_f64();
            }
        }
        let before = self.pictures.decoded();
        let more = self.pictures.seek(self.elapsed)?;
        if self.pictures.decoded() != before {
            let (width, height) = self.pictures.size();
            self.texture.update_from_bytes(width as u32, height as u32, self.pictures.pixels());
        }
        Ok(more)
    }

    /// The picture as large as the window takes it, on black, as bright as `light` (0 to 1) says.
    pub fn draw(&self, light: f32) {
        clear_background(BLACK);
        gl_use_default_material();
        set_default_camera();
        let picture = vec2(self.texture.width(), self.texture.height());
        let size = picture * (screen_width() / picture.x).min(screen_height() / picture.y);
        let corner = (vec2(screen_width(), screen_height()) - size) * 0.5;
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(&self.texture, corner.x, corner.y, Color::new(light, light, light, 1.), params);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bink::made;
    use rodio::Source;

    /// TC-14 (R-EF-004.C21): the picture is the one for the time, and the last one is the end.
    #[test]
    fn pictures_go_by_the_time() {
        let mut film = Pictures::open(made::film(30)).unwrap();
        let sound = film.sound().unwrap().unwrap();
        assert_eq!((sound.channels(), sound.sample_rate()), (2, 44100));
        assert!((sound.total_duration().unwrap().as_secs_f64() - 2.).abs() < 1e-4);
        for (seconds, picture) in [(0., 1), (0.05, 1), (0.07, 2), (1., 16), (0.5, 16), (1.99, 30)] {
            assert!(film.seek(seconds).unwrap());
            assert_eq!(film.decoded(), picture, "{seconds}");
        }
        assert!(!film.seek(2.01).unwrap());
    }

    /// TC-14: what is no film is an error, not a stop.
    #[test]
    fn what_is_no_film_is_refused() {
        for data in [&b""[..], b"BIK", b"BIKi", b"RIFF and more that is no film at all"] {
            assert!(Pictures::open(data.to_vec()).is_err());
        }
    }
}
