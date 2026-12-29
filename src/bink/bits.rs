//! Bits read from the lowest bit of each 32-bit word up, never past the end of what was given.
use anyhow::{bail, Result};

pub struct Bits<'a> {
    data: &'a [u8],
    /// The place of the next bit.
    at: usize,
}

impl<'a> Bits<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    /// The next `count` bits (32 at most), the first read lowest.
    #[inline]
    pub fn take(&mut self, count: u32) -> Result<u32> {
        let end = self.at + count as usize;
        if end > self.data.len() * 8 {
            bail!("the film's data ends in the middle of a picture or a sound");
        }
        let value = self.peek(count);
        self.at = end;
        Ok(value)
    }

    /// The same bits without passing them; past the end they are 0.
    #[inline]
    pub fn peek(&self, count: u32) -> u32 {
        let first = self.at / 8;
        let word = match self.data.get(first..first + 8) {
            Some(bytes) => u64::from_le_bytes(bytes.try_into().unwrap()),
            None => {
                let mut bytes = [0; 8];
                let rest = &self.data[first.min(self.data.len())..];
                bytes[..rest.len()].copy_from_slice(rest);
                u64::from_le_bytes(bytes)
            }
        };
        ((word >> (self.at % 8)) & ((1_u64 << count) - 1)) as u32
    }

    #[inline]
    pub fn flag(&mut self) -> Result<bool> {
        Ok(self.take(1)? != 0)
    }

    /// The value, or its negative if the bit after it is set. Nothing has no sign bit.
    #[inline]
    pub fn signed(&mut self, value: i32) -> Result<i32> {
        Ok(if value != 0 && self.flag()? { -value } else { value })
    }

    /// On to the next whole 32-bit word.
    pub fn align(&mut self) {
        self.at = self.at.next_multiple_of(32);
    }

    /// The byte the next bit is in.
    pub fn byte(&self) -> usize {
        self.at / 8
    }

    /// Bits not read yet.
    pub fn left(&self) -> usize {
        (self.data.len() * 8).saturating_sub(self.at)
    }
}
