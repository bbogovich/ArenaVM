//! What the scripts tell the player: the mission's objectives and tactical notes, texts looked up
//! by a key, the music, a script to run after a while, and time slowed.
//!
//! The objectives and notes are named in two files of the game's own, and `@` keys in the level's
//! `extra.pre`. How long a text stays, how a long one scrolls and which line of the game's texts a
//! mission's failure names are assumed.

use super::super::characters::undone;
use super::{named, Host, Scene};
use crate::arena::script::objectives::Objective;
use crate::arena::script::world::{Event, World};
use crate::arena::script::lang::Value;
use crate::assets::Assets;
use serde::{Deserialize, Serialize};

const OBJECTIVES: &str = "ext_data/objectives.dat";
const NOTES: &str = "ext_data/tactical.dat";
/// The game's own texts, in an order that is all that names them.
const TEXTS: &str = "ext_data/sp_ingametext.dat";
/// The line of them each failure a script names is (matched by what they say: assumed).
const FAILURES: &[(&str, usize)] = &[("STAT_INSUBORDINATION", 30), ("STAT_YOUCAUSEDDEATHOFTEAMMATE", 31), ("STAT_DIDNTPROTECTTECH", 35)];
/// A status is kept by this name among what goes with the player from level to level.
const KEPT: &str = "ef1obj:";
/// The letters in a row of text, and the rows of a long one seen at once.
const WIDTH: usize = 68;
const WINDOW: usize = 8;
/// Seconds between one row and the next coming on.
const CRAWL: f32 = 1.5;
/// Seconds a failure stays when the script has not said.
const STATUS: f32 = 10.;

/// What a saved game keeps of this.
#[derive(Default, Serialize, Deserialize)]
pub(super) struct Mission {
    /// The piece the level has last asked for, as the map names it.
    music: Option<String>,
    delayed: Option<Delayed>,
    scroll: Option<Scroll>,
    status_for: Option<f32>,
}

#[derive(Serialize, Deserialize)]
struct Delayed {
    who: usize,
    script: String,
    at: Option<f32>,
}

#[derive(Serialize, Deserialize)]
struct Scroll {
    from: f32,
    text: String,
    /// It began in a scene, and goes with it.
    scene: bool,
}

/// What is done once after a level starts or is restored.
#[derive(Default)]
pub(super) struct Told {
    objectives: bool,
    music: bool,
}

/// Whether a `set` key is one of these.
pub(super) fn takes(key: &str) -> bool {
    key.starts_with("SET_OBJECTIVE_") || key.starts_with("SET_TACTICAL_") || matches!(key, "SET_LCARSTEXT" | "SET_SCROLLTEXT" | "SET_MISSIONSTATUSTEXT" | "SET_MISSIONSTATUSTIME" | "SET_DELAYEDSCRIPT" | "SET_DELAYSCRIPTTIME" | "SET_TIMESCALE")
}

/// The map's own piece.
pub(super) fn start(world: &World) -> Mission {
    let spawn = world.ents.iter().position(|e| e.class.eq_ignore_ascii_case("worldspawn"));
    Mission { music: spawn.and_then(|id| named(world, id, "music")), ..Mission::default() }
}

/// The `message` of what has been set off, if it has one.
pub(super) fn message(world: &mut World, id: usize) {
    if let Some(message) = named(world, id, "message") {
        print(world, &message, 4.);
    }
}

fn read(assets: &mut Assets, path: &str) -> Option<String> {
    assets.read(path).ok().map(|bytes| crate::arena::ui::game_text(&bytes))
}

/// The lines of a file that give a name and its text.
fn pairs(text: &str) -> impl Iterator<Item = (String, String)> + '_ {
    text.lines().filter_map(|line| {
        let mut words = crate::bsp::tokens(line).ok()?.into_iter();
        Some((words.next()?, words.next()?))
    })
}

/// Every objective and note the game names, none of them shown.
fn all(assets: &mut Assets) -> Vec<Objective> {
    let mut list = Vec::new();
    for (path, before) in [(OBJECTIVES, ""), (NOTES, "Tactical: ")] {
        let text = read(assets, path).unwrap_or_default();
        list.extend(pairs(&text).map(|(name, text)| Objective { name: name.to_ascii_lowercase(), text: format!("{before}{text}"), ..Objective::default() }));
    }
    list
}

