//! Characters made of rigid parts (`super::figures`) who fight: they notice whoever their side is
//! against by sight and by sound, go after them past the map's points, and shoot or strike with what
//! they hold. What each can do, and which sides there are, is the game's: it gives a figure's state a
//! `Fight`, and keeps the player's side in keys of the player's entity.
//!
//! The rules a figure below doesn't give a source for are assumed.
use super::arsenal::{self, ray_box};
use super::cover::{self, Cover};
use super::figures::{self, Body, Figure, Hold, Playing, State, ABOVE_FEET};
use super::noise::{Noise, RADIUS};
use super::world::{Ent, Event, World};
use crate::assets::Assets;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use serde::{Deserialize, Serialize};

/// Keys of the player's entity: their side, the side they are against, and that nobody sees them.
pub const PLAYER_TEAM: &str = "$team";
pub const PLAYER_AGAINST: &str = "$against";
pub const PLAYER_UNSEEN: &str = "$unseen";

/// How often one looks round, in seconds.
const LOOK: f32 = 0.15;
/// One nobody has seen for so long is given up.
const GIVE_UP: f32 = 18.;
/// How long one stays turned to a noise it can't place.
const WARY: f32 = 10.;
/// Another enemy is taken when it is this much nearer.
const NEARER: f32 = 0.6;
/// How far off its aim one may face and still fire, in degrees.
const FACING: f32 = 10.;
/// How long after its clip begins a blow lands.
const LANDS: f32 = 0.3;
/// How long pain stops one, and how long until it shows it again.
const FLINCH: f32 = 0.5;
const PAIN_AGAIN: f32 = 1.5;
/// One going after somebody stops at this much of its reach, and looks for a way so often; or, when
/// the last way led nowhere, after this long.
const CLOSE: f32 = 0.6;
const PLAN: f32 = 1.5;
const PLAN_AGAIN: f32 = 4.;
/// How loud a noise is right beside one, to be compared with `vigilance` times `FULLY`; and how
/// much of what was heard is forgotten in a second.
const LOUD: f32 = 40.;
const FULLY: f32 = 200.;
const FORGET: f32 = 10.;

/// What it does of its own accord.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Stance {
    /// It looks for nobody, and fights only who attacks it.
    #[default]
    Quiet,
    /// It fights from where it is.
    Stands,
    /// It goes after whom it fights.
    Chases,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Attack {
    /// A line that hits at once, for so much, some of the time, straying so many degrees.
    Ray { damage: f32, chance: f32, stray: f32 },
    /// A round the shared arsenal knows by this name.
    Shot(String),
    Blow { damage: f32 },
}

/// What it fights with.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arm {
    /// The means of its harm.
    pub name: String,
    pub attack: Attack,
    pub range: f32,
    /// Shots in one go: the fewest and the most; the seconds between two of them, and after the last.
    pub burst: (u32, u32),
    pub between: f32,
    pub pause: f32,
    pub sound: String,
    /// The clips of attacking, one of which is shown each time, and of holding it ready.
    pub clips: Vec<String>,
    pub ready: Option<String>,
}

/// What takes no more harm from a weapon of the player's that has hit such as it so often.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shield {
    pub after: u32,
    pub sound: String,
    /// The weapons it never learns.
    #[serde(default)]
    pub never: Vec<String>,
}

/// How often a hit makes one show pain, of 1: a small one, and one of `from` or more.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Winces {
    pub small: f32,
    pub big: f32,
    pub from: f32,
}

