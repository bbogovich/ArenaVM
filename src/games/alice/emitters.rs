//! Alice's particle emitters: which models she places, and what their files don't say.
use crate::particles::Emitters;

pub const EMITTERS: Emitters = Emitters {
    supported,
    opacity,
    clip: |model| lantern(model).then_some("lantern"),
    // One ten-second pixie is alive in a lantern from entry, then replaced; its sprite is 16 pixels.
    one_resident: lantern,
    stops: |image| image.contains("steam"),
    only_in_liquid: |image| image == "bubble",
};

fn lantern(model: &str) -> bool {
    model == "lantern.tik"
}

fn supported(model: &str) -> bool {
    model.ends_with(".tik")
        && (model.starts_with("altar_")
            || model.starts_with("fx_emitter_")
            || model.starts_with("fx_aaron_")
            || matches!(
                model,
                "firefly.tik"
                    | "lantern.tik"
                    | "p_h1.tik"
                    | "p_h2.tik"
                    | "p_m1.tik"
                    | "p_m2.tik"
                    | "fx_mushroom_steam.tik"
                    | "al_fire1.tik"
                    | "fx_bubbles_noair.tik"
                    | "fx_bubbles_air.tik"
                    | "fx_mockturtle_launcher.tik"
                    | "fx_waterfall_g1.tik"
                    | "fx_waterfall_g2.tik"
                    | "fx_waterfall_g3.tik"
                    | "fx_wfall_face.tik"
                    | "fx_wfall_face_qlair.tik"
            ))
}

/// The original 200+100/s additive altar plume saturates this renderer's LDR target. Keep the
/// weapon readable without reducing the authored motion, colours or other emitters.
fn opacity(model: &str) -> f32 {
    if super::inventory::WEAPONS.iter().any(|(id, _)| model == format!("altar_{id}.tik")) {
        0.12
    } else {
        1.
    }
}
