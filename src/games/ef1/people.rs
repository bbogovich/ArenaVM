//! Who the game's characters are: `ext_data/NPCs.cfg` (and `*.npc` files beside it) lists them by
//! kind with their models, sizes, speeds and sides, and `ext_data/boltons.cfg` what can hang on them.
//! The classes of the maps' entities name kinds of that list. What the classes stand for, their
//! health and the figures used when an entry leaves one out were read from the game's program
//! without running it; what that left open is marked assumed.
use crate::arena::script::figures::{Body, Manner, State};
use crate::assets::Assets;
use super::fighting;
use super::weapons::{read_tables, Tables};
use crate::parts::{clips, Assembly, Clip, Model, Part, Skin};
use anyhow::{Context, Result};
use macroquad::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// A map's flags on a character: not solid, and not put on the floor.
pub const NOT_SOLID: u32 = 0x40;
pub const NOT_DROPPED: u32 = 0x80;

/// A list's entries by name in small letters, each its keys in small letters.
type Entries = BTreeMap<String, Entry>;
pub type Entry = BTreeMap<String, String>;

/// `name { key value … }` blocks, one key to a line, with both kinds of comment.
fn entries(text: &str) -> Entries {
    let mut bare = String::new();
    let mut rest = text;
    while let Some((before, comment)) = rest.split_once("/*") {
        bare.push_str(before);
        rest = comment.split_once("*/").map_or("", |(_, after)| after);
    }
    bare.push_str(rest);
    let mut out = Entries::new();
    let (mut name, mut open) = (String::new(), None::<BTreeMap<String, String>>);
    for line in bare.lines() {
        let line = line.split("//").next().unwrap_or("").replace('{', "\n{\n").replace('}', "\n}\n");
        for line in line.lines().map(str::trim).filter(|l| !l.is_empty()) {
            match (line, &mut open) {
                ("{", _) => open = Some(BTreeMap::new()),
                // The first of a name counts (assumed).
                ("}", _) => {
                    if let Some(keys) = open.take() {
                        out.entry(name.to_ascii_lowercase()).or_insert(keys);
                    }
                }
                (_, Some(keys)) => {
                    let (key, value) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
                    keys.insert(key.to_ascii_lowercase(), value.trim().trim_matches('"').trim().to_owned());
                }
                (_, None) => name = line.trim_matches('"').to_owned(),
            }
        }
    }
    out
}

/// The kinds a map's character may be, one of which is picked at random.
pub fn kinds(class: &str, npc_type: &str, flags: u32) -> Vec<String> {
    let class = class.to_ascii_lowercase();
    let class = class.strip_prefix("npc_").unwrap_or(&class);
    let numbered = |stems: &[&str], to: usize| stems.iter().flat_map(|s| (1..=to).map(move |n| format!("{s}{n}"))).collect::<Vec<_>>();
    let one = |kind: &str| vec![kind.to_owned()];
    let own = match class {
        // These are always themselves.
        "kim" | "doctor" | "paris" | "torres" | "janeway" | "chakotay" | "neelix" | "vorik" | "foster" | "telsia" | "biessman" | "chang" | "chell" | "jurot" | "munroscav" => return one(class),
        "munro" => return one(if npc_type.eq_ignore_ascii_case("lt") { "munro_lt" } else { "munro" }),
        "starfleet_random" => {
            let (women, men) = (["bluef", "goldf", "redf"], ["bluem", "goldm", "redm"]);
            return match npc_type.to_ascii_lowercase().as_str() {
                "" => [numbered(&women, 3), numbered(&men, 8)].concat(),
                "female" => numbered(&women, 3),
                "male" => numbered(&men, 8),
                colour => {
                    let at = match colour {
                        "gold" => 1,
                        "red" => 2,
                        _ => 0,
                    };
                    [numbered(&women[at..=at], 3), numbered(&men[at..=at], 8)].concat()
                }
            };
        }
        "stasis" if flags & 2 != 0 => return one("stasisshooter"),
        "warriorbot" if flags & 1 != 0 => return one("warriorbot_boss"),
        "borg" => ["borgthin", "borgthin2", "borgthin3", "borgthin4", "borgbig", "borgbig2", "borgbig3", "borgbig4"].map(str::to_owned).to_vec(),
        "klingon" if npc_type.eq_ignore_ascii_case("klingonfem") => return ["klingonfem", "klingonfem2", "klingonfem3"].map(str::to_owned).to_vec(),
        "klingon" => ["klingon", "klingon2"].map(str::to_owned).to_vec(),
        "starfleet" => one("security"),
        "hirogen_alpha" => one("hirogenalpha"),
        "imperial_blue" => one("imperialblue"),
        "imperial_gold" => one("imperialgold"),
        "imperial_raider" => one("imperialraider"),
        "captainproton" => one("proton"),
        "satansrobot" => one("satan"),
        other => one(other),
    };
    if npc_type.is_empty() { own } else { one(&npc_type.to_ascii_lowercase()) }
}

