//! What a world keeps for armour that learns what it is hit with, and in its saves. The rules that
//! fill it belong to the game that declares such armour (`games::Rules::adaptive`).
use macroquad::prelude::Vec3;
use serde::{Deserialize, Serialize};

/// What has been learnt on this level, shared by all who wear it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Adaption {
    /// Harm taken from the player so far, by its means.
    pub kinds: Vec<(String, f32)>,
    /// When to load what earlier levels taught; none once done, or before one appears.
    pub load_at: Option<f32>,
    pub loaded: bool,
}

/// A shield patch to show: where, facing which way, for how long.
#[derive(Clone, Debug)]
pub struct Shield {
    pub at: Vec3,
    pub toward: Vec3,
    pub life: f32,
}