/// How one fights.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Fight {
    /// How far it sees, and how far to each side and up and down of straight ahead, in degrees.
    pub sight: f32,
    pub across: f32,
    pub up: f32,
    pub hearing: f32,
    /// How much noise it takes to know who made it.
    pub vigilance: f32,
    /// Seconds before it first attacks someone new.
    pub reaction: f32,
    /// How far its aim is off, in degrees at most.
    pub error: f32,
    /// How readily it attacks: 4 whenever it can.
    pub aggression: f32,
    pub stance: Stance,
    /// It runs to whom it goes after.
    pub charges: bool,
    pub arm: Option<Arm>,
    pub pains: Vec<String>,
    /// How often it shows them; every time, if nothing says.
    #[serde(default)]
    pub winces: Option<Winces>,
    /// How often one that fights somebody else turns on the player who hurts it.
    #[serde(default)]
    pub turns: f32,
    pub shield: Option<Shield>,
    pub ignores_enemies: bool,
    pub ignores_pain: bool,
    pub holds_fire: bool,
    /// Harm leaves it a little health; or does nothing at all.
    pub undying: bool,
    pub invincible: bool,
    /// Nobody notices it.
    pub unseen: bool,
    /// It keeps the enemy it has.
    pub locked: bool,
    /// It uses the places the map has for a fight.
    #[serde(default)]
    pub cover: Option<Cover>,
    pub mind: Mind,
}

/// What it is at just now.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Mind {
    pub enemy: Option<usize>,
    /// Whether it sees that one now, when it first noticed them, and when it last saw them.
    pub sees: bool,
    noticed: f32,
    last_seen: f32,
    /// Where it heard something, and until when it looks there.
    wary: Option<(Vec3, f32)>,
    alarm: f32,
    next_look: f32,
    next_shot: f32,
    left: u32,
    off: Vec2,
    next_off: f32,
    flinches: f32,
    next_pain: f32,
    next_told: f32,
    /// When the blow it has begun lands.
    blow: Option<f32>,
    next_plan: f32,
    planned: Option<(Vec3, Vec3)>,
    /// Where the one it goes after was when it set out.
    #[serde(default)]
    sought: Vec3,
    /// What has been told of it already.
    told: Vec<Told>,
}
impl Mind {
    /// Make an enemy of someone, or of nobody.
    pub fn take(&mut self, enemy: Option<usize>, now: f32) {
        if enemy != self.enemy {
            (self.enemy, self.sees, self.noticed, self.last_seen, self.left) = (enemy, false, now, now, 0);
        }
    }
    /// It has something else in its hand.
    pub fn disarm(&mut self) {
        (self.left, self.blow) = (0, None);
    }
    /// Let something be told of it once more.
    pub fn tell_again(&mut self, what: Told) {
        self.told.retain(|t| *t != what);
    }
}

/// What a script may wait for, each told once.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Told {
    /// It has noticed something; it has an enemy; it attacks for the first time.
    Woken,
    Angered,
    Attacks,
    /// The player has hurt or killed one of their own side.
    HurtByOwn,
    KilledByOwn,
    /// The player's weapon does nothing any more to such as it.
    Adapted,
}

/// Someone who can be fought.
pub(super) struct Foe<'a> {
    pub(super) id: usize,
    low: Vec3,
    high: Vec3,
    pub(super) team: &'a str,
    pub(super) against: &'a str,
    /// A gun that stands in a box of its own, which a line to it ends at.
    stands: bool,
}
impl Foe<'_> {
    pub(super) fn middle(&self) -> Vec3 {
        (self.low + self.high) * 0.5
    }
}

/// Whether two sides fight: either is against the other, and they aren't one.
pub fn hostile((team, against): (&str, &str), (other, theirs): (&str, &str)) -> bool {
    let is = |a: &str, b: &str| !a.is_empty() && a.eq_ignore_ascii_case(b);
    !is(team, other) && (is(against, other) || is(theirs, team))
}