/// The health a class has when its entity gives none; a borg's is between two, by `roll` (0 to 1).
fn health(class: &str, flags: u32, roll: f32) -> f32 {
    match class.to_ascii_lowercase().trim_start_matches("npc_") {
        "borg" => (30. + roll * 15.).floor(),
        "parasite" | "headbot" => 25.,
        "stasis" => if flags & 2 != 0 { 60. } else { 40. },
        "species8472" => 50.,
        "warriorbot" => if flags & 1 != 0 { 1500. } else { 300. },
        "harvester" => 60.,
        "hirogen_alpha" => 8.,
        "vohrsoth" => 10000.,
        _ => 100.,
    }
}

/// The game's people, read when first asked for.
#[derive(Default)]
pub struct Cast {
    /// The skill they are to fight at.
    pub skill: usize,
    lists: Option<(Entries, Entries)>,
    models: BTreeMap<String, Option<Rc<Model>>>,
    arms: Option<Rc<Tables>>,
    clips: BTreeMap<String, Rc<BTreeMap<String, Clip>>>,
    /// What was found missing, each said once.
    missing: BTreeSet<String>,
    /// Whether anything was missing of the one made last, for the census.
    flawed: bool,
}

impl Cast {
    fn miss(&mut self, what: String) {
        self.flawed = true;
        if !self.missing.contains(&what) {
            println!("characters: {what}");
            self.missing.insert(what);
        }
    }
    fn lists(&mut self, assets: &mut Assets) -> &(Entries, Entries) {
        self.lists.get_or_insert_with(|| {
            let mut read = |name: &str| assets.read(name).map(|b| String::from_utf8_lossy(&b).into_owned() + "\n").unwrap_or_default();
            let (mut people, worn) = (read("ext_data/npcs.cfg"), read("ext_data/boltons.cfg"));
            let more: Vec<String> = assets.names().filter(|n| n.starts_with("ext_data/") && n.ends_with(".npc")).map(str::to_owned).collect();
            for name in more {
                people += &assets.read(&name).map(|b| String::from_utf8_lossy(&b).into_owned() + "\n").unwrap_or_default();
            }
            (entries(&people), entries(&worn))
        })
    }
    fn model(&mut self, assets: &mut Assets, name: &str) -> Option<Rc<Model>> {
        if let Some(model) = self.models.get(name) {
            self.flawed |= model.is_none();
            return model.clone();
        }
        let model = match Model::load(assets, name) {
            Ok(model) => Some(model),
            Err(error) => {
                self.miss(format!("{error:#}"));
                None
            }
        };
        self.models.insert(name.to_owned(), model.clone());
        model
    }

    /// The rank the list gives one of a kind, if any.
    pub fn rank(&mut self, assets: &mut Assets, kind: &str) -> String {
        self.lists(assets).0.get(&kind.to_ascii_lowercase()).and_then(|keys| keys.get("rank")).cloned().unwrap_or_default()
    }

