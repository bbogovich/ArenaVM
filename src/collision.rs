//! Independent continuous box sweeps against static convex brush and patch hulls.
//! No original executable or gameplay code is called by this module.
pub mod model_shape;
use crate::bsp::{Bsp, Plane};
use anyhow::{ensure, Result};
#[cfg(test)]
use macroquad::prelude::vec3;
use macroquad::prelude::{Quat, Vec2, Vec3};

pub const SKIN: f32 = 0.03125;
/// Half the player's body in Alice; `player_body` is the running game's.
pub const PLAYER_HALF: Vec3 = Vec3::new(15., 15., 28.);
/// What a trace moves: a box, or a body round from above with rounded ends, as Quake 3's capsule is.
#[derive(Clone, Copy, Debug)]
pub struct Size {
    pub half: Vec3,
    /// How far a round body reaches to every side; none for a box.
    pub round: Option<f32>,
}
impl From<Vec3> for Size {
    fn from(half: Vec3) -> Self {
        Self { half, round: None }
    }
}
impl Size {
    /// How far its middle has to stay from a plane facing `normal`.
    fn reach(self, normal: Vec3) -> f32 {
        match self.round {
            Some(radius) => radius + normal.z.abs() * (self.half.z - radius),
            None => normal.abs().dot(self.half),
        }
    }
}
/// The running game's player's body, that tall. Elite Force II moves its player as a capsule: the
/// traces of the movement in gamex86.dll (`0x10186000` on) ask for one, 22 to each side, and EF2.exe
/// (`0x4bb868`) rounds it by the lesser of half its width and half its height. A square body as wide
/// doesn't fit through the slanting doors of the Enterprise's bridge.
pub fn player_body(height: f32) -> Size {
    let slice = player_slice(height * 0.5);
    Size { round: slice.round.map(|r| r.min(height * 0.5)), ..slice }
}
/// A level slice of it, that far up and down from its middle, as wide as the whole.
pub fn player_slice(half_height: f32) -> Size {
    let p = crate::games::active();
    Size { half: Vec3::new(p.half_width, p.half_width, half_height), round: p.round_body.then_some(p.half_width) }
}
pub const PLAYER_CENTER: Vec3 = Vec3::new(0., 0., 28.);
// Solid plus player-clip. Water, triggers, and monster-only clips are not solid.
const PLAYER_MASK: i32 = 1 | 0x10000;
const PLAYER_CLIP: i32 = 0x10000;
const MONSTER_CLIP: i32 = 0x20000;
/// What stops a shot, of the bits that stop bodies: Elite Force II's shots look for `0x6182001`
/// (gamex86.dll), which has solid and this bit but neither clip above. `clipall` and force-field
/// glass have it; `moveclip` doesn't.
const SHOT_MASK: i32 = 1 | 0x80000;
pub const LIQUID_MASK: i32 = 0x08 | 0x10 | 0x20;
/// The surface flag of something not solid.
const NONSOLID: i32 = 0x4000;

/// What a game's solids do differently. Each game declares it in `Profile::rules`; `Rules::NONE`
/// is what a game that declares nothing gets. Read once, when a world or a shape is made.
#[derive(Debug)]
pub struct Rules {
    /// Curves stop whoever comes at either side, not only at the front.
    pub curves_two_sided: bool,
    /// A curve flagged as not solid is open, whatever its contents say.
    pub flagged_curves_open: bool,
    /// A move that rounding turns towards a face it already touches stops there, however little
    /// it turns. Otherwise the last thousandth of a unit passes along the face.
    pub grazing_stops: bool,
    /// The world leaves out monster clips. (`World::actor_world` has them.)
    pub no_monster_clips: bool,
    /// The entity class whose brush model is a rope that can be held, where the game has one.
    pub rope_class: Option<&'static str>,
    /// The entity class of a volume that adds speed for as long as something is inside it.
    pub accelerator_class: Option<&'static str>,
    /// The contents of a brush that can be climbed, where ladders are brushes of the map.
    pub ladder_contents: i32,
    /// A ladder is climbed only while the middle of the body is in its volume, not beside it.
    pub ladders_by_middle: bool,
}
impl Rules {
    pub const NONE: Self = Self { curves_two_sided: false, flagged_curves_open: false, grazing_stops: false, no_monster_clips: false, rope_class: None, accelerator_class: None, ladder_contents: 0, ladders_by_middle: false };
    /// How much nearer to a face a move may come and still pass along it.
    fn graze(&self) -> f32 {
        if self.grazing_stops { 0. } else { 1e-3 }
    }
    /// Whether a curve with these flags and contents stops what `mask` says.
    fn solid_curve(&self, shader: &crate::bsp::Shader, mask: i32) -> bool {
        shader.contents & mask != 0 && !(self.flagged_curves_open && shader.flags & NONSOLID != 0)
    }
}
/// Whether a body with these feet is against a ladder's volume.
pub fn at_ladder(min: Vec3, max: Vec3, feet: Vec3, height: f32) -> bool {
    within_ladder(min, max, feet, height, ladder_reach(rules(), crate::games::active().half_width))
}
/// How far beside a ladder's volume the middle of a body can be and still climb it.
fn ladder_reach(rules: &Rules, half_width: f32) -> f32 {
    // A little beyond the body: its rungs may stand out in front of the volume.
    if rules.ladders_by_middle { 0. } else { half_width + 5. }
}
fn within_ladder(min: Vec3, max: Vec3, feet: Vec3, height: f32, near: f32) -> bool {
    feet.x >= min.x - near && feet.x <= max.x + near && feet.y >= min.y - near && feet.y <= max.y + near && feet.z <= max.z && feet.z + height >= min.z
}
/// The running game's.
fn rules() -> &'static Rules {
    crate::games::active().rules.collision
}

/// A box that stops shots and nothing else, under the id a trace leaves it out by.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub id: usize,
    pub center: Vec3,
    pub half: Vec3,
}

