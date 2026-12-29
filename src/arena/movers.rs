//! Doors and other brush entities a map defines, from the map's own keys. Level scripts lock,
//! open and close them through commands; everything else solid is the script world's.
use crate::bsp::Bsp;
use crate::collision::Collider;
use anyhow::Result;
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Closed,
    Opening,
    Open { remaining: f32 },
    Closing,
}

#[derive(Debug)]
pub struct Door {
    pub model: usize,
    pub direction: Vec3,
    pub travel: f32,
    pub speed: f32,
    /// Seconds open before closing again; negative stays open.
    pub wait: f32,
    pub position: f32,
    pub state: State,
    pub min: Vec3,
    pub max: Vec3,
    pub sound_move: Option<String>,
    pub sound_stop: Option<String>,
    /// Heard for as long as it moves, in a game that has such a sound.
    pub sound_loop: Option<String>,
    /// Doors that share one open and close together, whether or not they touch.
    pub team: Option<String>,
    /// Where a script has taken it, from where the map put it.
    pub moved: Vec3,
    /// On its way there.
    pub glide: Option<Glide>,
    /// What it sounds when someone uses it (`noise`, set by scripts: m3l1b's locked doors).
    pub noise: Option<String>,
    /// Opens when someone comes near. Otherwise it waits for a trigger, a script or the use key.
    pub auto: bool,
    /// Opened by something else (a panel's trigger, a script), so the use key only finds it shut.
    pub elsewhere: bool,
    pub locked: bool,
    /// Moves alone, whatever it touches.
    pub alone: bool,
    /// Fired while open, it closes.
    pub fired_shut: bool,
    /// Told to open, by a script or the use key; cleared once it starts.
    pub requested: bool,
    /// Takes whoever stands on it along, in a game that says so.
    pub carries: bool,
    /// What a game's own rules for approach and harm add, if it has them.
    pub manner: Option<super::approach::Manner>,
    pub collider: Collider,
}

/// A move a script has a door make, and how long of it is left.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    pub from: Vec3,
    pub to: Vec3,
    pub time: f32,
    pub left: f32,
}

/// `spawnflags` bit on doors that open as someone approaches. Inferred: most doors have it,
/// including ordinary corridor doors no script ever names.
const DOOR_AUTO_OPEN: u32 = 64;

/// `spawnflags` bit on doors that something else opens. The use key opens only doors with neither
/// this nor `DOOR_AUTO_OPEN` (gamex86.dll `0x101c19a4`).
const DOOR_ELSEWHERE: u32 = 128;

/// `spawnflags` bit on doors that move alone though they touch another. Inferred: Quake's "don't
/// link", and the maps set it on touching doors that must part (m8l2b's rune slabs, m4l1a's
/// lockers, m7l1a's gate) but not on a doorway's two leaves.
const DOOR_ALONE: u32 = 4;

/// What using a door did.
#[derive(Debug, PartialEq)]
pub enum Used {
    Nothing,
    /// It moves, one way or the other.
    Moves,
    /// Shut, and not for this to open.
    Shut,
}

/// `spawnflags` bit on doors that stay open until told to close (gamex86.dll `0x101c0a83`): m3l1a's
/// airlock and cargo bay doors, m3l1b's turbolift, m6l0's transporter room.
const DOOR_TOGGLE: u32 = 32;

/// `spawnflags` bits on doors that close when fired again while open (gamex86.dll DoorFire,
/// `0x101c2316`): m8l1b's staircases, lowered as the level starts and raised by a second `trigger`.
const DOOR_FIRED_SHUT: u32 = DOOR_TOGGLE | 1;

/// Seconds a door stays open: none for a door that waits to be closed, else its `wait` (3 s
/// without one).
fn door_wait(flags: u32, wait: Option<f32>) -> f32 {
    if flags & DOOR_TOGGLE != 0 {
        -1.
    } else {
        wait.unwrap_or(3.)
    }
}

/// A map angle: yaw in degrees, with -1 up and -2 down.
pub fn direction(angle: f32) -> Vec3 {
    match angle {
        a if a == -1. => Vec3::Z,
        a if a == -2. => -Vec3::Z,
        a => vec3(a.to_radians().cos(), a.to_radians().sin(), 0.),
    }
}

