//! The weapon in the player's hand, for a game that makes it of rigid parts (`Rules::arms`).
use super::level::Level;
use crate::arena::script::world::PLACED_BASE;
use crate::assets::Assets;
use crate::parts::Assembly;
use crate::render::Drawn;
use crate::skeletal::Transform;
use macroquad::prelude::*;

/// Its number among what the renderer moves, past any entity's whole model.
const ID: usize = 900_000;

pub(super) struct Hand {
    /// The weapon it is, and what is drawn if that weapon has anything to show.
    of: String,
    shown: Option<(Assembly, Drawn)>,
}

impl Level {
    /// Bring the hand up to date for a view, and say where it is drawn if it is.
    pub(super) fn show_hand(&mut self, assets: &mut Assets, view: &Camera3D) -> Option<(usize, Vec3, Quat)> {
        let arms = self.world.rules.arms?;
        let of = self.world.arsenal.weapon().map(|w| w.name.clone()).unwrap_or_default();
        if self.hand.as_ref().is_none_or(|h| h.of != of) {
            self.scene.remove_parts(ID);
            let shown = (arms.hand)(&self.world, assets).map(|assembly| {
                let drawn = self.scene.add_parts(assets, ID, &assembly);
                self.scene.set_overlay(ID);
                (assembly, drawn)
            });
            self.hand = Some(Hand { of, shown });
        }
        // Looking through the scope, or with nothing in them, the hands are out of sight.
        if self.world.arsenal.holstered || self.world.arsenal.zoom_fov() > 0. {
            return None;
        }
        let (assembly, drawn) = self.hand.as_mut()?.shown.as_mut().filter(|_| self.world.player_health > 0.)?;
        (arms.hold)(&self.world, assembly);
        let ahead = (view.target - view.position).try_normalize()?;
        let left = view.up.cross(ahead).try_normalize()?;
        let turn = Quat::from_mat3(&Mat3::from_cols(ahead, left, ahead.cross(left)));
        let light = self.scene.light_on(assembly, Transform { rotation: turn, translation: view.position });
        drawn.pose(assembly, turn, &light);
        Some((PLACED_BASE + ID, view.position, turn))
    }
}

/// Put what the hand holds in its place in the list, which the renderer searches by id.
pub(super) fn among(transforms: &mut Vec<(usize, Vec3, Quat)>, hand: (usize, Vec3, Quat)) {
    transforms.insert(transforms.partition_point(|t| t.0 < hand.0), hand);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::fixtures::Version;

    /// TC-5 (R-EF-003.C5): with something in the hand, a broken model is still found and drawn.
    #[test]
    fn the_hand_keeps_the_list_in_order() {
        let at = |id| (id, Vec3::ZERO, Quat::IDENTITY);
        let mut list = [Version::Whole, Version::Used, Version::Broken].map(|v| at(v.drawn_as(7))).to_vec();
        among(&mut list, at(PLACED_BASE + ID));
        assert_eq!(list.len(), 4);
        assert!(list.is_sorted_by_key(|t| t.0));
    }
}