/// Anyone living who fights or can be fought, by the figure's state for one that is taken out of
/// the world just now; a gun that stands there too, while it is on (assumed: one switched off is
/// let be).
pub(super) fn foe(world: &World, id: usize) -> Option<Foe<'_>> {
    let e = world.ents.get(id)?;
    if id == world.player {
        let (low, high) = player_box(e.origin, crate::games::active().body);
        let key = |name| e.key(name).unwrap_or("");
        let there = world.player_health > 0. && e.key(PLAYER_UNSEEN).is_none();
        return there.then(|| Foe { id, low, high, team: key(PLAYER_TEAM), against: key(PLAYER_AGAINST), stands: false });
    }
    if e.turret.is_some() {
        let (low, high) = world.damage_bounds_of(e).filter(|_| !e.removed && !e.hidden && e.turret.as_ref().is_some_and(|aim| aim.on))?;
        let (team, against) = super::turrets::side(e)?;
        return Some(Foe { id, low, high, team, against, stands: true });
    }
    let state = &e.figure.as_ref()?.state;
    if e.removed || e.hidden || state.fight.as_ref().is_some_and(|f| f.unseen) {
        return None;
    }
    let (low, high) = figures::target(e)?;
    Some(Foe { id, low, high, team: &state.team, against: &state.enemy_team, stands: false })
}
fn player_box(feet: Vec3, body: f32) -> (Vec3, Vec3) {
    let half = crate::games::active().half_width;
    (feet - vec3(half, half, 0.), feet + vec3(half, half, body))
}
fn side(world: &World, id: usize) -> Option<(&str, &str)> {
    let e = world.ents.get(id)?;
    if id == world.player {
        return Some((e.key(PLAYER_TEAM).unwrap_or(""), e.key(PLAYER_AGAINST).unwrap_or("")));
    }
    e.figure.as_ref().map(|f| (f.state.team.as_str(), f.state.enemy_team.as_str())).or_else(|| super::turrets::side(e))
}
/// Whether two in the world are on sides that fight, and whether they are on one side.
fn fights(world: &World, a: usize, b: usize) -> bool {
    side(world, a).zip(side(world, b)).is_some_and(|(a, b)| hostile(a, b))
}
fn together(world: &World, a: usize, b: usize) -> bool {
    side(world, a).zip(side(world, b)).is_some_and(|(a, b)| !a.0.is_empty() && a.0.eq_ignore_ascii_case(b.0))
}
/// Whether this is a living character whose side is against the player's, or who is after the player
/// though its side is told to leave everyone be.
pub fn against_player(world: &World, id: usize) -> bool {
    let after = |world: &World| world.ents[id].figure.as_ref().and_then(|f| f.state.fight.as_ref()).is_some_and(|f| f.mind.enemy == Some(world.player));
    id != world.player && foe(world, id).is_some() && (fights(world, id, world.player) || after(world))
}
/// The player's body for a shot of a figure's or a turret's; nothing inside when it passes them by,
/// and nothing at all when it is neither's.
pub(super) fn body_for(world: &World, owner: usize) -> Option<Option<(Vec3, Vec3)>> {
    side(world, owner).filter(|_| owner != world.player)?;
    let feet = world.ents.get(world.player)?.origin;
    Some((!together(world, owner, world.player)).then(|| player_box(feet, crate::games::active().body)))
}

/// What one has decided to do.
enum Deed {
    Shoot { from: Vec3, ahead: Vec3 },
    Swing,
    Land,
}

/// Let everyone who fights look about them and act. Called with the solid world letting
/// characters through each other.
pub fn tick(world: &mut World, assets: &mut Assets, solid: Option<&Solid>) {
    let fighter = |e: &Ent| e.figure.as_ref().is_some_and(|f| f.state.fight.is_some());
    if !world.ents.iter().any(fighter) {
        return;
    }
    let mut planned = false;
    for id in 0..world.ents.len() {
        let e = &mut world.ents[id];
        // One a script carries, or hides, does nothing by itself.
        if e.removed || e.hidden || e.motion.is_some() {
            continue;
        }
        let Some(mut figure) = e.figure.take_if(|f| !f.state.dead && f.state.fight.is_some()) else { continue };
        let Some(mut fight) = figure.state.fight.take() else { continue };
        let mut told = Vec::new();
        let deed = think(world, solid, id, &mut figure, &mut fight, &mut planned, &mut told);
        let arm = fight.arm.clone().filter(|_| deed.is_some());
        let enemy = fight.mind.enemy;
        for what in told {
            if !fight.mind.told.contains(&what) {
                fight.mind.told.push(what);
                world.stage.told.push((id, what));
            }
        }
        figure.state.fight = Some(fight);
        world.ents[id].figure = Some(figure);
        if let Some((deed, arm)) = deed.zip(arm) {
            act(world, assets, solid, id, enemy, deed, &arm);
        }
    }
}

