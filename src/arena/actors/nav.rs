//! Getting around: the map's path nodes as a graph, with edges tested the first time they are
//! needed, and routes over it.
use crate::collision::World as Solid;
use macroquad::prelude::*;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque};

const REACH: f32 = 520.;
const BODY_CENTER: Vec3 = vec3(0., 0., 40.);
const BODY_HALF: Vec3 = vec3(12., 12., 30.);
/// The body a walker's own steps are tested with: as wide as the one its route was found for, or a
/// corner the route passes would stop it for good; raised clear of steps, and inside the route's
/// body in height.
pub const STEP_BODY: (Vec3, Vec3) = (vec3(0., 0., 56.), vec3(12., 12., 22.));
/// Most nodes a search looks at before giving up for this tick.
const SEARCH_LIMIT: usize = 800;

#[derive(Clone, Debug, Default)]
pub struct Node {
    pub origin: Vec3,
    pub name: String,
    pub flags: u32,
    pub helper: bool,
    pub id: i32,
    pub target: String,
    pub anim: String,
    pub angle: Option<f32>,
    /// Which of a group of helper nodes is taken first, lowest first (`priority`).
    pub priority: i32,
    /// How long a character stays at it (`wait`, seconds), as a work node's.
    pub wait: f32,
    /// `waitforanim`: a work node is done when its clip has played once.
    pub wait_for_anim: bool,
    /// Threads a character runs on reaching the node and on leaving it, its work done
    /// (`setnodeentrythread`, `setnodeexitthread`).
    pub entry_thread: String,
    pub exit_thread: String,
    /// What it gives cover behind (`setcovertype`): `crate`, `wall` or empty.
    pub cover: String,
    /// How near a character must be to consider it, in place of the range asked for
    /// (`activationrange`); 0 when unset.
    pub activation: f32,
    /// What a custom node is for (`setcustomtype`): `alarm`, `hibernate`, `lift`, `idle`...
    pub custom: String,
}

/// What a character looks for in a node to fight from.
pub struct Search {
    pub kind: u32,
    pub range: f32,
    pub node_id: i32,
}

#[derive(Default)]
pub struct Nav {
    pub nodes: Vec<Node>,
    edges: BTreeMap<usize, Vec<usize>>,
    grid: BTreeMap<(i32, i32), Vec<usize>>,
    /// Which helper nodes a character holds, so two don't crowd onto one.
    pub reserved: BTreeMap<usize, usize>,
    /// Pairs of nodes a script has parted (`disconnectPathnodes`), the lower first.
    pub parted: BTreeSet<(usize, usize)>,
    /// From and to: nodes found to have no way between them, until a script changes the links.
    /// Someone after a thing they can't reach asks again at every look.
    cut_off: BTreeSet<(usize, usize)>,
}

fn cell(p: Vec3) -> (i32, i32) {
    ((p.x / REACH).floor() as i32, (p.y / REACH).floor() as i32)
}

/// Helper node kinds, from the flag each carries in the map: the flag agrees throughout with what
/// the rest of the node holds (a chain of targets, a cover type, a node id).
pub mod kind {
    pub const COVER: u32 = 8;
    pub const PATROL: u32 = 16;
    pub const CUSTOM: u32 = 64;
    pub const COMBAT: u32 = 128;
}

