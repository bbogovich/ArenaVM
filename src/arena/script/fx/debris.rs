//! What a broken thing throws where the map names the models: meshes that tumble, fall and bounce,
//! and effects set off where they start. A game says what each thing throws (`Debris`).
use super::*;
use macroquad::rand::gen_range;

/// The pieces of one break. A pair is a least and a most, chosen between for each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Debris {
    /// One is taken at random for each piece.
    pub models: Vec<String>,
    pub count: u32,
    /// Where the first starts, if not just anywhere as the others do.
    pub first: Option<Vec3>,
    /// The box each starts somewhere in.
    pub bounds: (Vec3, Vec3),
    pub velocity: (Vec3, Vec3),
    /// Degrees a second about each axis.
    pub spin: (f32, f32),
    pub scale: (f32, f32),
    pub gravity: f32,
    /// What of its speed a piece keeps as it meets a wall.
    pub bounce: f32,
    /// Seconds before a piece starts to fade, and how long the fading takes.
    pub stays: f32,
    pub fades: f32,
}

fn between((low, high): (f32, f32)) -> f32 {
    if high > low {
        gen_range(low, high)
    } else {
        low
    }
}
fn among((low, high): (Vec3, Vec3)) -> Vec3 {
    vec3(between((low.x, high.x)), between((low.y, high.y)), between((low.z, high.z)))
}

/// Throw the pieces. `look` sets off what a model does of itself at a place and answers what flies
/// from there, if anything does.
pub fn throw(world: &mut World, debris: &Debris, mut look: impl FnMut(&mut World, &str, Vec3) -> Option<Rc<Piece>>) {
    let now = world.time;
    let mut first = debris.first;
    for _ in 0..debris.count {
        if debris.models.is_empty() {
            return;
        }
        let model = &debris.models[gen_range(0, debris.models.len())];
        let at = first.take().unwrap_or_else(|| among(debris.bounds));
        let Some(piece) = look(world, model, at) else { continue };
        world.fx.particles.push(Particle {
            shader: String::new(),
            at,
            velocity: among(debris.velocity),
            accel: vec3(0., 0., -debris.gravity),
            born: now,
            dies: now + debris.stays + debris.fades,
            scale: between(debris.scale),
            scale_rate: 0.,
            scale_updown: false,
            alpha: 1.,
            color: Vec3::ONE,
            fade_after: Some(debris.stays),
            fade_in: 0.,
            roll: 0.,
            roll_rate: 0.,
            facing: None,
            align: false,
            angles: among((Vec3::splat(-180.), Vec3::splat(180.))),
            spin: among((Vec3::splat(debris.spin.0), Vec3::splat(debris.spin.1))),
            scale_delay: 0.,
            due: vec![0.; piece.trails.len()],
            piece: Some(piece),
            link: None,
            bounce: Some(debris.bounce),
            marks: 0,
            mark: None,
            absolute: false,
            overlay: false,
        });
    }
    let extra = world.fx.particles.len().saturating_sub(MAX_PARTICLES);
    world.fx.particles.drain(..extra);
}

/// What flies of a model: its mesh, unless its definition hides it, and what it gives off.
fn flying(world: &mut World, assets: &mut Assets, path: &str) -> Option<Rc<Piece>> {
    let hidden = model(world, assets, path).is_some_and(|m| m.server.iter().any(|(word, _)| word == "hide"));
    let found = piece(world, assets, path)?;
    if !hidden || found.surfaces.is_empty() {
        return Some(found);
    }
    let trails = found.trails.clone();
    (!trails.is_empty()).then(|| Rc::new(Piece { trails, ..Default::default() }))
}

/// Throw what has broken since the last tick.
pub fn tick(world: &mut World, assets: &mut Assets) {
    for debris in std::mem::take(&mut world.debris) {
        throw(world, &debris, |world, path, at| {
            burst(world, assets, path, at, Vec3::Z);
            flying(world, assets, path)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Issue #102: each piece starts in the box with a speed of its own, and fades after its time.
    #[test]
    fn pieces_start_in_the_box_and_go_in_time() {
        let mut w = World::new(&crate::bsp::Bsp::two_boxes());
        let debris = Debris { models: vec!["a".into()], count: 6, first: Some(vec3(1., 2., 7.)), bounds: (vec3(1., 2., 3.), vec3(5., 6., 7.)), velocity: (vec3(-100., -100., 200.), vec3(100., 100., 300.)), spin: (0., 600.), scale: (1., 1.), gravity: 800., bounce: 0.4, stays: 8., fades: 1. };
        throw(&mut w, &debris, |_, _, _| Some(Rc::default()));
        assert_eq!((w.fx.particles.len(), w.fx.particles[0].at), (6, vec3(1., 2., 7.)));
        for p in &w.fx.particles {
            assert!(p.at.cmpge(debris.bounds.0).all() && p.at.cmple(debris.bounds.1).all());
            assert!(p.velocity.cmpge(debris.velocity.0).all() && p.velocity.cmple(debris.velocity.1).all());
            assert!(p.spin.cmpge(Vec3::ZERO).all() && p.spin.max_element() <= 600.);
            assert_eq!((p.fade_after, p.dies - p.born, p.accel.z, p.bounce), (Some(8.), 9., -800., Some(0.4)));
        }
        w.fx.particles.clear();
        throw(&mut w, &debris, |_, _, _| None);
        assert!(w.fx.particles.is_empty(), "a model that is all effect leaves nothing flying");
    }
}