/// The nearest characters made of parts, for the debug dump.
pub fn report(world: &World, most: usize) -> Vec<String> {
    let Some(at) = world.ents.get(world.player).map(|e| e.origin) else { return Vec::new() };
    let mut near: Vec<(f32, usize)> = world.ents.iter().enumerate().filter(|(_, e)| !e.removed && e.figure.is_some()).map(|(id, e)| (e.origin.distance(at), id)).collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let line = |(far, id): &(f32, usize)| {
        let e = &world.ents[*id];
        let state = &e.figure.as_ref()?.state;
        let fights = state.fight.as_ref().map_or(String::new(), |f| {
            let enemy = f.mind.enemy.map_or(String::new(), |enemy| format!(" after #{enemy}{}", if f.mind.sees { ", seen" } else { "" }));
            let place = f.cover.as_ref().map_or(String::new(), |c| format!(" {:?}{}", c.doing, c.point.map_or(String::new(), |p| format!(" at place #{p}"))));
            let kneels = if state.crouched { " kneeling" } else { "" };
            format!(" {:?}{enemy}{place}{kneels}", f.stance)
        });
        let clip = |p: &Option<Playing>| p.as_ref().map_or("-".to_owned(), |p| p.clip.clone());
        Some(format!("  #{id} {} {} of {} health {:.0} holds {}{fights} clips {}/{}{}{} {far:.0} away at {:.0}", e.class, state.kind, state.team, state.health, if state.holds.is_empty() { "-" } else { &state.holds }, clip(&state.legs), clip(&state.torso), if state.dead { " dead" } else { "" }, if e.hidden { " hidden" } else { "" }, e.origin))
    };
    near.iter().take(most).filter_map(line).collect()
}

/// The degrees from one direction round to another, from -180 to 180.
fn round_to(from: f32, to: f32) -> f32 {
    (to - from + 180.).rem_euclid(360.) - 180.
}
fn yaw_of(way: Vec3) -> f32 {
    way.y.atan2(way.x).to_degrees()
}
pub(super) fn clear(solid: Option<&Solid>, from: Vec3, to: Vec3) -> bool {
    solid.is_none_or(|s| s.shot_sweep(from, to, Vec3::ZERO).fraction >= 1.)
}

