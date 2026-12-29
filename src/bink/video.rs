//! The pictures of a Bink film: three planes of blocks of eight by eight, each drawn anew or from
//! the picture before.
use super::bits::Bits;
use super::transform::{inverse, scales, ORDER};
use super::trees::Tree;
use anyhow::{bail, ensure, Result};

/// One plane of brightness or of colour, its sides whole blocks.
pub struct Plane {
    pub width: usize,
    height: usize,
    pub pixels: Vec<u8>,
}

impl Plane {
    fn new(width: usize, height: usize) -> Self {
        let (width, height) = (width.next_multiple_of(8), height.next_multiple_of(8));
        Self { width, height, pixels: vec![0; width * height] }
    }

    fn copy(&self) -> Self {
        Self { pixels: self.pixels.clone(), ..*self }
    }

    /// The block whose corner is there, if it lies inside.
    #[inline]
    fn block(&self, x: i32, y: i32) -> Result<[u8; 64]> {
        let inside = x >= 0 && y >= 0 && x + 8 <= self.width as i32 && y + 8 <= self.height as i32;
        ensure!(inside, "a film's block comes from outside its picture");
        let first = y as usize * self.width + x as usize;
        let mut block = [0; 64];
        for (row, to) in block.chunks_exact_mut(8).enumerate() {
            let at = first + row * self.width;
            to.copy_from_slice(&self.pixels[at..at + 8]);
        }
        Ok(block)
    }

    #[inline]
    fn draw(&mut self, x: usize, y: usize, block: &[u8; 64]) {
        for (row, from) in block.chunks_exact(8).enumerate() {
            let at = (y + row) * self.width + x;
            self.pixels[at..at + 8].copy_from_slice(from);
        }
    }

    /// The block drawn at twice its size.
    fn draw_double(&mut self, x: usize, y: usize, block: &[u8; 64]) {
        for (row, from) in block.chunks_exact(8).enumerate() {
            for line in [2 * row, 2 * row + 1] {
                let at = (y + line) * self.width + x;
                for (to, &pixel) in self.pixels[at..at + 16].chunks_exact_mut(2).zip(from) {
                    to.fill(pixel);
                }
            }
        }
    }
}

