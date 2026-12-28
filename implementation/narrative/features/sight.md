# Sight and the cone of fire

## What

Since `2fc2c6c` characters see as the game DLL says they do (`gamex86.dll`, read statically,
never run; `DLL_TASKS.md` T-03). A character sees another when all of these hold:

| Test | Rule | DLL |
|---|---|---|
| Range | Within 1536 units (before: 1500, assumed), or the character's `visiondistance` from its definition or its archetype in `gameplay.gdb`; no further than the level's far plane when the script sets one (`$world.farplane`) | Sensory constructor `0x10119edc` |
| Field of view | The character's `fov` from its data since `6423114` (most enemies see all round; Romulan guards 75 to 120 degrees), otherwise 150 in all; measured flat from the way its body faces | The same constructor; view test `0x101195ac` |
| A clear line | From its eyes to the target's middle, or failing that to the target's top | `CanSeeEntity` `0x1011976c` traces the two in turn |
| Rechecked | What it saw of each character holds for 0.2 to 0.3 s before it looks again | Read in the DLL's sight conditions |

Before, a character saw anything within 1500 units with a clear line, whichever way it faced, and
looked again every time it asked. A character whose data gives a narrow field no longer notices
a player behind it, so sneaking up on it works.

Sight is used to pick an enemy (every 0.5 s) and by the state-machine conditions `CAN_SEE_ENEMY`,
`CAN_SEE_PLAYER`, `CAN_SHOOT_ENEMY`, `CAN_ATTACK_ENEMY` and `ALLOWED_TO_MELEE_ENEMY`. The shot tests
that end a volley's aim ([enemy combat](enemy-combat.md)) and a sniper's `SnipeEnemy` use the
clear line only: a character aiming faces its enemy anyway.

Since `eaeb098` two more parts of seeing follow the DLL ([named actor flags](actor-flags.md)):

- **`notarget`.** A character with the flag `notarget` (`flags "+notarget"`) is never picked as
  an enemy (Borg drones a script keeps passive).
- **The cone of fire.** `IN_CONE_OF_FIRE` is true when someone aiming (the player, or a live
  character with a state machine) is nearer than the character's cone distance and aims within 5
  degrees of it, in yaw only. The cone distance is 128 unless its definition or a script sets it
  (`setcheckconeoffiredistance`). `IN_PLAYER_CONE_OF_FIRE` is true when that aimer is the player
  and nearer than 128. Only the first aimer found counts. Before, both were always false.

## How

1. **Picking an enemy.** `Context::look_round` (`src/arena/script/brain.rs`), every `LOOK` (0.5 s),
   takes the nearest live character of the other side within the vision distance that
   `Context::sees` and that isn't `notarget` (`is_enemy_of_mine`).
2. **`sees`.** The cache `Brain::sight` holds, per character, what was seen and until when; past
   that time `in_view` and `line_clear` run again and the answer is kept for a random 0.2 to 0.3 s
   (`SIGHT_RECHECK`).
3. **`in_view`.** Origin to origin: no further than `Brain::vision`, capped by `World::farplane`
   when it is set; then `in_field(facing, direction)` takes the flat direction to the target and
   compares it with the character's facing against half of its field of view (`FOV` in `brain.rs`
   is the default).
4. **`line_clear`.** `shot_sweep` from 56 units over the character's origin (`HEIGHT`) to 40
   units over the target's origin (`TARGET_MIDDLE`), and if that is blocked to 76 units
   (`TARGET_TOP`); either clear line is enough. Clip brushes that aren't solid don't block it
   (since `3b6cc31`).
5. **Cone of fire.** `Context::cone_of_fire` goes through the shown, living entities: the player
   aims along its weapon's forward direction (`arsenal.forward`), a character along its facing.
   `in_cone(from, yaw, target, range)` is true when the target is nearer than `range` and the yaw
   to it is within `CONE_YAW` (5 degrees) of the aim. The first aimer found answers; it is the
   player's cone too when that aimer is the player and nearer than `PLAYER_CONE_DISTANCE` (128).

