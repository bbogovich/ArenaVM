//! Where a player put into an Elite Force map stands, for a map opened from the list. It looks ahead
//! in the opening scripts for it, before any runs: some put the player there only after minutes of
//! film, and the checks that walk maps run none.
use crate::assets::Assets;
use crate::bsp::Bsp;
use crate::movement::EYE_HEIGHT;
use macroquad::prelude::{vec3, Vec3};

type Entity = std::collections::BTreeMap<String, String>;
/// The eye position and the facing, in radians.
type Place = (Vec3, f32);

/// Above the origin of a start or a tag, where the eye is that is asked for. The origin is 24
/// above the feet of a standing player (the box from -24 to 32, `docs/games/ef/README.md`), and
/// `Player::spawn` takes the feet to be `EYE_HEIGHT` under the eye it is given.
const EYE_ABOVE_ORIGIN: f32 = EYE_HEIGHT - 24.;
/// The game drops a player at a start in from a little above it: 9 units, as the stock format's
/// code does (assumed).
const START_LIFT: f32 = 9.;
/// What a team game's maps have beside Holomatch starts, in the order tried.
const TEAM_STARTS: [&str; 4] = ["team_ctf_redplayer", "team_ctf_blueplayer", "team_ctf_redspawn", "team_ctf_bluespawn"];
/// The name the game's scripts give the player.
const PLAYER: &str = "munro";
/// The script command for the camera, and its word for the start of a cut scene.
const CAMERA: i32 = 35;
const ENABLE: f32 = 62.;

/// The places a map opened from the list may put the player, the best first.
pub fn places(assets: &mut Assets, map: &Bsp) -> Vec<Place> {
    choose(&map.entities, &mut |name| assets.read(name).ok())
}

/// `places`, with the scripts read by `load`.
fn choose(entities: &[Entity], load: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> Vec<Place> {
    let starts = starts(entities);
    let mut places = Vec::new();
    if let Some(first) = starts.first() {
        let mut opening = Opening { entities, load, seen: Default::default(), cut_scene: false, moved: None, turned: None };
        opening.run(value(entities.iter().find(|e| is(e, "worldspawn")), "spawnscript"));
        opening.fire(value(Some(*first), "target"));
        opening.run(value(Some(*first), "spawnscript"));
        let tag = |name: &str| entities.iter().find(|e| is(e, "ref_tag") && value(Some(*e), "targetname").eq_ignore_ascii_case(name));
        if let Some(to) = opening.moved.as_deref().and_then(tag) {
            if let Some(origin) = origin(to) {
                // Turned as the script says; a move that says nothing keeps the start's facing.
                let facing = opening.turned.as_deref().and_then(tag).unwrap_or(first);
                places.push((origin + Vec3::Z * EYE_ABOVE_ORIGIN, yaw(facing)));
            }
        }
    }
    let there = standing(entities);
    let taken = |e: &&Entity| {
        origin(e).is_some_and(|o| there.iter().any(|t| (o.x - t.x).abs() < 24. && (o.y - t.y).abs() < 24. && (o.z - t.z).abs() < 56.))
    };
    // A start someone stands in is left to the last.
    let (busy, free): (Vec<&Entity>, Vec<&Entity>) = starts.into_iter().partition(taken);
    places.extend(free.into_iter().chain(busy).filter_map(|e| Some((origin(e)? + Vec3::Z * (START_LIFT + EYE_ABOVE_ORIGIN), yaw(e)))));
    places
}

/// The map's own starts, in the order tried. The campaign's: the one with no name first. A map
/// for several players has no such start: its Holomatch ones, those marked as initial first, then
/// its teams'. The game picks one of these by where others are; that order is assumed.
fn starts(entities: &[Entity]) -> Vec<&Entity> {
    let of = |class: &'static str| entities.iter().filter(move |e| is(e, class) && origin(e).is_some());
    let mut own: Vec<_> = of("info_player_start").collect();
    if !own.is_empty() {
        own.sort_by_key(|e| value(Some(*e), "targetname"));
        return own;
    }
    let initial = |e: &&Entity| value(Some(*e), "spawnflags").parse::<u32>().is_ok_and(|f| f & 1 == 1);
    let mut all: Vec<_> = of("info_player_deathmatch").collect();
    all.sort_by_key(|e| !initial(e));
    all.extend(TEAM_STARTS.into_iter().flat_map(of));
    all
}

/// Where those are who are in the map from its start.
fn standing(entities: &[Entity]) -> Vec<Vec3> {
    let present = |e: &&Entity| value(Some(*e), "classname").starts_with("NPC_") && value(Some(*e), "targetname").is_empty();
    entities.iter().filter(present).filter_map(origin).collect()
}

fn value<'a>(entity: Option<&'a Entity>, key: &str) -> &'a str {
    entity.and_then(|e| e.get(key)).map_or("", String::as_str)
}
fn is(entity: &Entity, class: &str) -> bool {
    value(Some(entity), "classname") == class
}
fn origin(entity: &Entity) -> Option<Vec3> {
    let v: Vec<f32> = value(Some(entity), "origin").split_whitespace().filter_map(|n| n.parse().ok()).collect();
    (v.len() == 3 && v.iter().all(|n| n.is_finite())).then(|| vec3(v[0], v[1], v[2]))
}
fn yaw(entity: &Entity) -> f32 {
    value(Some(entity), "angle").parse::<f32>().ok().filter(|a| a.is_finite()).unwrap_or(0.).to_radians()
}

