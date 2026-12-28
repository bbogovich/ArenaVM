//! Things that ask for an item: a level gives one a `key` (the original's Trigger command, which
//! script objects inherit), and using it says what is needed instead of running its use thread.
use super::world::World;

/// Where the key is kept among an entity's keys; a map's own keys never use this name.
pub(super) const KEY: &str = "script_key";

impl World {
    /// Answer a use of the keyed entity `id` as the original does (gamex86.dll `0x102e4480`);
    /// `false` if it asks for nothing, so its use thread runs as usual. Only the player's weapons
    /// count as held: ArenaVM keeps no other items.
    pub(super) fn use_keyed(&mut self, id: usize) -> bool {
        let Some(key) = self.ents[id].keys.get(KEY).filter(|k| !k.is_empty()).cloned() else { return false };
        let Some(slot) = self.arsenal.item_slot(&key) else {
            self.centerprint = Some((format!("$$ItemNeeded$${key}"), self.time + 4.));
            return true;
        };
        // Holding it is not enough: it is taken out, to be used on the thing, once a second at most.
        if self.ents[id].next_fire <= self.time {
            self.ents[id].next_fire = self.time + 1.;
            self.centerprint = Some((format!("$$NeedToUse$$ {key}"), self.time + 4.));
            self.arsenal.choose(slot);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::arsenal::PlayerWeapon;
    use super::super::commands::Binding;
    use super::super::lang::Value;
    use super::super::vm::Host;
    use super::super::world::tests::{ent, world};
    use crate::assets::Assets;
    use std::rc::Rc;

    fn weapon(name: &str, kind: &str) -> Rc<PlayerWeapon> {
        Rc::new(PlayerWeapon { name: name.into(), type_name: kind.into(), ..Default::default() })
    }

    #[test]
    fn a_keyed_door_says_what_is_needed_and_takes_it_out() {
        let (mut w, mut assets) = (world(), Assets::fixture());
        let door = w.add(ent("door"));
        w.ents[door].on_use = "open".into();
        assert!(!w.use_keyed(door), "no key: the use thread is its own");
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(door), "key", &[Value::Str("Tricorder".into())]);
        assert!(w.use_keyed(door));
        assert_eq!(w.centerprint.as_ref().unwrap().0, "$$ItemNeeded$$Tricorder");
        w.arsenal.weapons = vec![weapon("phaser", "phaser"), weapon("tricorder-stx", "tricorder")];
        w.arsenal.current = Some(0);
        assert!(w.use_keyed(door));
        assert_eq!(w.centerprint.as_ref().unwrap().0, "$$NeedToUse$$ Tricorder");
        assert_eq!(w.arsenal.current, Some(1));
        // Not again within a second.
        w.arsenal.current = Some(0);
        w.time += 0.5;
        assert!(w.use_keyed(door) && w.arsenal.current == Some(0));
        w.time += 0.6;
        assert!(w.use_keyed(door) && w.arsenal.current == Some(1));
        assert!(w.start_threads.is_empty());
    }

    #[test]
    fn a_script_puts_the_weapon_away_and_holds_it_there() {
        let (mut w, mut assets) = (world(), Assets::fixture());
        let player = w.player;
        w.arsenal.weapons = vec![weapon("phaser", "phaser")];
        w.arsenal.current = Some(0);
        let mut binding = Binding { world: &mut w, assets: &mut assets };
        binding.command(None, Some(player), "putawayweapon", &[Value::Str("dual".into())]);
        binding.command(None, Some(player), "disableuseweapon", &[Value::Float(1.)]);
        assert!(binding.world.arsenal.holstered && binding.world.arsenal.locked);
        binding.world.arsenal.choose(0);
        assert!(binding.world.arsenal.holstered, "locked");
        binding.command(None, Some(player), "disableuseweapon", &[Value::Float(0.)]);
        binding.world.arsenal.choose(0);
        assert!(!binding.world.arsenal.holstered);
    }

    #[test]
    fn the_player_has_no_turntowardsentity() {
        // Only characters answer it in the original (gamex86.dll `0x100c49dc`), so on the player
        // it does nothing, and is no unknown command.
        let (mut w, mut assets) = (world(), Assets::fixture());
        let (player, other) = (w.player, w.add(ent("krindo")));
        Binding { world: &mut w, assets: &mut assets }.command(None, Some(player), "turntowardsentity", &[Value::Entity(other)]);
        assert!(w.player_turn.is_none() && w.unknown.is_empty() && w.deferred.is_empty());
    }
}
