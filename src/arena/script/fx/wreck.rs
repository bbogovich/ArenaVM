//! What flies off a thing as it breaks, and what shows where it was: chunks, sparks, smoke and the
//! flash of an explosion. A game says what each is (`Wreck`); they are particles like any other, so
//! they go away by themselves, stand in nobody's way and are no more than the particle limit.
use super::*;
use crate::parts::{Model, Pose};
use macroquad::rand::gen_range;

/// What a thing gives off as it breaks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wreck {
    /// What its pieces are heard as.
    pub sound: Option<&'static str>,
    pub scatter: Vec<Scatter>,
}

/// One lot of a kind. A pair is a least and a most, chosen between for each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scatter {
    /// The thing's own piece, used in place of `models` where the game's data has it.
    pub own: Option<String>,
    /// Models, one taken at random for each piece. With none, and no `own`, each is a sprite.
    pub models: Vec<String>,
    /// A sprite's material, or one a model wears instead of its own.
    pub shader: String,
    pub count: (u32, u32),
    /// How far from the thing's place each starts, along each axis either way.
    pub jitter: f32,
    /// The way they go, and how far off it each may be along each axis.
    pub toward: Vec3,
    pub spread: f32,
    pub speed: f32,
    /// What the speed along each axis is multiplied by.
    pub swing: (f32, f32),
    pub gravity: f32,
    /// What of its speed it keeps as it meets a wall; none for one that goes through.
    pub bounce: Option<(f32, f32)>,
    pub life: (f32, f32),
    /// A sprite's width, or a model's scale.
    pub size: (f32, f32),
    /// How much of its first size it gains a second.
    pub growth: f32,
    /// It fades away over the second half of its life.
    pub fade: bool,
    /// Pieces are turned any way and spin up to this many degrees a second.
    pub tumble: f32,
    /// A model's turn, in pitch, yaw and roll.
    pub angles: Vec3,
}

fn between((low, high): (f32, f32)) -> f32 {
    if high > low {
        gen_range(low, high)
    } else {
        low
    }
}
fn either(n: f32) -> Vec3 {
    vec3(between((-n, n)), between((-n, n)), between((-n, n)))
}

impl World {
    /// Something has broken here: it is heard now, and given off at the next tick.
    pub fn wreck(&mut self, at: Vec3, wreck: Rc<Wreck>) {
        if let Some(sound) = wreck.sound {
            self.say_sound(sound.to_owned(), at, false);
        }
        self.wrecks.push((at, wreck));
    }
}

/// Give off a wreck at a place. `piece` answers what a model looks like, wearing the given
/// material if that isn't empty.
pub fn throw(world: &mut World, at: Vec3, wreck: &Wreck, mut piece: impl FnMut(&mut World, &str, &str) -> Option<Rc<Piece>>) {
    let now = world.time;
    for s in &wreck.scatter {
        let own = s.own.as_deref().and_then(|model| piece(world, model, &s.shader));
        let looks = match own {
            Some(own) => vec![own],
            None => s.models.iter().filter_map(|model| piece(world, model, &s.shader)).collect(),
        };
        if looks.is_empty() && !s.models.is_empty() {
            continue;
        }
        let count = gen_range(s.count.0, s.count.1.max(s.count.0) + 1);
        for _ in 0..count {
            let look = (!looks.is_empty()).then(|| looks[gen_range(0, looks.len())].clone());
            let way = s.toward + either(s.spread);
            let velocity = way * s.speed * vec3(between(s.swing), between(s.swing), between(s.swing));
            let life = between(s.life).max(0.01);
            let spin = either(s.tumble);
            world.fx.particles.push(Particle {
                shader: s.shader.clone(),
                at: at + either(s.jitter),
                velocity,
                accel: vec3(0., 0., -s.gravity),
                born: now,
                dies: now + life,
                scale: between(s.size),
                scale_rate: s.growth,
                scale_updown: false,
                alpha: 1.,
                color: Vec3::ONE,
                fade_after: s.fade.then_some(life * 0.5),
                fade_in: 0.,
                roll: 0.,
                roll_rate: 0.,
                align: false,
                angles: if s.tumble > 0. { either(180.) } else { s.angles },
                marks: 0,
                mark: None,
                spin,
                scale_delay: 0.,
                due: Vec::new(),
                absolute: look.is_none(),
                piece: look,
                facing: None,
                link: None,
                bounce: s.bounce.map(between),
                overlay: false,
            });
        }
    }
    let extra = world.fx.particles.len().saturating_sub(MAX_PARTICLES);
    world.fx.particles.drain(..extra);
}

/// A rigid model's first frame as a piece, read once.
fn model_piece(world: &mut World, assets: &mut Assets, path: &str, wears: &str) -> Option<Rc<Piece>> {
    let key = format!("{path}:{wears}");
    if let Some(found) = world.fx.pieces.get(&key) {
        return found.clone();
    }
    let found = Model::load(assets, path).ok().map(|model| {
        let surfaces = model.surfaces.iter().zip(model.shapes(Pose::still(0))).filter_map(|(surface, shape)| {
            let shader = match wears {
                "" => surface.shaders.first()?.to_ascii_lowercase().replace('\\', "/"),
                wears => wears.to_owned(),
            };
            let shader = shader.strip_suffix(".tga").map(str::to_owned).unwrap_or(shader);
            let vertices = shape.positions.into_iter().zip(surface.uv.iter().copied()).collect();
            Some(Look { shader, vertices, indices: surface.indices.clone() })
        });
        Rc::new(Piece { surfaces: surfaces.collect(), ..Default::default() })
    });
    world.fx.pieces.insert(key, found.clone());
    found
}

/// Give off what has broken since the last tick.
pub fn tick(world: &mut World, assets: &mut Assets) {
    for (at, wreck) in std::mem::take(&mut world.wrecks) {
        throw(world, at, &wreck, |world, path, wears| model_piece(world, assets, path, wears));
    }
}

#[cfg(test)]
#[path = "wreck_tests.rs"]
mod tests;
