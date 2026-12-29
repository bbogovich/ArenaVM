//! Bodies in each other's way: what stops the player or a walker, what gives way, and what a
//! push trigger does to characters.
use crate::arena::script::world::World;
use crate::collision::World as Solid;
use macroquad::prelude::*;
use super::body_box;

/// Characters in a push trigger go where it sends them (`World::push_at`): thrown, they fly
/// under the usual gravity until they land; blown, they slide along with it, and in the air keep
/// the speed it gave them (it sets their velocity: gamex86.dll `0x10318a39`). m4l1a's lurkers
/// wait in cubbies whose floors are pushers that throw them out into the bay.
pub(super) fn pushed_by_triggers(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let Some(solid) = solid else { return };
    if dt <= 0. {
        return;
    }
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(actor) = &e.actor else { continue };
        if !actor.rig.is_actor() || actor.health <= 0. || e.hidden || e.removed || e.bound.is_some() || world.moved_by_script(id) {
            continue;
        }
        let origin = e.origin;
        let (center, half) = body_box(actor);
        let thrown = actor.thrown;
        let push = world.push_at(origin, center.z * 2., crate::arena::script::world::CHARACTERS);
        let velocity = match (thrown, push) {
            (_, Some(crate::arena::script::world::Push::Blow(v))) if solid.actor_footing(origin, center, half, 2.).is_none() => v,
            (Some(v), _) => v,
            (None, push) => match push {
                Some(crate::arena::script::world::Push::Throw(v)) => v,
                Some(crate::arena::script::world::Push::Blow(v)) => {
                    let to = origin + (v.truncate() * dt).extend(0.);
                    let trace = solid.sweep(origin + center, to + center, half);
                    if !trace.start_solid {
                        world.ents[id].origin = origin.lerp(to, trace.fraction);
                    }
                    continue;
                }
                None => continue,
            },
        };
        let velocity = velocity - Vec3::Z * crate::movement::GRAVITY * dt;
        let to = origin + velocity * dt;
        // It bumps into the player rather than coming down inside them.
        let velocity = if crowds(origin, to, world.stance(world.player)) { velocity.with_x(0.).with_y(0.) } else { velocity };
        let to = origin + velocity * dt;
        let trace = solid.sweep(origin + center, to + center, half);
        let mut next = Some(velocity);
        if trace.start_solid {
            next = None;
        } else {
            world.ents[id].origin = origin.lerp(to, trace.fraction);
            if trace.fraction < 1. {
                // Landed, or hit a wall and drops from there.
                next = if trace.normal.z > 0.7 { None } else { Some(Vec3::Z * velocity.z.min(0.)) };
            }
        }
        if let Some(actor) = &mut world.ents[id].actor {
            actor.thrown = next;
        }
    }
}

/// How far a character's body reaches to every side where it stops the player.
const BODY: f32 = 12.;

/// How near a character must be for the player to push it: touching, and a little more.
fn push_reach(half_width: f32) -> f32 {
    half_width + BODY + 7.
}

