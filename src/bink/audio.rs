//! The sound of a Bink film: blocks of a few thousand samples, each given as the waves it is made
//! of and laid a little over the end of the one before.
use super::bits::Bits;
use anyhow::{ensure, Result};
use std::f64::consts::PI;

/// Where hearing's bands end, in hertz. One scale serves each band.
const BANDS: [u32; 25] = [
    0, 100, 200, 300, 400, 510, 630, 770, 920, 1080, 1270, 1480, 1720, 2000, 2320, 2700, 3150,
    3700, 4400, 5300, 6400, 7700, 9500, 12000, 15500,
];
/// How many eights of numbers share one size.
const GROUPS: [usize; 16] = [2, 3, 4, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16, 32, 64];
/// Each step of a band's scale, as a power of ten.
const SCALE_STEP: f64 = 0.066_399_998_962_879_18;

/// Decodes one track. The two sides of a stereo track are one row of samples, side by turns, and
/// are transformed as one.
pub struct Sound {
    /// Values in a block, of both sides together.
    size: usize,
    /// The pair of numbers each band begins at, and the last one's end.
    bands: Vec<usize>,
    /// The end of the last block, which the next one's beginning is blended with.
    tail: Vec<i16>,
    turns: Vec<(f32, f32)>,
}

impl Sound {
    pub fn new(rate: u32, channels: u16) -> Self {
        let each = match rate {
            44100.. => 2048,
            22050.. => 1024,
            _ => 512,
        };
        let size = each * channels as usize;
        let highest = (rate * channels as u32).div_ceil(2);
        let mut bands: Vec<usize> = BANDS
            .iter()
            .take_while(|&&band| band < highest)
            .map(|&band| (band as u64 * (size / 2) as u64 / highest as u64) as usize)
            .collect();
        bands.push(size / 2);
        let turns = (0..size / 2)
            .map(|n| (-2. * PI * n as f64 / size as f64).sin_cos())
            .map(|(sin, cos)| (cos as f32, sin as f32))
            .collect();
        Self { size, bands, tail: Vec::new(), turns }
    }

    /// Adds the sound of one packet; the bytes left over are the answer.
    pub fn read(&mut self, data: &[u8], out: &mut Vec<i16>) -> Result<usize> {
        let mut bits = Bits::new(data);
        while bits.left() >= 64 {
            self.block(&mut bits, out)?;
            bits.align();
        }
        Ok(bits.left() / 8)
    }

    fn block(&mut self, bits: &mut Bits, out: &mut Vec<i16>) -> Result<()> {
        let mut waves = vec![0_f32; self.size];
        for wave in &mut waves[..2] {
            *wave = float(bits)?;
        }
        let mut scales = [0_f32; BANDS.len()];
        let bands = self.bands.len() - 1;
        for scale in &mut scales[..bands] {
            *scale = 10_f64.powf(bits.take(8)? as f64 * SCALE_STEP) as f32;
        }
        let mut at = 2;
        while at < self.size {
            let groups = if bits.flag()? { GROUPS[bits.take(4)? as usize] } else { 1 };
            let end = (at + 8 * groups).min(self.size);
            let width = bits.take(4)?;
            if width > 0 {
                for wave in &mut waves[at..end] {
                    let value = bits.take(width)? as i32;
                    *wave = bits.signed(value)? as f32;
                }
            }
            at = end;
        }
        for (band, scale) in self.bands.windows(2).zip(scales) {
            for wave in &mut waves[(2 * band[0]).max(2)..(2 * band[1]).max(2)] {
                *wave *= scale;
            }
        }
        self.sum(&mut waves);
        let scale = 2. / (self.size as f32).sqrt();
        let mut block: Vec<i16> = waves.iter().map(|v| (v * scale).round_ties_even() as i16).collect();
        let over = self.size / 16;
        for (n, (new, &old)) in block.iter_mut().zip(&self.tail).enumerate() {
            let (n, over) = (n as i32, over as i32);
            *new = ((old as i32 * (over - n)).div_euclid(over) + (*new as i32 * n).div_euclid(over)) as i16;
        }
        self.tail = block.split_off(self.size - over);
        out.extend_from_slice(&block);
        Ok(())
    }