fn think(world: &World, solid: Option<&Solid>, id: usize, figure: &mut Figure, fight: &mut Fight, planned: &mut bool, told: &mut Vec<Told>) -> Option<Deed> {
    let Figure { state, body } = figure;
    let (now, e) = (world.time, &world.ents[id]);
    let eye = e.origin + Vec3::Z * (state.tall() * 0.88 - ABOVE_FEET);
    let faces = yaw_of(e.rotation * Vec3::X);
    // While a scene is shown everyone in it does as the scripts say.
    let idle = world.scripts_look();
    let sent = state.walk.as_ref().is_some_and(|w| w.pursuit.is_none());
    state.facing = None;
    if now >= fight.mind.next_look {
        look(world, solid, (id, &*state), fight, eye, faces, idle, now);
    }
    let Fight { mind, arm, cover, .. } = fight;
    // What it is after may be gone since.
    let enemy = mind.enemy.and_then(|enemy| foe(world, enemy));
    if enemy.is_none() {
        mind.take(None, now);
        (mind.blow, mind.planned) = (None, None);
        if let Some(cover) = cover {
            cover.leave();
            cover::kneel(state, cover, now);
        }
        if state.follows.is_none() && state.heals.is_none() && state.walk.as_ref().is_some_and(|w| w.pursuit.is_some()) {
            state.walk = None;
        }
        if let Some((at, until)) = mind.wary {
            told.push(Told::Woken);
            if now >= until {
                mind.wary = None;
            } else if !sent && !idle && fight.stance != Stance::Quiet {
                state.facing = Some(yaw_of(at - e.origin));
            }
        }
        return None;
    }
    let enemy = enemy?;
    told.extend([Told::Woken, Told::Angered]);
    if idle {
        if let Some(cover) = cover {
            cover::stand(state, cover, now);
        }
        return None;
    }
    let aim = enemy.low.lerp(enemy.high, 0.6).with_x(enemy.middle().x).with_y(enemy.middle().y);
    let far = e.origin.distance(enemy.middle().with_z(enemy.low.z + ABOVE_FEET));
    // On its way where a script sends it, it shoots only if it is to fight.
    if mind.sees && (!sent || fight.stance != Stance::Quiet) {
        state.facing = Some(yaw_of(aim - eye));
    }
    let arm = arm.as_ref()?;
    let mut seen_to = false;
    if let Some(cover) = cover {
        if fight.stance == Stance::Chases && !matches!(arm.attack, Attack::Blow { .. }) {
            let facing = cover::Facing { sees: mind.sees, middle: enemy.middle(), head: enemy.middle().with_z(enemy.high.z - 4.), reaches: far <= arm.range, runs: fight.charges };
            seen_to = cover::step(world, solid, id, state, cover, &facing, planned);
        } else {
            cover.leave();
        }
        cover::kneel(state, cover, now);
    }
    if seen_to {
        mind.planned = None;
    } else {
        pursue(world, solid, id, state, fight.stance, fight.charges, mind, arm, &enemy, far, planned, now);
    }
    if let Some(ready) = &arm.ready {
        if state.torso.is_none() {
            state.torso = Some(Playing { clip: ready.clone(), start: now, hold: Hold::Until(now + 1.) });
        }
    }
    if let Some(lands) = mind.blow {
        if now < lands {
            return None;
        }
        mind.blow = None;
        return (far <= arm.range + 16. && mind.sees).then_some(Deed::Land);
    }
    let ready = mind.sees && !fight.holds_fire && now >= mind.flinches && now >= mind.next_shot && now >= mind.noticed + fight.reaction && far <= arm.range;
    if !ready || round_to(faces, yaw_of(aim - eye)).abs() > FACING {
        return None;
    }
    if mind.left == 0 {
        if gen_range(0., 4.) > fight.aggression {
            mind.next_shot = now + 0.2;
            return None;
        }
        mind.left = gen_range(arm.burst.0.max(1), arm.burst.1.max(arm.burst.0).max(1) + 1);
    }
    // From what it holds, unless that sticks through a wall.
    let from = body.is_some().then(|| figures::muzzle(e, &*figure)).flatten();
    let state = &mut figure.state;
    let from = from.filter(|at| clear(solid, eye, *at)).unwrap_or(eye - Vec3::Z * 6.);
    if now >= mind.next_off {
        mind.next_off = now + gen_range(0.25, 2.);
        for off in [&mut mind.off.x, &mut mind.off.y] {
            if gen_range(0., 1.) < 0.5 {
                *off = gen_range(-1., 1.) * fight.error;
            }
        }
    }
    let straight = (aim - from).normalize_or_zero();
    if !matches!(arm.attack, Attack::Blow { .. }) {
        // Not through its own.
        let first = arsenal::trace(world, solid, from, straight, from.distance(aim), id).1;
        if first.is_some_and(|other| other != enemy.id && same(world, state, other)) || past_player(world, state, &enemy, from, straight, from.distance(aim)) {
            mind.next_shot = now + 0.3;
            return None;
        }
    }
    mind.left -= 1;
    mind.next_shot = now + if mind.left == 0 { arm.pause } else { arm.between };
    told.push(Told::Attacks);
    let clip = arm.clips.get((now * 7.) as usize % arm.clips.len().max(1));
    if let Some(clip) = clip {
        show(state, figure.body.as_ref(), clip, &arm.clips, now);
    }
    if matches!(arm.attack, Attack::Blow { .. }) {
        mind.blow = Some(now + LANDS);
        return Some(Deed::Swing);
    }
    let turned = Quat::from_rotation_z(mind.off.x.to_radians()) * Quat::from_axis_angle(straight.cross(Vec3::Z).normalize_or(Vec3::Y), mind.off.y.to_radians());
    Some(Deed::Shoot { from, ahead: turned * straight })
}

fn same(world: &World, state: &State, other: usize) -> bool {
    side(world, other).is_some_and(|s| !s.0.is_empty() && s.0.eq_ignore_ascii_case(&state.team))
}
/// Whether the player, of its own side, is in its line.
fn past_player(world: &World, state: &State, enemy: &Foe, from: Vec3, ahead: Vec3, far: f32) -> bool {
    enemy.id != world.player && same(world, state, world.player) && {
        let (low, high) = player_box(world.ents[world.player].origin, crate::games::active().body);
        ray_box(from, ahead, low, high).is_some_and(|t| t < far)
    }
}

