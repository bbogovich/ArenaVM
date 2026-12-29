//! The game's letters: sheets of white glyphs, and `ext_data/fonts.dat`, which says where each
//! byte's glyph is on the tiny, medium and big one.
use crate::assets::Assets;
use crate::games::Letters;

const PLACES: &str = "ext_data/fonts.dat";
/// Each sheet by the name its font is asked for by, in the order of the file's tables: its row
/// height and how wide its space is (the program's, read, not run).
const SHEETS: [(&str, f32, f32); 3] = [("tiny", 13., 3.), ("medium", 16., 4.), ("big", 25., 6.)];

pub fn letters(name: &str, assets: &mut Assets) -> Option<Letters> {
    let table = SHEETS.iter().position(|s| s.0 == name)?;
    let text = crate::arena::ui::game_text(&assets.read(PLACES).ok()?);
    of(&places(&text), table)
}

/// Every `{ x, y, width }` of the file, comments left out.
fn places(text: &str) -> Vec<[f32; 3]> {
    let text = text.lines().map(|l| l.split("//").next().unwrap_or_default()).collect::<Vec<_>>().join(" ");
    let entry = |part: &str| {
        let numbers = part.split('}').next()?.split(',').filter_map(|n| n.trim().parse().ok()).collect::<Vec<f32>>();
        <[f32; 3]>::try_from(numbers).ok()
    };
    text.split('{').filter_map(entry).collect()
}

fn of(places: &[[f32; 3]], table: usize) -> Option<Letters> {
    let entries = places.get(table * 256..(table + 1) * 256)?;
    let (name, height, space) = SHEETS[table];
    let (mut index, mut glyphs) = (Vec::new(), Vec::new());
    for (byte, &[x, y, width]) in entries.iter().enumerate() {
        let drawn = if byte == usize::from(b' ') { Some([0., 0., 0., 0.]) } else { (width > 0.).then_some([x, y, width + 1., height]) };
        index.push(drawn.map_or(-1, |_| glyphs.len() as i32));
        glyphs.extend(drawn);
    }
    if let Some(at) = usize::try_from(index[usize::from(b' ')]).ok() {
        glyphs[at] = [0., 0., space, 0.];
    }
    Some(Letters { picture: format!("gfx/2d/chars_{name}.tga"), height, index, glyphs })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_byte_has_the_glyph_of_its_place_in_its_sheets_table() {
        let mut text = String::from("{\n");
        for table in 0..3 {
            for byte in 0..256 {
                let width = if byte == usize::from(b'A') { 5 + table as i32 } else { -1 };
                text += &format!("{{ {byte}, {table}, {width} }}, // {{1,2,3}}\n");
            }
        }
        let letters = of(&places(&text), 1).unwrap();
        assert_eq!(letters.picture, "gfx/2d/chars_medium.tga");
        let at = |byte: u8| usize::try_from(letters.index[usize::from(byte)]).ok().map(|i| letters.glyphs[i]);
        assert_eq!(at(b'A'), Some([65., 1., 7., 16.]));
        assert_eq!(at(b' ').map(|g| g[2]), Some(4.));
        assert_eq!(at(b'B'), None);
        assert!(of(&places("{ 1, 2, 3 }"), 0).is_none());
    }
}
