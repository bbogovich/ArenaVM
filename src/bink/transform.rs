//! From the numbers of a block of eight by eight to its pixels: the order the numbers come in, what
//! each is multiplied by, and the inverse cosine transform in whole numbers.
//!
//! All of it is in fixed point, and every picture builds on the one before, so each rounding is as
//! the original's: a difference of one would add up over a film.
use std::sync::OnceLock;

/// Where in the block each number goes.
pub const ORDER: [u8; 64] = [
    0, 1, 8, 9, 2, 3, 10, 11, 4, 5, 12, 13, 6, 7, 14, 15, 20, 21, 28, 29, 22, 23, 30, 31, 16, 17,
    24, 25, 32, 33, 40, 41, 34, 35, 42, 43, 48, 49, 56, 57, 50, 51, 58, 59, 18, 19, 26, 27, 36, 37,
    44, 45, 38, 39, 46, 47, 52, 53, 60, 61, 54, 55, 62, 63,
];

/// How coarse each number is, in sixteenths: of a block that stands alone, and of one that
/// corrects a block moved from the picture before.
const ALONE: [u8; 64] = [
    16, 16, 16, 19, 16, 19, 22, 22, 22, 22, 26, 24, 26, 22, 22, 27, 27, 27, 26, 26, 26, 29, 29, 29,
    27, 27, 27, 26, 34, 34, 34, 29, 29, 29, 27, 27, 37, 34, 34, 32, 32, 29, 29, 38, 37, 35, 35, 34,
    35, 40, 40, 40, 38, 38, 48, 48, 46, 46, 58, 56, 56, 69, 69, 83,
];
const CORRECTING: [u8; 64] = [
    16, 17, 17, 18, 18, 18, 19, 19, 19, 19, 20, 20, 20, 20, 20, 21, 21, 21, 21, 21, 21, 22, 22, 22,
    22, 22, 22, 22, 23, 23, 23, 23, 23, 23, 23, 23, 24, 24, 24, 25, 24, 24, 24, 25, 26, 26, 26, 26,
    25, 27, 27, 27, 27, 27, 28, 28, 28, 28, 30, 30, 30, 31, 31, 33,
];
/// The sixteen steps of coarseness, as fractions.
const STEPS: [(u8, u8); 16] = [
    (1, 1), (4, 3), (5, 3), (2, 1), (8, 3), (7, 2), (4, 1), (5, 1),
    (6, 1), (8, 1), (12, 1), (17, 1), (22, 1), (28, 1), (34, 1), (44, 1),
];
/// The original's tables were made with a little less exact arithmetic than this one's: nearly all
/// its numbers come out with this factor, and these few (step, place, difference) are one off.
const LEAN: f64 = 1.000000044;
const ALONE_OFF: [(usize, usize, i32); 14] = [
    (14, 5, -1), (15, 10, -1), (8, 16, -1), (7, 17, -1), (15, 17, -1), (2, 21, -1), (11, 24, 1),
    (15, 33, -1), (8, 34, -1), (11, 35, 1), (2, 42, -1), (15, 44, 1), (6, 53, 1), (15, 62, -1),
];
const CORRECTING_OFF: [(usize, usize, i32); 6] =
    [(14, 12, -1), (13, 19, -1), (14, 19, 1), (1, 27, 1), (15, 27, 1), (12, 47, -1)];

/// What the numbers of a block are multiplied by, at each of the sixteen steps.
pub struct Scales {
    pub alone: [[i32; 64]; 16],
    pub correcting: [[i32; 64]; 16],
}

pub fn scales() -> &'static Scales {
    static TABLE: OnceLock<Box<Scales>> = OnceLock::new();
    TABLE.get_or_init(|| {
        Box::new(Scales {
            alone: scaled(&ALONE, &ALONE_OFF),
            correcting: scaled(&CORRECTING, &CORRECTING_OFF),
        })
    })
}