/// The sixteen ways a block of runs goes over its places, each as a string of the places' numbers.
const PATHS: [[u8; 64]; 16] = [
    [
        0, 8, 16, 24, 32, 40, 48, 56, 57, 49, 41, 33, 25, 17, 9, 1, 2, 10, 18, 26, 34, 42,
        50, 58, 59, 51, 43, 35, 27, 19, 11, 3, 4, 12, 20, 28, 36, 44, 52, 60, 61, 53, 45, 37,
        29, 21, 13, 5, 6, 14, 22, 30, 38, 46, 54, 62, 63, 55, 47, 39, 31, 23, 15, 7,
    ],
    [
        59, 58, 57, 56, 48, 49, 50, 51, 43, 42, 41, 40, 32, 33, 34, 35, 27, 26, 25, 24, 16, 17,
        18, 19, 11, 10, 9, 8, 0, 1, 2, 3, 4, 5, 6, 7, 15, 14, 13, 12, 20, 21, 22, 23,
        31, 30, 29, 28, 36, 37, 38, 39, 47, 46, 45, 44, 52, 53, 54, 55, 63, 62, 61, 60,
    ],
    [
        25, 17, 18, 26, 27, 19, 11, 3, 2, 10, 9, 1, 0, 8, 16, 24, 32, 40, 48, 56, 57, 49,
        41, 42, 50, 58, 59, 51, 43, 35, 34, 33, 29, 21, 22, 30, 31, 23, 15, 7, 6, 14, 13, 5,
        4, 12, 20, 28, 36, 44, 52, 60, 61, 53, 45, 46, 54, 62, 63, 55, 47, 39, 38, 37,
    ],
    [
        3, 11, 2, 10, 1, 9, 0, 8, 16, 24, 17, 25, 18, 26, 19, 27, 35, 43, 34, 42, 33, 41,
        32, 40, 48, 56, 49, 57, 50, 58, 51, 59, 60, 52, 61, 53, 62, 54, 63, 55, 47, 39, 46, 38,
        45, 37, 44, 36, 28, 20, 29, 21, 30, 22, 31, 23, 15, 7, 14, 6, 13, 5, 12, 4,
    ],
    [
        24, 25, 16, 17, 8, 9, 0, 1, 2, 3, 10, 11, 18, 19, 26, 27, 28, 29, 20, 21, 12, 13,
        4, 5, 6, 7, 14, 15, 22, 23, 30, 31, 39, 38, 47, 46, 55, 54, 63, 62, 61, 60, 53, 52,
        45, 44, 37, 36, 35, 34, 43, 42, 51, 50, 59, 58, 57, 56, 49, 48, 41, 40, 33, 32,
    ],
    [
        0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27, 32, 33, 34, 35, 40, 41,
        42, 43, 48, 49, 50, 51, 56, 57, 58, 59, 4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23,
        28, 29, 30, 31, 36, 37, 38, 39, 44, 45, 46, 47, 52, 53, 54, 55, 60, 61, 62, 63,
    ],
    [
        6, 7, 15, 14, 13, 5, 12, 4, 3, 11, 2, 10, 9, 1, 0, 8, 16, 24, 17, 25, 18, 26,
        19, 27, 20, 28, 21, 29, 22, 30, 23, 31, 39, 47, 38, 46, 37, 45, 36, 44, 35, 43, 34, 42,
        33, 41, 32, 40, 49, 48, 56, 57, 58, 50, 59, 51, 60, 52, 61, 53, 54, 55, 63, 62,
    ],
    [
        0, 1, 2, 3, 4, 5, 6, 7, 15, 14, 13, 12, 11, 10, 9, 8, 16, 17, 18, 19, 20, 21,
        22, 23, 31, 30, 29, 28, 27, 26, 25, 24, 32, 33, 34, 35, 36, 37, 38, 39, 47, 46, 45, 44,
        43, 42, 41, 40, 48, 49, 50, 51, 52, 53, 54, 55, 63, 62, 61, 60, 59, 58, 57, 56,
    ],
    [
        0, 8, 9, 1, 2, 3, 11, 10, 18, 19, 27, 26, 25, 17, 16, 24, 32, 40, 41, 33, 34, 35,
        43, 42, 50, 49, 48, 56, 57, 58, 59, 51, 52, 60, 61, 62, 63, 55, 54, 53, 45, 44, 36, 37,
        38, 46, 47, 39, 31, 23, 22, 30, 29, 28, 20, 21, 13, 12, 4, 5, 6, 14, 15, 7,
    ],
    [
        24, 25, 16, 17, 8, 9, 0, 1, 2, 3, 10, 11, 18, 19, 26, 27, 28, 29, 20, 21, 12, 13,
        4, 5, 6, 7, 14, 15, 22, 23, 30, 31, 38, 39, 46, 47, 54, 55, 62, 63, 60, 61, 52, 53,
        44, 45, 36, 37, 34, 35, 42, 43, 50, 51, 58, 59, 56, 57, 48, 49, 40, 41, 32, 33,
    ],
    [
        0, 8, 1, 9, 2, 10, 3, 11, 19, 27, 18, 26, 17, 25, 16, 24, 32, 40, 33, 41, 34, 42,
        35, 43, 51, 59, 50, 58, 49, 57, 48, 56, 60, 52, 61, 53, 62, 54, 63, 55, 47, 39, 46, 38,
        45, 37, 44, 36, 31, 23, 30, 22, 29, 21, 28, 20, 12, 4, 13, 5, 14, 6, 15, 7,
    ],
    [
        0, 8, 16, 24, 25, 26, 27, 19, 11, 3, 2, 1, 9, 17, 18, 10, 4, 12, 20, 28, 29, 30,
        31, 23, 15, 7, 6, 5, 13, 21, 22, 14, 36, 44, 52, 60, 61, 62, 63, 55, 47, 39, 38, 37,
        45, 53, 54, 46, 32, 40, 48, 56, 57, 58, 59, 51, 43, 35, 34, 33, 41, 49, 50, 42,
    ],
    [
        0, 8, 9, 1, 2, 3, 11, 10, 19, 27, 26, 18, 17, 16, 24, 25, 33, 32, 40, 41, 42, 34,
        35, 43, 51, 59, 58, 50, 49, 57, 56, 48, 52, 60, 61, 53, 54, 62, 63, 55, 47, 39, 38, 46,
        45, 44, 36, 37, 29, 28, 20, 21, 22, 30, 31, 23, 14, 15, 7, 6, 5, 13, 12, 4,
    ],
    [
        24, 16, 8, 0, 1, 2, 3, 11, 19, 27, 26, 25, 17, 10, 9, 18, 28, 20, 12, 4, 5, 6,
        7, 15, 23, 31, 30, 29, 21, 14, 13, 22, 60, 52, 44, 36, 37, 38, 39, 47, 55, 63, 62, 61,
        53, 46, 45, 54, 56, 48, 40, 32, 33, 34, 35, 43, 51, 59, 58, 57, 49, 42, 41, 50,
    ],
    [
        0, 8, 9, 1, 2, 10, 18, 17, 16, 24, 25, 26, 27, 19, 11, 3, 7, 6, 14, 15, 23, 22,
        21, 13, 5, 4, 12, 20, 28, 29, 30, 31, 63, 62, 54, 55, 47, 46, 45, 53, 61, 60, 52, 44,
        36, 37, 38, 39, 56, 48, 49, 57, 58, 50, 42, 41, 40, 32, 33, 34, 35, 43, 51, 59,
    ],
    [
        0, 1, 8, 9, 16, 17, 24, 25, 32, 33, 40, 41, 48, 49, 56, 57, 58, 59, 50, 51, 42, 43,
        34, 35, 26, 27, 18, 19, 10, 11, 2, 3, 4, 5, 12, 13, 20, 21, 28, 29, 36, 37, 44, 45,
        52, 53, 60, 61, 62, 63, 54, 55, 46, 47, 38, 39, 30, 31, 22, 23, 14, 15, 6, 7,
    ],
];

