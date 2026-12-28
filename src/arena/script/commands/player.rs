//! The player and their screen: freezing, the stand-in, the HUD and messages.

use super::Binding;
use crate::arena::script::lang::Value;
use crate::arena::script::vm::{float, text, vector, Reply};
use crate::arena::script::world::*;

/// `None` when a command to no entity is not one of these.
pub(super) fn global(binding: &mut Binding, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        "freezeplayer" => {
            world.frozen = true;
            done
        }
        "releaseplayer" => {
            world.frozen = false;
            done
        }
        "fakeplayer" => {
            crate::arena::script::acting::make_player_stand_in(world, binding.assets);
            done
        }
        "removefakeplayer" => {
            crate::arena::script::acting::end_player_stand_in(world);
            done
        }
        "centerprint" => {
            world.centerprint = Some((text(a), world.time + 4.));
            done
        }
        // `sendclientcommand player command`.
        "sendclientcommand" => {
            world.ui_commands.push(text(args.get(1)));
            done
        }
        _ => return None,
    })
}

/// `None` when a command to the entity `id` is not one of these.
pub(super) fn entity(binding: &mut Binding, id: usize, name: &str, args: &[Value]) -> Option<Reply> {
    let done = Reply::Value(Value::Float(0.));
    let a = args.first();
    let world = &mut *binding.world;
    Some(match name {
        "addhud" | "removehud" => {
            let hud = text(a).to_ascii_lowercase();
            world.huds.retain(|h| *h != hud);
            if name == "addhud" && !hud.is_empty() {
                world.huds.push(hud);
            }
            done
        }
        "setstat" => {
            world.stats.insert(text(a).to_ascii_lowercase(), float(args.get(1)));
            done
        }
        "playerviewangles" => {
            let angles = vector(a);
            world.player_turn = Some((angles.x, angles.y));
            done
        }
        // `secret` and `3rdPerson` play through a script's camera, the player's body in view;
        // `none` ends it (gamex86.dll `0x102b35e6`). Kept where a save finds it.
        "forcemovetype" if id == world.player => {
            let kind = text(a).to_ascii_lowercase();
            if kind == "none" {
                world.ents[id].keys.remove(MOVE_TYPE);
            } else {
                world.ents[id].keys.insert(MOVE_TYPE.into(), kind);
            }
            done
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::script::vm::Host;
    use super::super::Binding;
    use crate::arena::script::world::tests::{world};

    #[test]
    fn a_forced_move_type_lasts_until_none() {
        let mut assets = crate::assets::Assets::fixture();
        let mut w = world();
        let me = w.player;
        let mut force = |w: &mut World, kind: &str| {
            Binding { world: w, assets: &mut assets }.command(None, Some(me), "forcemovetype", &[Value::Str(kind.into())]);
        };
        force(&mut w, "3rdPerson");
        assert_eq!(w.ents[me].key(MOVE_TYPE), Some("3rdperson"));
        force(&mut w, "none");
        assert_eq!(w.ents[me].key(MOVE_TYPE), None);
    }
}
