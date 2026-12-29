//! The sixteen prefix codes for a number of four bits, and the order of the numbers under each,
//! which every plane of every picture gives anew.
use super::bits::Bits;
use anyhow::Result;
use std::sync::OnceLock;

/// How long the code of each place in the sixteen codes is; the codes follow from the lengths
/// (see `lookup`).
const LENGTHS: [[u8; 16]; 16] = [
    [4; 16],
    [1, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5],
    [2, 2, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5],
    [2, 3, 3, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5],
    [3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5],
    [3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5],
    [2, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5],
    [1, 3, 3, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
    [1, 2, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
    [1, 3, 4, 4, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6],
    [2, 2, 3, 4, 4, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6],
    [1, 4, 4, 4, 4, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6],
    [2, 2, 2, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6],
    [1, 3, 3, 3, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 7, 7],
    [1, 3, 3, 3, 5, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7],
    [2, 2, 3, 3, 3, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7],
];
/// The longest code.
const LONGEST: u32 = 7;

/// For each code and each seven bits to come: the place, and how many of the bits it took.
type Lookup = [[(u8, u8); 1 << LONGEST]; 16];

fn lookup() -> &'static Lookup {
    static TABLE: OnceLock<Box<Lookup>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([[(0, 0); 1 << LONGEST]; 16]);
        for (which, (lengths, entries)) in LENGTHS.iter().zip(table.iter_mut()).enumerate() {
            // Codes count up in order of length, written from their highest bit; but in the first
            // two each place takes the lowest value still free.
            let mut code = 0_u32;
            let mut before = lengths[0] as u32;
            for (place, &length) in lengths.iter().enumerate() {
                let length = length as u32;
                code <<= length - before;
                before = length;
                let first = match which {
                    0 | 1 => entries.iter().position(|&(_, taken)| taken == 0).unwrap_or(0) as u32,
                    _ => code.reverse_bits() >> (32 - length),
                };
                for rest in 0..1_u32 << (LONGEST - length) {
                    entries[(first | rest << length) as usize] = (place as u8, length as u8);
                }
                code += 1;
            }
        }
        table
    })
}

/// One of the codes with its numbers put in the order a picture gives.
#[derive(Clone, Copy, Default)]
pub struct Tree {
    code: usize,
    numbers: [u8; 16],
}

impl Tree {
    pub fn read(bits: &mut Bits) -> Result<Self> {
        let code = bits.take(4)? as usize;
        let mut numbers: [u8; 16] = std::array::from_fn(|n| n as u8);
        if code == 0 {
            return Ok(Self { code, numbers });
        }
        if bits.flag()? {
            // The first few by name, then the others as they come.
            let named = bits.take(3)? as usize + 1;
            let mut used = [false; 16];
            for number in &mut numbers[..named] {
                *number = bits.take(4)? as u8;
                used[*number as usize] = true;
            }
            let others = (0..16_u8).filter(|&n| !used[n as usize]);
            for (number, other) in numbers[named..].iter_mut().zip(others) {
                *number = other;
            }
        } else {
            // Merged from pairs, fours and eights, a bit telling which of the two comes next.
            let depth = bits.take(2)?;
            for level in 0..=depth {
                let half = 1 << level;
                let from = numbers;
                for (to, from) in numbers.chunks_mut(2 * half).zip(from.chunks(2 * half)) {
                    merge(bits, from.split_at(half), to)?;
                }
            }
        }
        Ok(Self { code, numbers })
    }

    #[inline]
    pub fn next(&self, bits: &mut Bits) -> Result<u8> {
        let (place, length) = lookup()[self.code][bits.peek(LONGEST) as usize];
        bits.take(length as u32)?;
        Ok(self.numbers[place as usize])
    }
}

fn merge(bits: &mut Bits, (mut a, mut b): (&[u8], &[u8]), to: &mut [u8]) -> Result<()> {
    for number in to {
        let second = match (a.is_empty(), b.is_empty()) {
            (false, false) => bits.flag()?,
            (empty, _) => empty,
        };
        let from = if second { &mut b } else { &mut a };
        *number = from[0];
        *from = &from[1..];
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_is_whole() {
        for entries in lookup() {
            assert!(entries.iter().all(|&(_, length)| length > 0));
        }
        for lengths in LENGTHS {
            assert_eq!(lengths.iter().map(|l| 128 >> l).sum::<u32>(), 128);
        }
    }

    #[test]
    fn the_first_two_codes_count_in_plain_order() {
        let of = |code: usize, bits: usize| lookup()[code][bits];
        assert!((0..16).all(|n| of(0, n) == (n as u8, 4)));
        assert_eq!([0, 1, 17, 3, 5, 15, 19, 31].map(|bits| of(1, bits).0), [0, 1, 1, 2, 3, 8, 9, 15]);
        // The others from their highest bit.
        assert_eq!([0, 2, 1, 9, 5, 21].map(|bits| of(2, bits).0), [0, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn a_tree_names_its_numbers_or_merges_them() {
        // Code 0: four plain bits.
        let mut bits = Bits::new(&[0b1010_0000, 0, 0, 0]);
        let tree = Tree::read(&mut bits).unwrap();
        assert_eq!(tree.next(&mut bits).unwrap(), 10);
        // Code 1, by name, one number: 9. Its code is one bit, 0.
        let mut bits = Bits::new(&[0b0001_0001, 0b1001, 0, 0]);
        let tree = Tree::read(&mut bits).unwrap();
        assert_eq!(tree.numbers[..4], [9, 0, 1, 2]);
        assert_eq!(tree.next(&mut bits).unwrap(), 9);
        // Code 1, merged in pairs, the first pair turned round.
        let mut bits = Bits::new(&[0b1000_0001, 0, 0, 0]);
        let tree = Tree::read(&mut bits).unwrap();
        assert_eq!(tree.numbers[..4], [1, 0, 2, 3]);
    }
}