/// A character the player walks into gives way, as a body pushed would: it steps aside off the
/// player's line at the player's speed, or straight on when something stops that, if it is
/// `pushable` and not an enemy. Inferred from m3l2, where a teammate left with its AI off stands
/// in the only doorway the player has and the script makes it pushable again for that moment.
pub(super) fn push_aside(world: &mut World, solid: Option<&Solid>, dt: f32) {
    let push = world.player_push;
    if push.length_squared() < 0.01 || dt <= 0. {
        return;
    }
    let feet = world.ents[world.player].origin;
    // As fast as the player comes on, so they are not held to a walk behind it.
    let step = crate::games::active().run_speed * push.length() * dt;
    let reach = push_reach(crate::games::active().half_width);
    for id in 0..world.ents.len() {
        let e = &world.ents[id];
        let Some(actor) = &e.actor else { continue };
        if !actor.pushable || actor.actor_type == "enemy" || actor.health <= 0. || e.hidden || e.removed || !e.solid {
            continue;
        }
        let away = (e.origin - feet).truncate();
        // Touching: the bodies are boxes, so it is measured along each axis: by distance, one half stepped aside
        // (26 across, 27 ahead, 37 apart) still overlapped the player's box and held it up, with
        // nothing pushing it further (Chang in m1l1a's first corridor).
        if away.x.abs() > reach || away.y.abs() > reach || (e.origin.z - feet.z).abs() > 64. || away.normalize_or_zero().dot(push.normalize_or_zero()) < 0.3 {
            continue;
        }
        let origin = e.origin;
        let (center, half) = body_box(actor);
        let ahead = push.normalize_or_zero();
        let side = vec2(-ahead.y, ahead.x) * if ahead.perp_dot(away) >= 0. { 1. } else { -1. };
        // Out of the player's way first, to its own side; straight on only when that is blocked.
        // (Pushed straight on, a teammate in a corridor was driven ahead of the player all the
        // way along it, the player held up behind.)
        for dir in [side, (side + ahead).normalize(), ahead, -side] {
            let moved = origin + (dir * step).extend(0.);
            let clear = solid.is_none_or(|s| s.sweep(origin + center, moved + center, half).fraction >= 1.);
            if clear {
                world.ents[id].origin = moved;
                break;
            }
        }
    }
}

/// How near a character's own walk comes to the player: the two bodies' half widths (15 and 12)
/// and a little room, so neither can end up inside the other (assumed distance).
pub(in crate::arena::script) const PERSONAL_SPACE: f32 = 40.;

/// Would a step from `from` to `to` take a body into the player's space at `player`? Only steps
/// that close in count, so one already too near can always step away.
pub(in crate::arena::script) fn crowds(from: Vec3, to: Vec3, player: Vec3) -> bool {
    let before = from.truncate().distance(player.truncate());
    let after = to.truncate().distance(player.truncate());
    after < PERSONAL_SPACE && after < before && (to.z - player.z).abs() < 80.
}

impl World {
    /// Boxes for characters near a point. Only people stop a walker; props have their own hulls.
    pub fn body_colliders(&self, near: Vec3) -> Vec<crate::collision::Collider> {
        let figures = self.ents.iter().filter_map(|e| crate::arena::script::figures::blocks(e, near)).map(|(low, high)| crate::collision::Collider::box_bounds(low, high));
        self.ents
            .iter()
            .filter(|e| e.solid && !e.hidden && !e.removed && e.origin.distance(near) < 256.)
            .filter(|e| e.actor.as_ref().is_some_and(|a| a.rig.is_actor() && a.health > 0.))
            // One the player is already inside (a script put it there, or it was pushed in) does
            // not hold the player: they can walk out of it rather than being stuck.
            .filter(|e| {
                let off = (e.origin - near).abs();
                let reach = BODY + crate::games::active().half_width;
                !(off.x < reach && off.y < reach && off.z < 80.)
            })
            .map(|e| crate::collision::Collider::box_bounds(e.origin + vec3(-BODY, -BODY, 0.), e.origin + vec3(BODY, BODY, 80.)))
            .chain(figures)
            .collect()
    }