/// Show a clip of its own on its arms, and on its legs too while it stands.
fn show(state: &mut State, body: Option<&Body>, clip: &str, alike: &[String], now: f32) {
    let length = body.and_then(|b| b.length(clip)).unwrap_or(0.5).min(2.);
    let standing = !state.moving() && !state.crouched;
    let tracks = [Some(&mut state.torso), Some(&mut state.legs).filter(|_| standing)];
    for track in tracks.into_iter().flatten() {
        match track {
            // The shots of one burst are one movement.
            Some(playing) if alike.contains(&playing.clip) && now < playing.start + length => playing.hold = Hold::Until((playing.start + length).max(now + 0.25)),
            _ => *track = Some(Playing { clip: clip.to_owned(), start: now, hold: Hold::Until(now + length) }),
        }
    }
}

/// See who is there, and choose an enemy.
#[allow(clippy::too_many_arguments)]
fn look(world: &World, solid: Option<&Solid>, (id, state): (usize, &State), fight: &mut Fight, eye: Vec3, faces: f32, idle: bool, now: f32) {
    let mind = &mut fight.mind;
    // Not all at once, and what it heard fades.
    mind.next_look = now + LOOK * gen_range(0.8, 1.2);
    mind.alarm = (mind.alarm - FORGET * LOOK).max(0.);
    let mine = (state.team.as_str(), state.enemy_team.as_str());
    let looks = !idle && !fight.ignores_enemies && fight.stance != Stance::Quiet;
    if fight.ignores_enemies && !fight.locked {
        mind.take(None, now);
    }
    let sees = |foe: &Foe, whole: bool| {
        let to = foe.middle() - eye;
        if to.length() > fight.sight {
            return false;
        }
        let across = round_to(faces, yaw_of(to)).abs();
        // Its middle, its head or its feet may show.
        let points = [foe.middle(), foe.middle().with_z(foe.high.z - 4.), foe.middle().with_z(foe.low.z + 4.)];
        let up = |at: &Vec3| ((at.z - eye.z).atan2((*at - eye).truncate().length())).to_degrees().abs();
        // The line to a gun ends short of its box, which would stand in it.
        let end = |at: Vec3| {
            let ahead = (at - eye).normalize_or_zero();
            let into = ray_box(eye, ahead, foe.low, foe.high).filter(|_| foe.stands);
            into.map_or(at, |into| eye + ahead * (into - 1.).max(0.))
        };
        (whole || across <= fight.across) && points.iter().any(|at| (whole || up(at) <= fight.up) && clear(solid, eye, end(*at)))
    };
    let mut kept = None;
    if let Some(enemy) = mind.enemy {
        let there = foe(world, enemy).filter(|f| fight.locked || hostile(mine, (f.team, f.against)));
        match there {
            None => mind.take(None, now),
            Some(foe) => {
                mind.sees = sees(&foe, true);
                if mind.sees {
                    mind.last_seen = now;
                    kept = Some(foe.middle().distance(eye));
                } else if now - mind.last_seen > GIVE_UP && !fight.locked {
                    mind.take(None, now);
                }
            }
        }
    }
    if !looks || (fight.locked && mind.enemy.is_some()) {
        return;
    }
    let within = kept.map_or(fight.sight, |far| far * NEARER);
    let mut others: Vec<(f32, Foe)> = (0..world.ents.len())
        .filter(|other| *other != id && Some(*other) != mind.enemy)
        .filter_map(|other| foe(world, other))
        .filter(|f| hostile(mine, (f.team, f.against)))
        .map(|f| (f.middle().distance(eye), f))
        .filter(|(far, _)| *far <= within)
        .collect();
    others.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, foe)) = others.iter().take(6).find(|(_, foe)| sees(foe, false)) {
        mind.take(Some(foe.id), now);
        mind.sees = true;
    }
}

