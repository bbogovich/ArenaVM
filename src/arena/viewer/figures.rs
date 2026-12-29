//! The characters made of rigid parts (`script::figures`), drawn where they stand.
use super::level::Level;
use crate::arena::script::figures::drawn_at;
use crate::assets::Assets;
use crate::render::Drawn;
use crate::skeletal::Transform;
use macroquad::prelude::*;
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

/// What is drawn of each entity, and the body it was made from.
pub(super) type Figures = BTreeMap<usize, (Weak<()>, Drawn)>;

impl Level {
    /// Bring those that can be seen from a view up to date.
    pub(super) fn show_figures(&mut self, assets: &mut Assets, view: &Camera3D) {
        let ents = &mut self.world.ents;
        let scene = &mut self.scene;
        self.figures.retain(|&id, _| {
            let there = ents[id].figure.is_some() && !ents[id].removed;
            if !there {
                scene.remove_parts(id);
            }
            there
        });
        let ahead = (view.target - view.position).normalize_or_zero();
        let from = scene.map.visibility.cluster(view.position, &scene.map.planes);
        for id in 0..ents.len() {
            let e = &mut ents[id];
            let Some(mut figure) = e.figure.take().filter(|_| !e.removed) else { continue };
            let (at, turned) = (drawn_at(e, &figure), e.rotation);
            if let Some(body) = &figure.body {
                let known = self.figures.get(&id).is_some_and(|(of, _)| of.upgrade().is_some_and(|of| Rc::ptr_eq(&of, &body.made)));
                if !known {
                    let drawn = scene.add_parts(assets, id, &body.assembly);
                    self.figures.insert(id, (Rc::downgrade(&body.made), drawn));
                }
                let round = Vec3::splat(80. * figure.state.scale.max(1.));
                let seen = !e.hidden && (at - view.position).dot(ahead) > -round.x * 2. && scene.map.visibility.bounds(from, at - round, at + round);
                if seen || !known {
                    figure.pose(self.world.time, id);
                    if let (Some(body), Some((_, drawn))) = (&figure.body, self.figures.get_mut(&id)) {
                        let light = scene.light_on(&body.assembly, Transform { rotation: turned, translation: at });
                        drawn.pose(&body.assembly, turned, &light);
                    }
                }
            }
            e.figure = Some(figure);
        }
    }
}
