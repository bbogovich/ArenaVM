//! The weapon selection bar, drawn while it is up.
use super::Game;
use crate::arena::script::arms::Picture;
use crate::arena::script::weapon_bar::{Has, layout, parse};
use macroquad::prelude::Color;

impl Game {
    /// After a change of weapon, the game's bar over the view for as long as it stays.
    pub(super) fn show_weapon_bar(&mut self) {
        let Some(bar) = self.level.world.rules.display.and_then(|d| d.bar) else { return };
        let world = &mut self.level.world;
        let Some((since, unheard)) = world.notices.bar else { return };
        let barred = world.arsenal.locked || world.arsenal.holstered || world.player_health <= 0. || world.vehicle.as_ref().is_some_and(|v| v.no_inventory);
        if world.time - since >= bar.seconds || barred {
            world.notices.bar = None;
            return;
        }
        let assets = &mut self.assets;
        let groups = world.notices.bar_list.get_or_insert_with(|| std::rc::Rc::new(assets.read(bar.file).map(|b| parse(&String::from_utf8_lossy(&b))).unwrap_or_default())).clone();
        let arsenal = &world.arsenal;
        let Some(held) = arsenal.weapon() else { return };
        let has = |name: &str| match arsenal.weapons.iter().find(|w| w.name == name) {
            None => Has::Not,
            Some(w) => {
                let ammo = &w.modes[0].ammo;
                let left = arsenal.ammo.get(ammo).copied().unwrap_or(0) + arsenal.clips.get(&w.name).copied().unwrap_or(0);
                if ammo.is_empty() || left > 0 { Has::Loaded } else { Has::Dry }
            }
        };
        let parts = layout(bar, &groups, &held.name, has);
        if unheard && !parts.is_empty() {
            self.ui.sounds.push(bar.change_sound.to_owned());
            world.notices.bar = Some((since, false));
        }
        // Each pass of a shader over the one before, in its own colour.
        let mut pictures = Vec::new();
        for p in parts {
            let picture = |image: &str, colour: Color| Picture { image: image.to_owned(), x: p.x, y: p.y, w: p.w, h: p.h, colour };
            match self.ui.specs.get(&p.shader) {
                Some(spec) => pictures.extend(spec.stages.iter().filter_map(|stage| {
                    let rgb = stage.constant_rgb.unwrap_or(macroquad::prelude::Vec3::ONE);
                    Some(picture(stage.images.first()?, Color::new(rgb.x, rgb.y, rgb.z, stage.constant_alpha.unwrap_or(1.))))
                })),
                None => pictures.push(picture(&p.shader, macroquad::prelude::WHITE)),
            }
        }
        self.ui.draw_pictures(&mut self.assets, &pictures);
    }
}
