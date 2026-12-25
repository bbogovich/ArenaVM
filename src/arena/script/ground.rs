//! Finding a player's way over the ground itself, for planning a drive where a map's path nodes
//! don't reach: an A* search over a grid of places a player fits, moving by the real solid world.
use crate::collision::World as Solid;
use macroquad::prelude::{vec3, Vec3};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// A little wider than the player, so a drive that cuts a corner still gets by.
const HALF: f32 = 18.;
const HEIGHT: f32 = 96.;
const STEP: f32 = 18.;
/// How high a plain jump gets the player up a ledge, with some to spare.
const JUMP: f32 = 40.;
/// The farthest drop taken.
const DROP: f32 = 160.;

/// Where a player at `feet` stands after a move of at most 16 units to (x, y), rising up to `rise`.
fn shuffle(solid: &Solid, feet: Vec3, x: f32, y: f32, rise: f32) -> Option<Vec3> {
    let half = vec3(HALF, HALF, (HEIGHT - rise) / 2.);
    let up = Vec3::Z * (rise + half.z);
    let (from, to) = (feet + up, vec3(x, y, feet.z) + up);
    let across = solid.sweep(from, to, half);
    if across.start_solid || across.fraction < 1. {
        return None;
    }
    let reach = rise + DROP;
    let down = solid.sweep(to, to - Vec3::Z * reach, half);
    (!down.start_solid && down.fraction < 1. && down.normal.z > 0.7).then(|| vec3(x, y, feet.z + rise - reach * down.fraction + 0.1))
}

/// Walks straight from `from` to (x, y), stepping up and dropping down; with `jump`, over one ledge.
pub fn straight(solid: &Solid, from: Vec3, x: f32, y: f32, jump: bool) -> Option<Vec3> {
    let across = vec3(x - from.x, y - from.y, 0.);
    let parts = (across.length() / 16.).ceil().max(1.);
    let mut feet = from;
    for i in 1..=parts as usize {
        let p = from + across * (i as f32 / parts);
        feet = shuffle(solid, feet, p.x, p.y, STEP).or_else(|| jump.then(|| shuffle(solid, feet, p.x, p.y, JUMP)).flatten())?;
    }
    Some(feet)
}

/// The way from one point to another in cells of `cell` units, with the corners a straight walk
/// doesn't need left out; each point says whether getting there takes a jump. Without a way there,
/// the way to the nearest place that can be reached, and `false`.
pub fn route(solid: &Solid, from: Vec3, to: Vec3, cell: f32) -> (Vec<(Vec3, bool)>, bool) {
    type Key = (i32, i32, i32);
    let half = vec3(HALF, HALF, 1.);
    let drop = solid.sweep(from + Vec3::Z * 24., from - Vec3::Z * 400., half);
    let start = from + Vec3::Z * (24. - 424. * drop.fraction + 1.1);
    let key = |p: Vec3| -> Key { (((p.x - start.x) / cell).round() as i32, ((p.y - start.y) / cell).round() as i32, (p.z / 48.).round() as i32) };
    let left = |p: Vec3| (p.truncate() - to.truncate()).length() + (p.z - to.z).abs() * 0.5;
    let mut open = BinaryHeap::from([(Reverse(0i64), key(start))]);
    let mut seen: HashMap<Key, (f32, Vec3, Option<Key>, bool)> = HashMap::from([(key(start), (0., start, None, false))]);
    let mut done = std::collections::HashSet::new();
    let (mut best, mut arrived) = (key(start), false);
    while let Some((_, k)) = open.pop() {
        if !done.insert(k) {
            continue;
        }
        let (cost, feet, ..) = seen[&k];
        if left(feet) < left(seen[&best].1) {
            best = k;
        }
        if (feet.truncate() - to.truncate()).length() < cell && (feet.z - to.z).abs() < 100. {
            (best, arrived) = (k, true);
            break;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (x, y) = (start.x + (k.0 + dx) as f32 * cell, start.y + (k.1 + dy) as f32 * cell);
            let (next, jump) = match straight(solid, feet, x, y, false) {
                Some(p) => (p, false),
                None => match straight(solid, feet, x, y, true) {
                    Some(p) => (p, true),
                    None => continue,
                },
            };
            let to_next = cost + (next - feet).length() + if jump { 200. } else { 0. };
            let n = key(next);
            if seen.get(&n).is_none_or(|s| to_next < s.0) && !done.contains(&n) {
                seen.insert(n, (to_next, next, Some(k), jump));
                open.push((Reverse(((to_next + left(next) * 1.2) * 16.) as i64), n));
            }
        }
    }
    let mut way = vec![];
    let mut at = Some(best);
    while let Some(k) = at {
        let (_, p, before, jump) = seen[&k];
        way.push((p, jump));
        at = before;
    }
    way.reverse();
    // Keep only the corners: from each kept point, the farthest one a straight walk gets to.
    let mut kept = vec![way[0]];
    let mut i = 0;
    while i + 1 < way.len() {
        let mut far = i + 1;
        for j in i + 2..way.len().min(i + 40) {
            if way[i + 1..=j].iter().any(|p| p.1) {
                break;
            }
            if straight(solid, way[i].0, way[j].0.x, way[j].0.y, false).is_some_and(|p| (p.z - way[j].0.z).abs() < 24.) {
                far = j;
            }
        }
        kept.push(way[far]);
        i = far;
    }
    (kept, arrived)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_route_goes_round_a_wall_and_jumps_a_ledge_only_when_it_must() {
        let floor = (vec3(-500., -500., -10.), vec3(500., 500., 0.));
        let wall = (vec3(-20., -500., 0.), vec3(20., 200., 200.));
        let (way, there) = route(&Solid::fixture(&[floor, wall]), vec3(-200., 0., 0.), vec3(200., 0., 0.), 32.);
        assert!(there && way.iter().all(|p| !p.1));
        assert!(way.iter().any(|p| p.0.y > 200.), "{way:?}");
        // Closed right across but only a low ledge: over it, by one jump.
        let ledge = (vec3(0., -500., 0.), vec3(500., 500., 36.));
        let (way, there) = route(&Solid::fixture(&[floor, ledge]), vec3(-200., 0., 0.), vec3(200., 0., 36.), 32.);
        assert!(there);
        assert_eq!(way.iter().filter(|p| p.1).count(), 1, "{way:?}");
        // Too high to jump: as near as it gets.
        let high = (vec3(0., -500., 0.), vec3(500., 500., 90.));
        let (way, there) = route(&Solid::fixture(&[floor, high]), vec3(-200., 0., 0.), vec3(200., 0., 90.), 32.);
        assert!(!there && way.last().unwrap().0.x < 0.);
    }
}