/// How far a door slides: its own extent along its direction, less the part left showing.
pub fn travel(min: Vec3, max: Vec3, direction: Vec3, lip: f32) -> f32 {
    ((max - min) * direction.abs()).element_sum().abs() - lip
}

impl Door {
    pub fn state_code(&self) -> u8 {
        match self.state {
            State::Closed => 0,
            State::Opening => 1,
            State::Open { .. } => 2,
            State::Closing => 3,
        }
    }
    pub fn state_remaining(&self) -> f32 {
        if let State::Open { remaining } = self.state { remaining } else { 0. }
    }
    pub fn set_state(&mut self, code: u8, remaining: f32) {
        self.state = match code {
            1 => State::Opening,
            2 => State::Open { remaining },
            3 => State::Closing,
            _ => State::Closed,
        };
    }
    /// Someone used it: a plain door opens. One that `faced` the player as they used it also closes
    /// if it stood open, and says it is shut if something else is to open it.
    pub fn used(&mut self, faced: bool) -> Used {
        match self.state {
            State::Closed if self.elsewhere && faced => Used::Shut,
            State::Closed | State::Closing if !(self.locked || self.auto || self.elsewhere) => {
                self.requested = true;
                Used::Moves
            }
            State::Open { .. } if faced && !(self.locked || self.auto || self.elsewhere) => {
                self.requested = false;
                self.state = State::Closing;
                Used::Moves
            }
            _ => Used::Nothing,
        }
    }
    pub fn offset(&self) -> Vec3 {
        self.moved + self.direction * self.position
    }
    /// Taken somewhere by a script, shut, in some seconds or at once.
    pub fn shift(&mut self, to: Vec3, seconds: f32) {
        let from = self.offset();
        (self.position, self.state, self.requested) = (0., State::Closed, false);
        self.moved = if seconds > 0. { from } else { to };
        self.glide = (seconds > 0.).then_some(Glide { from, to, time: seconds, left: seconds });
    }
    /// Advance one step. Returns the sound to start at this moment, if any.
    pub fn tick(&mut self, dt: f32, wanted: bool, blocked: bool) -> Option<&str> {
        if let Some(glide) = &mut self.glide {
            glide.left = (glide.left - dt).max(0.);
            self.moved = glide.to.lerp(glide.from, glide.left / glide.time);
            if glide.left > 0. {
                return None;
            }
            self.glide = None;
            return self.sound_stop.as_deref();
        }
        match self.state {
            State::Closed => {
                if self.manner.as_mut().map_or(wanted, |m| m.ready(dt, wanted)) {
                    if let Some(manner) = &mut self.manner {
                        manner.note(super::approach::STARTED);
                    }
                    self.state = State::Opening;
                    return self.sound_move.as_deref();
                }
            }
            State::Opening => {
                self.position = (self.position + self.speed * dt).min(self.travel);
                if self.position >= self.travel {
                    self.state = State::Open { remaining: self.wait };
                    if let Some(manner) = &mut self.manner {
                        manner.note(super::approach::OPENED);
                    }
                    return self.sound_stop.as_deref();
                }
            }
            State::Open { remaining } => {
                if remaining >= 0. {
                    let remaining = remaining - dt;
                    if remaining <= 0. && !wanted {
                        self.state = State::Closing;
                        return self.sound_move.as_deref();
                    }
                    self.state = State::Open { remaining: remaining.max(0.) };
                }
            }
            State::Closing => {
                if wanted || blocked {
                    self.state = State::Opening;
                    return self.sound_move.as_deref();
                }
                self.position = (self.position - self.speed * dt).max(0.);
                if self.position <= 0. {
                    self.state = State::Closed;
                    if let Some(manner) = &mut self.manner {
                        manner.note(super::approach::SHUT);
                    }
                    return self.sound_stop.as_deref();
                }
            }
        }
        None
    }
    /// Something it can't go past: it goes back from where it was, at `was`. Nothing for one a
    /// script is taking somewhere.
    pub fn back_off(&mut self, was: f32) {
        if self.glide.is_none() {
            self.state = if self.position > was { State::Closing } else { State::Opening };
            self.position = was;
        }
    }
    pub fn moving(&self) -> bool {
        self.glide.is_some() || matches!(self.state, State::Opening | State::Closing)
    }
}

