# Training 1: movement (`ent-training1`)

| | |
|---|---|
| Part of | Holodeck training, level 1 of 4 |
| Reached from | New Game on the main menu |
| Leads to | [`ent-training2`](ent-training2.md), through the level's exit trigger |
| Script | `maps/ent-training1.scr`, with `maps/training/global_training.scr` |
| ArenaVM status | Plays start to exit in the real game loop (`ARENAVM_DRIVE`, November 2026), with no teleports. Checked by hand on 0.8.4 and by `--arena-visit-check`. |

## What happens

Munro starts in a holodeck course with Tuvok as the instructor. Tuvok teaches one movement at a
time, and each lesson unlocks the next section of the course:

1. Walk around the starting area.
2. Jump up onto crates.
3. Crouch under pipes.
4. Jump, then crouch, over and under a combination of obstacles.
5. Climb a ladder.
6. Crouch-jump up a stack of crates onto a high ledge. A player clip (`jumpBlockClip`) in front
   of the far crates is removed once the player drops onto the pit floor, so the crates are
   climbed from the pit, not jumped to from the near stack.
7. Crawl through a Jefferies tube to the exit.

Each lesson shows an objective when it starts and marks it done when the player reaches the
lesson's confirm trigger. Tuvok moves ahead of the player between lessons; the map has
`tuvokWarpToPos` markers for him.

`globalLoadout_AssignWeapons("training")` gives only the tricorder's structural-integrity view
mode. A locked door (`triggerLockedDoor`) plays a refusal sound when touched and stays shut.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Tuvok | `char/starfleet_tuvok-training.tik` | Instructor, speaks every lesson |
| Munro | `char/hazardteam_munro_starfleet-munro` | Placed in the map; the script sets the player's model to `models/char/munro_voyager.tik` |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `area1End` | After the Jefferies tube, Tuvok signs off, the holodeck grid fades in and the script changes level to `ent-training2`. A `trigger_exit` at (5964, -132, 20) marks the end area |
| Ladders | Two `trigger_ladder` volumes, at (5936, -196, 222) and (3690, -40, 346) | Letting go holds position; jump lets go |
| Secret | `trigger_secret` at (2160, -560, 396) | Counts a secret area. The script's `trainingSecret` shows a found-secret message and unlocks a Jefferies tube door (`secret_jtubedoor`) |
| Collectible | `secret_goldenstarship_akira` | One of the game's golden starship collectibles |

## ArenaVM status

- November 2026, real game loop driven by `ARENAVM_DRIVE=@scripts/drives/ef2/ent-training1.drive`:
  every lesson's trigger, the Jefferies tube (crouched) and both ladders were played as a player
  would, and the level changed to `ent-training2` at about 115 s, in one run. The ladder at (3690, -40) is climbed
  through a hatch: at the top the player jumps off backwards onto the floor behind.
- November 2026, the crouch-jump crates, played with no teleport: the course is crates whose
  `setsize` (scaled) matches `clipall` brushes the map puts round them (`area1DuckJumpClip`).
  From the entrance ledge (z 392) the player drops into the pit (z 172); the pit's floor trigger
  runs `removeClip`, which removes `jumpBlockClip` in front of the far crates. Then up the north
  side: a small case (+36, a jump), a crate (+72, which needs the crouch-jump: a standing jump at
  `sv_jumpvelocity` 325 rises 66 units, adding `sv_crouchjumpvelocity` 45 gives 85), a large
  crate (+56) and the far ledge (+56). The earlier drive went straight at the far stack, a
  220-unit wall from the pit floor, so found no way; the movement and collision were not at fault.
- `--arena-visit-check ent-training1` walks the lesson triggers in order: every objective is shown
  and completed, and the level ends to `ent-training2` at about 69 seconds.
- `--arena-path-check` climbs both ladders and holds height after letting go.
- Hand test on 0.8.3: walking, jumping, crouching and the crouch-jump section cleared.
- Crouched and standing heights (54, 92) were chosen to fit this level's pipes. See
  [ARENAVM.md](../../../../ARENAVM.md#known-gaps).

## Sources

Read from the player's own data at run time: the map's entities, the level script, and the
objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
