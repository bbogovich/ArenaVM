//! The weapon in the player's hand, for a game that makes it of rigid parts (`Rules::arms`).
use super::level::Level;
use crate::arena::script::world::PLACED_BASE;
use crate::assets::Assets;
use crate::parts::Assembly;
use crate::render::Drawn;
use crate::skeletal::Transform;
use macroquad::prelude::*;

/// Its number among what the renderer moves, past any entity's.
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