/// One kind of value that a plane's blocks use, read for a row of blocks or more at a time.
struct Bundle {
    values: Vec<i16>,
    next: usize,
    count_bits: u32,
    /// No more of them are to come in this plane.
    over: bool,
}

impl Bundle {
    /// `most` is the size the original gives it, which the length of its counts comes from.
    fn new(most: usize) -> Self {
        let count_bits = usize::BITS - (most - 1).leading_zeros();
        Self { values: Vec::new(), next: 0, count_bits, over: false }
    }

    #[inline]
    fn take(&mut self) -> Result<i16> {
        let Some(&value) = self.values.get(self.next) else {
            bail!("a film's block asks for more than its picture gives");
        };
        self.next += 1;
        Ok(value)
    }

    fn take_block(&mut self) -> Result<&[i16]> {
        let Some(values) = self.values.get(self.next..self.next + 8) else {
            bail!("a film's block asks for more than its picture gives");
        };
        self.next += 8;
        Ok(values)
    }

    /// How many values come now: none while some are left, or after the last.
    fn refill(&mut self, bits: &mut Bits) -> Result<usize> {
        if self.over || self.next < self.values.len() {
            return Ok(0);
        }
        let count = bits.take(self.count_bits)? as usize;
        self.over = count == 0;
        if count > 0 {
            self.values.clear();
            self.next = 0;
        }
        Ok(count)
    }

    /// Values of four bits, or all the same.
    fn read_plain(&mut self, bits: &mut Bits, tree: &Tree, signed: bool) -> Result<()> {
        let count = self.refill(bits)?;
        if count == 0 {
            return Ok(());
        }
        let sign = |bits: &mut Bits, value: i32| if signed { bits.signed(value) } else { Ok(value) };
        if bits.flag()? {
            let value = bits.take(4)? as i32;
            let value = sign(bits, value)? as i16;
            self.values.resize(count, value);
        } else {
            for _ in 0..count {
                let value = tree.next(bits)? as i32;
                self.values.push(sign(bits, value)? as i16);
            }
        }
        Ok(())
    }

    /// Kinds of blocks: as plain, but the four highest numbers repeat the last kind.
    fn read_kinds(&mut self, bits: &mut Bits, tree: &Tree) -> Result<()> {
        let count = self.refill(bits)?;
        if count == 0 {
            return Ok(());
        }
        if bits.flag()? {
            let value = bits.take(4)? as i16;
            self.values.resize(count, value);
            return Ok(());
        }
        let mut last = 0;
        while self.values.len() < count {
            let kind = tree.next(bits)? as i16;
            if kind < 12 {
                last = kind;
                self.values.push(kind);
            } else {
                let more = [4, 8, 12, 32][kind as usize - 12];
                ensure!(self.values.len() + more <= count, "a film's blocks run over");
                self.values.resize(self.values.len() + more, last);
            }
        }
        Ok(())
    }

