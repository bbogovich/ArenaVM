//! A projectile that looks for someone ahead of it and turns toward them. The game's weapon gives
//! the figures (`Round::homing`); how it turns is here.
use super::arsenal::{trace, Flying};
use super::world::World;
use crate::arena::script::figures;
use crate::collision::World as Solid;
use macroquad::prelude::{vec3, Vec3};

/// How a projectile seeks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Homing {
    /// Seconds after its launch that it first looks, and between one look and the next.
    pub first: f32,
    pub every: f32,
    /// How far ahead it looks, and how far to either side of that point it looks too.
    pub ahead: f32,
    pub aside: f32,
    /// How long it goes on unguided after the one it was after has died.
    pub lost: f32,
}

/// What a seeking projectile is after.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seek {
    target: Option<usize>,
    next: Option<f32>,
}

/// Within this of its heading (the cosine of the angle) it turns straight to what it is after.
const NEARLY_AHEAD: f32 = 0.7;

/// The way to take next for what is heading `heading` and wants to go `to`, both of length one:
/// there at once if that is nearly ahead, half the way if it is wide of that, and an eighth of a
/// turn to its side if it is behind.
/// The sideways step is taken level (assumed).
fn turned(heading: Vec3, to: Vec3) -> Vec3 {
    let ahead = heading.dot(to);
    let way = if ahead >= NEARLY_AHEAD {
        to
    } else if ahead >= 0. {
        heading + to
    } else {
        let side = heading.cross(Vec3::Z).normalize_or(Vec3::Y);
        let way = if side.dot(to) > 0. { heading + side } else { heading - side };
        vec3(way.x, way.y, (to.z + heading.z) * 0.5)
    };
    way.normalize_or(heading)
}

/// The living character `id` as something to go for: its middle.
fn character(world: &World, id: usize) -> Option<Vec3> {
    let e = world.ents.get(id).filter(|e| !e.removed && !e.hidden)?;
    if e.actor.as_ref().is_some_and(|a| a.rig.is_actor() && a.health > 0.) {
        return Some(world.middle_of(id));
    }
    figures::target(e).map(|(low, high)| (low + high) * 0.5)
}

/// Who it would meet going toward a point ahead, or to one side of that point or the other.
fn found(world: &World, solid: Option<&Solid>, homing: &Homing, from: Vec3, heading: Vec3, owner: usize) -> Option<(usize, Vec3)> {
    let ahead = from + heading * homing.ahead;
    let side = heading.cross(Vec3::Z).normalize_or(Vec3::Y) * homing.aside;
    [ahead, ahead + side, ahead - side].into_iter().find_map(|end| {
        let way = end - from;
        let (_, who) = trace(world, solid, from, way.normalize_or(heading), way.length(), owner);
        who.and_then(|id| character(world, id).map(|at| (id, at)))
    })
}

/// Look, or turn, if it is time to.
pub fn steer(world: &World, solid: Option<&Solid>, homing: &Homing, shot: &mut Flying) {
    let now = world.time;
    if now < *shot.seek.next.get_or_insert(now + homing.first) {
        return;
    }
    shot.seek.next = Some(now + homing.every);
    let heading = shot.velocity.normalize_or_zero();
    let speed = shot.velocity.length();
    let way = match shot.seek.target {
        Some(id) => match character(world, id) {
            Some(at) => turned(heading, (at - shot.at).normalize_or(heading)),
            None => {
                (shot.seek.target, shot.seek.next) = (None, Some(now + homing.lost));
                return;
            }
        },
        // One it has just found it turns straight to.
        None => match found(world, solid, homing, shot.at, heading, shot.owner) {
            Some((id, at)) => {
                shot.seek.target = Some(id);
                (at - shot.at).normalize_or(heading)
            }
            None => return,
        },
    };
    shot.velocity = way * speed;
}

/// Turn toward whoever the character that shot it is fighting now, if it is time to.
pub fn pursue(world: &World, every: f32, shot: &mut Flying) {
    if world.time < *shot.seek.next.get_or_insert(world.time + every) {
        return;
    }
    shot.seek.next = Some(world.time + every);
    let enemy = world.ents.get(shot.owner).and_then(|e| e.figure.as_ref()?.state.fight.as_ref()?.mind.enemy);
    let Some(at) = enemy.and_then(|id| super::fighters::foe(world, id)).map(|foe| foe.middle()) else { return };
    let heading = shot.velocity.normalize_or_zero();
    shot.velocity = turned(heading, (at - shot.at).normalize_or(heading)) * shot.velocity.length();
}

