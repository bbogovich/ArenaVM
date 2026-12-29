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
/// The fourth choice, the easiest, is among the button texts and not with the other three: the
/// program's screen asks for it by its place in the file (`efuix86.dll`, read, not run).
const CADET: usize = 193;
/// The health the player may have, and on the fourth choice (`efuix86.dll` sets `handicap`).
pub const HEALTH: f32 = 100.;
const CADET_HEALTH: f32 = 200.;
/// What they are called where the data doesn't say (assumed).
const PLAIN: [&str; 3] = ["Easy", "Medium", "Hard"];

/// The skill of the level being played, 0 easiest to 2: the one source of it for the game's rules.
pub fn of(world: &World) -> usize {
    (world.skill.max(0.) as usize).min(2)
}

/// The most health and armour the player may have: what the choice set (`World::handicap`), and no
/// more than usual above the first skill (`efgamex86.dll` `ClientUserinfoChanged`, read, not run).
pub fn max_health(world: &World) -> f32 {
    let asked = if (1. ..=CADET_HEALTH).contains(&world.handicap) { world.handicap } else { HEALTH };
    if of(world) == 0 { asked } else { asked.min(HEALTH) }
}

fn skills(assets: &mut Assets) -> Vec<Skill> {
    let text = assets.read(WORDS).map(|bytes| crate::arena::ui::game_text(&bytes)).unwrap_or_default();
    choices(&text)
}

fn choices(text: &str) -> Vec<Skill> {
    let mut all = named(text);
    if all.len() != PLAIN.len() {
        all = PLAIN.iter().enumerate().map(|(skill, name)| Skill { name: (*name).to_owned(), note: String::new(), skill, health: HEALTH }).collect();
    }
    let cadet = text.lines().filter(|line| line.trim_start().starts_with('"')).nth(CADET).and_then(pair);
    if let Some((name, note)) = cadet {
        all.insert(0, Skill { name, note, skill: 0, health: CADET_HEALTH });
    }
    all
}

/// A name and a note, each in quotation marks.
fn pair(line: &str) -> Option<(String, String)> {
    let mut parts = line.split('"').skip(1).step_by(2);
    Some((parts.next()?.to_owned(), parts.next()?.to_owned()))
}

/// The first lines after the screen's comment, each a name and a note in quotation marks.
fn named(text: &str) -> Vec<Skill> {
    let start = |line: &&str| line.trim().strip_prefix("//").is_some_and(|c| c.trim().eq_ignore_ascii_case(SECTION));
    let lines = text.lines().skip_while(|line| !start(line)).skip(1).map_while(pair).take(PLAIN.len());
    lines.enumerate().map(|(skill, (name, note))| Skill { name, note, skill, health: HEALTH }).collect()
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

    /// TC-19 (R-EF-004.C34): the data's fourth choice is offered first, and only it raises the limit.
    #[test]
    fn the_cadet_choice_is_first_and_alone_has_more_health() {
        let filler = "\"x\" \"y\"\r\n".repeat(CADET - 3);
        let text = format!("// New Game\r\n\"ONE\" \"a\"\r\n\"TWO\" \"b\"\r\n\"THREE\" \"c\"\r\n{filler}\"SOFT\"\t\"FOR CADETS\"\r\n");
        let told = choices(&text).into_iter().map(|s| (s.name, s.skill, s.health)).collect::<Vec<_>>();
        let row = |name: &str, skill, health| (name.to_owned(), skill, health);
        assert_eq!(told, [row("SOFT", 0, 200.), row("ONE", 0, 100.), row("TWO", 1, 100.), row("THREE", 2, 100.)]);
        assert_eq!(choices("").iter().map(|s| (s.name.as_str(), s.skill, s.health)).collect::<Vec<_>>(), [("Easy", 0, 100.), ("Medium", 1, 100.), ("Hard", 2, 100.)]);

        let mut world = World::default();
        let limits = [(0., 200.), (0., 100.), (1., 200.), (2., 100.), (0., 0.)].map(|(skill, handicap)| {
            (world.skill, world.handicap) = (skill, handicap);
            max_health(&world)
        });
        assert_eq!(limits, [200., 100., 100., 100., 100.]);
    }
}