    fn read_patterns(&mut self, bits: &mut Bits, tree: &Tree) -> Result<()> {
        for _ in 0..self.refill(bits)? {
            let low = tree.next(bits)?;
            self.values.push((low | tree.next(bits)? << 4) as i16);
        }
        Ok(())
    }

    /// Colours: the upper half by the tree that the last upper half names, then the lower.
    fn read_colours(&mut self, bits: &mut Bits, trees: &mut Colours) -> Result<()> {
        let count = self.refill(bits)?;
        if count == 0 {
            return Ok(());
        }
        let mut colour = |bits: &mut Bits| -> Result<i16> {
            trees.last = trees.upper[trees.last as usize].next(bits)?;
            Ok((trees.last << 4 | trees.lower.next(bits)?) as i16)
        };
        if bits.flag()? {
            let value = colour(bits)?;
            self.values.resize(count, value);
        } else {
            for _ in 0..count {
                self.values.push(colour(bits)?);
            }
        }
        Ok(())
    }

    /// The even part of each transformed block: the first in full, then differences.
    fn read_levels(&mut self, bits: &mut Bits, signed: bool) -> Result<()> {
        let count = self.refill(bits)?;
        if count == 0 {
            return Ok(());
        }
        let first = bits.take(11 - signed as u32)? as i32;
        let mut last = if signed { bits.signed(first)? } else { first } as i16;
        self.values.push(last);
        while self.values.len() < count {
            let group = (count - self.values.len()).min(8);
            let size = bits.take(4)?;
            for _ in 0..group {
                if size > 0 {
                    let step = bits.take(size)? as i32;
                    last = last.wrapping_add(bits.signed(step)? as i16);
                }
                self.values.push(last);
            }
        }
        Ok(())
    }
}

/// The trees colours are read by, and the last colour's upper half.
struct Colours {
    upper: [Tree; 16],
    lower: Tree,
    last: u8,
}

/// The numbers of a block still to be looked at, as a list walked once for each bit of their size:
/// four at a time, or groups that split, or single ones.
struct Search {
    list: [(u8, Mode); 96],
    first: usize,
    end: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Gone,
    /// Four numbers here, and sixteen after them that split into fours.
    Twenty,
    Split,
    Four,
    One,
}

impl Search {
    fn new(more: &[(u8, Mode)]) -> Self {
        // At most 63 single numbers are put before these, and nine fours after.
        let mut list = [(0, Mode::Gone); 96];
        list[64..67].copy_from_slice(&[(4, Mode::Twenty), (24, Mode::Twenty), (44, Mode::Twenty)]);
        list[67..67 + more.len()].copy_from_slice(more);
        Self { list, first: 64, end: 67 + more.len() }
    }