    /// Someone of a kind as a map's entity gives them, or none if the kind isn't listed.
    pub fn state(&mut self, assets: &mut Assets, kind: &str, class: &str, flags: u32, given: Option<f32>, roll: f32) -> Option<State> {
        let Some(entry) = self.lists(assets).0.get(&kind.to_ascii_lowercase()).cloned() else {
            self.miss(format!("no {kind} in the game's list"));
            return None;
        };
        let figure = |key: &str, or: f32| entry.get(key).and_then(|v| v.split_whitespace().next()?.parse::<f32>().ok()).filter(|n| n.is_finite()).unwrap_or(or);
        // One size for all ways: the one entry with three is within a tenth of it.
        let scale = if entry.contains_key("scalex") { (figure("scalex", 100.) + figure("scaley", 100.) + figure("scalez", 100.)) / 3. } else { figure("scale", 100.) };
        let health = given.unwrap_or_else(|| health(class, flags, roll));
        let clips = self.clips_of(assets, &look(&entry, "legsmodel", "hazard"), &look(&entry, "torsomodel", "hazard"));
        // The first it has; one with none of them keeps still.
        let first = |names: &[&str]| names.iter().find(|n| clips.contains_key(**n)).unwrap_or(&names[0]).to_string();
        let manner = Manner {
            stand: first(&["BOTH_STAND1", "BOTH_FLY_IDLE1", "BOTH_STAND2"]),
            walk: first(&["BOTH_WALK1", "BOTH_WALK2", "BOTH_RUN1", "BOTH_FLY_IDLE1", "BOTH_STAND1"]),
            run: first(&["BOTH_RUN1", "BOTH_RUN2", "BOTH_WALK1", "BOTH_FLY_IDLE1", "BOTH_STAND1"]),
            die: first(&["BOTH_DEATH1", "BOTH_DEATH2"]),
            crouch: ["BOTH_CROUCH1", "BOTH_CROUCH1IDLE", "BOTH_CROUCH1WALK", "BOTH_UNCROUCH1"].map(|clip| if clips.contains_key(clip) { clip.to_owned() } else { String::new() }),
        };
        let text = |key: &str| entry.get(key).cloned().unwrap_or_default();
        let team = fighting::team(&text("playerteam"));
        let enemy_team = match fighting::team(&text("enemyteam")) {
            // The list says nothing of whom they are against (assumed).
            none if none.is_empty() && team == "parasite" => fighting::PLAYERS.to_owned(),
            other => other,
        };
        let mut state = State {
            kind: kind.to_ascii_lowercase(),
            half_width: figure("width", 15.),
            height: figure("height", 56.),
            health,
            max_health: health,
            team,
            enemy_team,
            scale: scale / 100.,
            worn: entry.get("bolton").into_iter().cloned().collect(),
            manner,
            falls: !text("movetype").eq_ignore_ascii_case("flyswim") && flags & NOT_DROPPED == 0,
            yaw_speed: figure("yawspeed", 50.),
            walk_speed: figure("walkspeed", 150.),
            run_speed: figure("runspeed", 300.),
            // Where the list says nothing, as much lower as the player crouches (assumed).
            crouch_height: figure("crouchheight", figure("height", 56.) * 40. / 56.),
            // The original's own figures where the list says nothing.
            neck: Some([figure("headyawrangeleft", 80.), figure("headyawrangeright", 80.), figure("headpitchrangeup", 45.), figure("headpitchrangedown", 45.)]),
            ..State::default()
        };
        state.fight = Some(Box::new(fighting::fight(&entry, &state, &clips, self.skill)));
        let holds = fighting::carries(&state, class, flags);
        fighting::give(&mut state, holds, flags & fighting::SINGLE != 0, &self.arms(assets), self.skill);
        state.run_speed += super::by_skill::hurry(&state, self.skill);
        fighting::practise(&mut state, &clips);
        Some(state)
    }
    fn arms(&mut self, assets: &mut Assets) -> Rc<Tables> {
        self.arms.get_or_insert_with(|| Rc::new(read_tables(assets))).clone()
    }

    /// The clips in the legs' folder, or the torso's for one without legs.
    fn clips_of(&mut self, assets: &mut Assets, legs: &(String, String), torso: &(String, String)) -> Rc<BTreeMap<String, Clip>> {
        let folder = if legs.0 == "none" { &torso.0 } else { &legs.0 };
        if let Some(clips) = self.clips.get(folder) {
            self.flawed |= clips.is_empty();
            return clips.clone();
        }
        let name = format!("models/players/{folder}/animation.cfg");
        let read = assets.read(&name).map(|b| clips(&String::from_utf8_lossy(&b))).unwrap_or_default();
        if read.is_empty() {
            self.miss(format!("no clips in {name}"));
        }
        let read = Rc::new(read);
        self.clips.insert(folder.clone(), read.clone());
        read
    }

