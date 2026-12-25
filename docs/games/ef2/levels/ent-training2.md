# Training 2: jumping, injury and terminals (`ent-training2`)

| | |
|---|---|
| Part of | Holodeck training, level 2 of 4 |
| Reached from | [`ent-training1`](ent-training1.md), through its exit thread `area1End` |
| Leads to | [`ent-training3`](ent-training3.md), through the script thread `area2End` |
| Script | `maps/ent-training2.scr`, with `maps/training/global_training.scr` |
| ArenaVM status | Plays start to exit in the real game loop (`ARENAVM_DRIVE`, November 2026), with no teleports: the jumps, the fall, the terminal, the power panel, the door and the lift. |

## What happens

Munro starts on the holodeck grid at (512, 1216, 0). Tuvok introduces the second exam, the player
is moved to (-1856, -64, 256), the grid fades and the lessons start:

1. **Jumping.** `area2Jumping1` shows `jumpGapT2`: a run of platforms with gaps between them. A
   fall into the pit hits a `trigger_teleport` at (-1536, 768, -236), which puts the player back at
   `area2destination1` (-1408, -96, 256), the start of the jumps. Reaching `area2Jumping1_end`
   completes the objective and unlocks `area2Door2` (its light turns green).
2. **The fall.** `area2Falling1` at (-992, 1792, 340) locks `area2Door2` behind the player and shows
   `jumpDownT2`. The player drops from the ledge (feet at 256) to the floor below (-192), about 450
   units. `area2Falling2` on that floor completes `jumpDownT2` and shows `healthT2`. Tuvok explains
   the suit's health readout and points out the terminal on the wall.
3. **Health terminal.** A Klingon health console stands at (-639, 1408, -125). Using it (Use key)
   heals the player. A `trigger_useonce` over it, `triggerHealthTerminal`, runs
   `healthTerminalUsed`: it completes `healthT2`, makes `triggerArea2doors1` triggerable, and sets
   `doorSwitchAbleToBeUsed` to 1. The trigger does not check health, so the script suggests the
   objective completes on use whether or not the player was hurt.
4. **Door panel.** `triggerArea2doors1` shows `panelT2` and Tuvok explains automatic and locked
   doors. The power panel (`area2DoorUnlockTrigger`, archetype `TrainingPowerPanel`) unlocks
   `area2doors_door2` only after the terminal has been used; before that it plays an error sound.
   The door's own button (`area2doors_door2button`, archetype `DoorPanel`) then opens it, and the
   first time it does, `liftT2` is shown.
5. **Lift.** The use trigger at (160, 2188, -132) runs `area2Lift1_move`: the door closes behind
   the player, `liftT2` completes, and `area2Lift1_lift` rises 448 units over 4 seconds. The script
   moves it in 100 small steps that speed up then slow down (`moveAxisAlignedEntity`).
6. **End.** `area2End` at (560, 2504, 340) completes `consoleT2`, fades out and changes level to
   `ent-training3`.

## The health terminal

| What | Value |
|---|---|
| Entity | `enviro_klingon_health-console` at (-639, 1408, -125) |
| TIKI | `enviro/klingon_health_console.tik`: `classname Dispenser`, archetype `KlingonHealthTerminal` |
| Gives | Health, 200 in total, 40 a second |
| `dispenser_instant` | Set: one press runs it until the player is full or it is empty (ArenaVM's reading, see [ARENAVM.md](../../../../ARENAVM.md#known-gaps)) |
| Sound | `sound/environment/terminal/klingon_healthloop.wav` |

## Characters

| Character | TIKI | Role |
|---|---|---|
| Tuvok (`tuvok`) | `char/starfleet_tuvok-training.tik` | Spawned by the script at (656, 1216, 0). Instructor; warps between lessons (`tuvokWarpToPos2`) |
| Tuvok (`tuvokDummy`) | `char/starfleet_tuvok-training.tik` | Placed hidden, not solid, AI off at (-252, 1728, 144). Many lines are played on both; the script appears to use the dummy to carry the sound and to wait on |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `area2End`, `trigger_once` at (560, 2504, 340) | Spawns a `trigger_changelevel` to `ent-training3` and fires it. Not gated by the script |
| Gate | `area2Door2` | Locked until `area2Jumping1_end`; relocked by `area2Falling1` |
| Gate | `area2doors_door2` | Unlocked by the power panel, which works only after the terminal is used |
| Fall catchers | `trigger_teleport` at (-1536, 768, -236) and (640, 2944, -544) | Return the player to `area2destination1` and `area2destination2` (640, 2552, 264) |
| Leftovers | Four `trigger_once` at the start with thread `area1WalkAround` | That thread is in `ent-training1.scr`, not this script, so they do nothing. `area2bridge1_bridge` and `area1bridge_button0` are not used either |
| Secrets | None | No `trigger_secret` or golden starship in this map |

## ArenaVM status

- November 2026, real game loop driven by `ARENAVM_DRIVE=@scripts/drives/ef2/ent-training2.drive`:
  the three platform jumps (each a running jump from the edge), the drop, the health terminal
  (Use), the power panel, the door's panel and the lift all answer as they should, every
  objective completes, and the level changes to `ent-training3` at 75 s. Doors hold open 3 s, so
  the player has to walk through promptly; a route that meets a door frame at an angle sticks.
- `--arena-visit-check ent-training2` (a staged check, not a play-through) reaches the exit to
  `ent-training3` at about 20 seconds. It goes nearest trigger first from the map's spawn point,
  so it visits only `area1WalkAround`, the door button, the power panel, the lift and `area2End`.
  Because `area2End` isn't gated, this says little about the lessons: the jumping, fall and
  terminal triggers were not visited. The check also resets the player's health every tick.
- `--arena-path-check "ent-training2 -992 1792 260 1 0 walk"` walks off the drop ledge and lands
  at (-399, 1792, -192) at 827 units a second: 10 damage. That uses Quake 3's thresholds, which are
  assumed for Elite Force II (see [ARENAVM.md](../../../../ARENAVM.md#known-gaps)).
- With `ARENAVM_TRACE=volumes`, the same path check lists the console as a health `Dispenser`
  with 200 left at 40 a second, instant. ArenaVM starts it when Use is pressed within 96 units.
- Not hand-tested on 0.8.4.

## Sources

Read from the player's own data at run time: the map's entities, the level script, and the
objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