/// Go after an enemy it can't see or reach, and stop once it can.
#[allow(clippy::too_many_arguments)]
fn pursue(world: &World, solid: Option<&Solid>, id: usize, state: &mut State, stance: Stance, charges: bool, mind: &mut Mind, arm: &Arm, enemy: &Foe, far: f32, planned: &mut bool, now: f32) {
    let going = state.walk.as_ref().is_some_and(|w| w.pursuit.is_some());
    if stance != Stance::Chases || (state.walk.is_some() && !going) {
        return;
    }
    let near = if matches!(arm.attack, Attack::Blow { .. }) { arm.range * 0.8 } else { arm.range * CLOSE };
    if mind.sees && far <= near {
        if going {
            state.walk = None;
        }
        return;
    }
    if now < mind.next_plan || *planned {
        return;
    }
    let here = world.ents[id].origin;
    let goal = enemy.middle().with_z(enemy.low.z + ABOVE_FEET);
    if let Some((_, from)) = mind.planned.take().filter(|_| !going) {
        if from.distance(here) < 16. {
            mind.next_plan = now + PLAN_AGAIN;
            return;
        }
    } else if going && mind.sought.distance(goal) < 64. {
        return;
    }
    *planned = true;
    mind.next_plan = now + PLAN;
    mind.planned = Some((goal, here));
    mind.sought = goal;
    let place = super::spreading::place(world, solid, id, state, enemy.id, goal, near).unwrap_or(goal);
    state.go(place, figures::ways(world));
    if let Some(walk) = &mut state.walk {
        walk.pursuit = Some(charges);
    }
    // It doesn't slide along in a clip it was left standing in.
    state.legs = None;
}

fn act(world: &mut World, assets: &mut Assets, solid: Option<&Solid>, id: usize, enemy: Option<usize>, deed: Deed, arm: &Arm) {
    let at = world.ents[id].origin;
    let sound = |world: &mut World| {
        if !arm.sound.is_empty() {
            world.events.push(Event::Sound(arm.sound.clone(), at));
        }
    };
    match (deed, &arm.attack) {
        (Deed::Swing, _) => {}
        (Deed::Land, Attack::Blow { damage }) => {
            if let Some(enemy) = enemy {
                sound(world);
                world.hurt_at(enemy, *damage, Some(id), &arm.name, None);
            }
        }
        (Deed::Shoot { from, ahead }, Attack::Shot(round)) => {
            sound(world);
            arsenal::launch(world, assets, round, from, ahead, id);
            world.shot_noise(id);
        }
        (Deed::Shoot { from, ahead }, Attack::Ray { damage, chance, stray }) => {
            sound(world);
            let ahead = arsenal::stray(ahead, Vec2::splat(stray.to_radians().tan() * arm.range), arm.range);
            let (mut reach, mut who) = arsenal::trace(world, solid, from, ahead, arm.range, id);
            if let Some(Some((low, high))) = body_for(world, id) {
                if let Some(t) = ray_box(from, ahead, low, high).filter(|t| *t <= reach) {
                    (reach, who) = (t, Some(world.player));
                }
            }
            let to = from + ahead * reach;
            world.tracers.push((from, to, world.time + 0.08));
            if let Some(who) = who.filter(|_| gen_range(0., 1.) < *chance) {
                world.hurt_at(who, *damage, Some(id), &arm.name, Some(to));
            }
            world.shot_noise(id);
        }
        _ => {}
    }
}