/// A block of a compiled script and the bytes of its members.
struct Block<'a> {
    id: i32,
    members: Vec<&'a [u8]>,
}

/// The blocks of a compiled level script (`IBI`), as far as it can be read: a header of 8 bytes,
/// then each block's id, member count and a byte of flags, and each member's id, size and bytes.
fn blocks(data: &[u8]) -> Vec<Block<'_>> {
    fn number(data: &mut &[u8]) -> Option<i32> {
        let (head, rest) = data.split_first_chunk()?;
        *data = rest;
        Some(i32::from_le_bytes(*head))
    }
    fn block<'a>(data: &mut &'a [u8]) -> Option<Block<'a>> {
        let id = number(data)?;
        let count = number(data)?;
        *data = data.get(1..)?;
        let mut members = Vec::new();
        for _ in 0..count {
            number(data)?;
            let size = usize::try_from(number(data)?).ok()?;
            members.push(data.get(..size)?);
            *data = &data[size..];
        }
        Some(Block { id, members })
    }
    let mut out = Vec::new();
    if let Some(mut rest) = data.strip_prefix(b"IBI\0").and_then(|d| d.get(4..)) {
        while let Some(next) = block(&mut rest) {
            out.push(next);
        }
    }
    out
}

/// A member that is a string.
fn string<'a>(block: &Block<'a>, member: usize) -> &'a str {
    block.members.get(member).and_then(|m| m.strip_suffix(b"\0")).and_then(|m| std::str::from_utf8(m).ok()).unwrap_or("")
}

/// A member that is a number.
fn float(block: &Block, member: usize) -> Option<f32> {
    block.members.get(member).and_then(|m| <[u8; 4]>::try_from(*m).ok()).map(f32::from_le_bytes)
}

/// What the scripts a map opens with do to the player, read without running them: the last place
/// they put him once a cut scene has begun, in the order written, waits and conditions aside. A
/// move with no cut scene before it is one in the middle of play, which begins at the start.
struct Opening<'a> {
    entities: &'a [Entity],
    load: &'a mut dyn FnMut(&str) -> Option<Vec<u8>>,
    /// The scripts and targets done, so that none is done twice.
    seen: std::collections::BTreeSet<String>,
    cut_scene: bool,
    moved: Option<String>,
    turned: Option<String>,
}

