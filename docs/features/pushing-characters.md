# Pushing characters aside

## What

Since `7eb72a5` a character the player walks into gives way: it slides on, away from the player,
at the player's walking speed, or to one side when something stops it. Only characters that are
`pushable` and not enemies give way. Every character is pushable unless a script says
`pushable 0`; the `pushable` command sets it again, and it is kept in saves.

That characters give way is **inferred**: in `m3l2-forever` a teammate is left standing in the
only doorway the player has, with its AI off, and the script makes it pushable again for that
moment. How far and how fast a character moves is **assumed** (`ARENAVM.md`). It has not been
seen working in a real run: the `m3l2` drive left the turbolift once both door leaves opened
([doors](doors.md)), and no step of it is recorded as pushing a teammate.

This is separate from teammates stepping out of the player's way on their own (`IN_THE_WAY`,
`MoveFromConeOfFire`; [characters on lifts](characters-on-lifts.md)), which their state machines
decide.

## How

1. **The player's push.** Each frame the game loop (`run`, `src/arena/viewer.rs`) stores the
   player's walking input, at most length 1, in `World::player_push` (zero in a
   [turret](turrets.md)).
2. **Who gives way.** After the characters' own frame, `push_aside`
   (`src/arena/script/acting.rs`) looks at every character that is pushable, not of
   `actor_type` `enemy`, alive, shown, not removed and solid. One gives way when its origin is
   within 34 units of the player's feet across (the player's half width 15, a character's 14,
   and a little more), within 64 units up or down, and in the direction the player is walking
   (a cosine of at least 0.3).
3. **Where it goes.** The step is the profile's walking speed times the push's length times the
   frame time. It tries straight on, then to the side the character already stands toward, then
   the other side, and takes the first move its body box can sweep without hitting anything.
4. **Saves.** `ActorState::pushable` (default true for older saves) keeps the flag.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/acting.rs` | `push_aside` (called from `tick_all`); `pushable` in the character commands |
| `src/arena/actors/mod.rs` | `Actor::pushable` (true by default) |
| `src/arena/script/world.rs` | `World::player_push` |
| `src/arena/viewer.rs` | `run`: `player_push` from the walking input |
| `src/arena/script/savestate.rs` | `ActorState::pushable` (`#[serde(default = "pushable")]`) |

## Why

- **The script expects it.** `m3l2` leaves a teammate with its AI off in a doorway and makes it
  pushable; without a push the player would be shut in.
- **Not enemies.** An enemy shoved about by walking into it would change fights; the scripts
  that call `pushable` are about teammates.

## How to test

| Test | Expect |
|---|---|
| `scripts/check.sh` | Passes (`7eb72a5`); there is no unit test of `push_aside` |
| Walk into a teammate (for example Chell in `m3l1a-forever`) | It slides away at walking speed, or to one side against a wall; an enemy does not move |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/m3l2-forever.drive` from `m3l2`'s arrival | The player leaves the turbolift and reaches Franklin's scene (at `7eb72a5`); this run doesn't show whether a teammate was pushed |

Known gaps: not verified in a real run; the distances and speed are assumed. See
[actors](../architecture/actors.md).