pub struct Movers {
    pub doors: Vec<Door>,
    pub teleports: Vec<(Vec3, Vec3, Vec3)>,
    pub level_exits: Vec<(Vec3, Vec3, String)>,
}

fn float(e: &std::collections::BTreeMap<String, String>, key: &str) -> Option<f32> {
    e.get(key).and_then(|v| v.parse().ok()).filter(|v: &f32| v.is_finite())
}

impl Movers {
    pub fn load(map: &Bsp) -> Result<Self> {
        let mut result = Self { doors: vec![], teleports: vec![], level_exits: vec![] };
        for e in &map.entities {
            let class = e.get("classname").map(String::as_str).unwrap_or("");
            let Some(index) = e
                .get("model")
                .and_then(|m| m.strip_prefix('*'))
                .and_then(|m| m.parse::<usize>().ok())
                .filter(|&i| i < map.models.len())
            else {
                continue;
            };
            let model = &map.models[index];
            let (min, max) = (model.min, model.max);
            match class {
                "func_door" => {
                    // A model with an origin brush keeps its bounds about that origin, not where
                    // it stands (m4l1a's `jimmyjuicer` door): its brushes say where it is.
                    let collider = Collider::model_and_patches(map, index)?;
                    let (min, max) = collider.extent().unwrap_or((min, max));
                    let direction = direction(float(e, "angle").unwrap_or(0.));
                    let flags = e.get("spawnflags").and_then(|f| f.parse::<u32>().ok()).unwrap_or(0);
                    result.doors.push(Door {
                        model: index,
                        direction,
                        travel: travel(min, max, direction, float(e, "lip").unwrap_or(8.)).max(0.),
                        speed: float(e, "speed").filter(|s| *s > 0.).unwrap_or(100.),
                        wait: door_wait(flags, float(e, "wait")),
                        position: 0.,
                        state: State::Closed,
                        min,
                        max,
                        sound_move: e.get("sound_move").cloned(),
                        sound_stop: e.get("sound_stop").cloned(),
                        sound_loop: None,
                        team: None,
                        moved: Vec3::ZERO,
                        glide: None,
                        auto: flags & DOOR_AUTO_OPEN != 0,
                        elsewhere: flags & DOOR_ELSEWHERE != 0,
                        locked: e.contains_key("lock"),
                        alone: flags & DOOR_ALONE != 0,
                        fired_shut: flags & DOOR_FIRED_SHUT != 0,
                        noise: None,
                        requested: false,
                        carries: false,
                        manner: None,
                        collider,
                    });
                }
                "trigger_changelevel" => {
                    if let Some(next) = e.get("map") {
                        result.level_exits.push((min, max, next.clone()));
                    }
                }
                "trigger_teleport" => {
                    let destination = e
                        .get("target")
                        .and_then(|target| {
                            map.entities.iter().find(|d| d.get("targetname") == Some(target))
                        })
                        .and_then(|d| d.get("origin"))
                        .and_then(|o| crate::bsp::vector(o));
                    if let Some(destination) = destination {
                        result.teleports.push((min, max, destination));
                    }
                }
                _ => {}
            }
        }
        Ok(result)
    }
    /// The solid shapes, as they stand now, of the doors that are `solid` (told by model).
    pub fn colliders(&self, solid: impl Fn(usize) -> bool) -> Vec<Collider> {
        self.doors.iter().filter(|d| solid(d.model)).map(Door::shape).collect()
    }
    /// How far an inline model's door has slid; zero for anything that isn't a door.
    pub fn slide(&self, model: usize) -> Vec3 {
        self.doors.iter().find(|d| d.model == model).map_or(Vec3::ZERO, Door::offset)
    }
    /// A door and those that open and close with it: the ones its closed shape touches, and theirs
    /// in turn. Often only one leaf of a doorway has a name for its panel to open (m7l2a).
    pub fn linked(&self, model: usize) -> Vec<usize> {
        let Some(first) = self.doors.iter().position(|d| d.model == model) else { return vec![] };
        if let Some(team) = &self.doors[first].team {
            return (0..self.doors.len()).filter(|&i| self.doors[i].team.as_ref() == Some(team)).collect();
        }
        let mut found = vec![first];
        let mut next = 0;
        while next < found.len() {
            let door = &self.doors[found[next]];
            next += 1;
            if door.alone {
                continue;
            }
            for (i, other) in self.doors.iter().enumerate() {
                let touching = other.min.cmple(door.max + Vec3::ONE).all() && other.max.cmpge(door.min - Vec3::ONE).all();
                if touching && !other.alone && other.team.is_none() && !found.contains(&i) {
                    found.push(i);
                }
            }
        }
        found
    }
    /// The doors a use counts as facing: those it faced, and, where one of them stands open and may
    /// be shut, the open leaves linked to it, so a doorway shuts as one (gamex86.dll `0x101c19a4`
    /// hands a use of any leaf to the first). A team's doors are left to what made the team.
    pub fn faced_with(&self, faced: &[bool]) -> Vec<bool> {
        let shuts = |d: &Door| matches!(d.state, State::Open { .. }) && !(d.locked || d.auto || d.elsewhere);
        let mut with = faced.to_vec();
        for (door, _) in self.doors.iter().zip(faced).filter(|(d, &f)| f && d.team.is_none() && shuts(d)) {
            for i in self.linked(door.model) {
                with[i] |= shuts(&self.doors[i]);
            }
        }
        with
    }
    /// Told to open, with the doors linked to it. One that stands open starts its wait over
    /// (gamex86.dll `0x101c11b8`), so a door opened just before it would shut doesn't.
    pub fn open(&mut self, model: usize) {
        for i in self.linked(model) {
            let door = &mut self.doors[i];
            door.requested = true;
            if let State::Open { remaining } = &mut door.state {
                if *remaining >= 0. {
                    *remaining = door.wait;
                }
            }
        }
    }
    /// Fired by a trigger or a script's `trigger`: opens, or closes if it stands open and is one that
    /// does. `fired` holds the doors fired at the same moment, so that a doorway whose leaves are all
    /// fired moves once.
    pub fn fire(&mut self, model: usize, fired: &mut Vec<usize>) {
        if fired.contains(&model) {
            return;
        }
        let Some(door) = self.doors.iter().find(|d| d.model == model) else { return };
        let shut = door.fired_shut && matches!(door.state, State::Open { .. } | State::Opening);
        fired.extend(self.linked(model).into_iter().map(|i| self.doors[i].model));
        if shut {
            self.close(model);
        } else {
            self.open(model);
        }
    }
    /// Told to close, with the doors linked to it.
    pub fn close(&mut self, model: usize) {
        for i in self.linked(model) {
            let door = &mut self.doors[i];
            door.requested = false;
            door.position = door.position.max(0.);
            if door.state != State::Closed {
                door.state = State::Closing;
            }
        }
    }
    pub fn door_mut(&mut self, model: usize) -> Option<&mut Door> {
        self.doors.iter_mut().find(|d| d.model == model)
    }
}

