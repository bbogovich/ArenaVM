# Adaptive armour and damage modifiers

## What

Since `6ba659b` the Borg adapt to the player's weapons as the game DLL does: after 300 damage of
one kind, hits of that kind do nothing to any Borg. They learn up to three kinds, never the
I-Mod's, and carry `phaser`, `vaporize`, `comp_rifle` and `vaporize_comp` on to later levels.
A weapon a script marks broken (`addbroken`, the jammed I-Mod of `m1l1b`) plays its `_broken`
clip and fires nothing. Teammates with a line for it remark on a weapon learnt (unit tested,
not heard in play). The shield shown on a hit is a flat patch, not its model (not modelled).

Since `d0652fc` a character's `damagemodifier` scales harm by who did it or what with, and is
saved. A stray shot never turns a friend against its own side (**assumed**, not read from the
DLL). Before, modifiers were ignored: the escort in `m4l1a`, set to take nothing from the player,
was hurt by a stray shot and killed them.

## How

The rules are Elite Force II's own and live in `src/games/ef2/adapt.rs` (since `4ea464e`): a
table of harm per kind, the threshold, the carry to the next level and `cleararmoradaptions`.
`ShieldArmor` is separate ([dodging and blocking](dodging-blocking.md)). Modifiers are
`DamageModifier` (`src/arena/actors/mod.rs`).

## Where

| File | Symbols |
|---|---|
| `src/games/ef2/adapt.rs` | `LIMIT`, `KINDS`, `NEVER`, `CARRIED`, `learn`, `load_adaption`, `clear_adaption` |
| `src/arena/actors/mod.rs` | `DamageModifier` |

## Why

The adaptation rules are in the game DLL, not its data, so an earlier version of this site said
they couldn't be modelled. They were then read from the DLL (`gamex86.dll` `0x1012457c`,
`0x10124eb8`, `0x10124d40`, `0x10124a10`).

## How to test

| Test | Expect |
|---|---|
| Unit tests `the_borg_learn_three_kinds_of_harm_but_never_the_i_mod`, `what_they_learn_carries_to_the_next_level_three_seconds_in` (`adapt.rs`) | Pass |
| Unit tests `a_broken_weapon_fires_nothing_until_it_is_mended` (`arsenal.rs`), `harm_is_modified_by_who_did_it_and_friends_never_turn_on_the_player` (`acting.rs`) | Pass |

Seen in `m1l1b`: adapted drones unhurt by 8 s of phaser, the shield patch, and the I-Mod
malfunctioning without using ammunition. The `m1l3` boss's `disable` and `cripple` states have
not been checked since.
