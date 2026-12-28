# Dodging, blocking and close combat

## What

How characters avoid harm and fight at close range.

| Piece | What happens | Since |
|---|---|---|
| Strafing | `Strafe` needs 64 units clear to its side, plays `strafe_left` or `strafe_right` and is moved by the clip's own travel; `CircleStrafeEntity` heads round its target and fails when held in one place. Before, both held still and never ended (T-24) | `9a90bb8` |
| Warnings | Characters notice projectiles heading for them and the player's swings; `ATTACKED` counts hits that did no harm; harm thresholds and group counts answer (T-11, T-12) | `8fe790c` |
| Shield armour | `armor "ShieldArmor"` takes whole hits from the front until it is used up | `8fe790c` |
| Melee reach | Each swing has its own width, height and length from its data (before, every swing reached 128); a landed one runs the attacker's `meleehit` thread. The width is the reach to each side; only the middle line stops at a wall | `29a24d9`, `5b91676` |
| Fighting on the move | A fighter told to walk faces its enemy and uses the clip for its way (walk, strafe or back-pedal) (T-05) | `b77ff80` |
| Sniping | `SnipeEnemy` holds its aim before the shot and, when told to, misses by a random amount. Unit tested; not watched in mission 11 (T-26) | `b7892e9` |
| Leaping | `LeapToEnemy` lobs a character at its enemy at the angle given; it stops short of the player | `34de4cc` |
| Clips that move bodies | A numbered clip is found by its plain name; `movementmode "anim"` lets the clip's travel move the body until it says `normal` | `bccefb9` |

Watched in play: one lurker's dodge in `m4l1a`, side-steps of 40 to 60 units, knife and bat'leth
fighters closing in (`m9l1a`) and a shield stopping a hit from the front only (`m8l1a`). Circling
is unit tested only.

## How

Behaviours are in `src/arena/script/brain.rs` (`strafe`, `circlestrafeentity`, `leaptoenemy`,
`circle`, `walk_path`). The player's shots and swings tell characters through `warn`, `bears_on`
and `swing_reaches` (`src/arena/script/arsenal.rs`). Shield armour is `Guard`
(`src/arena/actors/mod.rs`). The bearing for the front is taken from the way the character faces
(**assumed**, `DLL_TASKS.md` T-12).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/brain.rs` | `Context::start_behavior`, `circle`, `run_behaviors` |
| `src/arena/script/arsenal.rs` | `warn`, `bears_on`, `swing_reaches`, `meets_first` |
| `src/arena/actors/mod.rs` | `Guard` (`read`, `take`) |

## Why

The data asks for these behaviours in many states; a behaviour that never ends leaves a character
standing where it began to dodge. The rules were read from `gamex86.dll` (`DLL_TASKS.md`).

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_dodge_goes_the_way_its_clip_does_and_fails_where_there_is_no_room`, `a_circler_goes_round_its_enemy_and_fails_when_held`, `a_projectile_warns_who_it_is_heading_for_and_who_it_passes` (`src/arena/script/acting/moving_tests.rs`, `acting/clip_events.rs`) | Pass |
| Unit tests `a_sniper_holds_its_aim_before_the_shot_and_misses_when_told`, `a_character_leaps_at_its_enemy_and_lands_short_of_the_player`, `a_state_finds_a_numbered_clip_which_moves_the_body_until_it_says` | Pass |
| Unit tests `a_shield_takes_hits_from_the_front_until_its_armour_runs_out` (`games/ef2/adapt.rs`), `a_swing_reaches_as_far_as_its_own_size` (`arsenal.rs`) | Pass |