    /// What someone is drawn with. What can't be found is left out, and said.
    pub fn body(&mut self, assets: &mut Assets, state: &State) -> Body {
        let entry = self.lists(assets).0.get(&state.kind).cloned().unwrap_or_default();
        let looks = [look(&entry, "legsmodel", "hazard"), look(&entry, "torsomodel", "hazard"), look(&entry, "headmodel", "munro")];
        let clips = self.clips_of(assets, &looks[0], &looks[1]);
        let mut assembly = Assembly::default();
        let (mut at, mut faces) = ([None; 3], Vec::new());
        for (i, (part, tag)) in [("lower", "tag_legs"), ("upper", "tag_torso"), ("head", "tag_head")].into_iter().enumerate() {
            let (folder, skin) = &looks[i];
            if folder == "none" {
                continue;
            }
            let stem = format!("models/players/{folder}/{part}");
            let name = if assets.contains(&format!("{stem}.mdr")) { format!("{stem}.mdr") } else { format!("{stem}.md3") };
            let Some(model) = self.model(assets, &name) else { continue };
            let worn = format!("{stem}_{skin}");
            let skin = self.skin(assets, &format!("{worn}.skin"));
            let mut part = Part::new(model.clone(), skin);
            part.scale = state.scale;
            let on = at[..i].iter().rev().flatten().next().copied();
            at[i] = match on {
                None => {
                    assembly = Assembly::single(part);
                    Some(0)
                }
                Some(on) => self.attached(&mut assembly, on, tag, part, &state.kind),
            };
            if let (2, Some(on), Some(head)) = (i, on, at[i]) {
                faces = super::faces::fit(assets, &mut assembly, head, on, &model, &worn, state);
            }
        }
        for name in &state.worn {
            self.hang(assets, &mut assembly, &at, name, state);
        }
        let held = at[1].and_then(|torso| self.held(assets, &mut assembly, torso, state));
        Body { assembly, legs: at[0].into_iter().collect(), torso: at[1].into_iter().collect(), head: at[2], faces, held, clips, made: Rc::default() }
    }
    /// Put its weapon in its hand, if that is one that shows.
    fn held(&mut self, assets: &mut Assets, assembly: &mut Assembly, torso: usize, state: &State) -> Option<usize> {
        let model = self.arms(assets).weapons.iter().find(|d| d.name == state.holds).map(|d| d.model.clone())?;
        if model.is_empty() || model.contains("noweap") {
            return None;
        }
        let model = self.model(assets, &model)?;
        let mut part = Part::new(model, Skin::default());
        part.scale = state.scale;
        self.attached(assembly, torso, "tag_weapon", part, &state.kind)
    }
    fn attached(&mut self, assembly: &mut Assembly, on: usize, tag: &str, part: Part, kind: &str) -> Option<usize> {
        match assembly.attach(on, tag, part) {
            Ok(at) => Some(at),
            Err(error) => {
                self.miss(format!("{kind}: {error:#}"));
                None
            }
        }
    }
    fn skin(&mut self, assets: &mut Assets, name: &str) -> Skin {
        Skin::load(assets, name).unwrap_or_else(|_| {
            self.miss(format!("no skin {name}"));
            Skin::default()
        })
    }
    /// Hang something from the list of such things on the legs, the torso or the head.
    fn hang(&mut self, assets: &mut Assets, assembly: &mut Assembly, at: &[Option<usize>; 3], name: &str, state: &State) {
        let Some(entry) = self.lists(assets).1.get(&name.to_ascii_lowercase()).cloned() else {
            return self.miss(format!("nothing called {name} to hang on anyone"));
        };
        let figure = |key: &str, or: f32| entry.get(key).and_then(|v| v.parse::<f32>().ok()).filter(|n| n.is_finite()).unwrap_or(or);
        // The others hang on the weapon in the hand, which none of the list does.
        let Some(on) = at.get(figure("targetmodel", 0.) as usize).copied().flatten() else { return };
        let Some(model) = entry.get("modelname").and_then(|n| self.model(assets, &n.to_ascii_lowercase())) else { return };
        let mut part = Part::new(model, Skin::default());
        part.scale = state.scale * figure("scale", 100.) / 100.;
        let tag = entry.get("targettag").cloned().unwrap_or_default();
        if let Some(part) = self.attached(assembly, on, &tag, part, name) {
            if let Some(joint) = &mut assembly.parts[part].joint {
                let turn = |key| figure(key, 0.).to_radians();
                joint.turn = Quat::from_euler(EulerRot::ZYX, turn("yawoffset"), turn("pitchoffset"), turn("rolloffset"));
                joint.offset = vec3(figure("xoffset", 0.), figure("yoffset", 0.), figure("zoffset", 0.)) * state.scale;
            }
        }
    }
}