#[cfg(test)]
mod tests {
    //! TC-6 (R-EF-007): a seeking projectile.
    use super::*;
    use crate::arena::script::arsenal::{tick_flying, Round};
    use crate::arena::script::figures::{Figure, Manner, State};
    use crate::arena::script::world::Ent;
    use crate::assets::Assets;

    const HOMING: Homing = Homing { first: 0.1, every: 0.2, ahead: 1024., aside: 102.4, lost: 1. };

    fn near(a: Vec3, b: Vec3) -> bool {
        a.distance(b) < 0.01
    }

    #[test]
    fn it_turns_at_once_to_what_is_nearly_ahead_and_part_way_to_what_is_not() {
        let ahead = vec3(1., 0.3, 0.).normalize();
        assert!(near(turned(Vec3::X, ahead), ahead));
        // Square off to the left: half the way there.
        assert!(near(turned(Vec3::X, Vec3::Y), vec3(1., 1., 0.).normalize()));
        // Behind and to the right: an eighth of a turn to that side.
        assert!(near(turned(Vec3::X, vec3(-1., -0.2, 0.).normalize()), vec3(1., -1., 0.).normalize()));
    }

    fn someone(w: &mut World, at: Vec3) -> usize {
        let manner = Manner { stand: "STAND".into(), walk: "WALK".into(), run: "RUN".into(), die: "DIE".into(), crouch: Default::default() };
        let state = State { half_width: 16., height: 56., health: 100., max_health: 100., scale: 1., manner, ..State::default() };
        w.add_named(Ent { origin: at, solid: true, triggerable: true, figure: Some(Figure::new(state)), ..Ent::default() })
    }
    /// The player at the origin, and a seeking shot of theirs going along x, low enough to meet
    /// someone standing on the same floor.
    fn shot() -> (World, Assets) {
        let mut w = World { player_health: 100., time: 10., ..World::default() };
        w.player = w.add_named(Ent::default());
        let round = Round { speed: 500., splash: 0., direct: 125., life: Some(10.), own_speed: true, homing: Some(HOMING), ..Round::default() };
        let mut assets = Assets::fixture();
        w.rounds.insert("models/shot".into(), Some(round));
        crate::arena::script::arsenal::launch(&mut w, &mut assets, "models/shot", vec3(0., 0., 10.), Vec3::X, 0);
        (w, assets)
    }
    fn fly(w: &mut World, a: &mut Assets, seconds: f32) {
        for _ in 0..(seconds * 20.).round() as usize {
            w.time += 0.05;
            tick_flying(w, a, None, 0.05);
        }
    }

    #[test]
    fn it_finds_a_character_a_little_to_one_side_and_hits_them() {
        let (mut w, mut a) = shot();
        let them = someone(&mut w, vec3(600., 60., 0.));
        fly(&mut w, &mut a, 0.2);
        let v = w.flying[0].velocity;
        assert!(v.y > 40. && (v.length() - 500.).abs() < 1., "{v}");
        fly(&mut w, &mut a, 2.);
        assert!(w.flying.is_empty());
        assert!(w.ents[them].figure.as_ref().unwrap().state.dead);
    }

    #[test]
    fn it_looks_only_ahead() {
        let (mut w, mut a) = shot();
        someone(&mut w, vec3(300., 250., 0.));
        fly(&mut w, &mut a, 0.6);
        assert!(near(w.flying[0].velocity, vec3(500., 0., 0.)));
    }

    #[test]
    fn it_follows_one_who_moves_and_goes_on_when_they_die() {
        let (mut w, mut a) = shot();
        let them = someone(&mut w, vec3(900., 0., 0.));
        fly(&mut w, &mut a, 0.2);
        w.ents[them].origin = vec3(500., 400., 0.);
        fly(&mut w, &mut a, 0.4);
        assert!(w.flying[0].velocity.y > 250., "{}", w.flying[0].velocity);
        w.ents[them].figure.as_mut().unwrap().state.dead = true;
        let was = w.flying[0].velocity;
        fly(&mut w, &mut a, 0.5);
        assert!(near(w.flying[0].velocity, was));
    }
}
