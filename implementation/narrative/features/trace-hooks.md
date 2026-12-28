# Developer trace hooks for characters, sounds and drives

## What

0.9.5 added and extended environment-variable traces for the real loop, used to find the faults
of the `ai-movement` and `tricorder-sound` branches and to read `m4l1a`'s drive. All of them print
to standard output; none changes the game. The full list of hooks is in
[testing](../testing.md#hooks-for-hands-free-runs).

| Hook | Since | Prints |
|---|---|---|
| `ARENAVM_TRACE_ACTORS=<seconds>` | `37f91fa` | Every that many seconds of play (0: every frame), `actors <time> player <feet>`, then an `actor <time> <line>` for every character within 2000 units of the player: place, clip, state machine (master and package state) and the behaviour running with its arguments |
| `ARENAVM_TRACE_STATES=<targetname\|all>` | `37f91fa` | `state <time> <name> master\|package <state> at <x> <y> <z>` each time that character's (or every character's) state machine enters a state |
| `ARENAVM_TRACE_SOUND=1` | extended in `6eead51` | Besides `sound` and `dialog` lines, `loop <time> <path> at <x> <y> <z>` each time a loop starts (a script's or, since `6eead51`, a clip's) and `loop end <time> <path>` when it ends; before, a `loop` line only the first time a script loop of that sound started in the run |
| `ARENAVM_TRACE_FEET=1` | extended in `5e4bff7` | The `feet` line ends ` frozen` while a scene freezes the player, or ` immobile` while the arsenal holds them; with a drive, `drive: held up at <where>: <names>` (what is solid just ahead, from `World::solid_at`) when a `go` step starts trying to get unstuck |
| `ARENAVM_DRIVE` | `2bf6b77` | When the player dies, `drive <time> <map> the player died during [<n>] <step>`, and the drive ends, so the run ends instead of waiting on the mission-failure screen |

Later hooks: `ARENAVM_TRACE_HURT` (each harm to the player and who did it; `=all` for everyone),
`ARENAVM_TRACE_WALK` (what holds up a walker), `ARENAVM_TRACE_THINGS` (where things with a name
are and face), `ARENAVM_TRACE_FIRES`, `ARENAVM_TRACE_TALK`, `ARENAVM_TRACE_FX`,
`ARENAVM_TRACE_NOISE`, `ARENAVM_TRACE_QUAKE` and `ARENAVM_TRACE_SWING`. `ARENAVM_SEED` fixes the
random numbers for a check.

## How

1. **Actors.** `Checks` (`src/arena/viewer/checks.rs`) reads `ARENAVM_TRACE_ACTORS` as seconds and, when
   that long has passed since the last print, prints `acting::report(world, feet)`, whose lines
   since `37f91fa` include `Brain::behavior_name` (the behaviour and its arguments, `-` for none).
2. **States.** `Context` (`src/arena/script/brain.rs`), as it enters a state, prints a `state`
   line when `ARENAVM_TRACE_STATES` is `all` or the character's targetname (any case).
3. **Loops.** `Game::loop_sounds` keeps last frame's loop cues and compares them with this frame's; a cue that
   is new prints `loop`, one gone prints `loop end`.
4. **Feet and held-up drives.** The `feet` line reads `World::frozen` and the arsenal's
   `immobile`; `Drive::tick` prints what `World::solid_at` finds 28 units ahead, from 8 to 80
   units up, when its unstick attempt changes.
5. **Death.** `Drive::tick` checks `player_health` each frame; at 0 or below with steps left, it
   prints the step and marks every step done.

## Where

| File | Symbols |
|---|---|
| `src/arena/viewer/checks.rs` | `Checks::trace`: `ARENAVM_TRACE_ACTORS`, the feet line and its `frozen` / `immobile` suffix |
| `src/arena/viewer/events.rs` | `Game::loop_sounds`: the `loop` / `loop end` lines |
| `src/arena/script/acting.rs` | `report` (with the behaviour) |
| `src/arena/script/brain.rs` | `Brain::behavior_name`; the `ARENAVM_TRACE_STATES` line |
| `src/arena/drive.rs` | `Drive::tick`: the held-up line under `ARENAVM_TRACE_FEET`, the end on the player's death |

## Why

- **Seeing who moves.** The `m1l1a` hand-test faults (walking on the spot, drones cycling CORE,
  PATROL, WORK every think) don't show in a capture; a periodic line per character and a line per
  state entered do (277 state entries in 39 s for one drone).
- **Loops end too.** The tricorder's hum outlived its clip; a trace of loops starting only once
  per run couldn't show that.
- **A dead player is not a stall.** A drive waiting on its step behind the mission-failure screen
  looked like a hang (`m4l1a`'s return from the weapons locker at 30 health); ending the drive
  says where the player died and lets the run exit.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_TRACE_ACTORS=1 arenavm --data <discs> --map m1l1a-borg_sphere --frames 600` | An `actors` line each second, an `actor` line for each character near the player |
| `ARENAVM_TRACE_STATES=all` on the same | `state` lines as machines enter states |
| `ARENAVM_TRACE_SOUND=1` with the tricorder's fire held | `loop` and `loop end` for the scan hum |
| A drive from `m4l1a`'s weapons-locker save at low health | `the player died during [5] go -250 9600`, then the run ends (as in `2bf6b77`) |

There are no unit tests of the traces. See [drive routes](drive-routes.md), [AI movement](ai-movement.md)
and [clip sounds](clip-sounds.md).