    /// Walks the list once, giving `found` each number that this bit is the highest of. It answers
    /// whether to go on.
    #[inline]
    fn pass(
        &mut self,
        bits: &mut Bits,
        mut found: impl FnMut(&mut Bits, usize) -> Result<bool>,
    ) -> Result<bool> {
        let mut at = self.first;
        while at < self.end {
            let (place, mode) = self.list[at];
            if mode == Mode::Gone || !bits.flag()? {
                at += 1;
                continue;
            }
            let four = match mode {
                Mode::Twenty => {
                    self.list[at] = (place + 4, Mode::Split);
                    true
                }
                Mode::Split => {
                    self.list[at].1 = Mode::Four;
                    for more in 1..4 {
                        self.list[self.end] = (place + 4 * more, Mode::Four);
                        self.end += 1;
                    }
                    false
                }
                Mode::Four => {
                    self.list[at].1 = Mode::Gone;
                    at += 1;
                    true
                }
                Mode::One | Mode::Gone => {
                    self.list[at].1 = Mode::Gone;
                    at += 1;
                    if !found(bits, place as usize)? {
                        return Ok(false);
                    }
                    false
                }
            };
            if four {
                for place in place..place + 4 {
                    if bits.flag()? {
                        self.first -= 1;
                        self.list[self.first] = (place, Mode::One);
                    } else if !found(bits, place as usize)? {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }
}

/// The numbers of a transformed block, but for the first, which its bundle gives.
fn read_numbers(bits: &mut Bits, first: i16) -> Result<[i16; 64]> {
    let mut numbers = [0; 64];
    numbers[0] = first;
    let mut search = Search::new(&[(1, Mode::One), (2, Mode::One), (3, Mode::One)]);
    for bit in (0..bits.take(4)?).rev() {
        search.pass(bits, |bits, place| {
            let size = 1 << bit | bits.take(bit)? as i32;
            numbers[ORDER[place] as usize] = bits.signed(size)? as i16;
            Ok(true)
        })?;
    }
    Ok(numbers)
}

/// Small corrections to a block's pixels, one by one, the greatest first.
fn read_corrections(bits: &mut Bits, block: &mut [u8; 64]) -> Result<()> {
    let mut left = bits.take(7)? as usize;
    let mut corrections = [0_i8; 64];
    let mut known = [0_u8; 64];
    let mut count = 0;
    let mut search = Search::new(&[(0, Mode::Four)]);
    // One more change is made than the number says; what is left after it is not read.
    let mut change = move || {
        let more = left > 0;
        left = left.saturating_sub(1);
        more
    };
    'all: for bit in (0..=bits.take(3)?).rev() {
        let size = (1_u8 << bit) as i8;
        for &at in &known[..count] {
            if bits.flag()? {
                let value = &mut corrections[at as usize];
                *value = if *value < 0 { value.wrapping_sub(size) } else { value.wrapping_add(size) };
                if !change() {
                    break 'all;
                }
            }
        }
        let more = search.pass(bits, |bits, place| {
            let at = ORDER[place];
            corrections[at as usize] = if bits.flag()? { size.wrapping_neg() } else { size };
            known[count] = at;
            count += 1;
            Ok(change())
        })?;
        if !more {
            break;
        }
    }
    for (pixel, correction) in block.iter_mut().zip(corrections) {
        *pixel = pixel.wrapping_add_signed(correction);
    }
    Ok(())
}

/// What the blocks of one plane are drawn from.
struct Source {
    kinds: Bundle,
    double_kinds: Bundle,
    colours: Bundle,
    patterns: Bundle,
    across: Bundle,
    down: Bundle,
    alone: Bundle,
    correcting: Bundle,
    runs: Bundle,
}

const SKIP: i16 = 0;
const DOUBLE: i16 = 1;
const MOVED: i16 = 2;
const RUNS: i16 = 3;
const MOVED_CORRECTED: i16 = 4;
const TRANSFORMED: i16 = 5;
const FILLED: i16 = 6;
const MOVED_TRANSFORMED: i16 = 7;
const TWO_COLOURS: i16 = 8;
const RAW: i16 = 9;

impl Source {
    fn new(width: usize) -> Self {
        let blocks = width / 8;
        let bundle = |each: usize| Bundle::new(0x200 + blocks * each);
        Self {
            kinds: bundle(1),
            double_kinds: Bundle::new(0x200 + width / 16),
            colours: bundle(64),
            patterns: bundle(8),
            across: bundle(1),
            down: bundle(1),
            alone: bundle(1),
            correcting: bundle(1),
            runs: bundle(48),
        }
    }

    /// A block that needs nothing from the picture before, or nothing if the kind is not one.
    fn fresh(&mut self, bits: &mut Bits, kind: i16) -> Result<Option<[u8; 64]>> {
        let mut block = [0_u8; 64];
        match kind {
            RUNS => {
                let path = &PATHS[bits.take(4)? as usize];
                let mut at = 0;
                while at < 63 {
                    let same = bits.flag()?;
                    let run = self.runs.take()? as usize + 1;
                    ensure!(at + run <= 64, "a run of a film's colours leaves its block");
                    let mut colour = 0;
                    for (n, &place) in path[at..at + run].iter().enumerate() {
                        if n == 0 || !same {
                            colour = self.colours.take()? as u8;
                        }
                        block[place as usize] = colour;
                    }
                    at += run;
                }
                if at == 63 {
                    block[path[63] as usize] = self.colours.take()? as u8;
                }
            }
            TRANSFORMED => {
                let first = self.alone.take()?;
                let numbers = read_numbers(bits, first)?;
                block = inverse(&numbers, &scales().alone[bits.take(4)? as usize]);
            }
            FILLED => block = [self.colours.take()? as u8; 64],
            TWO_COLOURS => {
                let colours = [self.colours.take()? as u8, self.colours.take()? as u8];
                let rows = self.patterns.take_block()?;
                for (row, pattern) in block.chunks_exact_mut(8).zip(rows) {
                    for (x, pixel) in row.iter_mut().enumerate() {
                        *pixel = colours[(pattern >> x & 1) as usize];
                    }
                }
            }
            RAW => {
                for row in block.chunks_exact_mut(8) {
                    for (pixel, &colour) in row.iter_mut().zip(self.colours.take_block()?) {
                        *pixel = colour as u8;
                    }
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(block))
    }
}

/// Draws one plane from the bits, over what `now` holds.
fn draw_plane(bits: &mut Bits, now: &mut Plane, before: &Plane) -> Result<()> {
    let mut from = Source::new(now.width);
    let kinds = Tree::read(bits)?;
    let double_kinds = Tree::read(bits)?;
    let mut colours = Colours { upper: [Tree::default(); 16], lower: Tree::default(), last: 0 };
    for tree in &mut colours.upper {
        *tree = Tree::read(bits)?;
    }
    colours.lower = Tree::read(bits)?;
    let patterns = Tree::read(bits)?;
    let across = Tree::read(bits)?;
    let down = Tree::read(bits)?;
    let runs = Tree::read(bits)?;
    for y in (0..now.height).step_by(8) {
        from.kinds.read_kinds(bits, &kinds)?;
        from.double_kinds.read_kinds(bits, &double_kinds)?;
        from.colours.read_colours(bits, &mut colours)?;
        from.patterns.read_patterns(bits, &patterns)?;
        from.across.read_plain(bits, &across, true)?;
        from.down.read_plain(bits, &down, true)?;
        from.alone.read_levels(bits, false)?;
        from.correcting.read_levels(bits, true)?;
        from.runs.read_plain(bits, &runs, false)?;
        let mut x = 0;
        while x < now.width {
            let kind = from.kinds.take()?;
            match kind {
                SKIP => now.draw(x, y, &before.block(x as i32, y as i32)?),
                DOUBLE => {
                    // It covers this row and the next, which only passes it.
                    if y % 16 == 0 {
                        let inside = x + 16 <= now.width && y + 16 <= now.height;
                        ensure!(inside, "a film's double block leaves its picture");
                        let kind = from.double_kinds.take()?;
                        if let Some(block) = from.fresh(bits, kind)? {
                            now.draw_double(x, y, &block);
                        }
                    }
                    x += 8;
                }
                MOVED | MOVED_CORRECTED | MOVED_TRANSFORMED => {
                    let across = from.across.take()? as i32;
                    let down = from.down.take()? as i32;
                    let mut block = before.block(x as i32 + across, y as i32 + down)?;
                    if kind == MOVED_CORRECTED {
                        read_corrections(bits, &mut block)?;
                    } else if kind == MOVED_TRANSFORMED {
                        let first = from.correcting.take()?;
                        let numbers = read_numbers(bits, first)?;
                        let scale = &scales().correcting[bits.take(4)? as usize];
                        for (pixel, add) in block.iter_mut().zip(inverse(&numbers, scale)) {
                            *pixel = pixel.wrapping_add(add);
                        }
                    }
                    now.draw(x, y, &block);
                }
                _ => match from.fresh(bits, kind)? {
                    Some(block) => now.draw(x, y, &block),
                    None => bail!("a film's block is of an unknown kind"),
                },
            }
            x += 8;
        }
    }
    bits.align();
    Ok(())
}

/// The picture shown and the one before it.
pub struct Picture {
    pub now: [Plane; 3],
    before: [Plane; 3],
}

impl Picture {
    pub fn new(width: usize, height: usize) -> Self {
        let (half, low) = (width.div_ceil(2), height.div_ceil(2));
        let now = [Plane::new(width, height), Plane::new(half, low), Plane::new(half, low)];
        let before = [now[0].copy(), now[1].copy(), now[2].copy()];
        Self { now, before }
    }

    /// Draws the next picture; how many bytes each of the two parts leaves unread is the answer.
    pub fn draw(&mut self, data: &[u8]) -> Result<[usize; 2]> {
        std::mem::swap(&mut self.now, &mut self.before);
        let Some(offset) = data.first_chunk::<4>() else { bail!("a film's picture is empty") };
        let offset = u32::from_le_bytes(*offset) as usize;
        ensure!((4..=data.len()).contains(&offset), "a film's picture has no colours");
        let mut bits = Bits::new(&data[4..offset]);
        draw_plane(&mut bits, &mut self.now[0], &self.before[0])?;
        let bright = bits.left() / 8;
        let mut bits = Bits::new(&data[offset..]);
        for plane in 1..3 {
            draw_plane(&mut bits, &mut self.now[plane], &self.before[plane])?;
        }
        Ok([bright, bits.left() / 8])
    }
}