impl Opening<'_> {
    /// Fire a target: scripts it runs are followed, and what passes the firing on.
    fn fire(&mut self, name: &str) {
        if name.is_empty() || !self.seen.insert(format!("target {}", name.to_ascii_lowercase())) {
            return;
        }
        let entities = self.entities;
        for e in entities.iter().filter(|e| value(Some(*e), "targetname").eq_ignore_ascii_case(name)) {
            self.run(value(Some(e), "usescript"));
            if ["target_relay", "target_delay", "target_scriptrunner", "trigger_once", "trigger_relay"].iter().any(|c| is(e, c)) {
                self.fire(value(Some(e), "target"));
            }
        }
    }

    fn run(&mut self, script: &str) {
        let path = format!("real_scripts/{}.ibi", script.to_ascii_lowercase().replace('\\', "/"));
        if script.is_empty() || !self.seen.insert(path.clone()) {
            return;
        }
        let Some(data) = (self.load)(&path) else { return };
        // Who each open block is about: `affect` names one, the rest keep the one around them.
        let mut about: Vec<bool> = Vec::new();
        for block in blocks(&data) {
            match block.id {
                // affect
                19 => about.push(string(&block, 0).eq_ignore_ascii_case(PLAYER)),
                // if, else, task, loop
                38 | 39 | 41 | 27 => about.push(about.last().copied().unwrap_or(false)),
                // the end of one of those
                25 => {
                    about.pop();
                }
                // set(key, get(…, tag))
                26 if self.cut_scene && about.last() == Some(&true) && block.members.len() == 4 => {
                    let tag = Some(string(&block, 2).to_owned()).filter(|t| !t.is_empty());
                    match string(&block, 0).to_ascii_uppercase().as_str() {
                        "SET_ORIGIN" => (self.moved, self.turned) = (tag, None),
                        "SET_ANGLES" => self.turned = tag,
                        _ => {}
                    }
                }
                CAMERA if float(&block, 0) == Some(ENABLE) => self.cut_scene = true,
                // use
                30 => self.fire(string(&block, 0)),
                // run
                32 => self.run(string(&block, 0)),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(keys: &[(&str, &str)]) -> Entity {
        keys.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }
    fn at(class: &str, origin: &str, more: &[(&str, &str)]) -> Entity {
        let mut e = entity(more);
        e.insert("classname".into(), class.into());
        e.insert("origin".into(), origin.into());
        e
    }
    fn none(_: &str) -> Option<Vec<u8>> {
        None
    }
    fn xs(places: &[Place]) -> Vec<i32> {
        places.iter().map(|(eye, _)| eye.x as i32).collect()
    }

    const AFFECT: i32 = 19;
    const END: i32 = 25;
    const SET: i32 = 26;
    const USE: i32 = 30;
    const RUN: i32 = 32;

    /// A compiled script of these blocks, each with its members: a member's id and bytes.
    fn script(blocks: &[(i32, Vec<(i32, Vec<u8>)>)]) -> Vec<u8> {
        let mut out = b"IBI\0\0\0\xc0?".to_vec();
        for (id, members) in blocks {
            out.extend(id.to_le_bytes());
            out.extend((members.len() as i32).to_le_bytes());
            out.push(0);
            for (member, bytes) in members {
                out.extend(member.to_le_bytes());
                out.extend((bytes.len() as i32).to_le_bytes());
                out.extend(bytes);
            }
        }
        out
    }
    fn text(s: &str) -> (i32, Vec<u8>) {
        (4, [s.as_bytes(), b"\0"].concat())
    }
    fn number(n: f32) -> (i32, Vec<u8>) {
        (6, n.to_le_bytes().to_vec())
    }
    /// `set(key, get(…, tag))`.
    fn set_to_tag(key: &str, tag: &str) -> (i32, Vec<(i32, Vec<u8>)>) {
        (SET, vec![text(key), (49, 49f32.to_le_bytes().to_vec()), text(tag), number(54.)])
    }
    fn cut_scene() -> (i32, Vec<(i32, Vec<u8>)>) {
        (CAMERA, vec![number(ENABLE)])
    }
    fn moves(who: &str, tag: &str) -> Vec<(i32, Vec<(i32, Vec<u8>)>)> {
        vec![(AFFECT, vec![text(who), number(56.)]), set_to_tag("SET_ORIGIN", tag), set_to_tag("SET_ANGLES", tag), (END, vec![])]
    }

    /// TC-2 (R-EF-002.C1): the map's start is where the player stands, the unnamed one first, at
    /// the height the game gives it and facing as it says.
    #[test]
    fn a_maps_start_is_taken_the_unnamed_one_first() {
        let entities = [
            at("info_player_deathmatch", "9 0 0", &[]),
            at("info_player_start", "2 0 100", &[("targetname", "lift")]),
            at("info_player_start", "1 0 100", &[("angle", "90")]),
        ];
        let places = choose(&entities, &mut none);
        assert_eq!(xs(&places), [1, 2]);
        // Feet 24 under the origin and 9 up, the eye 48 above them.
        assert_eq!(places[0].0, vec3(1., 0., 133.));
        assert!((places[0].1 - std::f32::consts::FRAC_PI_2).abs() < 0.001);
    }

    /// TC-2: without one, a Holomatch start, the initial ones first, then a team's.
    #[test]
    fn a_map_without_one_uses_its_multiplayer_starts() {
        let entities = [
            at("team_ctf_redspawn", "5 0 0", &[]),
            at("team_ctf_blueplayer", "4 0 0", &[]),
            at("info_player_deathmatch", "1 0 0", &[]),
            at("team_ctf_redplayer", "3 0 0", &[]),
            at("info_player_deathmatch", "2 0 0", &[("spawnflags", "1")]),
            at("light", "7 0 0", &[]),
        ];
        assert_eq!(xs(&choose(&entities, &mut none)), [2, 1, 3, 4, 5]);
    }

    /// TC-2: a start someone stands in passes to the next one.
    #[test]
    fn a_start_someone_stands_in_is_tried_last() {
        let entities = [
            at("info_player_deathmatch", "0 0 0", &[]),
            at("info_player_deathmatch", "500 0 0", &[]),
            at("NPC_Borg", "10 0 0", &[]),
            at("NPC_Spawned_later", "500 0 0", &[("targetname", "later")]),
        ];
        assert_eq!(xs(&choose(&entities, &mut none)), [500, 0]);
    }

    /// TC-3 (R-EF-002.C1): where the map's opening scripts put the player comes first.
    #[test]
    fn the_opening_scripts_put_the_player_where_play_begins() {
        let entities = [
            at("worldspawn", "0 0 0", &[("spawnscript", "a/World")]),
            at("info_player_start", "1 0 0", &[("target", "Go"), ("angle", "90")]),
            at("target_scriptrunner", "0 0 0", &[("targetname", "go"), ("usescript", "a/setup")]),
            at("target_scriptrunner", "0 0 0", &[("targetname", "intro"), ("usescript", "a/intro")]),
            at("ref_tag", "300 0 100", &[("targetname", "Begin"), ("angle", "180")]),
            at("ref_tag", "200 0 100", &[("targetname", "Meanwhile")]),
        ];
        let mut load = |name: &str| match name {
            "real_scripts/a/world.ibi" => Some(script(&[vec![cut_scene()], moves("kenn", "meanwhile")].concat())),
            "real_scripts/a/setup.ibi" => Some(script(&[(USE, vec![text("intro")])])),
            "real_scripts/a/intro.ibi" => Some(script(&[(RUN, vec![text("a/last")])])),
            "real_scripts/a/last.ibi" => Some(script(&[moves("MUNRO", "meanwhile"), moves("munro", "begin")].concat())),
            _ => None,
        };
        let places = choose(&entities, &mut load);
        assert_eq!(xs(&places), [300, 1]);
        assert_eq!(places[0].0.z, 124.);
        assert!((places[0].1 - std::f32::consts::PI).abs() < 0.001);
    }

    /// TC-3: a move in the middle of play, with no cut scene before it, leaves the map's start.
    #[test]
    fn a_move_without_a_cut_scene_is_not_where_play_begins() {
        let entities = [
            at("worldspawn", "0 0 0", &[("spawnscript", "a")]),
            at("info_player_start", "1 0 0", &[]),
            at("ref_tag", "300 0 0", &[("targetname", "later")]),
        ];
        let lesson = script(&moves("munro", "later"));
        assert_eq!(xs(&choose(&entities, &mut |_| Some(lesson.clone()))), [1]);
        let film = script(&[vec![cut_scene()], moves("munro", "later")].concat());
        assert_eq!(xs(&choose(&entities, &mut |_| Some(film.clone()))), [300, 1]);
    }

    /// TC-3: a script that isn't one, is cut short or calls itself leaves the map's own start.
    #[test]
    fn a_damaged_script_moves_nobody() {
        let entities = [
            at("worldspawn", "0 0 0", &[("spawnscript", "a")]),
            at("info_player_start", "1 0 0", &[]),
            at("ref_tag", "300 0 0", &[("targetname", "begin")]),
        ];
        let whole = script(&[vec![cut_scene()], moves("munro", "begin")].concat());
        for bytes in [b"text".to_vec(), whole[..whole.len() / 2].to_vec(), script(&[(RUN, vec![text("a")])])] {
            assert_eq!(xs(&choose(&entities, &mut |_| Some(bytes.clone()))), [1]);
        }
    }
}
