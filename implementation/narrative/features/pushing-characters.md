# Pushing characters aside

## What

Since `7eb72a5` a character the player walks into gives way. Since `83c54d7` it steps off the
player's line first, to its own side, at the player's speed, and straight on only when the side is
blocked; before, it slid straight on at walking speed, so in a corridor the player drove a
teammate 500 units ahead, held to a walk behind it ([AI movement](ai-movement.md)). Only characters that are
`pushable` and not enemies give way. Every character is pushable unless a script says
`pushable 0`; the `pushable` command sets it again, and it is kept in saves.

That characters give way is **inferred**: in `m3l2-forever` a teammate is left standing in the
only doorway the player has, with its AI off, and the script makes it pushable again for that
moment. How far and how fast a character moves is **assumed** (`ARENAVM.md`). The `m3l2` drive
left the turbolift once both door leaves opened ([doors](doors.md)), and no step of it is recorded
as pushing a teammate; since `83c54d7` the push was seen in a hand walk into and round Chang in
`m1l1a`, where he steps aside and never comes within 30 units of the player.

Since `e19ae80` a pushed character steps on until its body's box no longer meets the player's
across the line. Walking back up `m1l1a`'s first corridor, Chang (standing after his combat node
failed) held the player up 5 s and the player climbed onto his head: he was pushed 26 units aside
and no further, because a character gave way only while within 34 units of the player by
distance, and the bodies are boxes, so half aside (26 across, 27 ahead, 37 apart) still
overlapped the player's line with nothing pushing it on. The same 400-unit walk past him now
takes 2.1 s, not 6.8, with no climbing.

Since `cb55b46` and `31d1730` a character the player is already inside (one a script walked to
the player's spot) doesn't hold the player, who can walk away from it but not further in
([character clips and bodies](character-clips.md)).

This is separate from teammates stepping out of the player's way on their own (`IN_THE_WAY`,
`MoveFromConeOfFire`; [characters on lifts](characters-on-lifts.md)), which their state machines
decide.

## How

1. **The player's push.** Each frame the game loop (`Game::move_player`, `src/arena/viewer/player.rs`) stores the
   player's walking input, at most length 1, in `World::player_push` (zero in a
   [turret](turrets.md)).
2. **Who gives way.** After the characters' own frame, `push_aside`
   (`src/arena/script/acting/pushing.rs`) looks at every character that is pushable, not of
   `actor_type` `enemy`, alive, shown, not removed and solid. One gives way when its origin is
   within 34 units of the player's feet along each axis (the player's half width taken as 15, though it is 22 since `f0e9d43`, so the bodies met just
   out of reach; the fix is after `7f62fbd`: the half width, the 12 of a character's body and 7 more; since `e19ae80`, before: 34 by distance), within 64 units
   up or down, and in the direction the player is walking
   (a cosine of at least 0.3).
3. **Where it goes.** The step is the profile's running speed (since `83c54d7`; before, its
   walking speed) times the push's length times the frame time. It tries the side the character
   already stands toward, then half way between that side and straight on, then straight on,
   then the other side (since `83c54d7`; before: straight on, its side, the other side), and
   takes the first move its body box can sweep without hitting anything.
4. **Saves.** `ActorState::pushable` (default true for older saves) keeps the flag.

## Where

| File | Symbols |
|---|---|
| `src/arena/script/acting/pushing.rs`, `acting.rs`, `acting/commands.rs` | `push_aside` (called from `tick_all`); `pushable` in the character commands |
| `src/arena/actors/mod.rs` | `Actor::pushable` (true by default) |
| `src/arena/script/world.rs` | `World::player_push` |
| `src/arena/viewer/player.rs` | `run`: `player_push` from the walking input |
| `src/arena/script/savestate.rs` | `ActorState::pushable` (`#[serde(default = "pushable")]`) |

## Why

- **The script expects it.** `m3l2` leaves a teammate with its AI off in a doorway and makes it
  pushable; without a push the player would be shut in.
- **Not enemies.** An enemy shoved about by walking into it would change fights; the scripts
  that call `pushable` are about teammates.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_character_the_player_walks_into_steps_off_the_players_line` (`src/arena/script/acting/pushing.rs`, since `83c54d7`) | Pass |
| Unit test `a_character_half_out_of_the_players_way_steps_clear_of_it` (`src/arena/script/acting/pushing.rs`, since `e19ae80`) | Pass: a character diagonally ahead, half aside, steps on until it is clear of the player's box |
| `scripts/check.sh` | Passes (`7eb72a5`, `e19ae80`); `83c54d7` records unit tests and a hand walk, not a gate run |
| Walk into a teammate (for example Chang in `m1l1a`, with `ARENAVM_TRACE_ACTORS=0.1`) | It steps off the player's line, straight on only against a wall; an enemy does not move |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/m3l2-forever.drive` from `m3l2`'s arrival | The player leaves the turbolift and reaches Franklin's scene (at `7eb72a5`); this run doesn't show whether a teammate was pushed |

Known gaps: seen by hand walking, not on a drive's route; the distances are assumed. See
[actors](../architecture/actors.md).