#[derive(Clone, Copy, Debug)]
struct Bounds {
    min: Vec3,
    max: Vec3,
}
impl Bounds {
    fn overlaps(self, other: Self) -> bool {
        self.min.cmple(other.max).all() && self.max.cmpge(other.min).all()
    }
    fn union(self, other: Self) -> Self {
        Self {
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }
}
/// Conservative segment/expanded-box broad phase. A long diagonal sight line
/// must not test every brush in the entire rectangle between its endpoints.
struct SweepBounds {
    bounds: Bounds,
    start: Vec3,
    inverse: Vec3,
    padding: Vec3,
}
impl SweepBounds {
    fn new(start: Vec3, end: Vec3, half: Vec3) -> Self {
        let delta = end - start;
        let mut inverse = Vec3::ZERO;
        for axis in 0..3 {
            if delta[axis] != 0. { inverse[axis] = 1. / delta[axis]; }
        }
        let padding = half + Vec3::splat(SKIN);
        Self { bounds: Bounds { min: start.min(end) - padding, max: start.max(end) + padding }, start, inverse, padding }
    }
    fn overlaps(&self, bounds: Bounds) -> bool {
        if !bounds.overlaps(self.bounds) { return false; }
        let mut enter = 0_f32;
        let mut leave = 1_f32;
        for axis in 0..3 {
            // The enclosing box above already checks parallel/zero-length axes.
            if self.inverse[axis] == 0. { continue; }
            let a = (bounds.min[axis] - self.padding[axis] - self.start[axis]) * self.inverse[axis];
            let b = (bounds.max[axis] + self.padding[axis] - self.start[axis]) * self.inverse[axis];
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
            if enter > leave { return false; }
        }
        true
    }
}
#[derive(Clone, Debug)]
struct Hull {
    planes: Vec<Plane>,
    bounds: Bounds,
    /// Part of a moving shape that stops bodies and lets shots by.
    shots_pass: bool,
    /// A piece of a curve, whose first plane is its back: it stops only what comes at its front.
    one_sided: bool,
    /// A curve's piece keeps its corners, for a body that is round: see `past_corner`.
    corners: Vec<Vec3>,
}
/// The convex outline of `points`, counter-clockwise.
fn outline(mut points: Vec<Vec2>) -> Vec<Vec2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let mut around: Vec<Vec2> = Vec::new();
    for back in [false, true] {
        let kept = around.len();
        let mut add = |p: Vec2| {
            while around.len() >= kept + 2 && (around[around.len() - 1] - around[around.len() - 2]).perp_dot(p - around[around.len() - 1]) <= 0. {
                around.pop();
            }
            around.push(p);
        };
        if back { points.iter().rev().for_each(|&p| add(p)) } else { points.iter().for_each(|&p| add(p)) }
        // Each half ends where the other begins.
        around.pop();
    }
    around
}
impl Hull {
    /// Exact convex-volume membership, the same test `World::liquid_at` applies to static liquids.
    fn contains(&self, point: Vec3) -> bool {
        point.cmpge(self.bounds.min).all()
            && point.cmple(self.bounds.max).all()
            && self
                .planes
                .iter()
                .all(|p| p.normal.dot(point) <= p.distance)
    }
}
impl Hull {
    /// The side of a curve's piece that faces a body round from above, `radius` wide and more than
    /// `slack` clear of it. Its planes, moved out by that radius, meet in points further off than
    /// that: past a square corner by nearly half as much again. A brush keeps its own sides, bevels
    /// and all: levels are built to them (m7l2b's broken floor lets a player fall past its ledges).
    fn past_corner(&self, middle: Vec3, radius: f32, slack: f32) -> Option<Plane> {
        if self.corners.is_empty() {
            return None;
        }
        let seen = outline(self.corners.iter().map(|c| c.truncate()).collect());
        let at = middle.truncate();
        let mut nearest: Option<(f32, Vec2)> = None;
        let mut outside = false;
        for (i, &a) in seen.iter().enumerate() {
            let along = seen[(i + 1) % seen.len()] - a;
            outside |= along.perp_dot(at - a) < 0.;
            let point = a + along * ((at - a).dot(along) / along.length_squared()).clamp(0., 1.);
            let distance = point.distance(at);
            if nearest.is_none_or(|(d, _)| distance < d) {
                nearest = Some((distance, point));
            }
        }
        let (distance, point) = nearest.filter(|(d, _)| outside && *d > radius + slack)?;
        let normal = ((at - point) / distance).extend(0.);
        Some(Plane { normal, distance: normal.truncate().dot(point) })
    }
    /// Box sweeps also need world-axis and edge/axis separating planes. Rotating
    /// the BSP's precomputed bevels alone leaves phantom solid corners outside
    /// the model bounds, so a downward trace can report start-solid at clear feet.
    /// Turned by `rotation` about `pivot`, which moves to `origin`. Every plane of a convex hull
    /// still bounds it once turned, so the planes are turned as they are; the box round it is
    /// the box round its turned corners, a little loose.
    fn turned(&self, pivot: Vec3, origin: Vec3, rotation: Quat) -> Self {
        let planes = self
            .planes
            .iter()
            .map(|p| {
                let normal = rotation * p.normal;
                Plane { normal, distance: p.distance - p.normal.dot(pivot) + normal.dot(origin) }
            })
            .collect();
        let (lo, hi) = (self.bounds.min, self.bounds.max);
        let mut bounds = Bounds { min: Vec3::splat(f32::MAX), max: Vec3::splat(f32::MIN) };
        for i in 0..8 {
            let corner = Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z });
            let at = origin + rotation * (corner - pivot);
            bounds.min = bounds.min.min(at);
            bounds.max = bounds.max.max(at);
        }
        let corners = self.corners.iter().map(|c| origin + rotation * (*c - pivot)).collect();
        Self { planes, bounds, shots_pass: self.shots_pass, one_sided: self.one_sided, corners }
    }
    fn transformed(source: &[Plane], origin: Vec3, rotation: Quat) -> Result<Self> {
        let mut vertices = Vec::<Vec3>::new();
        for (i, a) in source.iter().enumerate() {
            for (j, b) in source.iter().enumerate().skip(i + 1) {
                for c in &source[j + 1..] {
                    let determinant = a.normal.dot(b.normal.cross(c.normal));
                    if determinant.abs() < 0.00001 {
                        continue;
                    }
                    let v = (a.distance * b.normal.cross(c.normal)
                        + b.distance * c.normal.cross(a.normal)
                        + c.distance * a.normal.cross(b.normal))
                        / determinant;
                    if v.is_finite()
                        && source.iter().all(|p| p.normal.dot(v) - p.distance <= 0.01)
                        && !vertices.iter().any(|p| p.distance_squared(v) < 0.0001)
                    {
                        vertices.push(v);
                    }
                }
            }
        }
        ensure!(
            vertices.len() >= 4,
            "Inline collision brush has no closed volume"
        );
        let mut edges = Vec::<Vec3>::new();
        for (i, a) in vertices.iter().enumerate() {
            for b in &vertices[i + 1..] {
                // Two shared supporting planes identify a hull edge. Do not add
                // diagonals joining vertices across a face or the brush interior.
                if source
                    .iter()
                    .filter(|p| {
                        (p.normal.dot(*a) - p.distance).abs() <= 0.01
                            && (p.normal.dot(*b) - p.distance).abs() <= 0.01
                    })
                    .count()
                    >= 2
                {
                    let edge = (rotation * (*b - *a)).normalize();
                    if !edges
                        .iter()
                        .any(|e| e.distance_squared(edge).min(e.distance_squared(-edge)) < 1e-10)
                    {
                        edges.push(edge);
                    }
                }
            }
        }
        let points = vertices
            .iter()
            .map(|v| origin + rotation * *v)
            .collect::<Vec<_>>();
        let mut planes = source
            .iter()
            .map(|p| {
                let normal = rotation * p.normal;
                Plane {
                    normal,
                    distance: p.distance + normal.dot(origin),
                }
            })
            .collect::<Vec<_>>();
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        for axis in axes {
            add_support(&mut planes, &points, axis);
            add_support(&mut planes, &points, -axis);
        }
        for edge in edges {
            for axis in axes {
                let bevel = edge.cross(axis);
                if bevel.length_squared() > 0.000001 {
                    add_support(&mut planes, &points, bevel.normalize());
                    add_support(&mut planes, &points, -bevel.normalize());
                }
            }
        }
        Ok(Self {
            planes,
            bounds: Bounds {
                min: points.iter().copied().reduce(Vec3::min).unwrap(),
                max: points.iter().copied().reduce(Vec3::max).unwrap(),
            },
            shots_pass: false,
            one_sided: false,
            corners: Vec::new(),
        })
    }
}
fn add_support(planes: &mut Vec<Plane>, points: &[Vec3], normal: Vec3) {
    // Near-parallel is insufficient here: even the first fraction of a degree
    // of shelf rotation needs its own world-axis bevel to agree with the bounds.
    if planes
        .iter()
        .any(|p| p.normal.distance_squared(normal) < 1e-10)
    {
        return;
    }
    let distance = points
        .iter()
        .map(|p| normal.dot(*p))
        .fold(f32::NEG_INFINITY, f32::max);
    planes.push(Plane { normal, distance });
}
/// A checked inline BSP model, transformed independently of the static BVH.
#[derive(Clone, Debug)]
pub struct Collider {
    hulls: std::sync::Arc<Vec<Hull>>,
    /// How far the hulls stand from where they were made. Moving a shape changes only this: a
    /// lift's room can be thousands of hulls, and moves every frame.
    offset: Vec3,
    /// A search tree over many hulls, made at the first query and shared by every moved copy.
    tree: std::sync::Arc<std::sync::OnceLock<Node>>,
    /// Around the hulls where they stand.
    bounds: Option<Bounds>,
    lazy: Option<std::sync::Arc<model_shape::Placed>>,
    /// `Rules::graze` of the game it was made for.
    graze: f32,
    /// Made only of player clip: it stops the player, and characters pass (a Borg forcefield).
    pub(crate) player_clip_only: bool,
}
/// A brush-entity or moving liquid volume, published by a level controller each frame.
/// `contents` carries the liquid bits (`LIQUID_MASK`); the volume may move between frames.
#[derive(Clone, Debug)]
pub struct Liquid {
    pub contents: i32,
    pub volume: Collider,
}
impl Collider {
    /// The box around everything solid in it.
    pub fn extent(&self) -> Option<(Vec3, Vec3)> {
        if let Some(b) = self.bounds {
            return Some((b.min, b.max));
        }
        self.hulls().iter().map(|h| h.bounds).reduce(Bounds::union).map(|b| (b.min + self.offset, b.max + self.offset))
    }
    fn hulls(&self) -> &[Hull] {
        self.lazy.as_ref().map_or(self.hulls.as_slice(), |p|p.hulls())
    }
    /// Each hull the query may meet; the query is in the hulls' own place, without the offset.
    fn visit(&self, query: &SweepBounds, callback: &mut impl FnMut(&Hull)) {
        /// Fewer than this are looked through one by one.
        const TREE_FROM: usize = 64;
        let hulls = self.hulls();
        if hulls.len() < TREE_FROM {
            hulls.iter().filter(|h| query.overlaps(h.bounds)).for_each(callback);
            return;
        }
        let tree = self.tree.get_or_init(|| Node::build(hulls, &mut (0..hulls.len()).collect::<Vec<_>>()));
        tree.visit(query, &mut |i| {
            if query.overlaps(hulls[i].bounds) {
                callback(&hulls[i]);
            }
        });
    }
    /// A representative point in one convex brush, even when the union's
    /// bounding-box centre lies in a gap between disconnected brushes.
    pub(crate) fn interior_point(&self) -> Option<Vec3> {
        for hull in self.hulls().iter() {
            let center = (hull.bounds.min + hull.bounds.max) * 0.5;
            if hull.contains(center) {
                return Some(center + self.offset);
            }
            let mut sum = Vec3::ZERO;
            let mut count = 0;
            for (i, a) in hull.planes.iter().enumerate() {
                for (j, b) in hull.planes.iter().enumerate().skip(i + 1) {
                    for c in &hull.planes[j + 1..] {
                        let det = a.normal.dot(b.normal.cross(c.normal));
                        if det.abs() < 0.00001 {
                            continue;
                        }
                        let v = (a.distance * b.normal.cross(c.normal)
                            + b.distance * c.normal.cross(a.normal)
                            + c.distance * a.normal.cross(b.normal))
                            / det;
                        if v.is_finite()
                            && hull
                                .planes
                                .iter()
                                .all(|p| p.normal.dot(v) <= p.distance + 0.01)
                        {
                            sum += v;
                            count += 1;
                        }
                    }
                }
            }
            if count > 0 && hull.contains(sum / count as f32) {
                return Some(sum / count as f32 + self.offset);
            }
        }
        None
    }
    /// Whether the point lies inside any of this collider's convex hulls.
    pub fn contains(&self, point: Vec3) -> bool {
        let point = point - self.offset;
        let mut inside = false;
        self.visit(&SweepBounds::new(point, point, Vec3::ZERO), &mut |h| inside = inside || h.contains(point));
        inside
    }
    #[cfg(test)]
    pub fn fixture(min: Vec3, max: Vec3) -> Self {
        Self::box_bounds(min, max)
    }
    /// An axis-aligned entity hull (model rotation does not rotate its bounds).
    pub fn box_bounds(min: Vec3, max: Vec3) -> Self {
        Self::from_hulls(World::fixture(&[(min, max)]).hulls)
    }
    fn from_hulls(hulls: Vec<Hull>) -> Self {
        let bounds = hulls.iter().map(|h| h.bounds).reduce(Bounds::union);
        Self {
            hulls: std::sync::Arc::new(hulls),
            offset: Vec3::ZERO,
            tree: Default::default(),
            bounds,
            lazy: None,
            graze: rules().graze(),
            player_clip_only: false,
        }
    }
    pub fn triangles(triangles: &[[Vec3; 3]], origin: Vec3, rotation: Quat) -> Self {
        Self::from_hulls(
            triangles
                .iter()
                .filter_map(|t| {
                    triangle_hull(
                        origin + rotation * t[0],
                        origin + rotation * t[1],
                        origin + rotation * t[2],
                    )
                })
                .collect(),
        )
    }
    /// A model that people meet as the box around it, and shots only where it is drawn.
    pub fn boxed_mesh(mesh: &[[Vec3; 3]], min: Vec3, max: Vec3) -> Self {
        let around = Self::box_bounds(min, max).hulls.iter().map(|h| Hull { shots_pass: true, ..h.clone() }).collect::<Vec<_>>();
        let drawn = mesh.iter().filter_map(|t| triangle_hull(t[0], t[1], t[2]));
        Self::from_hulls(around.into_iter().chain(drawn).collect())
    }
    /// The same solid turned by `rotation` about `pivot` and moved so that `pivot` lands on
    /// `origin`: an inline model that a script has moved and turned.
    pub fn placed(&self, pivot: Vec3, origin: Vec3, rotation: Quat) -> Self {
        if rotation.angle_between(Quat::IDENTITY) < 1e-4 {
            return self.translated(origin - pivot);
        }
        let hulls = self.hulls().iter().map(|h| h.turned(pivot - self.offset, origin, rotation)).collect::<Vec<_>>();
        Self { player_clip_only: self.player_clip_only, ..Self::from_hulls(hulls) }
    }
    /// The same solid moved by `offset`, sharing its hulls.
    pub fn translated(&self, offset: Vec3) -> Self {
        let bounds = self.bounds.map(|b| Bounds { min: b.min + offset, max: b.max + offset });
        Self { offset: self.offset + offset, bounds, ..self.clone() }
    }
    pub fn model(
        map: &Bsp,
        index: usize,
        origin: Vec3,
        rotation: Quat,
        solids_only: bool,
    ) -> Result<Self> {
        let model = map
            .models
            .get(index)
            .ok_or_else(|| anyhow::anyhow!("Invalid inline model {index}"))?;
        let mut hulls = Vec::new();
        let mut clip_only = true;
        for i in model.brushes.clone() {
            let brush = &map.brushes[i];
            let contents = map.shaders[brush.shader].contents;
            if solids_only && contents & PLAYER_MASK == 0 {
                continue;
            }
            // (`moveclip` stops both: m4l1a's shuttle ramp is one, and must hold up who leaves.)
            clip_only &= contents & (PLAYER_MASK | MONSTER_CLIP) == PLAYER_CLIP;
            let planes = map.side_planes[brush.sides.clone()]
                .iter()
                .map(|&p| map.planes[p])
                .collect::<Vec<_>>();
            let hull = Hull::transformed(&planes, origin, rotation)?;
            hulls.push(Hull { shots_pass: contents & SHOT_MASK == 0, ..hull });
        }
        let any = !hulls.is_empty();
        Ok(Self { player_clip_only: solids_only && any && clip_only, ..Self::from_hulls(hulls) })
    }
    /// `model` with its curved surfaces, solid as the world's are: the bars of m7l1b's sewer gate
    /// are patches between two brush rails, and brushes alone let anyone walk through it. What a
    /// curve stops is up to its contents alone: every clip carries the nonsolid flag (`0x4000`) too,
    /// and the clips round m5l2b's canisters are there to be stood on.
    pub fn model_and_patches(map: &Bsp, index: usize) -> Result<Self> {
        Self::model_and_patches_by(map, index, rules())
    }
    fn model_and_patches_by(map: &Bsp, index: usize, rules: &Rules) -> Result<Self> {
        let brushes = Self::model(map, index, Vec3::ZERO, Quat::IDENTITY, true)?;
        let mut hulls = Vec::new();
        let mut clip_only = brushes.player_clip_only || brushes.hulls().is_empty();
        for surface in &map.surfaces[map.models[index].surfaces.clone()] {
            let shader = &map.shaders[surface.shader];
            if surface.kind != 2 || !rules.solid_curve(shader, PLAYER_MASK) {
                continue;
            }
            clip_only &= shader.contents & (PLAYER_MASK | MONSTER_CLIP) == PLAYER_CLIP;
            let (v, i) = map.triangulate(surface);
            hulls.extend(i.chunks_exact(3).filter_map(|t| {
                curve_hull(v[t[0] as usize].position, v[t[1] as usize].position, v[t[2] as usize].position, rules)
                    .map(|h| Hull { shots_pass: shader.contents & SHOT_MASK == 0, ..h })
            }));
        }
        if hulls.is_empty() {
            return Ok(brushes);
        }
        hulls.extend(brushes.hulls().iter().cloned());
        Ok(Self { player_clip_only: clip_only, ..Self::from_hulls(hulls) })
    }
    pub fn trace(&self, start: Vec3, end: Vec3, size: impl Into<Size>) -> Trace {
        let size = size.into();
        let mut out = Trace::default();
        let query = SweepBounds::new(start, end, size.half);
        if self.bounds.is_some_and(|b| query.overlaps(b)) {
            self.clip(start, end, size, &mut out);
        }
        out
    }
    /// `trace` for a shot, which its clips let by: m5l2b's gas towers stand in a `moveclip` box, and
    /// their vents are welded shut through it.
    fn shot_trace(&self, start: Vec3, end: Vec3, half: Vec3) -> Trace {
        let mut out = Trace::default();
        if self.bounds.is_some_and(|b| SweepBounds::new(start, end, half).overlaps(b)) {
            let (start, end) = (start - self.offset, end - self.offset);
            self.visit(&SweepBounds::new(start, end, half), &mut |h| {
                if !h.shots_pass {
                    clip_hull(h, start, end, half, self.graze, &mut out);
                }
            });
        }
        out
    }
    fn clip(&self, start: Vec3, end: Vec3, size: Size, out: &mut Trace) {
        let (start, end) = (start - self.offset, end - self.offset);
        self.visit(&SweepBounds::new(start, end, size.half), &mut |h| clip_hull(h, start, end, size, self.graze, out));
    }
    pub fn touches(&self, start: Vec3, end: Vec3, size: impl Into<Size>) -> bool {
        let t = self.trace(start, end, size);
        t.start_solid || t.fraction < 1.
    }
    /// Whether a body that tall at `feet` overlaps a curve that has just moved `by` towards its own
    /// front: the domed top of a rising pod takes up whoever stands on it (m5l2b), while the ring
    /// round a lift slides past whoever is walking out through it (m8l2b).
    pub fn curve_moved_into(&self, feet: Vec3, height: f32, by: Vec3) -> bool {
        let size = player_body(height);
        let middle = feet + Vec3::Z * size.half.z - self.offset;
        self.hulls().iter().filter(|h| h.one_sided).any(|h| {
            // A curve's first plane is its back.
            h.planes[0].normal.dot(by) < -0.01 * by.length()
                && h.planes.iter().all(|p| p.normal.dot(middle) - p.distance - size.reach(p.normal) < 0.)
                && size.round.is_none_or(|r| h.past_corner(middle, r, 0.).is_none())
        })
    }
    /// Small contact correction for opt-in rotating pushers. Their passenger's
    /// axis-aligned box does not rotate with the model, so carrying its centre
    /// alone may leave a corner inside a neighbouring face. World obstruction
    /// must still be checked by the caller before committing this displacement.
    pub fn separate_body(&self, feet: Vec3, limit: f32) -> Option<Vec3> {
        let start=feet+PLAYER_CENTER;
        let size=player_slice(PLAYER_HALF.z);
        let mut point=start;
        for _ in 0..32 {
            let local=point-self.offset;
            let correction=self.hulls().iter().find_map(|h| {
                if local.cmplt(h.bounds.min-size.half).any() || local.cmpgt(h.bounds.max+size.half).any() {return None;}
                let mut nearest=(f32::INFINITY,Vec3::ZERO);
                for p in &h.planes {
                    let depth=p.distance+size.reach(p.normal)-p.normal.dot(local);
                    if depth<0. {return None;}
                    if depth<nearest.0 {nearest=(depth,p.normal);}
                }
                nearest.0.is_finite().then_some(nearest.1*(nearest.0+SKIN))
            });
            let Some(delta)=correction else {
                return (!self.touches(point,point,size)).then_some(point-PLAYER_CENTER);
            };
            point+=delta;
            if point.distance(start)>limit {return None;}
        }
        None
    }
    /// A rider stays upright when a platform tilts. Rotating the feet alone can
    /// embed the bottom corner of the body in the newly tilted support.
    pub fn rider_feet(&self, carried: Vec3) -> Option<(Vec3, Vec3)> {
        let size = player_slice(PLAYER_HALF.z);
        let above = carried + Vec3::Z * 2.;
        let below = carried - Vec3::Z * 2.;
        let t = self.trace(above + PLAYER_CENTER, below + PLAYER_CENTER, size);
        let feet = above.lerp(below, t.fraction);
        (!t.start_solid
            && t.fraction < 1.
            && t.normal.z >= 0.65
            && !self.touches(feet + PLAYER_CENTER, feet + PLAYER_CENTER, size))
        .then_some((feet, t.normal))
    }
}
#[derive(Debug)]
enum Node {
    Leaf {
        bounds: Bounds,
        hulls: Vec<usize>,
    },
    Branch {
        bounds: Bounds,
        left: Box<Node>,
        right: Box<Node>,
    },
}
impl Node {
    fn build(hulls: &[Hull], indices: &mut [usize]) -> Self {
        let bounds = indices
            .iter()
            .map(|&i| hulls[i].bounds)
            .reduce(Bounds::union)
            .unwrap();
        if indices.len() <= 8 {
            return Self::Leaf {
                bounds,
                hulls: indices.to_vec(),
            };
        }
        let extent = bounds.max - bounds.min;
        let axis = if extent.x >= extent.y && extent.x >= extent.z {
            0
        } else if extent.y >= extent.z {
            1
        } else {
            2
        };
        indices.sort_unstable_by(|&a, &b| {
            (hulls[a].bounds.min[axis] + hulls[a].bounds.max[axis])
                .total_cmp(&(hulls[b].bounds.min[axis] + hulls[b].bounds.max[axis]))
        });
        let middle = indices.len() / 2;
        let (a, b) = indices.split_at_mut(middle);
        Self::Branch {
            bounds,
            left: Box::new(Self::build(hulls, a)),
            right: Box::new(Self::build(hulls, b)),
        }
    }
    fn visit(&self, query: &SweepBounds, callback: &mut impl FnMut(usize)) {
        match self {
            Self::Leaf { bounds, hulls } => {
                if query.overlaps(*bounds) {
                    for &h in hulls {
                        callback(h);
                    }
                }
            }
            Self::Branch {
                bounds,
                left,
                right,
            } => {
                if query.overlaps(*bounds) {
                    left.visit(query, callback);
                    right.visit(query, callback);
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Trace {
    pub fraction: f32,
    pub normal: Vec3,
    pub start_solid: bool,
    pub all_solid: bool,
}
impl Default for Trace {
    fn default() -> Self {
        Self {
            fraction: 1.,
            normal: Vec3::ZERO,
            start_solid: false,
            all_solid: false,
        }
    }
}
#[derive(Debug)]
pub struct World {
    pub traversal: crate::traversal::Traversal,
    dynamic: Vec<Collider>,
    /// Those of them a route goes round (`set_obstacles`).
    obstacles: Vec<Collider>,
    /// People in the way of the player, who don't get in each other's way or their own.
    bodies: Vec<Collider>,
    pub bodies_off: std::cell::Cell<bool>,
    /// How tall the player's body is just now: crouching changes it.
    body_height: std::cell::Cell<f32>,
    settled_supports: Vec<Collider>,
    weapon_obstacles: Vec<(usize, Collider)>,
    camera_obstacles: Vec<Collider>,
    liquids: Vec<(i32, Hull)>,
    dynamic_liquids: Vec<Liquid>,
    /// The map's brushes that can be climbed (`Rules::ladder_contents`).
    ladders: Vec<Bounds>,
    hulls: Vec<Hull>,
    /// Hulls that stop bodies but not shots: player and monster clips with no solid contents.
    clip_only: Vec<bool>,
    /// What stops each hull's bodies: solid, player clip and monster clip bits.
    blocks: Vec<i32>,
    /// The clip bits that don't stop the body moving now: monster clips for the player (the
    /// default), player clips while characters move (`for_characters`).
    passes: std::cell::Cell<i32>,
    tree: Option<Node>,
    /// `Rules::graze` of the game it was made for.
    graze: f32,
    pub brush_count: usize,
    pub patch_count: usize,
    pub min: Vec3,
    pub max: Vec3,
}

impl World {
    pub fn from_bsp(map: &Bsp) -> Result<Self> {
        Self::from_bsp_by(map, rules())
    }
    fn from_bsp_by(map: &Bsp, rules: &Rules) -> Result<Self> {
        // Monster clips stop characters only.
        Self::from_bsp_mask(map, if rules.no_monster_clips { PLAYER_MASK } else { PLAYER_MASK | MONSTER_CLIP }, rules)
    }
    /// Move characters, not the player, until called again with false: player clips let them
    /// through and monster clips stop them, as in the Quake 3 family.
    pub fn for_characters(&self, on: bool) {
        self.passes.set(if on { PLAYER_CLIP } else { MONSTER_CLIP });
    }
    /// Whether player clips are letting what moves through.
    pub fn passes_characters(&self) -> bool {
        self.passes.get() == PLAYER_CLIP
    }
    /// Scripted actors use solid and monster-clip, not Alice's player-only clips.
    pub fn actor_world(map: &Bsp) -> Result<Self> {
        let world = Self::from_bsp_mask(map, 1 | MONSTER_CLIP, rules())?;
        world.for_characters(true);
        Ok(world)
    }
    fn from_bsp_mask(map: &Bsp, mask: i32, rules: &Rules) -> Result<Self> {
        let mut hulls = Vec::new();
        let mut clip_only = Vec::new();
        let mut blocks = Vec::new();
        let mut liquids = Vec::new();
        let mut ladders = Vec::new();
        for index in map.world_brushes.clone() {
            let brush = &map.brushes[index];
            let contents = map.shaders[brush.shader].contents;
            if contents & (mask | LIQUID_MASK | rules.ladder_contents) == 0 {
                continue;
            }
            let planes = map.side_planes[brush.sides.clone()]
                .iter()
                .map(|&p| map.planes[p])
                .collect::<Vec<_>>();
            // The shipped brushes include six axial bounding planes. Require those rather than
            // guessing finite bounds and accidentally culling a collidable wall.
            let (min, max) = brush_bounds(&planes);
            ensure!(
                min.is_finite() && max.is_finite() && min.cmple(max + Vec3::splat(0.01)).all(),
                "Brush {index} lacks valid axial bounds"
            );
            let hull = Hull {
                planes,
                bounds: Bounds { min, max },
                shots_pass: false,
                one_sided: false,
                corners: Vec::new(),
            };
            if contents & rules.ladder_contents != 0 {
                ladders.push(hull.bounds);
            }
            if contents & LIQUID_MASK != 0 {
                liquids.push((contents & LIQUID_MASK, hull.clone()));
            }
            if contents & mask != 0 {
                hulls.push(hull);
                clip_only.push(contents & 1 == 0);
                blocks.push(contents & mask);
            }
        }
        let brush_count = hulls.len();
        for index in map.world_surfaces.clone() {
            let surface = &map.surfaces[index];
            let shader = &map.shaders[surface.shader];
            let solid = match surface.kind {
                2 => rules.solid_curve(shader, mask),
                crate::bsp::TERRAIN => shader.contents & mask != 0,
                _ => false,
            };
            if !solid {
                continue;
            }
            let (v, i) = map.triangulate(surface);
            for t in i.chunks_exact(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| v[i as usize].position);
                let hull = if surface.kind == 2 { curve_hull(a, b, c, rules) } else { triangle_hull(a, b, c) };
                if let Some(hull) = hull {
                    hulls.push(hull);
                    clip_only.push(shader.contents & 1 == 0);
                    blocks.push(shader.contents & mask);
                }
            }
        }
        let patch_count = hulls.len() - brush_count;
        let tree = if hulls.is_empty() {
            None
        } else {
            Some(Node::build(
                &hulls,
                &mut (0..hulls.len()).collect::<Vec<_>>(),
            ))
        };
        Ok(Self {
            traversal: crate::traversal::Traversal::load(map)?,
            dynamic: Vec::new(),
            obstacles: Vec::new(),
            bodies: Vec::new(),
            bodies_off: std::cell::Cell::new(false),
            body_height: std::cell::Cell::new(crate::games::active().body),
            settled_supports: Vec::new(),
            weapon_obstacles: Vec::new(),
            camera_obstacles: Vec::new(),
            liquids,
            dynamic_liquids: Vec::new(),
            ladders,
            hulls,
            tree,
            graze: rules.graze(),
            brush_count,
            patch_count,
            clip_only,
            blocks,
            passes: std::cell::Cell::new(MONSTER_CLIP),
            min: map.world_min,
            max: map.world_max,
        })
    }

    /// Trace a box centre from start to end. Zero extents give a point trace.
    pub fn sweep(&self, start: Vec3, end: Vec3, size: impl Into<Size>) -> Trace {
        self.sweep_except(start, end, size, None)
    }
    /// Damage traces may contact a destructible obstacle itself, but must still
    /// respect every other obstacle. Movement never supplies an exception.
    /// For traces: which kind of solid stops a body going that way first, and where that solid is
    /// if it isn't part of the map.
    pub fn what_stops(&self, start: Vec3, end: Vec3, size: impl Into<Size>) -> String {
        let size = size.into();
        let whole = self.sweep(start, end, size);
        if whole.fraction >= 1. && !whole.start_solid {
            return "nothing".into();
        }
        let kinds = [("thing", &self.dynamic), ("obstacle", &self.obstacles), ("character", &self.bodies)];
        let hit = kinds.into_iter().flat_map(|(kind, list)| list.iter().map(move |c| (kind, c))).find(|(_, c)| {
            let t = c.trace(start, end, size);
            if whole.start_solid { t.start_solid } else { t.fraction <= whole.fraction + 1e-3 }
        });
        let how = if whole.start_solid { "being in " } else { "" };
        hit.map_or_else(|| format!("{how}the map, facing {:.1}", whole.normal), |(kind, c)| {
            let (low, high) = c.extent().unwrap_or_default();
            format!("{how}{kind} from {low:.0} to {high:.0}")
        })
    }
    pub fn sweep_except(&self, start: Vec3, end: Vec3, size: impl Into<Size>, ignore: Option<usize>) -> Trace {
        let size = size.into();
        let mut result = self.sweep_geometry(start, end, size);
        for (id, collider) in &self.weapon_obstacles {
            if Some(*id) == ignore {
                continue;
            }
            collider.clip(start, end, size, &mut result);
        }
        result
    }
    /// Visible scenery can block the view without changing player or weapon collision.
    pub fn set_camera_obstacles(&mut self, obstacles: Vec<Collider>) {
        self.camera_obstacles = obstacles;
    }
    pub fn camera_sweep(&self, start: Vec3, end: Vec3, half: Vec3) -> Trace {
        let mut result = self.sweep(start, end, half);
        for collider in &self.camera_obstacles {
            let trace = collider.trace(start, end, half);
            result.start_solid |= trace.start_solid;
            result.all_solid |= trace.all_solid;
            if trace.fraction < result.fraction {
                result.fraction = trace.fraction;
                result.normal = trace.normal;
            }
        }
        result
    }
    pub fn set_weapon_obstacles(&mut self, obstacles: Vec<Target>) {
        self.weapon_obstacles = obstacles
            .into_iter()
            .map(|t| {
                (
                    t.id,
                    Collider::from_hulls(
                        Self::fixture(&[(t.center - t.half, t.center + t.half)]).hulls,
                    ),
                )
            })
            .collect();
    }
    pub fn sweep_geometry(&self, start: Vec3, end: Vec3, size: impl Into<Size>) -> Trace {
        let size = size.into();
        let mut result = self.ledge_trace(start, end, size);
        let bodies = if self.bodies_off.get() { &[][..] } else { &self.bodies[..] };
        // Player clips let characters through, in an inline model as in the world.
        let characters = self.passes.get() & PLAYER_CLIP != 0;
        let solids = self.dynamic.iter().filter(|c| !(characters && c.player_clip_only)).map(|c| (c, false));
        for (collider, body) in solids.chain(bodies.iter().map(|c| (c, true))) {
            let t = collider.trace(start, end, size);
            // A person who has walked into the player (a character a script sends to where the
            // player stands) doesn't hold the player fast: the player can step away from them,
            // though not on into them.
            if body && t.start_solid {
                let middle = collider.extent().map_or(start, |(lo, hi)| (lo + hi) * 0.5);
                if (end - middle).truncate().length() >= (start - middle).truncate().length() {
                    continue;
                }
            }
            result.start_solid |= t.start_solid;
            result.all_solid |= t.all_solid;
            if t.fraction < result.fraction {
                result.fraction = t.fraction;
                result.normal = t.normal;
            }
        }
        result
    }
    pub fn set_body_height(&self, height: f32) {
        self.body_height.set(height);
    }
    pub fn crouched(&self) -> bool {
        let p = crate::games::active();
        p.crouched_body < p.body && self.body_height.get() <= p.crouched_body
    }
    /// Could a body of this height stand at these feet?
    pub fn room_for(&self, feet: Vec3, height: f32) -> bool {
        let center = feet + Vec3::Z * height * 0.5;
        !self.sweep(center, center, player_body(height)).start_solid
    }
    /// Is a body there inside something that would hold it fast? Unlike `room_for`, not in a curve:
    /// whoever comes through the back of one walks on out of it, as into the ring of clip round
    /// m8l2b's end lift.
    pub fn held_at(&self, feet: Vec3, height: f32) -> bool {
        let center = feet + Vec3::Z * height * 0.5;
        // Any move at all lets curves off.
        self.sweep(center, center + Vec3::Z * 0.01, player_body(height)).start_solid
    }
    /// How far of `by` a body at `feet` can be carried by what it stands on: the level's own walls
    /// hold it back, or slide it along, while the platform goes on under it. Rising is left alone,
    /// and so is one already inside a wall. What is lower than a step doesn't stop it sideways.
    pub fn carried_by(&self, feet: Vec3, height: f32, by: Vec3) -> Vec3 {
        let step = 18f32.min(height * 0.5);
        let raised = player_slice((height - step) * 0.5);
        let mut at = feet + Vec3::Z * (step + raised.half.z);
        let (from, mut left) = (at, by.with_z(0.));
        for _ in 0..2 {
            if left.length_squared() < 1e-9 {
                break;
            }
            let t = self.ledge_trace(at, at + left, raised);
            if t.start_solid {
                return by;
            }
            // Short of the wall, not on it, so the next move along it doesn't start inside it.
            let clear = if t.fraction < 1. { (t.fraction - 0.03 / left.length()).max(0.) } else { 1. };
            at += left * clear;
            left *= 1. - t.fraction;
            left -= t.normal.with_z(0.) * left.dot(t.normal);
        }
        let along = (at - from).with_z(0.);
        // Going down, rock or floor beside the platform keeps them while it sinks on without them.
        let whole = player_body(height);
        let centre = feet + along + Vec3::Z * whole.half.z;
        if by.z < 0. {
            let t = self.ledge_trace(centre, centre + Vec3::Z * by.z, whole);
            if !t.start_solid && t.fraction < 1. {
                return along.with_z((by.z * t.fraction + 0.03).min(0.));
            }
        }
        along.with_z(by.z)
    }
    pub fn set_bodies(&mut self, bodies: Vec<Collider>) {
        self.bodies = bodies;
    }
    /// What a shot meets: as `sweep`, but player and monster clips that aren't solid let it
    /// through, as they do in the Quake 3 family.
    pub fn shot_sweep(&self, start: Vec3, end: Vec3, half: Vec3) -> Trace {
        let query = SweepBounds::new(start, end, half);
        let mut result = Trace::default();
        if let Some(tree) = &self.tree {
            tree.visit(&query, &mut |index| {
                let hull = &self.hulls[index];
                if !self.clip_only.get(index).copied().unwrap_or(false) && query.overlaps(hull.bounds) {
                    clip_hull(hull, start, end, half, self.graze, &mut result);
                }
            });
        }
        let bodies = if self.bodies_off.get() { &[][..] } else { &self.bodies[..] };
        // Player clips let characters through, in an inline model as in the world.
        let characters = self.passes.get() & PLAYER_CLIP != 0;
        for collider in self.dynamic.iter().filter(|c| !(characters && c.player_clip_only)).chain(bodies) {
            let t = collider.shot_trace(start, end, half);
            result.start_solid |= t.start_solid;
            result.all_solid |= t.all_solid;
            if t.fraction < result.fraction {
                result.fraction = t.fraction;
                result.normal = t.normal;
            }
        }
        result
    }
    /// Static support probes for hanging; moving/rotating entities are excluded.
    pub fn ledge_trace(&self, start: Vec3, end: Vec3, size: impl Into<Size>) -> Trace {
        let size = size.into();
        let query = SweepBounds::new(start, end, size.half);
        let mut result = Trace::default();
        let passes = self.passes.get();
        if let Some(tree) = &self.tree {
            tree.visit(&query, &mut |index| {
                let hull = &self.hulls[index];
                if self.blocks.get(index).is_none_or(|b| b & !passes != 0) && query.overlaps(hull.bounds) {
                    clip_hull(hull, start, end, size, self.graze, &mut result);
                }
            });
        }
        for c in &self.settled_supports {
            c.clip(start, end, size, &mut result);
        }
        result
    }
    /// Keep movers, doors and live weapon obstacles when using an actor collision mask.
    pub fn copy_dynamic_from(&mut self, other: &Self) {
        self.dynamic.clone_from(&other.dynamic);
        self.traversal.actor_pushes.clone_from(&other.traversal.actor_pushes);
        self.settled_supports.clone_from(&other.settled_supports);
        self.weapon_obstacles.clone_from(&other.weapon_obstacles);
        self.dynamic_liquids.clone_from(&other.dynamic_liquids);
    }
    /// The things that stand where they are until they are broken, which routes go round. They are
    /// solid through `set_dynamic` like the rest; this only tells the route search of them.
    pub fn set_obstacles(&mut self, obstacles: Vec<Collider>) {
        self.obstacles = obstacles;
    }
    pub fn has_obstacles(&self) -> bool {
        !self.obstacles.is_empty()
    }
    /// Does one of those stand in the way? One already touched can always be left.
    pub fn obstructed(&self, start: Vec3, end: Vec3, half: Vec3) -> bool {
        self.obstacles.iter().any(|c| {
            let t = c.trace(start, end, half);
            !t.start_solid && t.fraction < 1.
        })
    }
    pub fn set_dynamic(&mut self, colliders: Vec<Collider>) {
        self.dynamic = colliders;
    }
    /// Geometry a controller has permanently settled may support hanging and pull-ups.
    /// Active movers are deliberately excluded.
    pub fn set_settled_supports(&mut self, colliders: Vec<Collider>) {
        self.settled_supports = colliders;
    }
    /// Replace the brush-entity and moving liquid volumes. They add to the map's own liquids.
    pub fn set_dynamic_liquids(&mut self, liquids: Vec<Liquid>) {
        self.dynamic_liquids = liquids;
    }
    /// Exact convex-volume membership, including sloped liquid faces. Liquids are not solids.
    pub fn liquid_at(&self, point: Vec3) -> i32 {
        let map_liquid = self.liquids.iter().fold(0, |mask, (contents, hull)| {
            if point.cmpge(hull.bounds.min).all()
                && point.cmple(hull.bounds.max).all()
                && hull
                    .planes
                    .iter()
                    .all(|p| p.normal.dot(point) <= p.distance)
            {
                mask | contents
            } else {
                mask
            }
        });
        self.dynamic_liquids
            .iter()
            .fold(map_liquid, |mask, liquid| {
                if liquid.volume.contains(point) {
                    mask | (liquid.contents & LIQUID_MASK)
                } else {
                    mask
                }
            })
    }
    /// Whether a body with these feet is against one of the map's own ladders.
    pub fn on_ladder(&self, feet: Vec3, height: f32) -> bool {
        self.ladders.iter().any(|b| at_ladder(b.min, b.max, feet, height))
    }
    pub fn liquid_count(&self) -> usize {
        self.liquids.len()
    }
    pub fn body_trace(&self, feet: Vec3, end: Vec3) -> Trace {
        let size = player_body(self.body_height.get());
        let center = Vec3::Z * size.half.z;
        self.sweep(feet + center, end + center, size)
    }
    pub fn body_clear(&self, feet: Vec3) -> bool {
        !self.body_trace(feet, feet).start_solid
    }
    /// Resolve an editor actor origin onto the first walkable support below it.
    /// Check the whole declared body, including dynamic platforms. A small lift
    /// permits editor placements that overlap the floor; walls and ceilings are
    /// never crossed to search for another room's floor.
    pub fn actor_footing(&self, origin: Vec3, center: Vec3, half: Vec3, drop: f32) -> Option<Vec3> {
        if !origin.is_finite()
            || !center.is_finite()
            || !half.is_finite()
            || half.min_element() <= 0.
            || !drop.is_finite()
            || drop < 0.
        {
            return None;
        }
        for lift in [0., 1., 2., 4., 8.] {
            let start = origin + Vec3::Z * lift;
            if self.sweep(start + center, start + center, half).start_solid {
                continue;
            }
            let end = origin - Vec3::Z * drop;
            let trace = self.sweep(start + center, end + center, half);
            if !trace.start_solid && trace.fraction < 1. && trace.normal.z >= 0.65 {
                let landed = start.lerp(end, trace.fraction);
                if !self
                    .sweep(landed + center, landed + center, half)
                    .start_solid
                {
                    return Some(landed);
                }
            }
            // The first clear body determines the accessible space. Raising it
            // farther could jump over a thin obstruction or change floors.
            return None;
        }
        None
    }
    /// Correct only tiny existing overlaps. The entire escape must avoid any
    /// newly encountered solid, and its endpoint must fit the full player box.
    /// Deep obstructions are left for explicit recovery, never a large teleport.
    pub fn correct_footing(&self, feet: Vec3) -> Option<Vec3> {
        let height = self.body_height.get();
        if !self.held_at(feet, height) {
            return None;
        }
        for distance in [0.125, 0.25, 0.5, 1.] {
            // Prefer lifting off a floor, then check equally small side/diagonal escapes.
            for z in [1., 0., -1.] {
                for x in [0., -1., 1.] {
                    for y in [0., -1., 1.] {
                        let direction = Vec3::new(x, y, z).normalize_or_zero();
                        if direction == Vec3::ZERO {
                            continue;
                        }
                        let next = feet + direction * distance;
                        let trace = self.body_trace(feet, next);
                        if !trace.all_solid && trace.fraction >= 1. && !self.held_at(next, height) {
                            return Some(next);
                        }
                    }
                }
            }
        }
        None
    }

    pub fn fixture(boxes: &[(Vec3, Vec3)]) -> Self {
        let hulls = boxes
            .iter()
            .map(|&(min, max)| {
                let mut planes = Vec::new();
                for axis in 0..3 {
                    let mut normal = Vec3::ZERO;
                    normal[axis] = 1.;
                    planes.push(Plane {
                        normal,
                        distance: max[axis],
                    });
                    planes.push(Plane {
                        normal: -normal,
                        distance: -min[axis],
                    });
                }
                Hull {
                    planes,
                    bounds: Bounds { min, max },
                    shots_pass: false,
                    one_sided: false,
                    corners: Vec::new(),
                }
            })
            .collect::<Vec<_>>();
        let tree = if hulls.is_empty() {
            None
        } else {
            Some(Node::build(
                &hulls,
                &mut (0..hulls.len()).collect::<Vec<_>>(),
            ))
        };
        Self {
            dynamic: Vec::new(),
            obstacles: Vec::new(),
            bodies: Vec::new(),
            bodies_off: std::cell::Cell::new(false),
            body_height: std::cell::Cell::new(crate::games::active().body),
            settled_supports: Vec::new(),
            weapon_obstacles: Vec::new(),
            camera_obstacles: Vec::new(),
            liquids: Vec::new(),
            dynamic_liquids: Vec::new(),
            ladders: Vec::new(),
            traversal: Default::default(),
            brush_count: hulls.len(),
            patch_count: 0,
            clip_only: vec![false; hulls.len()],
            blocks: vec![1; hulls.len()],
            passes: std::cell::Cell::new(MONSTER_CLIP),
            hulls,
            tree,
            graze: rules().graze(),
            min: Vec3::splat(-10000.),
            max: Vec3::splat(10000.),
        }
    }
    #[cfg(test)]
    pub fn add_liquid(&mut self, min: Vec3, max: Vec3, contents: i32, slope: Option<Plane>) {
        let mut hull = Self::fixture(&[(min, max)]).hulls.remove(0);
        if let Some(p) = slope {
            hull.planes.push(p);
        }
        self.liquids.push((contents, hull));
    }
    /// Cuts one of a fixture's boxes down by more planes.
    #[cfg(test)]
    pub fn fixture_planes(&mut self, hull: usize, planes: impl IntoIterator<Item = Plane>) {
        self.hulls[hull].planes.extend(planes);
    }
    #[cfg(test)]
    pub fn ramp_fixture() -> Self {
        let mut world = Self::fixture(&[(vec3(-200., -300., -1000.), vec3(500., 300., 1000.))]);
        world.hulls[0].planes.push(Plane {
            normal: vec3(-0.5, 0., 1.).normalize(),
            distance: 0.,
        });
        world
    }
}

/// What a sweep meets of one hull.
enum Met {
    Nothing,
    /// The hull's back, which lets it through.
    Back,
    /// It starts inside, and may end outside.
    Inside { ends_out: bool },
    At { fraction: f32, normal: Vec3 },
}
/// `graze` is `Rules::graze`; `more` are planes that bound the hull besides its own.
fn meet_hull(hull: &Hull, more: &[Plane], start: Vec3, end: Vec3, size: Size, graze: f32) -> Met {
    let mut enter = f32::NEG_INFINITY;
    let mut leave = 1.0f32;
    let mut normal = Vec3::ZERO;
    let mut through_back = false;
    let mut starts_out = false;
    let mut ends_out = false;
    for (side, p) in hull.planes.iter().chain(more).enumerate() {
        let expanded = p.distance + size.reach(p.normal);
        let a = p.normal.dot(start) - expanded;
        let b = p.normal.dot(end) - expanded;
        starts_out |= a >= 0.;
        ends_out |= b >= 0.;
        // A start exactly on a face is allowed to move along it or out of it. A move along a
        // face it rests on, which rounding makes approach the face by a hair while staying
        // outside it, misses the hull too: clipping it would stop the move dead at the start
        // (as it does in a game with `Rules::grazing_stops`).
        if a >= 0. && (b >= a || (b >= 0. && a - b < graze)) {
            return Met::Nothing;
        }
        if a < 0. && b < 0. {
            continue;
        }
        if a > b {
            let fraction = (a - SKIN) / (a - b);
            if fraction > enter {
                enter = fraction;
                normal = p.normal;
                through_back = hull.one_sided && side == 0;
            }
        } else if b > a {
            leave = leave.min((a + SKIN) / (a - b));
        }
        if enter > leave {
            return Met::Nothing;
        }
    }
    if through_back {
        Met::Back
    } else if !starts_out {
        Met::Inside { ends_out }
    } else if enter.is_finite() && enter < leave {
        Met::At { fraction: enter, normal }
    } else {
        Met::Nothing
    }
}
/// `graze` is `Rules::graze`.
fn clip_hull(hull: &Hull, start: Vec3, end: Vec3, size: impl Into<Size>, graze: f32, result: &mut Trace) {
    /// Each finds the corner more closely: a sweep past one turns the side that faces it.
    const TRIES: usize = 8;
    let size = size.into();
    let mut met = meet_hull(hull, &[], start, end, size, graze);
    if let Some(radius) = size.round {
        let mut sides = [Plane { normal: Vec3::ZERO, distance: 0. }; TRIES];
        for tries in 0..TRIES {
            let (at, slack) = match met {
                Met::Inside { .. } => (start, 0.),
                Met::At { fraction, .. } if fraction < result.fraction => (start.lerp(end, fraction.max(0.)), SKIN + 0.01),
                _ => break,
            };
            let Some(side) = hull.past_corner(at, radius, slack) else { break };
            // Whoever is behind a curve comes out past its edges as through its back.
            if hull.one_sided && matches!(met, Met::Inside { .. }) && start != end && side.normal.dot(hull.planes[0].normal) > 1e-3 {
                break;
            }
            sides[tries] = side;
            met = meet_hull(hull, &sides[..=tries], start, end, size, graze);
        }
    }
    match met {
        Met::Nothing | Met::Back => {}
        // As Quake 3's patches: whoever came through the back of a curve moves on out of it, and
        // only a test in place finds them in it.
        Met::Inside { .. } if hull.one_sided && start != end => {}
        Met::Inside { ends_out } => {
            result.start_solid = true;
            if !ends_out {
                result.all_solid = true;
                result.fraction = 0.;
            }
        }
        Met::At { fraction, normal } => {
            if fraction < result.fraction {
                result.fraction = fraction.max(0.);
                result.normal = normal;
            }
        }
    }
}

// A thin, two-sided triangular prism. Face and edge/axis bevels describe the
// Minkowski expansion for a box. Tessellation is an approximation of curved patches.
/// A triangle of a curve, wound as `Bsp::triangulate` gives it. Quake 3 collides with a curve's front
/// alone, the side its normals are on: m8l2b's end lift stands in a ring of clip that lets riders in
/// and keeps them there. A game can have them stop both sides (`Rules::curves_two_sided`).
/// Half of what a triangle is given to be solid.
const CURVE_THICKNESS: f32 = 0.125;
fn curve_hull(a: Vec3, b: Vec3, c: Vec3, rules: &Rules) -> Option<Hull> {
    let hull = triangle_hull(a, b, c)?;
    let through = hull.planes[0].normal * CURVE_THICKNESS;
    let corners = [a, b, c].iter().flat_map(|p| [*p + through, *p - through]).collect();
    Some(Hull { one_sided: !rules.curves_two_sided, corners, ..hull })
}
fn triangle_hull(a: Vec3, b: Vec3, c: Vec3) -> Option<Hull> {
    let cross = (b - a).cross(c - a);
    if cross.length_squared() < 1e-6 {
        return None;
    }
    let n = cross.normalize();
    let thickness = CURVE_THICKNESS;
    let points = [
        a + n * thickness,
        b + n * thickness,
        c + n * thickness,
        a - n * thickness,
        b - n * thickness,
        c - n * thickness,
    ];
    let mut normals = vec![n, -n];
    let axes = [Vec3::X, Vec3::Y, Vec3::Z];
    for axis in axes {
        normals.push(axis);
        normals.push(-axis);
    }
    for edge in [b - a, c - b, a - c, n] {
        let edge = edge.normalize();
        let side = edge.cross(n);
        if side.length_squared() > 1e-6 {
            normals.push(side.normalize());
        }
        for axis in axes {
            let bevel = edge.cross(axis);
            if bevel.length_squared() > 1e-6 {
                normals.push(bevel.normalize());
                normals.push(-bevel.normalize());
            }
        }
    }
    let mut planes: Vec<Plane> = Vec::new();
    for normal in normals {
        if planes.iter().any(|p| p.normal.dot(normal) > 0.99999) {
            continue;
        }
        let distance = points
            .iter()
            .map(|p| normal.dot(*p))
            .fold(f32::NEG_INFINITY, f32::max);
        planes.push(Plane { normal, distance });
    }
    let min = points.iter().copied().reduce(Vec3::min)?;
    let max = points.iter().copied().reduce(Vec3::max)?;
    Some(Hull {
        planes,
        bounds: Bounds { min, max },
        shots_pass: false,
        one_sided: false,
        corners: Vec::new(),
    })
}

/// A bevel among a brush's later sides may turn a sliver inside out (Elite Force's voy4). Quake 3
/// takes the bounds from the first six sides alone, so those stand in then.
fn brush_bounds(planes: &[Plane]) -> (Vec3, Vec3) {
    let (min, max) = axial_bounds(planes);
    if min.cmple(max + Vec3::splat(0.01)).all() || planes.len() <= 6 {
        return (min, max);
    }
    axial_bounds(&planes[..6])
}

/// The box that a brush's axis-aligned sides enclose. Infinite where it has none.
fn axial_bounds(planes: &[Plane]) -> (Vec3, Vec3) {
    let (mut min, mut max) = (Vec3::splat(f32::NEG_INFINITY), Vec3::splat(f32::INFINITY));
    for p in planes {
        for axis in 0..3 {
            if p.normal[(axis + 1) % 3].abs() < 1e-6 && p.normal[(axis + 2) % 3].abs() < 1e-6 {
                if p.normal[axis] > 0.99999 {
                    max[axis] = max[axis].min(p.distance / p.normal[axis]);
                }
                if p.normal[axis] < -0.99999 {
                    min[axis] = min[axis].max(p.distance / p.normal[axis]);
                }
            }
        }
    }
    (min, max)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_brush_turned_inside_out_by_a_bevel_keeps_its_first_six_bounds() {
        // voy4's brush 479 in Elite Force: a seventh side puts its top under its bottom.
        let side = |normal: Vec3, distance: f32| Plane { normal, distance };
        let mut planes = Vec::new();
        for n in [Vec3::X, Vec3::Y, Vec3::Z] {
            planes.extend([side(-n, 0.), side(n, 6.)]);
        }
        planes.push(side(Vec3::Z, -2.));
        assert_eq!(brush_bounds(&planes), (Vec3::ZERO, Vec3::splat(6.)));
        assert_eq!(brush_bounds(&planes[..6]), (Vec3::ZERO, Vec3::splat(6.)));
    }
    #[test]
    fn what_carries_the_player_down_into_rock_leaves_them_on_it() {
        // A ledge at the side of a sinking platform, 10 units under it.
        let w = World::fixture(&[(vec3(10., -50., -100.), vec3(80., 50., -10.))]);
        let taken = |by: f32| w.carried_by(Vec3::ZERO, 56., vec3(0., 0., by)).z;
        assert_eq!(taken(-5.), -5.);
        assert!((-10.0..-9.9).contains(&taken(-30.)));
        assert_eq!(w.carried_by(vec3(-40., 0., 0.), 56., vec3(0., 0., -30.)).z, -30., "clear of it");
    }
    #[test]
    fn what_carries_the_player_into_a_wall_leaves_them_at_it() {
        let world = World::fixture(&[(Vec3::new(50., -100., 0.), Vec3::new(60., 100., 200.)), (Vec3::new(20., -100., -10.), Vec3::new(50., 100., 4.))]);
        let carried = |feet: Vec3, by: Vec3| world.carried_by(feet, 72., by);
        assert_eq!(carried(Vec3::ZERO, Vec3::new(5., 5., 3.)), Vec3::new(5., 5., 3.));
        let into = carried(Vec3::ZERO, Vec3::new(80., 7., 3.));
        assert!((into.x + PLAYER_HALF.x - 50.).abs() < 0.1, "held at the wall: {into}");
        assert!((into.y - 7.).abs() < 0.1 && into.z == 3., "and slid along it: {into}");
        assert_eq!(carried(Vec3::X * 50., Vec3::X * 3.), Vec3::X * 3., "one already inside isn't held");
    }
    #[test]
    fn a_shot_passes_the_clips_of_a_moving_shape_and_not_its_solid_parts() {
        let part = |x: f32, shots_pass| Hull { shots_pass, ..World::fixture(&[(Vec3::new(x, -20., 0.), Vec3::new(x + 10., 20., 60.))]).hulls[0].clone() };
        let mut world = World::fixture(&[]);
        let (a, b) = (Vec3::new(-100., 0., 30.), Vec3::new(100., 0., 30.));
        let moved = Collider::from_hulls(vec![part(0., true), part(50., false)]);
        for shape in [moved.clone(), moved.placed(Vec3::ZERO, Vec3::ZERO, Quat::from_rotation_z(0.1))] {
            world.set_dynamic(vec![shape]);
            assert!((world.sweep(a, b, Vec3::ZERO).fraction - 0.5).abs() < 0.03, "a body stops at the clip");
            assert!((world.shot_sweep(a, b, Vec3::ZERO).fraction - 0.75).abs() < 0.03, "a shot at the solid part");
        }
    }
    #[test]
    fn a_boxed_mesh_stops_people_at_its_box_and_shots_where_it_is_drawn() {
        // Two walls of a wrecked hall, 100 apart, and somebody standing between them.
        let wall = |x: f32| [[vec3(x, -50., 0.), vec3(x, 50., 0.), vec3(x, 50., 100.)], [vec3(x, -50., 0.), vec3(x, 50., 100.), vec3(x, -50., 100.)]];
        let hall = Collider::boxed_mesh(&[wall(-50.), wall(50.)].concat(), vec3(-50., -50., 0.), vec3(50., 50., 100.)).translated(vec3(1000., 0., 0.));
        let (outside, inside) = (vec3(1000., -200., 50.), vec3(1000., 0., 50.));
        assert!(hall.shot_trace(outside, inside, Vec3::ZERO).fraction >= 1., "a shot goes in at the open end");
        assert!(hall.trace(outside, inside, vec3(16., 16., 40.)).fraction < 1., "a person doesn't");
        // Off the seam between a wall's two triangles, which a line without width can slip along.
        assert!(hall.shot_trace(vec3(800., 10., 50.), vec3(1000., 10., 50.), Vec3::ZERO).fraction < 1., "a wall stops a shot");
    }
    #[test]
    fn a_player_clip_model_stops_the_player_and_lets_characters_through() {
        let mut world = World::fixture(&[]);
        let mut field = Collider::fixture(Vec3::new(40., -100., 0.), Vec3::new(50., 100., 100.));
        field.player_clip_only = true;
        world.set_dynamic(vec![field.translated(Vec3::ZERO)]);
        let (a, b) = (Vec3::new(0., 0., 40.), Vec3::new(100., 0., 40.));
        assert!(world.sweep(a, b, Vec3::splat(12.)).fraction < 1., "the player is stopped");
        world.for_characters(true);
        assert!(world.sweep(a, b, Vec3::splat(12.)).fraction >= 1., "a character passes");
    }
    #[test]
    fn a_move_along_a_face_rounding_brings_closer_is_not_stopped() {
        // A floor tilted a little, as m4l1a's catwalk grates are, and a body resting on it.
        let n = vec3(0., 0.0712, 0.9975).normalize();
        let hull = Hull { shots_pass: false, one_sided: false, corners: Vec::new(), planes: vec![Plane { normal: n, distance: 0. }, Plane { normal: -Vec3::Z, distance: 100. }], bounds: Bounds { min: Vec3::splat(-1000.), max: Vec3::new(1000., 1000., 10.) } };
        let half = Vec3::new(15., 15., 28.);
        let rest = n.abs().dot(half) / n.z + 0.02;
        let start = Vec3::new(0., 0., rest);
        let mut trace = Trace::default();
        let end = start + Vec3::new(2.5, 0., -0.00001);
        clip_hull(&hull, start, end, half, Rules::NONE.graze(), &mut trace);
        assert!(trace.fraction >= 1. && !trace.start_solid, "{trace:?}");
        // Unless the game has it stop there. Along the face or away from it still passes.
        let stops = Rules { grazing_stops: true, ..Rules::NONE };
        let go = |end: Vec3| {
            let mut trace = Trace::default();
            clip_hull(&hull, start, end, half, stops.graze(), &mut trace);
            assert!(!trace.start_solid);
            trace.fraction
        };
        assert_eq!(go(end), 0.);
        assert_eq!((go(start + Vec3::X * 2.5), go(start + Vec3::new(2.5, 0., 0.00001))), (1., 1.));
    }
    #[test]
    fn player_clips_stop_the_player_and_monster_clips_stop_characters() {
        let mut w = World::fixture(&[(vec3(-10., -10., -10.), vec3(10., 10., 10.)), (vec3(90., -10., -10.), vec3(110., 10., 10.))]);
        w.blocks = vec![PLAYER_CLIP, MONSTER_CLIP];
        let half = Vec3::splat(1.);
        let hits = |w: &World| (w.sweep(vec3(-30., 0., 0.), vec3(30., 0., 0.), half).fraction < 1., w.sweep(vec3(70., 0., 0.), vec3(130., 0., 0.), half).fraction < 1.);
        assert_eq!(hits(&w), (true, false));
        w.for_characters(true);
        assert_eq!(hits(&w), (false, true));
        w.for_characters(false);
        assert_eq!(hits(&w), (true, false));
    }

    #[test]
    fn trigger_probe_is_inside_a_brush_in_a_disconnected_volume() {
        let world = super::World::fixture(&[
            (
                super::Vec3::new(-100., -10., -10.),
                super::Vec3::new(-60., 10., 10.),
            ),
            (
                super::Vec3::new(60., -10., -10.),
                super::Vec3::new(100., 10., 10.),
            ),
        ]);
        let collider = super::Collider::from_hulls(world.hulls);
        assert!(!collider.contains(super::Vec3::ZERO));
        assert!(collider.contains(collider.interior_point().unwrap()));
    }
    use super::*;
    #[test]
    fn only_settled_controller_geometry_can_support_a_ledge() {
        let mut w=World::fixture(&[]);
        let ledge=Collider::box_bounds(vec3(-64.,-64.,0.),vec3(64.,64.,128.));
        let high=vec3(0.,0.,160.);let low=vec3(0.,0.,80.);
        w.set_dynamic(vec![ledge.clone()]);
        assert!(w.sweep(high,low,Vec3::ZERO).fraction<1.);
        assert_eq!(w.ledge_trace(high,low,Vec3::ZERO).fraction,1.);
        w.set_settled_supports(vec![ledge]);
        assert!(w.ledge_trace(high,low,Vec3::ZERO).fraction<1.);
        let mut actor=World::fixture(&[]);actor.copy_dynamic_from(&w);
        assert!(actor.ledge_trace(high,low,Vec3::ZERO).fraction<1.);
        w.set_settled_supports(vec![]);
        assert_eq!(w.ledge_trace(high,low,Vec3::ZERO).fraction,1.);
    }
    #[test]
    fn controller_liquids_add_to_the_map_liquids_and_can_move_or_vanish() {
        let mut world = World::fixture(&[(vec3(-100., -100., -10.), vec3(100., 100., 0.))]);
        world.add_liquid(vec3(-100., -100., 0.), vec3(0., 100., 50.), 0x08, None);
        let in_map = vec3(-50., 0., 10.);
        let in_pool = vec3(50., 0., 10.);
        assert_eq!(world.liquid_at(in_map), 0x08);
        assert_eq!(world.liquid_at(in_pool), 0);
        let pool = |x: f32| Liquid {
            contents: 0x10 | 0x1000,
            volume: Collider::fixture(vec3(x, -100., 0.), vec3(x + 100., 100., 50.)),
        };
        world.set_dynamic_liquids(vec![pool(0.)]);
        // The controller's volume adds its liquid bits (only LIQUID_MASK bits survive).
        assert_eq!(world.liquid_at(in_pool), 0x10);
        assert_eq!(world.liquid_at(in_map), 0x08);
        // A moving liquid is replaced wholesale each frame.
        world.set_dynamic_liquids(vec![pool(100.)]);
        assert_eq!(world.liquid_at(in_pool), 0);
        world.set_dynamic_liquids(Vec::new());
        assert_eq!(world.liquid_at(in_map), 0x08);
    }
    #[test]
    fn tangent_landing_at_large_coordinates_does_not_pin_player_or_break_saving() {
        // Synthetic floor and oblique wall, reproducing the rounded tangent
        // contact encountered beside a school entrance pillar. No game assets.
        let mut wall = World::fixture(&[(vec3(-1800., 1800., -600.), vec3(-1400., 2200., 0.))])
            .hulls
            .remove(0);
        wall.planes.push(Plane {
            normal: vec3(-0.65079135, 0.7592566, 0.),
            distance: 2543.2927,
        });
        let world_by = |rules: &Rules| {
            let mut world = World::fixture(&[(vec3(-2200., 1400., -600.), vec3(-1300., 2400., -512.))]);
            world.graze = rules.graze();
            world.set_dynamic(vec![Collider { graze: rules.graze(), ..Collider::from_hulls(vec![wall.clone()]) }]);
            world
        };
        // The tangent contact stops the first sweep dead only where a grazing move stops; the
        // landing must settle cleanly either way.
        for stops in [true, false] {
            let world = world_by(&Rules { grazing_stops: stops, ..Rules::NONE });
            let mut player = crate::movement::Player::new(vec3(-1761.25, 1867.965, -508.66));
            player.velocity = vec3(97.96471, 83.96974, -200.);
            let trace = world.body_trace(player.feet, player.feet + player.velocity / 120.);
            assert!(!trace.start_solid && !trace.all_solid);
            assert_eq!(trace.fraction == 0., stops);
            for _ in 0..1200 {
                player.tick(&world, crate::movement::Controls::default());
                assert!(world.body_clear(player.feet));
                player.validate_save().unwrap();
            }
            assert!(player.grounded);
            assert!(player.velocity.length() < 0.1);
            assert_eq!(player.landings, 1);
            assert!((player.feet.z + 512.).abs() < 0.1);
        }
    }
    #[test]
    fn rotated_corner_is_clear_and_has_walkable_top_contact() {
        let source = World::fixture(&[(vec3(-4., -40., -4.), vec3(52., 40., 480.))]);
        for degrees in [0.1875_f32, 22.5, 45., -45.] {
            let hull = Hull::transformed(
                &source.hulls[0].planes,
                vec3(100., 3000., 64.),
                Quat::from_rotation_y(degrees.to_radians()),
            )
            .unwrap();
            // Both the broad phase and the convex sweep must agree just above
            // the highest corner, including the first tiny rotation increment.
            let top = vec3(if degrees > 0. { -4. } else { 52. }, 0., 480.);
            let corner = vec3(100., 3000., 64.) + Quat::from_rotation_y(degrees.to_radians()) * top;
            let feet = corner + Vec3::Z * 0.1;
            let mut world = World::fixture(&[]);
            world.set_dynamic(vec![Collider::from_hulls(vec![hull])]);
            assert!(world.body_clear(feet), "{degrees}");
            let t = world.body_trace(feet, feet - Vec3::Z * 2.);
            assert!(
                !t.start_solid && !t.all_solid && t.fraction < 1.,
                "{degrees}: {t:?}"
            );
            assert_eq!(t.normal, Vec3::Z, "{degrees}");
            let mut p = crate::movement::Player::new(feet + Vec3::Z * 40.);
            for _ in 0..240 {
                p.tick(&world, Default::default());
            }
            assert!(p.grounded && world.body_clear(p.feet), "{degrees}: {p:?}");
            let before = p.feet;
            p.tick(
                &world,
                crate::movement::Controls {
                    jump: true,
                    ..Default::default()
                },
            );
            assert!(p.jumps == 1 && p.feet.z > before.z, "{degrees}");
        }
    }
    #[test]
    fn tiny_overlap_escape_is_bounded_and_does_not_cross_another_solid() {
        let floor = (vec3(-100., -100., -10.), vec3(100., 100., 0.));
        let w = World::fixture(&[floor]);
        let feet = vec3(0., 0., -0.001);
        let corrected = w.correct_footing(feet).unwrap();
        assert!(corrected.z > 0. && corrected.distance(feet) <= 1. && w.body_clear(corrected));
        assert!(w.correct_footing(vec3(0., 0., -2.)).is_none());
        assert!(w.correct_footing(Vec3::Z).is_none());
        let roof = (vec3(-100., -100., 56.02), vec3(100., 100., 56.04));
        let tight = World::fixture(&[floor, roof]);
        assert!(
            tight.correct_footing(feet).is_none(),
            "Must not pass through the thin roof to a clear endpoint"
        );
        let mut p = crate::movement::Player::new(feet);
        p.tick(
            &w,
            crate::movement::Controls {
                jump: true,
                ..Default::default()
            },
        );
        assert!(p.jumps == 1 && p.feet.z > 0. && w.body_clear(p.feet));
    }
    #[test]
    fn sweep_prevents_tunnelling_and_allows_parallel_motion() {
        let w = World::fixture(&[(vec3(0., -100., -100.), vec3(1., 100., 100.))]);
        let t = w.sweep(vec3(-100., 0., 0.), vec3(1000., 0., 0.), Vec3::splat(2.));
        assert!(!t.start_solid);
        assert!(t.fraction < 0.1);
        assert_eq!(t.normal, -Vec3::X);
        let stop = -100. + 1100. * t.fraction;
        assert!((stop + 2. + SKIN).abs() < 0.001);
        assert_eq!(
            w.sweep(vec3(-2., 0., 0.), vec3(-2., 10., 0.), Vec3::splat(2.))
                .fraction,
            1.
        );
        assert_eq!(
            w.sweep(vec3(-2., 0., 0.), vec3(-1.99999, 0., 0.), Vec3::splat(2.))
                .fraction,
            0.
        );
        assert_eq!(
            w.sweep(vec3(-2., 0., 0.), vec3(-10., 0., 0.), Vec3::splat(2.))
                .fraction,
            1.
        );
    }
    #[test]
    fn reports_embedded_body_and_can_exit() {
        let w = World::fixture(&[(Vec3::splat(-10.), Vec3::splat(10.))]);
        let t = w.sweep(Vec3::ZERO, Vec3::X, Vec3::ZERO);
        assert!(t.start_solid && t.all_solid);
        assert_eq!(t.fraction, 0.);
        let t = w.sweep(Vec3::ZERO, vec3(20., 0., 0.), Vec3::ZERO);
        assert!(t.start_solid && !t.all_solid);
        assert_eq!(t.fraction, 1.);
    }
    #[test]
    fn a_moved_or_turned_shape_of_many_hulls_is_met_where_it_stands() {
        let boxes = (0..100).map(|i| (vec3(i as f32 * 20., 0., 0.), vec3(i as f32 * 20. + 10., 10., 10.))).collect::<Vec<_>>();
        let made = super::Collider::from_hulls(World::fixture(&boxes).hulls);
        let away = vec3(5000., -300., 40.);
        let moved = made.translated(away).translated(vec3(0., 0., 1.));
        let at = away + vec3(1985., 5., 6.);
        assert!(moved.contains(at) && !made.contains(at) && !moved.contains(at + vec3(10., 0., 0.)));
        assert_eq!(moved.extent().unwrap().1, away + vec3(1990., 10., 11.));
        let t = moved.trace(at + Vec3::Z * 50., at - Vec3::Z * 50., Vec3::ZERO);
        assert!((t.fraction - 0.45).abs() < 0.01 && t.normal == Vec3::Z, "{t:?}");
        assert!(moved.separate_body(at + Vec3::Z * 4. , 100.).is_some_and(|f| f.distance(at) > 5.));
        // Turned a quarter about where its corner was moved to: the row now runs along y.
        let turned = moved.placed(away, Vec3::ZERO, Quat::from_rotation_z(std::f32::consts::FRAC_PI_2));
        assert!(turned.contains(vec3(-5., 1985., 6.)) && !turned.contains(vec3(1985., 5., 6.)));
    }
    #[test]
    fn a_curve_a_body_is_passing_through_does_not_hold_it() {
        let mut world = World::fixture(&[(vec3(-500., -500., -50.), vec3(500., 500., -10.))]);
        let feet = vec3(-20., -20., 0.);
        let curve = curve_hull(vec3(-100., -100., 30.), vec3(-100., 100., 30.), vec3(100., -100., 30.), &Rules::NONE).unwrap();
        world.set_dynamic(vec![Collider::from_hulls(vec![curve])]);
        assert!(!world.room_for(feet, 72.) && !world.held_at(feet, 72.), "the ring round a lift, as something else moves");
        // Stood up, and just come through its back: a hair inside it isn't an overlap to put right, or
        // whoever's step ended there was set back on every tick.
        world.set_body_height(72.);
        let up = curve_hull(vec3(-100., 0., -100.), vec3(100., 0., -100.), vec3(-100., 0., 300.), &Rules::NONE).unwrap();
        let sides = [up.clone(), up.turned(Vec3::ZERO, Vec3::ZERO, Quat::from_rotation_z(std::f32::consts::PI))];
        for side in sides {
            world.set_dynamic(vec![Collider::from_hulls(vec![side])]);
            assert!(!world.room_for(vec3(-20., 14.6, 0.), 72.));
            assert!(world.correct_footing(vec3(-20., 14.6, 0.)).is_none());
        }
        world.set_dynamic(vec![Collider::box_bounds(vec3(-40., -40., 20.), vec3(0., 0., 40.))]);
        assert!(world.held_at(feet, 72.), "a door that closed on the player");
    }
    #[test]
    fn a_curve_moves_only_whoever_it_comes_at_face_first() {
        // Its front is up: the top of a pod.
        let hull = [curve_hull(vec3(-100., -100., 0.), vec3(-100., 100., 0.), vec3(100., -100., 0.), &Rules::NONE), curve_hull(vec3(-100., -100., 0.), vec3(100., -100., 0.), vec3(-100., 100., 0.), &Rules::NONE)];
        let top = hull.into_iter().flatten().find(|h| h.planes[0].normal.z < 0.).unwrap();
        let pod = Collider::from_hulls(vec![top]);
        let sunk = vec3(-20., -20., -0.5);
        assert!(pod.curve_moved_into(sunk, 72., vec3(0., -0.3, 1.)), "rising under their feet");
        assert!(!pod.curve_moved_into(sunk, 72., -Vec3::Z), "going down away from them");
        assert!(!pod.curve_moved_into(sunk, 72., Vec3::X), "sliding along");
        assert!(!pod.curve_moved_into(sunk + Vec3::Z * 2., 72., Vec3::Z), "clear of it");
    }
    #[test]
    fn a_curve_stops_only_what_comes_at_its_front() {
        // Wound as `triangulate` winds a cell whose width runs along x and height along y: up is the front.
        let hull = curve_hull(vec3(-100., -100., 0.), vec3(-100., 100., 0.), vec3(100., -100., 0.), &Rules::NONE).unwrap();
        let turned = hull.turned(Vec3::ZERO, Vec3::ZERO, Quat::from_rotation_x(std::f32::consts::PI));
        let go = |hull: &Hull, from: f32, to: f32| {
            let mut t = Trace::default();
            clip_hull(hull, vec3(-20., -20., from), vec3(-20., -20., to), Vec3::splat(5.), Rules::NONE.graze(), &mut t);
            t
        };
        assert!(go(&hull, 50., -50.).fraction < 0.5);
        assert_eq!(go(&hull, -50., 50.).fraction, 1.);
        let on = go(&hull, -2., 50.);
        assert!(on.fraction == 1. && !on.start_solid, "on its way through: {on:?}");
        assert!(go(&hull, 2., 2.).start_solid);
        let flat = |hull: &Hull, from: f32, to: f32| {
            let mut t = Trace::default();
            clip_hull(hull, vec3(-20., 20., from), vec3(-20., 20., to), Vec3::splat(5.), Rules::NONE.graze(), &mut t);
            t.fraction
        };
        assert!(flat(&turned, -50., 50.) < 0.5 && flat(&turned, 50., -50.) == 1., "its front turns with it");
    }
    /// A map whose only solid is a flat curve across `y` = 0, in the world and as model 1.
    fn curved_map(flags: i32, contents: i32) -> Bsp {
        let mut map = Bsp::parse_for_test();
        map.vertices = (0..9).map(|i| crate::bsp::MapVertex {
            position: vec3((i % 3) as f32 * 40. - 40., 0., (i / 3) as f32 * 40. - 40.),
            normal: Vec3::Y, uv: Default::default(), light_uv: Default::default(), color: [255; 4],
        }).collect();
        map.shaders = vec![crate::bsp::Shader { name: String::new(), flags, contents }];
        map.models[1].brushes = 0..0;
        map.world_surfaces = 0..1;
        let curve = &mut map.surfaces[0];
        (curve.kind, curve.vertex_count, curve.patch_width, curve.patch_height) = (2, 9, 3, 3);
        map
    }
    /// Whether the curve stops who comes from either side: in the world, in a moving model, and in
    /// a model kept to be placed.
    fn curve_stops(map: &Bsp, rules: &'static Rules) -> [[bool; 2]; 3] {
        let world = World::from_bsp_by(map, rules).unwrap();
        let model = Collider::model_and_patches_by(map, 1, rules).unwrap();
        let kept = model_shape::Template::model_by(map, 1, rules).unwrap().at(Vec3::ZERO, Quat::IDENTITY);
        let ways = [50., -50.].map(|y| (vec3(0., y, 0.), vec3(0., -y, 0.)));
        let half = Vec3::splat(8.);
        [
            ways.map(|(a, b)| world.sweep(a, b, half).fraction < 1.),
            ways.map(|(a, b)| model.trace(a, b, half).fraction < 1.),
            ways.map(|(a, b)| kept.trace(a, b, half).fraction < 1.),
        ]
    }
    #[test]
    fn a_games_curves_stop_one_side_or_both() {
        static BOTH: Rules = Rules { curves_two_sided: true, ..Rules::NONE };
        let map = curved_map(0, 1);
        let one = curve_stops(&map, &Rules::NONE);
        assert!(one.iter().all(|[a, b]| a != b), "{one:?}");
        assert_eq!(curve_stops(&map, &BOTH), [[true; 2]; 3]);
    }
    #[test]
    fn a_curve_flagged_as_not_solid_is_open_only_in_a_game_that_says_so() {
        static OPEN: Rules = Rules { flagged_curves_open: true, ..Rules::NONE };
        let flagged = curved_map(NONSOLID, 1);
        assert!(curve_stops(&flagged, &Rules::NONE).iter().all(|[a, b]| a | b));
        assert_eq!(curve_stops(&flagged, &OPEN), [[false; 2]; 3]);
        assert!(curve_stops(&curved_map(0, 1), &OPEN).iter().all(|[a, b]| a | b), "one without the flag");
    }
    #[test]
    fn a_world_has_monster_clips_unless_the_game_leaves_them_out() {
        let map = curved_map(0, MONSTER_CLIP);
        let kept = World::from_bsp_by(&map, &Rules::NONE).unwrap();
        assert!(kept.patch_count > 0);
        let out = World::from_bsp_by(&map, &Rules { no_monster_clips: true, ..Rules::NONE }).unwrap();
        assert_eq!(out.patch_count, 0);
        assert!(World::actor_world(&map).unwrap().patch_count > 0, "characters keep them in either");
    }
    // TC-4 (R-EF-009.C7)
    #[test]
    fn a_maps_ladder_brush_is_climbed_only_in_a_game_that_names_its_contents() {
        static LADDERS: Rules = Rules { ladder_contents: 0x80, ..Rules::NONE };
        let mut map = curved_map(0, 1);
        // A thin box from the floor to 300.
        let (min, max) = (vec3(0., 0., 0.), vec3(10., 40., 300.));
        let first = map.planes.len();
        for (axis, side) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().flat_map(|a| [(a, 1.), (a, -1.)]) {
            let normal = axis * side;
            map.planes.push(crate::bsp::Plane { normal, distance: normal.dot(if side > 0. { max } else { min }) });
        }
        let sides = map.side_planes.len()..map.side_planes.len() + 6;
        map.side_planes.extend(first..first + 6);
        map.shaders.push(crate::bsp::Shader { name: "ladder".into(), flags: 0, contents: 0x80 });
        let brush = map.brushes.len();
        map.brushes.push(crate::bsp::MapBrush { sides, shader: map.shaders.len() - 1 });
        map.world_brushes = brush..brush + 1;
        let world = World::from_bsp_by(&map, &LADDERS).unwrap();
        assert_eq!(world.brush_count, 0, "it stops nobody");
        assert!(world.on_ladder(vec3(-15., 20., 0.), 56.), "within reach");
        assert!(!world.on_ladder(vec3(-60., 20., 0.), 56.), "too far off");
        assert!(!world.on_ladder(vec3(-15., 20., 301.), 56.), "above its top");
        assert!(!World::from_bsp_by(&map, &Rules::NONE).unwrap().on_ladder(vec3(-15., 20., 0.), 56.), "another game");
    }
    // TC-4 (R-EF-009.C7)
    #[test]
    fn beside_a_ladder_is_on_it_only_where_the_game_says_so() {
        static MIDDLE: Rules = Rules { ladders_by_middle: true, ..Rules::NONE };
        let (min, max) = (vec3(-1740., 2704., -16.), vec3(-1698., 2746., 176.));
        let on = |rules: &Rules, feet| within_ladder(min, max, feet, 40., ladder_reach(rules, 12.));
        // On the ledge beside its top, going into a crawlway.
        assert!(!on(&MIDDLE, vec3(-1686., 2756., 156.)));
        assert!(on(&Rules::NONE, vec3(-1686., 2756., 156.)));
        // Climbing it.
        assert!(on(&MIDDLE, vec3(-1704., 2725., 60.)));
        assert!(!on(&MIDDLE, vec3(-1704., 2725., 177.)));
    }
    #[test]
    fn patch_triangle_has_both_sides_and_bounds() {
        let hull = triangle_hull(
            vec3(-100., -100., 0.),
            vec3(100., -100., 0.),
            vec3(0., 100., 0.),
        )
        .unwrap();
        for (start, end) in [
            (vec3(0., 0., 100.), vec3(0., 0., -100.)),
            (vec3(0., 0., -100.), vec3(0., 0., 100.)),
        ] {
            let mut t = Trace::default();
            clip_hull(&hull, start, end, Vec3::splat(1.), Rules::NONE.graze(), &mut t);
            assert!(t.fraction > 0.4 && t.fraction < 0.5);
        }
        let mut t = Trace::default();
        clip_hull(
            &hull,
            vec3(200., 0., 100.),
            vec3(200., 0., -100.),
            Vec3::splat(1.),
            Rules::NONE.graze(),
            &mut t,
        );
        assert_eq!(t.fraction, 1.);
    }
    /// The Enterprise's bridge has doors 53 wide that stand at a slant: a round body 44 across goes
    /// through, a square one catches its corners.
    #[test]
    fn a_round_body_fits_a_slanting_gap_a_square_one_does_not() {
        let across = vec3(0.894, -0.447, 0.).normalize();
        let along = vec3(0.447, 0.894, 0.).normalize();
        let post = |side: f32| {
            let planes = [(across * side, 57.), (-across * side, -26.7), (along, 10.), (-along, 10.), (Vec3::Z, 200.), (-Vec3::Z, 0.)];
            Hull {
                planes: planes.map(|(normal, distance)| Plane { normal, distance }).to_vec(),
                bounds: Bounds { min: Vec3::splat(-300.), max: Vec3::splat(300.) },
                shots_pass: false,
                one_sided: false,
                corners: Vec::new(),
            }
        };
        let gap = Collider::from_hulls(vec![post(1.), post(-1.)]);
        let (from, to) = (vec3(0., 0., 50.) - along * 60., vec3(0., 0., 50.) + along * 60.);
        let half = vec3(22., 22., 48.);
        assert!(gap.touches(from, to, half));
        assert!(!gap.touches(from, to, Size { half, round: Some(22.) }));
        // As wide as before against a wall that faces along an axis, and as tall.
        let round = Size { half, round: Some(22.) };
        assert_eq!((round.reach(Vec3::X), round.reach(Vec3::Z)), (22., 48.));
    }
    /// Moves a round body `by` as `movement::slide` does, and gives where it ends.
    fn walk_round(shape: &Collider, mut at: Vec3, by: Vec3) -> Vec3 {
        let mut left = by;
        let mut normals = Vec::new();
        for _ in 0..5 {
            let t = shape.trace(at, at + left, Size { half: vec3(22., 22., 48.), round: Some(22.) });
            assert!(!t.start_solid, "in it at {at}");
            at += left * t.fraction;
            if t.fraction >= 1. {
                break;
            }
            normals.push(t.normal);
            left = crate::movement::constrain(left * (1. - t.fraction), &normals);
        }
        at
    }
    /// The pipe beside the way out of m1l1c's tunnel: a bend, then a straight length. Its flat end
    /// facets stood 22 out along the axes, further than a round body reaches past a corner, and with
    /// the bend's own face held a player who touched neither end.
    #[test]
    fn a_round_body_walks_along_a_pipe_past_its_bend() {
        let line = [(1791.4, -101.), (1797.7, -92.), (1799.9, -80.), (1799.9, -41.)];
        let pieces = line.windows(2).flat_map(|w| {
            let at = |(x, y): (f32, f32), z: f32| vec3(x, y, z);
            let (a, b, c, d) = (at(w[0], -178.), at(w[1], -178.), at(w[0], -164.), at(w[1], -164.));
            [curve_hull(a, c, b, &Rules::NONE), curve_hull(b, c, d, &Rules::NONE)]
        });
        let pipe = Collider { graze: Rules::NONE.graze(), ..Collider::from_hulls(pieces.map(Option::unwrap).collect()) };
        for from in [1806., 1812., 1816., 1819., 1822., 1826.] {
            for to in [1800., 1810., 1820.] {
                let mut at = vec3(from, -140., -144.);
                for _ in 0..80 {
                    let way = vec3(to, -20., at.z) - at;
                    at = walk_round(&pipe, at, way.normalize() * 2.5);
                }
                assert!(at.y > -45., "from {from} towards {to}, caught at {at}");
            }
        }
        // It is still as solid as it is drawn: nobody ends nearer than they are wide.
        let end = walk_round(&pipe, vec3(1850., -60., -144.), vec3(-100., 0., 0.));
        assert!((end.x - 1822.).abs() < 0.3, "{end}");
    }
    /// A curve's corner keeps a round body as far off as it is wide, whichever way it comes. A brush
    /// keeps its own sides, and a box meets both as before.
    #[test]
    fn a_round_body_meets_a_curves_corner_where_it_reaches_it() {
        let round = Size { half: vec3(22., 22., 48.), round: Some(22.) };
        let (from, to) = (vec3(60., -60., 0.), Vec3::ZERO);
        let meets = |shape: &Collider, size: Size| from.lerp(to, shape.trace(from, to, size).fraction);
        let curve = Collider::from_hulls(vec![curve_facing_east()]);
        let met = meets(&curve, round);
        assert!((met.truncate().length() - 22.).abs() < 0.3, "{met}");
        let normal = curve.trace(from, to, round).normal;
        assert!(normal.distance(vec3(1., -1., 0.).normalize()) < 0.02, "{normal}");
        let square = meets(&curve, round.half.into());
        assert!((square.x - 22.).abs() < 0.3, "{square}");
        // Clear of the corner, though in the square round it: free to stand and to fall by.
        let beside = vec3(17., -17., 0.);
        assert!(!curve.touches(beside, beside, round) && curve.touches(beside, beside, round.half));
        assert!(!curve.touches(beside, beside - Vec3::Z * 200., round));
        let brush = Collider::box_bounds(vec3(-50., 0., -50.), vec3(0., 50., 50.));
        assert!((meets(&brush, round).x - 22.).abs() < 0.1 && brush.touches(beside, beside, round));
    }
    /// A curve's piece on x = 0, from y = 0 northward.
    fn curve_facing_east() -> Hull {
        let (a, b, c) = (vec3(0., 0., -100.), vec3(0., 40., -100.), vec3(0., 0., 300.));
        [curve_hull(a, b, c, &Rules::NONE), curve_hull(a, c, b, &Rules::NONE)].into_iter().flatten().find(|h| h.planes[0].normal.x < 0.).unwrap()
    }
    /// A curve still lets out whoever is behind it, and holds whoever is in front, at its edges too.
    #[test]
    fn a_round_body_beside_a_curves_edge_is_in_front_of_it_or_behind() {
        let round = Size { half: vec3(22., 22., 48.), round: Some(22.) };
        let curve = Collider::from_hulls(vec![curve_facing_east()]);
        let (front, behind) = (vec3(17., -17., 0.), vec3(-17., -17., 0.));
        assert!(curve.trace(front, front + vec3(-10., 10., 0.), round).fraction < 1.);
        assert_eq!(curve.trace(behind, behind + vec3(40., 40., 0.), round).fraction, 1.);
    }
}

#[cfg(test)]
mod performance_tests;