```mermaid
flowchart TD
    L["look_round every 0.5 s,<br/>or a condition: CAN_SEE_ENEMY, CAN_SEE_PLAYER…"] --> S["Context::sees(other)"]
    S --> C{"Brain::sight holds an answer<br/>not yet 0.2–0.3 s old?"}
    C -->|yes| A["that answer"]
    C -->|no| V["in_view: within vision<br/>(and the far plane), within its fov, flat"]
    V -->|no| N["not seen; kept 0.2–0.3 s"]
    V -->|yes| T["line_clear: eyes to the middle,<br/>else to the top (shot_sweep)"]
    T --> K["seen or not; kept 0.2–0.3 s"]
    F["IN_CONE_OF_FIRE"] --> CF["cone_of_fire: first aimer nearer than<br/>the cone distance, within 5° in yaw"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/brain.rs` | `VISION` (1536), `FOV`, `TARGET_MIDDLE` (40), `TARGET_TOP` (76), `SIGHT_RECHECK` (0.2, 0.3), `LOOK`; `Context::sees`, `in_view`, `line_clear`, `look_round`, `is_enemy_of_mine`; `in_field`; `Brain::sight`; `CONE_YAW` (5), `PLAYER_CONE_DISTANCE` (128), `Context::cone_of_fire`, `in_cone`; the conditions in `Context::condition`; tests `the_field_of_view_is_75_degrees_either_side_flat`, `the_cone_of_fire_is_five_degrees_either_side_within_its_range`, and the sight cases in the state-machine test (behind it, 79 degrees out, too far) |
| `src/arena/actors/mod.rs` | `Actor::cone_distance`, `CONE_DISTANCE` (128), `Actor::flag` |
| `src/arena/script/savestate.rs` | `ActorState::cone_distance` (128 for older saves) |

## Why

- **The DLL gives the figures.** The sensory code in the DLL holds the 150-degree default, the
  1536 range, the two traces and the recheck time (`DLL_TASKS.md`, `DLL_GAP_ANALYSIS.md` on the
  code branch). Each character's own `fov` figure replaces the default since `6423114`.
- **The body's facing, not the head's.** The DLL measures from the eye's tag; ArenaVM uses the
  body's facing, taken to be close enough (**assumed**, `DLL_TASKS.md` T-03).
- **Where a target is looked at.** The middle and the top are 40 and 76 units over the target's
  feet: heights for a body box ArenaVM chose (**assumed** in the code).
- **The shot test keeps the line only.** A character told to fire is already facing its enemy;
  testing the field of view again would only add a way to miss.
- **Cone of fire, yaw only.** The DLL's strategos (`0x102d9410`) tests yaw within 5 degrees and a
  distance (default 128, `0x102d7f20`; the player's 128 at `0x10557550`), so pitch is ignored as it
  is there.

## How to test

| Test | Expect |
|---|---|
| Unit test `the_field_of_view_is_75_degrees_either_side_flat` (`brain.rs`) | Pass: 71.6 degrees off is seen, 76 isn't, nor behind |
| Unit test `the_cone_of_fire_is_five_degrees_either_side_within_its_range` (`brain.rs`) | Pass: 4 degrees off is in, 6 isn't; past the range isn't; a longer range set by the definition works; across 0 and 360 |
| The state-machine sight test (`brain.rs`) | An enemy behind the character, 79 degrees to its side, or 1600 units away is not noticed |
| Walk up behind an enemy with a narrow field of view (not recorded as run) | It doesn't notice the player until the player comes within its field of view |
| `scripts/check.sh` | Should pass; `2fc2c6c` and `eaeb098` record unit tests and real-loop checks, not a gate run |

`eaeb098` was checked by the `m1l1a` drive still reaching `m1l1b`; `2fc2c6c` names no run of sight
in the real loop beyond `m1l1a`'s lift scene. Hearing is separate ([hearing and alarms](noise-alarms.md)). Known gaps: the trace isn't the DLL's own mask (`0x40019`) but ArenaVM's shot
sweep. See [actors](../architecture/actors.md#state-machines).
