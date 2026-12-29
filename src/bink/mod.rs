//! Bink films (`BIKi`), as Elite Force has them: the file's frames, their pictures and their sound.
//!
//! Written from descriptions of the format and from static reading of the decoder that comes with
//! the game; the implementation page names the source of each table and rule. A film is not
//! trusted: whatever is wrong in it is an error, and what it can ask for is bounded.
mod audio;
mod bits;
mod transform;
mod trees;
mod video;

use anyhow::{ensure, Context, Result};

/// A track of sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub rate: u32,
    pub channels: u16,
    /// Made with the cosine transform, which none of the game's films uses.
    cosine: bool,
}

pub struct Film {
    data: Vec<u8>,
    pub width: usize,
    pub height: usize,
    pub fps: f32,
    pub frames: usize,
    pub decoded: usize,
    pub tracks: Vec<Track>,
    /// Where each frame begins, and the last one ends.
    places: Vec<usize>,
    picture: video::Picture,
    pixels: Vec<u8>,
    /// Bytes that the last picture left unread, of its brightness and of its colours.
    pub unread: [usize; 2],
}

/// No film's side is longer.
const LARGEST: usize = 2048;
/// Nor does one last longer, in seconds: its sound is held in memory whole.
const LONGEST: usize = 1200;

fn word(data: &[u8], at: usize) -> Result<u32> {
    let bytes = data.get(at..).and_then(|rest| rest.first_chunk()).context("the film is cut off")?;
    Ok(u32::from_le_bytes(*bytes))
}

impl Film {
    pub fn new(data: Vec<u8>) -> Result<Self> {
        ensure!(data.starts_with(b"BIKi"), "not a Bink film of the known version");
        let field = |n: usize| word(&data, 4 * n).map(|value| value as usize);
        let (frames, width, height) = (field(2)?, field(5)?, field(6)?);
        let (rate, per) = (field(7)?, field(8)?);
        let (flags, tracks) = (field(9)?, field(10)?);
        let sides = 1..=LARGEST;
        ensure!(sides.contains(&width) && sides.contains(&height), "a film of {width}x{height}");
        ensure!(per > 0 && (per..=100 * per).contains(&rate), "a film of {rate}/{per} pictures a second");
        ensure!(flags & 0x12_0000 == 0, "a film with transparency or without colours");
        ensure!(tracks <= 16, "a film of {tracks} sound tracks");
        let table = 44 + 12 * tracks;
        ensure!(frames > 0 && frames < data.len() / 4, "a film of {frames} pictures");
        ensure!(frames as u64 * per as u64 <= LONGEST as u64 * rate as u64, "a film of {frames} pictures");
        let tracks = (0..tracks)
            .map(|n| {
                let value = word(&data, 44 + 4 * (tracks + n))?;
                let channels = if value >> 29 & 1 == 1 { 2 } else { 1 };
                Ok(Track { rate: value & 0xffff, channels, cosine: value >> 28 & 1 == 1 })
            })
            .collect::<Result<_>>()?;
        let places = (0..=frames)
            .map(|n| Ok(word(&data, table + 4 * n)? as usize & !1))
            .collect::<Result<Vec<_>>>()?;
        ensure!(places[0] >= table + 4 * (frames + 1), "a film's pictures begin in its header");
        ensure!(places.is_sorted() && places[frames] <= data.len(), "the film is cut off");
        Ok(Self {
            width,
            height,
            fps: rate as f32 / per as f32,
            frames,
            decoded: 0,
            tracks,
            places,
            picture: video::Picture::new(width, height),
            pixels: vec![255; width * height * 4],
            unread: [0; 2],
            data,
        })
    }

    /// Four bytes a pixel: red, green, blue and 255.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// A frame's packets of sound, one for each track, and its picture's.
    fn frame(&self, n: usize) -> Result<(Vec<&[u8]>, &[u8])> {
        let mut rest = &self.data[self.places[n]..self.places[n + 1]];
        let mut sounds = Vec::with_capacity(self.tracks.len());
        for _ in &self.tracks {
            let length = word(rest, 0)? as usize;
            let packet = rest.get(4..4 + length).context("a film's sound is cut off")?;
            sounds.push(packet);
            rest = &rest[4 + length..];
        }
        Ok((sounds, rest))
    }

    /// Draws the next picture; false when there is none.
    pub fn next(&mut self) -> Result<bool> {
        if self.decoded == self.frames {
            return Ok(false);
        }
        let (from, to) = (self.places[self.decoded], self.places[self.decoded + 1]);
        let packet = self.frame(self.decoded)?.1.len();
        self.unread = self
            .picture
            .draw(&self.data[to - packet..to])
            .with_context(|| format!("picture {} at {from}", self.decoded))?;
        self.decoded += 1;
        self.colour();
        Ok(true)
    }

    /// The planes as red, green and blue.
    fn colour(&mut self) {
        let [bright, first, second] = &self.picture.now;
        for (y, row) in self.pixels.chunks_exact_mut(4 * self.width).enumerate() {
            let bright = &bright.pixels[y * bright.width..];
            let half = y / 2 * first.width;
            let (blue, red) = (&first.pixels[half..], &second.pixels[half..]);
            for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
                pixel[..3].copy_from_slice(&rgb(bright[x], blue[x / 2], red[x / 2]));
            }
        }
    }

    /// All of a track's sound, the sides by turns, no longer than the pictures last.
    pub fn sound(&self, track: usize) -> Result<Vec<i16>> {
        let track_kind = self.tracks.get(track).context("the film has no such sound track")?;
        audio::supported(track_kind.rate, track_kind.channels, track_kind.cosine)?;
        let each = track_kind.rate as f64 * self.frames as f64 / self.fps as f64;
        let most = each.ceil() as usize * track_kind.channels as usize;
        let mut decoder = audio::Sound::new(track_kind.rate, track_kind.channels);
        let mut out = Vec::new();
        for n in 0..self.frames {
            let packet = self.frame(n)?.0[track];
            if packet.len() > 4 && out.len() < most {
                decoder.read(&packet[4..], &mut out).with_context(|| format!("sound {n}"))?;
            }
        }
        out.truncate(most);
        Ok(out)
    }
}

/// Television's brightness (16 to 235) and two colour differences to red, green and blue.
fn rgb(bright: u8, blue: u8, red: u8) -> [u8; 3] {
    let bright = 298 * (bright as i32 - 16) + 128;
    let (blue, red) = (blue as i32 - 128, red as i32 - 128);
    [bright + 409 * red, bright - 100 * blue - 208 * red, bright + 516 * blue]
        .map(|value| (value >> 8).clamp(0, 255) as u8)
}

#[cfg(test)]
pub mod made;
#[cfg(test)]
mod tests;
