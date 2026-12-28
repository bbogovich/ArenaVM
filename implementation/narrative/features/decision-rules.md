# Character decisions from the game DLL

## What

The conditions and behaviours the state machines use to decide, as the game DLL has them
(`gamex86.dll`, read statically, never run; the task numbers are `DLL_TASKS.md`'s).

| Piece | Rule | Since |
|---|---|---|
| `RANGE`, `PLAYER_RANGE` | Strictly nearer; an optional height band then the flat distance, or flat only (T-09) | `dca06ad` |
| `ENEMY_WITHIN_RANGE ( min , max )` | Both ends included | `dca06ad` |
| `CHANCE ( p , 1 )` | Rolls once a state | `dca06ad` |
| Follow ranges while fighting | `followcombatrange` 512 and `followcombatrangemin` 256; out of range is a distance of at least the range (T-15) | `dca06ad` |
| Activation delay | `setactivationdelay`, `startactivationtimer`, `ACTIVATION_DELAY_DONE` (T-16) | `dca06ad` |
| Turning | `RotateToEntity`, `Watch` and `WatchEntity` take a turn speed: s/60 of the usual rate (60 is the DLL's default; the unit is **assumed**) (T-10, T-19) | `dca06ad` |
| `NO_PATH` and state flags | Set when a move finds no route; `NO_PATH` and `OTHER_DIED` clear on a state change (T-13) | `dd7ae02` |
| Health, yaw and nearby enemies | `HEALTH_PERCENT_IN_RANGE` (inclusive), `CHECK_ENEMY_YAW_RANGE` (the reading of the bearing is **derived**), `ANY_ENEMIES_NEARBY` (strictly within range) | `dd7ae02` |
| `CAN_SHOOT_ENEMY` | Tests the line only, as the volley's shot test does, not the field of view | `84a0f37` |
| `LEFT_CLEAR`, `RIGHT_CLEAR`, `REAR_CLEAR` | A body sweep that far to that side, then floor at the end; they were always true (T-02) | `a0508e6` |
| `IN_THE_WAY` | The player walking at the character with a bullet or projectile weapon out: within 200 units and 0.75 of their speed, the character within 30 degrees of their view; or touching it while moving (the reach of 34 is **assumed**) (T-07) | `2c381c6` |
| `ATTACKED_BY_PLAYER` | Cleared at each state change, so a teammate turns on the player after eight hits, not one; `failmission` fails the mission after its delay | `d8e2595` |
| Whom to fight | `sethatemodifier` divides the distance by a figure; `setTargetType` limits whom a character attacks (the bug queen and others go for the player alone) | `fa7d102`, `f2d0e78` |
| Fighting spots | The shortest walk wins; never the spot held by itself or another, never within 96 units of the player; cover only where something hides it from the enemy; spots with a `nodeid` only for that id | `c8e7190` |
| Machines with no `START` | `statemap`'s machines begin at `IDLE` | `34de4cc` |

Before, several of these were always true or false, or were read with other limits. The last
change to fighting spots made fights harder: three recorded routes had to be remade.

## How

The conditions are answered in `Context::condition` and the behaviours started in
`start_behavior` and run in `run_behaviors` (`src/arena/script/brain.rs`). `within` holds the
distance rule, `side_clear` the body sweep and floor test, `in_the_way` the player test,
`most_hated` and `look_round` the choice of enemy, and `combat_node`, `cover_node` and
`fighting_node` the choice of spot, with `Nav::fighting_node`, `hold` and `release`
(`src/arena/actors/nav.rs`) reserving it. The world keeps the player's velocity each tick.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/brain.rs` | `Context::condition`, `within`, `side_clear`, `follow_ranges`, `in_the_way`, `look_round`, `most_hated`, `combat_node`, `cover_node`, `fighting_node` |
| `src/arena/actors/nav.rs` | `Nav::fighting_node`, `hold`, `release` |
| `src/arena/script/acting/commands.rs` | `sethatemodifier`, `settargettype`; tests |

## Why

The data names these conditions and passes them numbers, but not what they mean. The game's own
logic does, so it was read rather than guessed (`DLL_TASKS.md`, "Method").

## How to test

| Test | Expect |
|---|---|
| Unit tests `ranges_are_strict_and_height_bands_go_flat`, `a_chance_rolled_once_a_state_is_false_after_its_roll`, `a_side_is_clear_with_room_and_floor_there`, `one_stray_shot_is_forgiven_and_eight_turn_a_teammate_on_the_player` (`src/arena/script/acting/minds_tests.rs`, `acting/commands.rs`, `acting/harm.rs`) | Pass |
| Unit tests `the_more_hated_enemy_is_chosen_though_further`, `a_target_type_limits_whom_a_character_takes_on`, `a_machine_without_a_start_begins_at_idle` (`src/arena/script/acting/minds_tests.rs`) | Pass |
| Unit test `a_fighter_takes_the_shortest_walk_and_never_its_own_spot_again` (`nav.rs`) | Pass |

See also [sight](sight.md) and [enemy combat](enemy-combat.md).
