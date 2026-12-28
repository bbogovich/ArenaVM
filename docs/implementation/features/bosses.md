# Bosses, parts and boss bars

## What

| Piece | What happens | Since |
|---|---|---|
| Parts on bones | `attachactor` hangs characters from another's bones: they follow, hide and go with it, are saved with it, and its shots pass them; `childusebehaviorpackage` gives a part its orders. The Klingon boss has its arms (T-17) | `18e0295` |
| Its own gun | `StationaryFireCombat` aims, then fires for the time given; a streaming weapon fires every server frame until its clip ends | `d8adc51` |
| The Borg boss | Stages start at 1 and level scripts move them; `globalstate` rules apply; `TeleportToPlayer` and the nearest helper node work (T-25); `immortal` stops health at 1 rather than stopping harm; `SHOW_PAIN`, `PAIN`, `SMALL_PAIN` are three conditions | `84cc355` |
| Behaviour packages | Scripts' `setbehaviorpackage` sets a character's machine aside for a package | `e87a6d8` |
| The last boss | Hidden characters think and their clips run on; characters that can fly don't fall; `m11l3b`'s serpent surfaces and fights | `ace958a`, `ac83675` |
| Health bars and timers | `addhud`, `removehud`, `setstat`, `updatebosshealth`, `maxbosshealth`, `addhealth`, `maxhealth`, `iswithindistanceof` and `killalldialog` work | `e194a4a` |
| Gauges | A model with `hide` that is only there for its health has health and fills its bar, so `m5l2c` fails on the fourteenth hit on Chell, not the first | `e1ef7b8` |

The `m1l3` route fired in bursts and kept moving and won six of six seeds (`84cc355`). The side of
the player a teleport lands on is **assumed**. `childsuicide` isn't done (no data uses it).

## How

`attach_parts`, `hang` and `carry_attached` (`src/arena/script/acting/bodies.rs`, `acting/carrying.rs`) place parts; `teleport`
and `scripted_package` are in `brain.rs`; `World::boss` gives the HUD its bar.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/acting/bodies.rs`, `acting/carrying.rs` | `attach_parts`, `hang`, `ATTACHED` |
| `src/arena/script/brain.rs` | `teleport`, `scripted_package`, `tell_part` |
| `src/arena/script/world.rs` | `World::boss` |

## Why

These fights are written as data and scripts; each needed a piece of the engine that was missing.

## How to test

| Test | Expect |
|---|---|
| Unit tests `a_part_hangs_from_its_bone_and_one_bodys_shots_pass_its_parts`, `a_stationary_fighter_aims_fires_for_its_time_and_is_done`, `a_streaming_weapon_fires_on_until_its_clip_ends`, `a_boss_starts_at_stage_one_and_a_level_moves_it_on`, `a_teleport_goes_to_a_named_place_or_beside_the_player` (`src/arena/script/acting/bodies.rs`, `acting/clip_events.rs`, `acting/commands.rs`) | Pass |
| Unit tests `a_script_sets_a_characters_machine_aside_for_a_package`, `scripts_put_up_a_health_bar_and_wear_it_down`, `an_unseen_gauge_holds_health_and_fills_the_bar` | Pass |
