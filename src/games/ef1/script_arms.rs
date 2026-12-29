//! What a level script gives the player to fight with: `SET_ARMOR` and `SET_WEAPON`.
use super::icarus::Value;
use super::weapons::{add_ammo, give, held, most, tables};
use crate::arena::script::world::World;

/// Set the player's armour or what is in their hands. False when the key is neither, or names a
/// weapon there is no way to give.
///
/// `SET_WEAPON`, as the program reads it (`Q3_SetWeapon`): a weapon is added to those carried, its
/// ammunition filled and it is taken out. `WP_NONE`, a name it doesn't know and `drop` leave the
/// hands empty. (That `drop` throws the weapon away isn't done; assumed to matter to no script.)
pub fn set(world: &mut World, key: &str, value: &Value) -> bool {
    match key {
        "SET_ARMOR" => world.arsenal.armor = value.number().max(0.),
        "SET_WEAPON" => return weapon(world, &value.text().to_ascii_lowercase()),
        _ => return false,
    }
    true
}

fn weapon(world: &mut World, named: &str) -> bool {
    let Some(tables) = tables(world) else { return false };
    let def = tables.weapons.iter().find(|d| d.name != "none" && named.strip_prefix("wp_") == Some(d.name.as_str()));
    let Some(def) = def else {
        world.arsenal.holstered = true;
        return matches!(named, "wp_none" | "drop");
    };
    give(world, &tables, def);
    let room = most(world, &tables, def.ammo) - held(world, def.ammo);
    add_ammo(world, &tables, def.ammo, room);
    world.arsenal.select(&def.name);
    true
}

#[cfg(test)]
mod tests;