fn scaled(coarse: &[u8; 64], off: &[(usize, usize, i32)]) -> [[i32; 64]; 16] {
    let wave = |n: usize| match n {
        0 => 1.,
        n => std::f64::consts::SQRT_2 * (n as f64 * std::f64::consts::PI / 16.).cos(),
    };
    let mut table: [[i32; 64]; 16] = std::array::from_fn(|step| {
        let (over, under) = STEPS[step];
        std::array::from_fn(|at| {
            let exact = 4096. * coarse[at] as f64 * wave(at / 8) * wave(at % 8) * over as f64
                / under as f64;
            (exact * LEAN + 0.5).floor() as i32
        })
    });
    for &(step, at, by) in off {
        table[step][at] += by;
    }
    table
}

/// Eight numbers to eight, in steps of so many places.
#[inline(always)]
fn eight(x: [i32; 8]) -> [i32; 8] {
    let (p0, p1) = (x[0] + x[4], x[0] - x[4]);
    let p2 = x[2] + x[6];
    let p3 = (2896_i32.wrapping_mul(x[2] - x[6]) >> 11) - p2;
    let (e0, e3) = (p0 + p2, p0 - p2);
    let (e1, e2) = (p1 + p3, p1 - p3);
    let (s35, d53) = (x[5] + x[3], x[5] - x[3]);
    let (s17, d17) = (x[1] + x[7], x[1] - x[7]);
    let o7 = s17 + s35;
    let z5 = 3784_i32.wrapping_mul(d17 + d53) >> 11;
    let o6 = ((-5352_i32).wrapping_mul(d53) >> 11) - o7 + z5;
    let o5 = (2896_i32.wrapping_mul(s17 - s35) >> 11) - o6;
    let o4 = (2217_i32.wrapping_mul(d17) >> 11) - z5 + o5;
    [e0 + o7, e1 + o6, e2 + o5, e3 - o4, e3 + o4, e2 - o5, e1 - o6, e0 - o7]
}

/// The block's pixels, or what is to be added to them.
pub fn inverse(numbers: &[i16; 64], scale: &[i32; 64]) -> [u8; 64] {
    let mut half = [0_i32; 64];
    for column in 0..8 {
        let x: [i32; 8] = std::array::from_fn(|row| {
            let at = row * 8 + column;
            (numbers[at] as i32).wrapping_mul(scale[at]) >> 11
        });
        let out = if (1..8).all(|row| numbers[row * 8 + column] == 0) { [x[0]; 8] } else { eight(x) };
        for (row, value) in out.into_iter().enumerate() {
            half[row * 8 + column] = value;
        }
    }
    let mut pixels = [0; 64];
    for (row, to) in half.chunks_exact(8).zip(pixels.chunks_exact_mut(8)) {
        for (to, value) in to.iter_mut().zip(eight(row.try_into().unwrap())) {
            *to = ((value + 0x7f) >> 8) as u8;
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_of_one_number_is_flat() {
        let mut numbers = [0; 64];
        numbers[0] = 100;
        // One is 65536 >> 11 = 32 before the last division by 256, an eighth of a pixel's step;
        // and that division rounds a half down.
        assert_eq!(inverse(&numbers, &scales().alone[0]), [12; 64]);
        numbers[0] = 101;
        assert_eq!(inverse(&numbers, &scales().alone[0]), [13; 64]);
    }

    #[test]
    fn the_order_has_every_place_once() {
        let mut order = ORDER;
        order.sort();
        assert!(order.iter().enumerate().all(|(n, &at)| n == at as usize));
    }

    #[test]
    fn even_the_wildest_numbers_do_not_overflow() {
        for wild in [i16::MIN, i16::MAX] {
            for scale in scales().alone.iter().chain(&scales().correcting) {
                inverse(&[wild; 64], scale);
                inverse(&std::array::from_fn(|n| if n % 3 == 0 { wild } else { !wild }), scale);
            }
        }
    }
}