/// A noise reaches those near it: who hears an enemy clearly knows them, and else looks there.
pub(super) fn hear(world: &mut World, noise: &Noise) {
    const EARS: Vec3 = vec3(0., 0., 48.);
    let Some(maker) = noise.maker.filter(|_| !world.scripts_look()) else { return };
    if foe(world, maker).is_none() {
        return;
    }
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let listens = |f: &Fight| f.stance != Stance::Quiet && !f.ignores_enemies && f.mind.enemy.is_none();
        let Some(earshot) = e.figure.as_ref().filter(|f| !f.state.dead && !e.removed && !e.hidden).and_then(|f| f.state.fight.as_ref()).filter(|f| listens(f)).map(|f| f.hearing) else { continue };
        let far = e.origin.distance(noise.at);
        if id == maker || far > earshot.min(RADIUS) || !(fights(world, id, maker) || together(world, id, maker)) || !world.areas.joined(noise.at + EARS, e.origin + EARS) {
            continue;
        }
        let (now, foe) = (world.time, fights(world, id, maker));
        let Some(fight) = world.ents[id].figure.as_mut().and_then(|f| f.state.fight.as_mut()) else { continue };
        fight.mind.wary = Some((noise.at, now + WARY));
        if foe {
            fight.mind.alarm += LOUD * (1. - far / earshot.max(1.));
            if fight.mind.alarm >= fight.vigilance * FULLY {
                fight.mind.take(Some(maker), now);
            }
        }
    }
}

/// Take health from a character for whoever attacks it, and let it and the level's scripts answer.
pub(super) fn harm(world: &mut World, id: usize, amount: f32, from: Option<usize>, means: &str) {
    let living = |world: &World| world.ents[id].figure.as_ref().is_some_and(|f| !f.state.dead);
    if !living(world) || amount <= 0. {
        return;
    }
    let (now, player) = (world.time, world.player);
    let by_player = from == Some(player);
    let own = from.is_some_and(|by| by != id && together(world, by, id));
    // The shots of their own side pass characters by; the player's don't.
    if own && !by_player {
        return;
    }
    let angry = from.filter(|&by| fights(world, id, by));
    let Some(f) = world.ents[id].figure.as_mut() else { return };
    let mut amount = amount;
    if let Some(fight) = &mut f.state.fight {
        if fight.invincible {
            return;
        }
        if let Some(shield) = fight.shield.as_ref().filter(|s| by_player && !s.never.iter().any(|m| m == means)) {
            let hits = world.stage.adapted.entry(means.to_owned()).or_default();
            *hits += 1;
            if *hits >= shield.after {
                if *hits == shield.after {
                    world.stage.told.push((id, Told::Adapted));
                }
                let (sound, at) = (shield.sound.clone(), world.ents[id].origin);
                world.events.push(Event::Sound(sound, at));
                return;
            }
        }
        if fight.undying {
            amount = amount.min(f.state.health - 1.).max(0.);
        }
    }
    figures::hurt(world, id, amount);
    let died = !living(world);
    world.ents[id].activator = from;
    if own {
        world.stage.told.push((id, if died { Told::KilledByOwn } else { Told::HurtByOwn }));
    }
    let at = world.ents[id].origin;
    if died {
        world.stage.harmed.push((id, true));
        world.make_noise(at, None);
        return;
    }
    let Some(state) = world.ents[id].figure.as_mut().map(|f| &mut f.state) else { return };
    let Some(mut fight) = state.fight.take() else {
        world.stage.harmed.push((id, false));
        return;
    };
    if let Some(cover) = &mut fight.cover {
        cover.hurt = true;
    }
    let mind = &mut fight.mind;
    let tell = now >= mind.next_told;
    if tell {
        mind.next_told = now + 1.;
    }
    let shows = fight.winces.map_or(1., |w| if amount >= w.from { w.big } else { w.small });
    if !fight.ignores_pain && now >= mind.next_pain && gen_range(0., 1.) < shows {
        if let Some(clip) = fight.pains.get((now * 7.) as usize % fight.pains.len().max(1)) {
            let playing = Playing { clip: clip.clone(), start: now, hold: Hold::Until(now + FLINCH) };
            if !state.moving() {
                state.legs = Some(playing.clone());
            }
            state.torso = Some(playing);
        }
        (mind.flinches, mind.next_pain, mind.blow) = (now + FLINCH, now + PAIN_AGAIN, None);
    }
    if let Some(by) = angry.filter(|_| !fight.ignores_enemies && !fight.locked && (mind.enemy.is_none() || !mind.sees || (by_player && gen_range(0., 1.) < fight.turns))) {
        mind.take(Some(by), now);
    }
    state.fight = Some(fight);
    if tell {
        world.stage.harmed.push((id, false));
    }
}

#[cfg(test)]
#[path = "fighters_tests.rs"]
pub(super) mod tests;