    /// Adds up the waves: number 0 is the constant, number 1 the fastest wave, both at half their
    /// strength, and each pair after them a cosine and a sine.
    fn sum(&self, waves: &mut [f32]) {
        let half = self.size / 2;
        let wave = |n: usize| match n {
            0 => (waves[0], 0.),
            n if n == half => (waves[1], 0.),
            n => (waves[2 * n], waves[2 * n + 1]),
        };
        // A row of plain numbers is had from a complex one of half its length.
        let mut row: Vec<(f32, f32)> = (0..half)
            .map(|n| {
                let ((a, b), (c, d)) = (wave(n), wave(half - n));
                let (cos, sin) = self.turns[n];
                let (even, odd) = ((a + c, b - d), (a - c, b + d));
                let odd = (odd.0 * cos - odd.1 * sin, odd.0 * sin + odd.1 * cos);
                ((even.0 - odd.1) / 2., (even.1 + odd.0) / 2.)
            })
            .collect();
        let shift = usize::BITS - half.trailing_zeros();
        for n in 0..half {
            let other = n.reverse_bits() >> shift;
            if other > n {
                row.swap(n, other);
            }
        }
        let mut length = 1;
        while length < half {
            let step = half / length;
            for part in row.chunks_exact_mut(2 * length) {
                let (low, high) = part.split_at_mut(length);
                for (n, (a, b)) in low.iter_mut().zip(high).enumerate() {
                    let (cos, sin) = self.turns[n * step];
                    let turned = (b.0 * cos - b.1 * sin, b.0 * sin + b.1 * cos);
                    *b = (a.0 - turned.0, a.1 - turned.1);
                    *a = (a.0 + turned.0, a.1 + turned.1);
                }
            }
            length *= 2;
        }
        for (pair, (a, b)) in waves.chunks_exact_mut(2).zip(row) {
            pair.copy_from_slice(&[a, b]);
        }
    }
}

/// A number of 29 bits: a power of two, 23 bits to multiply it by, and a sign.
fn float(bits: &mut Bits) -> Result<f32> {
    let power = bits.take(5)? as i32;
    let value = bits.take(23)? as f32 * 2_f32.powi(power - 23);
    Ok(if bits.flag()? { -value } else { value })
}

/// Whether this engine can play a track of that kind.
pub fn supported(rate: u32, channels: u16, other_transform: bool) -> Result<()> {
    ensure!((8000..=48000).contains(&rate), "a film's sound of {rate} samples a second");
    ensure!((1..=2).contains(&channels), "a film's sound of {channels} channels");
    ensure!(!other_transform, "a film's sound uses the cosine transform");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_add_up_as_their_formula_says() {
        let sound = Sound::new(11025, 1);
        let size = sound.size;
        let mut waves = vec![0.; size];
        for (n, value) in [(0, 6.), (1, 4.), (2, 3.), (3, -5.), (10, 1.5), (2 * 200 + 1, 7.)] {
            waves[n] = value;
        }
        let given = waves.clone();
        sound.sum(&mut waves);
        for k in 0..size {
            let turn = |j: usize| 2. * PI * (j * k % size) as f64 / size as f64;
            let mut exact = (given[0] as f64 + given[1] as f64 * (PI * k as f64).cos()) / 2.;
            for j in 1..size / 2 {
                exact += given[2 * j] as f64 * turn(j).cos() + given[2 * j + 1] as f64 * turn(j).sin();
            }
            assert!((waves[k] as f64 - exact).abs() < 1e-3, "{k}: {} {exact}", waves[k]);
        }
    }
}