impl Nav {
    pub fn from_entities(entities: &[BTreeMap<String, String>]) -> Self {
        let mut nav = Self::default();
        let helpers = crate::games::active().rules.classes.helper_nodes;
        for e in entities {
            let class = e.get("classname").map(String::as_str).unwrap_or("");
            let helper = helpers.contains(&class);
            if !helper && class != "info_pathnode" {
                continue;
            }
            let Some(origin) = e.get("origin").and_then(|s| crate::bsp::vector(s)) else { continue };
            let lookup = |key: &str| {
                e.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v.clone())
            };
            nav.add(Node {
                origin,
                name: e.get("targetname").map(|n| n.to_ascii_lowercase()).unwrap_or_default(),
                flags: lookup("spawnflags").and_then(|v| v.parse().ok()).unwrap_or(0),
                helper,
                id: lookup("nodeid").or_else(|| lookup("setnodeid")).and_then(|v| v.parse().ok()).unwrap_or(0),
                target: lookup("target").map(|v| v.to_ascii_lowercase()).unwrap_or_default(),
                custom: lookup("setcustomtype").unwrap_or_default().to_ascii_lowercase(),
                cover: lookup("setcovertype").unwrap_or_default().to_ascii_lowercase(),
                anim: lookup("setnodeanim").unwrap_or_default().to_ascii_lowercase(),
                angle: lookup("angle").and_then(|v| v.parse().ok()),
                activation: lookup("activationrange").and_then(|v| v.parse().ok()).unwrap_or(0.),
                priority: lookup("priority").and_then(|v| v.parse().ok()).unwrap_or(0),
                wait: lookup("wait").and_then(|v| v.parse().ok()).unwrap_or(0.),
                wait_for_anim: lookup("waitforanim").is_some_and(|v| v.trim() != "0"),
                entry_thread: lookup("setnodeentrythread").unwrap_or_default(),
                exit_thread: lookup("setnodeexitthread").unwrap_or_default(),
            });
        }
        nav
    }
    fn add(&mut self, node: Node) {
        let at = self.nodes.len();
        self.grid.entry(cell(node.origin)).or_default().push(at);
        self.nodes.push(node);
    }
    fn around(&self, p: Vec3) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = cell(p);
        (-1..=1).flat_map(move |dx| {
            (-1..=1).flat_map(move |dy| {
                self.grid.get(&(x + dx, y + dy)).into_iter().flatten().copied()
            })
        })
    }
    /// Can a body go in a straight line? Doors don't count: they open for those who come.
    pub fn clear(solid: &Solid, a: Vec3, b: Vec3) -> bool {
        let lift = Vec3::Z * 18.;
        let trace = solid.ledge_trace(a + BODY_CENTER + lift, b + BODY_CENTER + lift, BODY_HALF);
        !trace.start_solid && trace.fraction >= 1.
    }
    /// Is the straight way clear of the map, and of what stands in it for good if `avoid`?
    fn open(solid: &Solid, a: Vec3, b: Vec3, avoid: bool) -> bool {
        Self::clear(solid, a, b) && !(avoid && Self::blocked(solid, a, b))
    }
    /// Does something that stands there until it is broken stand in the way?
    fn blocked(solid: &Solid, a: Vec3, b: Vec3) -> bool {
        let up = BODY_CENTER + Vec3::Z * 18.;
        solid.obstructed(a + up, b + up, BODY_HALF)
    }
    /// How much of the straight way from `a` to `b` a body can go.
    pub fn clear_length(solid: &Solid, a: Vec3, b: Vec3) -> f32 {
        let lift = Vec3::Z * 18.;
        let trace = solid.ledge_trace(a + BODY_CENTER + lift, b + BODY_CENTER + lift, BODY_HALF);
        if trace.start_solid { 0. } else { a.distance(b) * trace.fraction.clamp(0., 1.) }
    }
    fn neighbours(&mut self, solid: &Solid, at: usize) -> Vec<usize> {
        if let Some(found) = self.edges.get(&at) {
            return found.clone();
        }
        let from = self.nodes[at].origin;
        let near = self.around(from).filter(|&n| n != at).collect::<Vec<_>>();
        let found = near
            .into_iter()
            .filter(|&n| {
                let to = self.nodes[n].origin;
                from.distance(to) <= REACH && (to.z - from.z).abs() < 200. && Self::clear(solid, from, to)
            })
            .collect::<Vec<_>>();
        self.edges.insert(at, found.clone());
        found
    }
    /// The nearest node a body at `p` can walk straight to.
    pub fn nearest(&self, solid: &Solid, p: Vec3) -> Option<usize> {
        self.nearest_open(solid, p, false)
    }
    fn nearest_open(&self, solid: &Solid, p: Vec3, avoid: bool) -> Option<usize> {
        let mut near = self.around(p).collect::<Vec<_>>();
        near.sort_by(|a, b| {
            self.nodes[*a].origin.distance_squared(p).total_cmp(&self.nodes[*b].origin.distance_squared(p))
        });
        near.into_iter().take(12).find(|&n| {
            let to = self.nodes[n].origin;
            (to.z - p.z).abs() < 200. && Self::open(solid, p, to, avoid)
        })
    }
    /// Points to walk through to get from `from` to `to`, or `None` if no way is known.
    /// A way round things that stand there until they are broken is taken if there is one; if
    /// not, the way through where they stand, which they may have left by then.
    pub fn route(&mut self, solid: &Solid, from: Vec3, to: Vec3) -> Option<VecDeque<Vec3>> {
        let round = solid.has_obstacles().then(|| self.search(solid, from, to, true)).flatten();
        round.or_else(|| self.search(solid, from, to, false))
    }
    fn search(&mut self, solid: &Solid, from: Vec3, to: Vec3, avoid: bool) -> Option<VecDeque<Vec3>> {
        if from.distance(to) < 1024. && Self::open(solid, from, to, avoid) {
            return Some(VecDeque::from([to]));
        }
        let start = self.nearest_open(solid, from, avoid)?;
        let goal = self.nearest_open(solid, to, avoid)?;
        if self.cut_off.contains(&(start, goal)) {
            return None;
        }
        #[derive(PartialEq)]
        struct Open(f32, usize);
        impl Eq for Open {}
        impl PartialOrd for Open {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for Open {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                other.0.total_cmp(&self.0)
            }
        }
        let mut open = BinaryHeap::from([Open(0., start)]);
        let mut cost = BTreeMap::from([(start, 0f32)]);
        let mut came = BTreeMap::<usize, usize>::new();
        let mut looked = 0;
        let mut found = start == goal;
        while let Some(Open(_, at)) = open.pop() {
            if at == goal {
                found = true;
                break;
            }
            looked += 1;
            if looked > SEARCH_LIMIT {
                break;
            }
            let here = cost[&at];
            for next in self.neighbours(solid, at) {
                if self.parted.contains(&(at.min(next), at.max(next))) {
                    continue;
                }
                // (The neighbours are kept for good; what stands between them is not.)
                if avoid && Self::blocked(solid, self.nodes[at].origin, self.nodes[next].origin) {
                    continue;
                }
                let step = self.nodes[at].origin.distance(self.nodes[next].origin);
                if cost.get(&next).is_none_or(|c| here + step < *c) {
                    cost.insert(next, here + step);
                    came.insert(next, at);
                    let guess = self.nodes[next].origin.distance(self.nodes[goal].origin);
                    open.push(Open(here + step + guess, next));
                }
            }
        }
        if !found {
            if !avoid {
                self.cut_off.insert((start, goal));
            }
            return None;
        }
        let mut path = VecDeque::from([to]);
        let mut at = goal;
        loop {
            path.push_front(self.nodes[at].origin);
            match came.get(&at) {
                Some(&previous) => at = previous,
                None => break,
            }
        }
        Some(path)
    }
    /// The nearest helper node of a kind within range that no one else holds. Work nodes are those
    /// with an animation. A node with an id is only for characters given that id (`setnodeid`),
    /// and one without is for anyone (gamex86.dll `0x102443b8`).
    pub fn helper(&self, p: Vec3, range: f32, kind: u32, work: bool, who: usize, node_id: i32) -> Option<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.helper && n.origin.distance(p) <= range)
            .filter(|(_, n)| n.id == 0 || n.id == node_id)
            .filter(|(_, n)| if work { !n.anim.is_empty() } else { n.flags & kind != 0 })
            .filter(|(i, _)| self.reserved.get(i).is_none_or(|holder| *holder == who))
            .min_by(|a, b| a.1.origin.distance_squared(p).total_cmp(&b.1.origin.distance_squared(p)))
            .map(|(i, _)| i)
    }
    /// A node to fight from (gamex86.dll `0x102443b8`, and `0x102468c4` for cover): the one with the
    /// shortest walk to it, of those within range (or the node's own `activationrange`) that no one
    /// holds, `who` included, and that `fits`. It is held for `who`, and the last one let go.
    pub fn fighting_node(&mut self, solid: &Solid, from: Vec3, search: &Search, who: usize, fits: impl Fn(Vec3) -> bool) -> Option<usize> {
        let mut near = (0..self.nodes.len())
            .filter_map(|i| {
                let n = &self.nodes[i];
                let far = n.origin.distance(from);
                let range = if n.activation > 0. { n.activation } else { search.range };
                let free = !self.reserved.contains_key(&i);
                (n.helper && n.flags & search.kind != 0 && (n.id == 0 || n.id == search.node_id) && far < range && free).then_some((far, i))
            })
            .collect::<Vec<_>>();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut best: Option<(f32, usize)> = None;
        for (far, i) in near {
            // No walk is shorter than the straight line.
            if best.is_some_and(|(b, _)| far >= b) {
                break;
            }
            let to = self.nodes[i].origin;
            if !fits(to) {
                continue;
            }
            let Some(way) = self.route(solid, from, to) else { continue };
            let walk = way.iter().fold((0., from), |(sum, at), p| (sum + at.distance(*p), *p)).0;
            if best.is_none_or(|(b, _)| walk < b) {
                best = Some((walk, i));
            }
        }
        best.map(|(_, i)| {
            self.hold(i, who);
            i
        })
    }
    /// Keeps a node for a character, which lets go of any other.
    pub fn hold(&mut self, node: usize, who: usize) {
        self.release(who);
        self.reserved.insert(node, who);
    }
    pub fn release(&mut self, who: usize) {
        self.reserved.retain(|_, holder| *holder != who);
    }
    /// The nearest free helper node of a custom type (`setcustomtype`), as `helper` finds others.
    pub fn custom(&self, p: Vec3, range: f32, custom: &str, who: usize, node_id: i32) -> Option<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.helper && n.custom.eq_ignore_ascii_case(custom) && n.origin.distance(p) <= range)
            .filter(|(_, n)| n.id == 0 || n.id == node_id)
            .filter(|(i, _)| self.reserved.get(i).is_none_or(|holder| *holder == who))
            .min_by(|a, b| a.1.origin.distance_squared(p).total_cmp(&b.1.origin.distance_squared(p)))
            .map(|(i, _)| i)
    }
    /// Where a character stands to ride a lift: the helper nodes that target its call volume,
    /// by their priority, skipping those another holds. The node is held for `who`.
    pub fn lift_node(&mut self, volume: &str, who: usize) -> Option<usize> {
        let found = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.helper && !volume.is_empty() && n.target == volume)
            .filter(|(i, _)| self.reserved.get(i).is_none_or(|holder| *holder == who))
            .min_by_key(|(i, n)| (self.reserved.get(i) != Some(&who), n.priority))
            .map(|(i, _)| i)?;
        self.hold(found, who);
        Some(found)
    }
    /// Parts two named nodes, both ways, or lets them be joined again if the way between them is
    /// clear by then (gamex86.dll `0x10275d6c`, `0x10275aec`).
    pub fn link(&mut self, a: &str, b: &str, joined: bool) {
        let named = |name: &str| self.by_name(&name.trim_start_matches('$').to_ascii_lowercase());
        let (Some(a), Some(b)) = (named(a), named(b)) else { return };
        if joined {
            self.cut_off.clear();
            self.parted.remove(&(a.min(b), a.max(b)));
            // What stood between them when first tested may be gone.
            self.edges.remove(&a);
            self.edges.remove(&b);
        } else if a != b {
            self.parted.insert((a.min(b), a.max(b)));
        }
    }
    /// The pairs parted when a game was saved, in place of those parted now.
    pub fn restore_parted(&mut self, parted: &BTreeSet<(usize, usize)>) {
        self.parted.clone_from(parted);
        self.cut_off.clear();
    }
    pub fn by_name(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| !name.is_empty() && n.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

    fn sample() -> Nav {
        Nav::from_entities(&[
            entity(&[("classname", "info_pathnode"), ("origin", "0 0 0")]),
            entity(&[("classname", "info_helpernode"), ("origin", "100 0 0"), ("spawnflags", "16"), ("target", "NEXT"), ("targetname", "Here")]),
            entity(&[("classname", "info_helpernode"), ("origin", "50 0 0"), ("setnodeanim", "Work"), ("nodeID", "7")]),
            entity(&[("classname", "info_helpernode"), ("origin", "5000 0 0"), ("spawnflags", "16")]),
            entity(&[("classname", "light"), ("origin", "1 1 1")]),
        ])
    }

    #[test]
    fn nodes_keep_what_the_map_says_of_them() {
        let nav = sample();
        assert_eq!(nav.nodes.len(), 4);
        assert_eq!(nav.nodes[1].flags, 16);
        assert_eq!(nav.nodes[1].target, "next");
        assert_eq!(nav.by_name("here"), Some(1));
        assert_eq!(nav.nodes[2].anim, "work");
        assert_eq!(nav.nodes[2].id, 7);
    }

    #[test]
    fn lift_nodes_go_by_priority_one_character_each() {
        let lift = |priority: &str, x: &str| entity(&[("classname", "info_helpernode"), ("origin", &format!("{x} 0 0")), ("spawnflags", "64"), ("target", "LiftVolume"), ("priority", priority)]);
        let mut nav = Nav::from_entities(&[lift("2", "10"), lift("1", "20"), lift("3", "30")]);
        assert_eq!(nav.lift_node("liftvolume", 7), Some(1));
        assert_eq!(nav.lift_node("liftvolume", 7), Some(1), "keeps its own");
        assert_eq!(nav.lift_node("liftvolume", 8), Some(0), "the next is taken by another");
        assert_eq!(nav.lift_node("other", 9), None);
    }

    #[test]
    fn a_fighter_takes_the_shortest_walk_and_never_its_own_spot_again() {
        let spot = |x: &str, more: &[(&str, &str)]| {
            let origin = format!("{x} 0 0");
            entity(&[&[("classname", "info_helpernode"), ("origin", origin.as_str()), ("spawnflags", "128")], more].concat())
        };
        let mut nav = Nav::from_entities(&[spot("100", &[]), spot("-150", &[]), spot("50", &[("nodeid", "3")]), spot("-60", &[("activationrange", "40")])]);
        let solid = Solid::fixture(&[]);
        let search = Search { kind: kind::COMBAT, range: 512., node_id: 0 };
        assert_eq!(nav.fighting_node(&solid, Vec3::ZERO, &search, 7, |_| true), Some(0));
        assert_eq!(nav.fighting_node(&solid, Vec3::ZERO, &search, 7, |_| true), Some(1), "somewhere new");
        assert_eq!(nav.fighting_node(&solid, Vec3::ZERO, &search, 8, |p| p.x < 0.), None, "the other holds it");
        assert_eq!(nav.fighting_node(&solid, Vec3::ZERO, &search, 7, |_| true), Some(0), "it let go of the first");
        assert_eq!(nav.fighting_node(&solid, Vec3::ZERO, &Search { node_id: 3, ..search }, 9, |_| true), Some(2), "its id");
    }

    #[test]
    fn helpers_are_chosen_by_kind_range_and_who_holds_them() {
        let mut nav = sample();
        assert_eq!(nav.helper(Vec3::ZERO, 200., kind::PATROL, false, 1, 0), Some(1));
        assert_eq!(nav.helper(Vec3::ZERO, 50., kind::PATROL, false, 1, 0), None, "out of range");
        assert_eq!(nav.helper(Vec3::ZERO, 200., 0, true, 1, 7), Some(2));
        assert_eq!(nav.helper(Vec3::ZERO, 200., 0, true, 1, 0), None, "it has an id, the character none");
        nav.reserved.insert(1, 9);
        assert_eq!(nav.helper(Vec3::ZERO, 200., kind::PATROL, false, 1, 0), None, "held by another");
        assert_eq!(nav.helper(Vec3::ZERO, 200., kind::PATROL, false, 9, 0), Some(1), "its own");
        assert_eq!(nav.helper(Vec3::ZERO, 200., 0, true, 1, 7), Some(2), "its node id");
        assert_eq!(nav.helper(Vec3::ZERO, 200., 0, true, 1, 3), None, "another's node id");
    }

    #[test]
    fn routes_go_round_walls_by_way_of_nodes() {
        // A wall between the ends, with a gap the nodes pass through.
        let solid = Solid::fixture(&[(vec3(90., -500., -100.), vec3(110., 100., 300.))]);
        let mut nav = Nav::from_entities(&[
            entity(&[("classname", "info_pathnode"), ("origin", "0 0 0")]),
            entity(&[("classname", "info_pathnode"), ("origin", "20 300 0")]),
            entity(&[("classname", "info_pathnode"), ("origin", "180 300 0")]),
            entity(&[("classname", "info_pathnode"), ("origin", "200 0 0")]),
        ]);
        let goal = vec3(200., 0., 0.);
        let path = nav.route(&solid, vec3(-10., 0., 0.), goal).expect("a way round");
        assert!(path.len() >= 3, "{path:?}");
        assert_eq!(*path.back().unwrap(), goal);
        assert!(path.iter().any(|p| p.y > 200.), "by the gap: {path:?}");
    }

    #[test]
    fn a_route_does_not_use_nodes_a_script_has_parted() {
        let solid = Solid::fixture(&[(vec3(90., -500., -100.), vec3(110., 100., 300.))]);
        let mut nav = Nav::from_entities(&[
            entity(&[("classname", "info_pathnode"), ("origin", "20 300 0"), ("targetname", "Near")]),
            entity(&[("classname", "info_pathnode"), ("origin", "180 300 0"), ("targetname", "Far")]),
        ]);
        let way = |nav: &mut Nav| nav.route(&solid, Vec3::ZERO, vec3(200., 0., 0.)).is_some();
        assert!(way(&mut nav));
        nav.link("far", "near", false);
        assert!(!way(&mut nav), "either way round");
        nav.link("$near", "Far", true);
        assert!(way(&mut nav));
        nav.link("far", "near", false);
        assert!(!way(&mut nav) && !way(&mut nav));
        nav.restore_parted(&BTreeSet::new());
        assert!(way(&mut nav), "what was cut off is asked again");
    }

    #[test]
    fn routes_go_round_what_stands_until_broken_and_through_it_with_no_other_way() {
        use crate::collision::Collider;
        let mut solid = Solid::fixture(&[(vec3(90., -500., -100.), vec3(110., -200., 300.))]);
        let crates = Collider::fixture(vec3(90., -200., 0.), vec3(110., 100., 100.));
        let mut nav = Nav::from_entities(&[
            entity(&[("classname", "info_pathnode"), ("origin", "20 300 0")]),
            entity(&[("classname", "info_pathnode"), ("origin", "180 300 0")]),
        ]);
        let (from, goal) = (vec3(0., 0., 0.), vec3(200., 0., 0.));
        assert_eq!(nav.route(&solid, from, goal).unwrap().len(), 1, "nothing there yet");
        solid.set_dynamic(vec![crates.clone()]);
        solid.set_obstacles(vec![crates]);
        let path = nav.route(&solid, from, goal).unwrap();
        assert!(path.iter().any(|p| p.y > 200.), "round it: {path:?}");
        let wall = Collider::fixture(vec3(90., -200., 0.), vec3(110., 900., 100.));
        solid.set_obstacles(vec![wall]);
        assert_eq!(nav.route(&solid, from, goal).unwrap().len(), 1, "no way round");
        solid.set_obstacles(Vec::new());
        assert_eq!(nav.route(&solid, from, goal).unwrap().len(), 1, "broken");
    }
}