/// Text in rows of at most `WIDTH` letters; `\n` written out begins one too.
fn rows(text: &str) -> Vec<String> {
    let mut rows = Vec::new();
    for paragraph in text.replace("\\n", "\n").lines() {
        let mut row = String::new();
        for word in paragraph.split_whitespace() {
            if !row.is_empty() && row.len() + 1 + word.len() > WIDTH {
                rows.push(std::mem::take(&mut row));
            }
            if !row.is_empty() {
                row.push(' ');
            }
            row.push_str(word);
        }
        rows.push(row);
    }
    rows
}

/// Put a text before the player for some seconds.
fn print(world: &mut World, text: &str, seconds: f32) {
    world.centerprint = Some((rows(text).join("\n"), world.time + seconds));
}

impl Scene<'_> {
    /// The objectives as they stand: all the game names, marked as what goes with the player says.
    pub(super) fn recall(&mut self) {
        if std::mem::replace(&mut self.level.told.objectives, true) {
            return;
        }
        if self.world.objectives.list.is_empty() {
            self.world.objectives.list = all(self.assets);
        }
        for o in &mut self.world.objectives.list {
            let bits = match self.world.game_vars.get(&format!("{KEPT}{}", o.name)) {
                Some(Value::Float(bits)) => *bits as u8,
                _ => 0,
            };
            (o.shown, o.complete, o.failed) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
        }
    }

    fn keep(&mut self) {
        self.world.game_vars.retain(|name, _| !name.starts_with(KEPT));
        for o in &self.world.objectives.list {
            let bits = u8::from(o.shown) | u8::from(o.complete) << 1 | u8::from(o.failed) << 2;
            if bits != 0 {
                self.world.game_vars.insert(format!("{KEPT}{}", o.name), Value::Float(bits.into()));
            }
        }
    }

    fn objective(&mut self, me: usize, key: &str, name: &str) {
        let what = key.rsplit_once('_').map_or(key, |(_, what)| what);
        if what == "CLEARALL" {
            for o in &mut self.world.objectives.list {
                (o.shown, o.complete, o.failed) = (false, false, false);
            }
        } else if !self.world.objectives.list.iter().any(|o| o.name.eq_ignore_ascii_case(name)) {
            self.wrong(me, format!("there is no objective {name}"));
        } else {
            match what {
                "SHOW" => self.world.objectives.show(name, true),
                "HIDE" => self.world.objectives.show(name, false),
                "SUCCEEDED" => self.world.objectives.complete(name, true),
                "FAILED" => self.world.objectives.fail(name, true),
                _ => undone(self.world, format!("set {key}")),
            }
        }
        self.keep();
    }

    /// A text given as it is, or by a key of the level's own file.
    pub(super) fn worded(&mut self, me: usize, text: &str) -> Option<String> {
        if !text.starts_with('@') {
            return Some(text.to_owned());
        }
        let file = read(self.assets, &format!("real_scripts/{}/extra.pre", self.world.map_name)).unwrap_or_default();
        let found = pairs(&file).find(|(key, _)| key.eq_ignore_ascii_case(text)).map(|(_, words)| words);
        if found.is_none() {
            self.wrong(me, format!("the level has no text {text}"));
        }
        found
    }

    pub(super) fn mission(&mut self, me: usize, key: &str, text: &str) {
        let now = self.world.time;
        let number = text.trim().parse::<f32>().ok().filter(|n| n.is_finite());
        let none = text.is_empty() || text.eq_ignore_ascii_case("null");
        match key {
            _ if key.starts_with("SET_OBJECTIVE_") || key.starts_with("SET_TACTICAL_") => {
                self.recall();
                self.objective(me, key, text);
            }
            "SET_LCARSTEXT" => {
                if let Some(words) = self.worded(me, text) {
                    let seconds = 3. + rows(&words).len() as f32;
                    print(self.world, &words, seconds);
                }
            }
            "SET_SCROLLTEXT" => {
                let scene = self.level.kept.camera.on;
                self.level.kept.mission.scroll = self.worded(me, text).map(|text| Scroll { from: now, text, scene });
            }
            "SET_MISSIONSTATUSTIME" => self.level.kept.mission.status_for = number.map(|ms| ms / 1000.).filter(|s| *s > 0.),
            "SET_MISSIONSTATUSTEXT" => {
                let line = FAILURES.iter().find(|(name, _)| name.eq_ignore_ascii_case(text)).map(|(_, line)| *line);
                let file = read(self.assets, TEXTS).unwrap_or_default();
                match line.and_then(|line| crate::bsp::tokens(&file).ok()?.into_iter().nth(line)) {
                    Some(words) => {
                        let seconds = self.level.kept.mission.status_for.unwrap_or(STATUS);
                        print(self.world, &words, seconds);
                    }
                    None => self.wrong(me, format!("there is no status {text}")),
                }
            }
            // One at a time for the whole level (assumed): the scripts call it off from elsewhere.
            "SET_DELAYEDSCRIPT" => self.level.kept.mission.delayed = (!none).then(|| Delayed { who: me, script: text.to_owned(), at: None }),
            "SET_DELAYSCRIPTTIME" => {
                if let Some(delayed) = &mut self.level.kept.mission.delayed {
                    delayed.at = number.filter(|ms| *ms >= 0.).map(|ms| now + ms / 1000.);
                }
            }
            "SET_TIMESCALE" => match number {
                Some(n) => self.world.time_scale = Some(n.clamp(0.05, 10.)).filter(|n| *n != 1.),
                None => self.wrong(me, format!("{key} is given {text}")),
            },
            _ => undone(self.world, format!("set {key}")),
        }
    }

    /// Each tick: the music asked for, a script whose time has come, and a long text moving on.
    pub(super) fn tell(&mut self, machine: &mut super::Machine) {
        let now = self.world.time;
        if !std::mem::replace(&mut self.level.told.music, true) {
            self.music();
        }
        if self.level.kept.mission.delayed.as_ref().is_some_and(|d| d.at.is_some_and(|at| at <= now)) {
            if let Some(delayed) = self.level.kept.mission.delayed.take() {
                self.start(machine, delayed.who, &delayed.script);
            }
        }
        let on = self.level.kept.camera.on;
        if let Some(scroll) = &self.level.kept.mission.scroll {
            let all = rows(&scroll.text);
            // Rows come on at the foot and go off at the head.
            let come = ((now - scroll.from) / CRAWL) as usize + 1;
            let first = come.saturating_sub(WINDOW);
            if first >= all.len() || scroll.scene && !on {
                self.level.kept.mission.scroll = None;
                self.world.centerprint = None;
            } else {
                self.world.centerprint = Some((all[first..come.min(all.len())].join("\n"), now + 0.2));
            }
        }
    }

    /// A `target_play_music` set off.
    pub(super) fn play_music(&mut self, id: usize) {
        if let Some(music) = named(self.world, id, "music") {
            self.level.kept.mission.music = Some(music);
            self.music();
        }
    }

    /// Ask for the files of the piece: an opening and what follows, or the one.
    fn music(&mut self) {
        let Some(music) = self.level.kept.mission.music.clone() else { return };
        let mut files = Vec::new();
        for name in music.replace('\\', "/").split_whitespace() {
            match [name.to_owned(), format!("{name}.mp3"), format!("{name}.wav")].into_iter().find(|path| self.assets.contains(path)) {
                Some(path) => files.push(path.to_ascii_lowercase()),
                None => self.say(format!("there is no music {name}")),
            }
        }
        if !files.is_empty() {
            if self.trace {
                println!("script {:8.2} music {}", self.world.time, files.join(" "));
            }
            self.world.events.push(Event::Music(files.join(" ")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::ibi::made::{say, wait};
    use super::super::tests::{Play, RUNNER, START};
    use super::*;
    use crate::arena::script::world::Event;

    const OBJECTIVES: &str = "// made\nOBJ_FIRST\t\t\"Find the first thing.\"\nOBJ_SECOND \"Find // the second.\"\n";
    const NOTES: &str = "TACT_ONE\t \"They adapt.\"\n";
    const FILES: &[(&str, &str)] = &[("ext_data/objectives.dat", OBJECTIVES), ("ext_data/tactical.dat", NOTES)];

    fn level(name: &str, entities: &[&[(&str, &str)]], files: &[(&str, &str)], script: Vec<super::super::super::ibi::made::Block>) -> Play {
        let mut play = Play::with(name, entities, &[("a", script), ("late", vec![say(29, &["too late"])])], files);
        play.world.map_name = "made".into();
        play
    }
    fn state(play: &Play, name: &str) -> (bool, bool, bool) {
        let o = play.world.objectives.list.iter().find(|o| o.name == name).unwrap();
        (o.shown, o.complete, o.failed)
    }
    fn text(play: &Play) -> &str {
        play.world.centerprint.as_ref().map_or("", |p| &p.0)
    }

    /// TC-6 (R-EF-004.C5): scripts show, complete, fail and hide objectives and tactical notes.
    #[test]
    fn scripts_work_the_objectives_and_notes() {
        let script = vec![
            say(26, &["SET_OBJECTIVE_SHOW", "OBJ_FIRST"]),
            say(26, &["SET_OBJECTIVE_SHOW", "OBJ_SECOND"]),
            say(26, &["SET_TACTICAL_SHOW", "TACT_ONE"]),
            say(26, &["SET_OBJECTIVE_SUCCEEDED", "OBJ_FIRST"]),
            wait(1000.),
            say(26, &["SET_OBJECTIVE_FAILED", "OBJ_SECOND"]),
            say(26, &["SET_TACTICAL_HIDE", "TACT_ONE"]),
            say(26, &["SET_OBJECTIVE_HIDE", "OBJ_FIRST"]),
            wait(1000.),
            say(26, &["SET_OBJECTIVE_CLEARALL", "DEFAULT"]),
        ];
        let mut play = level("objectives", &[START, RUNNER], FILES, script);
        play.go(0.5);
        assert_eq!(state(&play, "obj_first"), (true, true, false));
        assert_eq!(state(&play, "obj_second"), (true, false, false));
        assert_eq!(play.world.objectives.list[1].text, "Find // the second.");
        let note = &play.world.objectives.list[2];
        assert_eq!((note.text.as_str(), note.shown), ("Tactical: They adapt.", true));
        assert!(play.world.objectives.news && play.world.deferred.is_empty());
        play.go(1.);
        assert_eq!(state(&play, "obj_second"), (true, false, true));
        assert_eq!(state(&play, "obj_first"), (false, true, false));
        assert!(!state(&play, "tact_one").0);
        play.go(1.);
        assert!(play.world.objectives.list.iter().all(|o| !o.shown && !o.complete && !o.failed));
    }

    /// TC-6 (C5): what stands goes with the player to the next level and into a saved game.
    #[test]
    fn objectives_are_saved_and_go_with_the_player() {
        let script = vec![say(26, &["SET_OBJECTIVE_SHOW", "OBJ_SECOND"]), say(26, &["SET_OBJECTIVE_SUCCEEDED", "OBJ_SECOND"])];
        let mut play = level("carried", &[START, RUNNER], FILES, script);
        play.go(0.5);
        let save = crate::arena::script::savestate::capture(&play.world, None, "m", play.feet, 0., 0., Vec::new());
        assert_eq!(save.objectives.list.iter().filter(|o| o.shown && o.complete).count(), 1);
        let mut next = level("next", &[START], FILES, Vec::new());
        next.world.game_vars = play.world.game_vars.clone();
        next.go(0.2);
        assert_eq!(state(&next, "obj_second"), (true, true, false));
        assert_eq!(state(&next, "obj_first"), (false, false, false));
    }

    /// TC-6 (C6): a text named by a key is the level's own, wrapped; a long one scrolls.
    #[test]
    fn texts_are_looked_up_in_the_levels_file() {
        let long = "word ".repeat(200);
        let extra = format!("@endlevel\t\"Entering New Area.\"\n\"@Scrolling1\"  \"{long}\\nThe end.\"\nsound/a.wav \"no\"\n");
        let files = [("real_scripts/made/extra.pre", extra.as_str())];
        let script = vec![say(26, &["SET_LCARSTEXT", "@ENDLEVEL"]), wait(8000.), say(26, &["SET_SCROLLTEXT", "@scrolling1"])];
        let mut play = level("texts", &[START, RUNNER], &files, script);
        play.go(0.5);
        assert_eq!(text(&play), "Entering New Area.");
        play.go(8.);
        let first = text(&play).to_owned();
        assert!(first.starts_with("word") && first.lines().all(|l| l.len() <= WIDTH), "{first:?}");
        play.go(16.);
        assert!(text(&play).lines().count() == WINDOW && text(&play) != "", "{:?}", text(&play));
        play.go(40.);
        assert!(play.world.centerprint.as_ref().is_none_or(|p| p.1 <= play.world.time));
    }

    /// TC-6 (C6): a mission's failure is named, and a `target_print` and a trigger's message show.
    #[test]
    fn failures_and_messages_are_shown() {
        let texts: String = (0..40).map(|n| format!("\"line {n}\"\n")).collect();
        let files = [("ext_data/sp_ingametext.dat", texts.as_str())];
        let world = [START, RUNNER, &[("classname", "target_print"), ("targetname", "say"), ("message", "Good job.")][..], &[("classname", "trigger_multiple"), ("targetname", "stop"), ("message", "Not here.")]];
        let script = vec![say(26, &["SET_MISSIONSTATUSTIME", "10000"]), say(26, &["SET_MISSIONSTATUSTEXT", "STAT_YOUCAUSEDDEATHOFTEAMMATE"])];
        let mut play = level("failures", &world, &files, script);
        play.go(0.5);
        assert_eq!(text(&play), "line 31");
        assert!(play.world.centerprint.as_ref().unwrap().1 > play.world.time + 8.);
        for (name, shown) in [("say", "Good job."), ("stop", "Not here.")] {
            play.world.fire_named(name, None);
            play.go(0.1);
            assert_eq!(text(&play), shown);
        }
    }

    /// TC-6 (C7): the map's piece plays, and a `target_play_music` gives an opening and what follows.
    #[test]
    fn the_levels_music_is_asked_for_by_file() {
        let world = [
            &[("classname", "worldspawn"), ("music", "music\\area\\one")][..],
            START,
            &[("classname", "target_play_music"), ("targetname", "win"), ("music", "music/win.mp3 music/two")],
        ];
        let files = [("music/area/one.mp3", "x"), ("music/win.mp3", "x"), ("music/two.wav", "x")];
        let mut play = level("music", &world, &files, Vec::new());
        let asked = |play: &mut Play| play.world.events.drain(..).filter_map(|e| if let Event::Music(m) = e { Some(m) } else { None }).collect::<Vec<_>>();
        play.go(0.3);
        assert_eq!(asked(&mut play), ["music/area/one.mp3"]);
        play.world.fire_named("win", None);
        play.go(0.3);
        assert_eq!(asked(&mut play), ["music/win.mp3 music/two.wav"]);
    }

    /// TC-6 (C8): a script set for later runs when its time comes, unless called off.
    #[test]
    fn a_delayed_script_runs_unless_called_off() {
        for off in [None, Some(("SET_DELAYEDSCRIPT", "NULL")), Some(("SET_DELAYSCRIPTTIME", "-1"))] {
            let mut script = vec![say(26, &["SET_DELAYEDSCRIPT", "late"]), say(26, &["SET_DELAYSCRIPTTIME", "1000"]), wait(200.)];
            script.extend(off.map(|(key, value)| say(26, &[key, value])));
            let mut play = level("delayed", &[START, RUNNER], &[], script);
            play.go(0.8);
            assert_eq!(text(&play), "");
            play.go(0.8);
            assert_eq!(text(&play), if off.is_none() { "too late" } else { "" }, "{off:?}");
        }
    }

    /// TC-6 (C8): scripts slow time and let it go.
    #[test]
    fn scripts_slow_time() {
        let script = vec![say(26, &["SET_TIMESCALE", "0.25"]), wait(500.), say(26, &["SET_TIMESCALE", "1.0"])];
        let mut play = level("slow", &[START, RUNNER], &[], script);
        play.go(0.2);
        assert_eq!(play.world.time_scale, Some(0.25));
        play.go(1.);
        assert_eq!(play.world.time_scale, None);
    }
}