/// Inside a box grown by `margin`. Triggers and door sensors both use it.
pub fn near(point: Vec3, min: Vec3, max: Vec3, margin: f32) -> bool {
    point.cmpge(min - Vec3::splat(margin)).all() && point.cmple(max + Vec3::splat(margin)).all()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_angles_follow_the_engine_convention() {
        assert_eq!(direction(-1.), Vec3::Z);
        assert_eq!(direction(-2.), -Vec3::Z);
        assert!((direction(90.) - Vec3::Y).length() < 1e-5);
    }
    #[test]
    fn a_toggle_door_stays_open_and_others_keep_their_wait() {
        assert_eq!(door_wait(160, None), -1.);
        assert_eq!(door_wait(164, Some(10.)), -1.);
        assert_eq!(door_wait(64, None), 3.);
        assert_eq!(door_wait(128, Some(-1.)), -1.);
        assert_eq!(door_wait(0, Some(5.)), 5.);
    }
    #[test]
    fn a_door_slides_its_extent_less_the_lip() {
        let t = travel(Vec3::ZERO, vec3(64., 8., 96.), Vec3::X, 8.);
        assert_eq!(t, 56.);
        assert_eq!(travel(Vec3::ZERO, vec3(64., 8., 96.), Vec3::Z, 0.), 96.);
    }
    fn door() -> Door {
        Door {
            model: 1,
            direction: Vec3::X,
            travel: 10.,
            speed: 10.,
            wait: 1.,
            position: 0.,
            state: State::Closed,
            min: Vec3::ZERO,
            max: Vec3::ONE,
            sound_move: Some("move".into()),
            sound_stop: Some("stop".into()),
            sound_loop: None,
            team: None,
            moved: Vec3::ZERO,
            glide: None,
            auto: true,
            elsewhere: false,
            locked: false,
            alone: false,
            fired_shut: false,
            noise: None,
            requested: false, carries: false,
            manner: None,
            collider: Collider::fixture(Vec3::ZERO, Vec3::ONE),
        }
    }
    #[test]
    fn a_door_a_script_has_done_away_with_blocks_nobody() {
        let m = Movers { doors: vec![door(), Door { model: 2, ..door() }], teleports: vec![], level_exits: vec![] };
        assert_eq!(m.colliders(|_| true).len(), 2);
        assert_eq!(m.colliders(|model| model != 2).len(), 1);
    }
    #[test]
    fn firing_an_open_toggle_door_shuts_it_once_for_all_its_leaves() {
        let leaf = |model, fired_shut| Door { model, fired_shut, auto: false, wait: -1., ..door() };
        for toggles in [true, false] {
            let mut m = Movers { doors: vec![leaf(1, toggles), leaf(2, toggles)], teleports: vec![], level_exits: vec![] };
            let mut fire = |m: &mut Movers| {
                let mut fired = vec![];
                m.fire(1, &mut fired);
                m.fire(2, &mut fired);
            };
            fire(&mut m);
            assert!(m.doors.iter().all(|d| d.requested), "both leaves open");
            m.doors.iter_mut().for_each(|d| d.state = State::Open { remaining: -1. });
            fire(&mut m);
            assert_eq!(m.doors.iter().all(|d| d.state == State::Closing), toggles);
        }
    }
    #[test]
    fn a_door_opened_again_while_open_starts_its_wait_over() {
        let mut m = Movers { doors: vec![door(), Door { model: 2, wait: -1., ..door() }], teleports: vec![], level_exits: vec![] };
        m.doors[0].state = State::Open { remaining: 0.1 };
        m.doors[1].state = State::Open { remaining: -1. };
        m.open(1);
        m.open(2);
        assert_eq!((m.doors[0].state, m.doors[1].state), (State::Open { remaining: m.doors[0].wait }, State::Open { remaining: -1. }));
    }
    #[test]
    fn a_door_opens_waits_closes_and_says_so() {
        let mut d = door();
        assert_eq!(d.tick(0.1, false, false), None);
        assert_eq!(d.tick(0.1, true, false), Some("move"));
        for _ in 0..9 {
            assert_eq!(d.tick(0.1, false, false), None);
        }
        assert_eq!(d.tick(0.11, false, false), Some("stop"));
        assert!(matches!(d.state, State::Open { .. }));
        assert_eq!(d.tick(1.01, false, false), Some("move"));
        assert_eq!(d.state, State::Closing);
        for _ in 0..12 {
            d.tick(0.1, false, false);
        }
        assert_eq!(d.state, State::Closed);
        assert_eq!(d.position, 0.);
    }
    #[test]
    fn touching_leaves_open_together_unless_marked_alone() {
        let leaf = |model: usize, x: f32, alone: bool| Door { model, min: vec3(x, 0., 0.), max: vec3(x + 10., 4., 90.), alone, ..door() };
        let mut m = Movers { doors: vec![leaf(1, 0., false), leaf(2, 10., false), leaf(3, 40., false), leaf(4, 20., true)], teleports: vec![], level_exits: vec![] };
        m.open(1);
        assert_eq!(m.doors.iter().map(|d| d.requested).collect::<Vec<_>>(), [true, true, false, false]);
        m.open(4);
        assert!(!m.doors[2].requested && m.doors[3].requested, "one marked alone takes nothing with it");
        m.doors[1].state = State::Open { remaining: -1. };
        m.close(1);
        assert_eq!((m.doors[0].state, m.doors[1].state, m.doors[1].requested), (State::Closed, State::Closing, false));
    }
    /// TC (R-EF2-010): Use on one leaf of an open doorway shuts both; other doors as before.
    #[test]
    fn use_shuts_every_leaf_of_an_open_doorway() {
        let leaf = |model: usize, x: f32| Door { model, auto: false, wait: -1., state: State::Open { remaining: -1. }, min: vec3(x, 0., 0.), max: vec3(x + 10., 4., 90.), ..door() };
        let used = |doors: Vec<Door>, faced: &[bool]| {
            let mut m = Movers { doors, teleports: vec![], level_exits: vec![] };
            let faced = m.faced_with(faced);
            m.doors.iter_mut().zip(faced).for_each(|(d, f)| { d.used(f); });
            m.doors.iter().map(|d| d.state == State::Closing).collect::<Vec<_>>()
        };
        assert_eq!(used(vec![leaf(1, 0.), leaf(2, 10.), leaf(3, 40.)], &[true, false, false]), [true, true, false]);
        assert_eq!(used(vec![leaf(1, 0.), leaf(2, 10.)], &[false, false]), [false, false], "neither faced");
        assert_eq!(used(vec![leaf(1, 0.)], &[true]), [true], "one leaf");
        assert_eq!(used(vec![leaf(1, 0.), Door { alone: true, ..leaf(2, 10.) }], &[true, false]), [true, false]);
        let team = |m, x| Door { team: Some("t".into()), alone: true, ..leaf(m, x) };
        assert_eq!(used(vec![team(1, 0.), team(2, 10.)], &[true, false]), [true, false], "a team's doors are its game's affair");
        assert_eq!(used(vec![Door { locked: true, ..leaf(1, 0.) }, leaf(2, 10.)], &[true, false]), [false, false], "a locked leaf faced");
        // One a script holds somewhere stands as closed, and Use doesn't send it anywhere.
        let held = Door { state: State::Closed, locked: true, ..leaf(2, 10.) };
        assert_eq!(used(vec![leaf(1, 0.), held], &[true, false]), [true, false]);
    }
    #[test]
    fn use_opens_only_plain_doors() {
        let mut d = door();
        assert_eq!(d.used(true), Used::Nothing, "an approach opens it");
        d.auto = false;
        assert_eq!(d.used(false), Used::Moves);
        assert!(d.requested);
        d.state = State::Open { remaining: -1. };
        assert_eq!(d.used(false), Used::Nothing);
        assert_eq!(d.used(true), Used::Moves);
        assert_eq!(d.state, State::Closing);
        let mut d = Door { auto: false, elsewhere: true, ..door() };
        assert_eq!((d.used(false), d.used(true)), (Used::Nothing, Used::Shut));
        assert!(!d.requested);
    }
    #[test]
    fn a_door_stays_open_for_someone_near_and_reopens_when_blocked() {
        let mut d = door();
        d.tick(0.1, true, false);
        for _ in 0..11 {
            d.tick(0.1, true, false);
        }
        for _ in 0..50 {
            d.tick(0.1, true, false);
        }
        assert!(matches!(d.state, State::Open { .. }));
        d.tick(0.1, false, false);
        assert_eq!(d.state, State::Closing);
        d.tick(0.1, false, true);
        assert_eq!(d.state, State::Opening);
    }
    /// TC-2 (R-EF-004.C3): a script takes a door where it says, and it says when it gets there.
    #[test]
    fn a_script_moves_a_door() {
        let mut d = door();
        d.shift(vec3(0., 0., 20.), 1.);
        assert!(d.moving());
        assert_eq!(d.tick(0.5, true, false), None, "nothing opens it on the way");
        assert_eq!((d.offset(), d.state), (vec3(0., 0., 10.), State::Closed));
        assert_eq!(d.tick(0.6, false, false), Some("stop"));
        assert_eq!((d.offset(), d.moving()), (vec3(0., 0., 20.), false));
        d.shift(Vec3::ZERO, 0.);
        assert_eq!(d.offset(), Vec3::ZERO);
    }
    #[test]
    fn a_negative_wait_stays_open() {
        let mut d = door();
        d.wait = -1.;
        d.tick(0.1, true, false);
        for _ in 0..11 {
            d.tick(0.1, false, false);
        }
        for _ in 0..50 {
            d.tick(0.1, false, false);
        }
        assert!(matches!(d.state, State::Open { .. }));
    }
}
