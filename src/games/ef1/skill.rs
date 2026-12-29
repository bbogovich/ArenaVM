//! The game's skills, as its New Game screen offers them, and the campaign's first level.
use crate::arena::script::world::World;
use crate::assets::Assets;
use crate::bsp::Difficulty;
use crate::games::{NewGame, Skill};

/// The program's New Game screen starts `borg1` (read from `efuix86.dll`, not run).
pub const NEW_GAME: NewGame = NewGame { first_map: "borg1", skills };

/// Where the three skills' names and what each is for are written, after a comment naming the screen.
const WORDS: &str = "ext_data/sp_buttontext.dat";
const SECTION: &str = "new game";
/// What they are called where the data doesn't say (assumed).
const PLAIN: [&str; 3] = ["Easy", "Medium", "Hard"];

/// The skill of the level being played, 0 easiest to 2: the one source of it for the game's rules.
pub fn of(world: &World) -> usize {
    (world.skill.max(0.) as usize).min(2)
}

fn skills(assets: &mut Assets) -> Vec<Skill> {
    let text = assets.read(WORDS).map(|bytes| crate::arena::ui::game_text(&bytes)).unwrap_or_default();
    let named = named(&text);
    if named.len() == PLAIN.len() {
        return named;
    }
    PLAIN.iter().map(|name| Skill { name: (*name).to_owned(), note: String::new() }).collect()
}

/// The first lines after the screen's comment, each a name and a note in quotation marks.
fn named(text: &str) -> Vec<Skill> {
    let start = |line: &&str| line.trim().strip_prefix("//").is_some_and(|c| c.trim().eq_ignore_ascii_case(SECTION));
    let quoted = |line: &str| {
        let mut parts = line.split('"').skip(1).step_by(2);
        Some(Skill { name: parts.next()?.to_owned(), note: parts.next()?.to_owned() })
    };
    text.lines().skip_while(|line| !start(line)).skip(1).map_while(quoted).take(PLAIN.len()).collect()
}

/// How many entities of each map each skill leaves out, for the level script check.
pub(super) fn census(assets: &mut Assets) -> anyhow::Result<String> {
    let maps = assets.names().filter_map(|n| n.strip_prefix("maps/").and_then(|n| n.strip_suffix(".bsp"))).map(str::to_owned).collect::<Vec<_>>();
    let (mut entities, mut out) = (0, [0; 3]);
    for name in &maps {
        for keys in crate::bsp::entities_of(&assets.read(&format!("maps/{name}.bsp"))?)? {
            entities += 1;
            let flags = keys.get("spawnflags").and_then(|f| f.trim().parse::<f32>().ok()).unwrap_or(0.) as u32;
            for (skill, count) in out.iter_mut().enumerate() {
                *count += usize::from(!Difficulty::for_skill(skill as f32).allows(flags));
            }
        }
    }
    Ok(format!("{} of {entities} entities of {} maps are left out on easy, {} on medium, {} on hard", out[0], maps.len(), out[1], out[2]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TC (R-EF-004): the skills are named as the game's own screen names them.
    #[test]
    fn the_skills_have_the_names_the_data_gives_them() {
        let text = "\"X\" \"not this\"\r\n\r\n// New Game \r\n\"ONE\"\t\t\"FOR A\"\r\n\"TWO\"  \"FOR B\"\r\n\"THREE\"\t\"FOR C\"\r\n\r\n\"MALE\" \"no\"\r\n";
        let names = named(text).into_iter().map(|s| (s.name, s.note)).collect::<Vec<_>>();
        let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
        assert_eq!(names, [pair("ONE", "FOR A"), pair("TWO", "FOR B"), pair("THREE", "FOR C")]);
        assert!(named("\"ONE\" \"FOR A\"").is_empty());
    }
}
