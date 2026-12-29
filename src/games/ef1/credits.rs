//! The game's credits. The names are in the strings file; which of its lines make each list is said
//! by tables in the game's menu library, which is read here as data and never run.
//!
//! A list of sections is a run of records of seven words, ended by one with no table: the title's
//! line, the table's address, a place on the page, the line of the full title, a colour's address
//! and nothing. A table is rows of three line numbers (from 1; nothing for an empty column), ended
//! by one word of nothing.

use crate::assets::Assets;

const LIBRARY: &str = "efuix86.dll";
const STRINGS: &str = "ext_data/sp_normaltext.dat";
/// The groups, one for each of the game's five credits buttons, in the order they stand in the library.
const GROUPS: usize = 5;
const RECORD: usize = 28;

pub struct Section {
    pub heading: String,
    pub rows: Vec<[String; 3]>,
}

/// The five groups' sections, or none when the library or its tables are not there.
pub fn read(assets: &mut Assets) -> Vec<Vec<Section>> {
    // Beside the data folder, where the game is installed, or in it.
    let beside = assets.base.parent().map(|p| p.join(LIBRARY));
    let Some(library) = [beside, Some(assets.base.join(LIBRARY))].into_iter().flatten().find_map(|p| std::fs::read(p).ok()) else { return Vec::new() };
    let strings = assets.read(STRINGS).map(|b| crate::arena::ui::game_text(&b)).unwrap_or_default();
    lists(&library, &quoted(&strings))
}

/// The first quoted words of each line that begins with a quote.
pub fn quoted(text: &str) -> Vec<String> {
    text.lines().filter_map(|line| line.trim().strip_prefix('"')?.split('"').next().map(str::to_owned)).collect()
}

/// A Windows library's parts, to find what an address in it holds.
struct Image<'a> {
    bytes: &'a [u8],
    /// Each part's address, place in the file and length, and whether it may be written to.
    parts: Vec<(u32, usize, usize, bool)>,
}

impl<'a> Image<'a> {
    fn read(bytes: &'a [u8]) -> Option<Self> {
        let half = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
        let word = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?));
        let header = word(0x3c)? as usize;
        if bytes.get(header..header.checked_add(4)?)? != b"PE\0\0" {
            return None;
        }
        let count = usize::from(half(header + 6)?);
        let optional = usize::from(half(header + 20)?);
        let base = word(header + 24 + 28)?;
        let parts = (0..count)
            .map(|i| {
                let at = header + 24 + optional + 40 * i;
                let (address, length, place) = (word(at + 12)?, word(at + 16)? as usize, word(at + 20)? as usize);
                Some((base.checked_add(address)?, place, length, word(at + 36)? & 0x8000_0000 != 0))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self { bytes, parts })
    }

    fn place(&self, address: u32) -> Option<usize> {
        self.parts.iter().find_map(|&(from, place, length, _)| {
            let into = address.checked_sub(from)? as usize;
            (into < length).then(|| place + into)
        })
    }

    fn word(&self, place: usize) -> Option<u32> {
        Some(u32::from_le_bytes(self.bytes.get(place..place.checked_add(4)?)?.try_into().ok()?))
    }

    /// The table at an address, if it is one of lines there are.
    fn table(&self, address: u32, lines: &[String]) -> Option<Vec<[String; 3]>> {
        let mut at = self.place(address)?;
        let mut rows = Vec::new();
        while self.word(at)? != 0 {
            let mut row: [String; 3] = Default::default();
            for (column, text) in row.iter_mut().enumerate() {
                let line = self.word(at + 4 * column)? as usize;
                if line != 0 {
                    text.clone_from(lines.get(line - 1)?);
                }
            }
            rows.push(row);
            at += 12;
        }
        (!rows.is_empty()).then_some(rows)
    }

    fn section(&self, at: usize, lines: &[String]) -> Option<Section> {
        let word = |i: usize| self.word(at + 4 * i);
        let line = |number: u32| lines.get((number as usize).checked_sub(1)?);
        line(word(0)?)?;
        // A place on a page of 640 by 480, a colour somewhere in the library, and nothing.
        if word(2)? >= 640 || word(3)? >= 480 || self.place(word(5)?).is_none() || word(6)? != 0 {
            return None;
        }
        Some(Section { heading: line(word(4)?)?.clone(), rows: self.table(word(1)?, lines)? })
    }
}

/// The groups' lists in a library, in the order they stand. None unless there are just as many as
/// the game has buttons.
pub fn lists(library: &[u8], lines: &[String]) -> Vec<Vec<Section>> {
    let Some(image) = Image::read(library) else { return Vec::new() };
    let mut found = Vec::new();
    for &(_, place, length, written) in &image.parts {
        if !written {
            continue;
        }
        let mut at = place;
        while at + RECORD <= place + length {
            let mut sections = Vec::new();
            let mut end = at;
            while let Some(section) = image.section(end, lines) {
                sections.push(section);
                end += RECORD;
            }
            // A list is ended by a record with no table.
            if sections.len() > 1 && image.word(end + 4) == Some(0) {
                found.push(sections);
                at = end + RECORD;
            } else {
                at += 4;
            }
        }
    }
    if found.len() == GROUPS {
        found
    } else {
        Vec::new()
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A library of one writable part at address 0x1000_1000, with `groups` lists of two sections.
    pub fn library(groups: usize) -> Vec<u8> {
        const BASE: u32 = 0x1000_0000;
        let mut data: Vec<u32> = Vec::new();
        // One table that the sections share: two rows, then the end.
        data.extend([3, 4, 0, 5, 0, 0, 0]);
        let at = |words: usize| BASE + 0x1000 + 4 * words as u32;
        for _ in 0..groups {
            for _ in 0..2 {
                data.extend([1, at(0), 100, 200, 2, at(0), 0]);
            }
            data.extend([0; 7]);
        }
        let mut bytes = vec![0u8; 0x200];
        bytes[0x3c] = 0x80;
        bytes[0x80..0x84].copy_from_slice(b"PE\0\0");
        bytes[0x86] = 1;
        bytes[0x94] = 0xe0;
        bytes[0x80 + 24 + 28..0x80 + 24 + 32].copy_from_slice(&BASE.to_le_bytes());
        let part = 0x80 + 24 + 0xe0;
        for (into, value) in [(12, 0x1000), (16, 4 * data.len() as u32), (20, 0x200), (36, 0xc000_0040)] {
            bytes[part + into..part + into + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes.extend(data.iter().flat_map(|w| w.to_le_bytes()));
        bytes
    }

    fn lines() -> Vec<String> {
        quoted("// x\r\n\"SHORT\"\r\n\"FULL TITLE\" \"d\"\r\n\"A Name\"\r\n\"Did it\"\r\n\"Another\"\r\n")
    }

    /// TC-6 (R-EF-009.C10): the five lists are found in the library, with their rows.
    #[test]
    fn the_groups_are_read_from_the_librarys_tables() {
        let groups = lists(&library(5), &lines());
        assert_eq!(groups.len(), 5);
        assert_eq!(groups[4].len(), 2);
        assert_eq!(groups[0][0].heading, "FULL TITLE");
        assert_eq!(groups[0][0].rows, [["A Name".to_owned(), "Did it".into(), String::new()], ["Another".into(), String::new(), String::new()]]);
    }

    /// TC-6 (R-EF-009.C10): a library that is not what is expected gives no credits.
    #[test]
    fn another_library_gives_none() {
        assert!(lists(b"not a library", &lines()).is_empty());
        assert!(lists(&library(4), &lines()).is_empty());
        assert!(lists(&library(5), &lines()[..2]).is_empty());
    }
}