/// The folder and the skin an entry gives for a part.
fn look(entry: &BTreeMap<String, String>, key: &str, or: &str) -> (String, String) {
    let value = entry.get(key).map_or(or, String::as_str).to_ascii_lowercase().replace('\\', "/");
    let (folder, skin) = value.split_once('/').unwrap_or((&value, "default"));
    (folder.to_owned(), skin.to_owned())
}

/// Look for every kind of character the maps place, for `--arena-level-script-check`, and make each
/// once: what is missing is said by name.
pub fn census(assets: &mut Assets) -> Result<String> {
    let maps: Vec<String> = assets.names().filter(|n| n.starts_with("maps/") && n.ends_with(".bsp")).map(str::to_owned).collect();
    let mut cast = Cast::default();
    let mut placed = 0;
    let mut wanted = BTreeMap::<String, (String, u32)>::new();
    for map in &maps {
        let data = assets.read(map)?;
        for entity in crate::bsp::entities_of(&data).with_context(|| format!("Reading {map}"))? {
            let get = |key: &str| entity.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map_or("", |(_, v)| v.as_str());
            let class = get("classname").to_ascii_lowercase();
            if !class.starts_with("npc_") {
                continue;
            }
            placed += 1;
            let flags = get("spawnflags").parse().unwrap_or(0);
            for kind in kinds(&class, get("npc_type"), flags) {
                wanted.entry(kind).or_insert((class.clone(), flags));
            }
        }
    }
    let mut whole = 0;
    for (kind, (class, flags)) in &wanted {
        cast.flawed = false;
        if let Some(state) = cast.state(assets, kind, class, *flags, None, 0.) {
            let body = cast.body(assets, &state);
            if !body.clips.contains_key(&state.manner.stand) {
                cast.miss(format!("{kind} has no clip to stand by"));
            }
        }
        whole += usize::from(!cast.flawed);
    }
    Ok(format!("{whole} of {} kinds of characters whole, {placed} placed in {} maps", wanted.len(), maps.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// TC-2 (R-EF-006.C1): an entry is read whatever its case, comments and quotes, and the first
    /// of a name counts.
    #[test]
    fn a_list_of_characters_is_read() {
        let list = entries("/* Old { list\n } */\nMadeUp // the first\n{\n headModel\tmade/up\n\tScale 110 // big\n fullName \"Made Up, Ltd\"\n}Other\n{\n}\nmadeup\n{\n scale 5\n}\n");
        assert_eq!(list.len(), 2);
        assert_eq!(list["madeup"]["scale"], "110");
        assert_eq!(list["madeup"]["fullname"], "Made Up, Ltd");
        assert_eq!(look(&list["madeup"], "headmodel", "x"), ("made".into(), "up".into()));
        assert_eq!(look(&list["other"], "headmodel", "x"), ("x".into(), "default".into()));
    }

    /// TC-1 (C1, C4): a class stands for kinds of the list, unless its entity names one.
    #[test]
    fn classes_stand_for_kinds() {
        let of = |class: &str, npc_type: &str, flags| kinds(class, npc_type, flags);
        assert_eq!(of("NPC_Starfleet", "", 0), ["security"]);
        assert_eq!(of("NPC_Starfleet", "Boothby", 0), ["boothby"]);
        assert_eq!(of("NPC_Kim", "other", 0), ["kim"]);
        assert_eq!(of("NPC_Stasis", "", 2), ["stasisshooter"]);
        assert_eq!(of("NPC_starfleet_random", "", 0).len(), 33);
        assert!(of("NPC_starfleet_random", "gold", 0).iter().all(|k| k.starts_with("gold")));
        assert_eq!(health("NPC_Borg", 0, 0.99), 44.);
        assert_eq!(health("NPC_Kim", 0, 0.), 100.);
    }
}