    /// Is anyone walking close by? Doors open for them too.
    pub fn walker_near(&self, min: Vec3, max: Vec3) -> bool {
        self.ents.iter().any(|e| {
            !e.removed
                && !e.hidden
                && (e.actor.as_ref().is_some_and(|a| a.walk.is_some()) || e.figure.as_ref().is_some_and(|f| f.state.walk.is_some()))
                && crate::arena::movers::near(e.origin, min, max, 96.)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::testing::*;

    #[test]
    fn a_character_in_the_players_way_steps_aside() {
        let open = Solid::fixture(&[]);
        let machine = "state START\n{\n states\n {\n MOVE : IN_THE_WAY\n }\n}\nstate MOVE\n{\n Behavior MoveFromConeOfFire ( \"walk\" )\n states\n {\n }\n}\n";
        let armed = || {
            let mut rifle = super::super::arsenal::PlayerWeapon::default();
            rifle.modes[0].bullet = true;
            Rc::new(rifle)
        };
        // (where the player is, how they move, armed?, in the way?)
        let cases = [
            (vec3(-60., 5., 0.), Vec3::ZERO, true, false),
            (vec3(-60., 5., 0.), vec3(150., 0., 0.), true, true),
            (vec3(-60., 5., 0.), vec3(150., 0., 0.), false, false),
            (vec3(-30., 5., 0.), vec3(100., 0., 0.), false, true),
        ];
        for (at, velocity, with_weapon, expected) in cases {
            let (mut w, mut assets) = world();
            let id = cast(&mut w, &mut assets, &[("idle", 4), ("walk", 10)], "teammate", Some(machine));
            w.ents[0].origin = at;
            w.arsenal.forward = Vec3::X;
            w.player_velocity = velocity;
            if with_weapon {
                w.arsenal.weapons.push(armed());
                w.arsenal.current = Some(0);
            }
            run(&mut w, &mut assets, Some(&open), 2.);
            let moved = master_state(&w, id) == "MOVE";
            assert_eq!(moved, expected, "player at {at}, moving {velocity}, armed {with_weapon}");
            if expected {
                assert!(w.ents[id].origin.y < -40., "stepped to the side away from the player's line: {}", w.ents[id].origin);
            }
        }
    }

    #[test]
    fn something_faded_out_stops_blocking_the_way_and_back_again() {
        let (mut w, _) = world();
        let box_ = crate::collision::Collider::box_bounds(Vec3::ZERO, Vec3::ONE);
        let id = w.add_named(Ent { solid: true, collider: Some(box_), ..Default::default() });
        assert_eq!(w.colliders().len(), 1);
        w.ents[id].alpha = Some(0.);
        assert_eq!(w.colliders().len(), 0);
        w.ents[id].alpha_fade = Some((0., 1., 0., 1.));
        w.tick(2., Vec3::Z * 500., false);
        assert_eq!(w.colliders().len(), 1);
        assert!(w.collision_dirty, "the player's collision is told");
    }

    #[test]
    fn a_character_the_player_walks_into_steps_off_the_players_line() {
        let open = Solid::fixture(&[]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
        w.ents[id].origin = vec3(30., 2., 0.);
        w.player_push = vec2(1., 0.);
        for _ in 0..6 {
            w.time += 0.05;
            tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
            w.ents[0].origin.x += 300. * 0.05;
            let p = w.ents[0].origin;
            if w.ents[id].origin.truncate().distance(p.truncate()) > 34. {
                break;
            }
        }
        let moved = w.ents[id].origin - vec3(30., 2., 0.);
        assert!(moved.y > 20. && moved.x.abs() < moved.y, "aside, not driven on ahead: {moved}");
    }

    #[test]
    fn a_character_that_stops_the_player_is_near_enough_to_push() {
        for half_width in [15., 16., 22.] {
            // Where the two bodies meet, and the hair's breadth collision leaves between them.
            assert!(push_reach(half_width) > half_width + BODY + 1., "{half_width}");
        }
    }

    #[test]
    fn a_character_half_out_of_the_players_way_steps_clear_of_it() {
        // Half aside, diagonally ahead, it still overlaps the held-up player's box across the
        // line: it goes on stepping until the player can pass.
        let open = Solid::fixture(&[]);
        let (mut w, mut assets) = world();
        let id = cast(&mut w, &mut assets, &[("idle", 4)], "teammate", None);
        w.ents[id].origin = vec3(27., 26., 0.);
        w.player_push = vec2(1., 0.);
        for _ in 0..10 {
            w.time += 0.05;
            tick(&mut w, &mut assets, Some(&open), Vec3::ZERO, 0.05);
        }
        let across = w.ents[id].origin.y;
        assert!(across >= BODY + crate::games::active().half_width, "still in the player's way: {across}");
    }
}
