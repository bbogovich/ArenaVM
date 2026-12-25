# Idryll ruins 2a: the hub, visited twice (`m5l2a-drull_ruins1`)

| | |
|---|---|
| Part of | Mission 5, Idryll ruins, maps 3 and 5 of the route (`m5l1a`, `m5l1b`, **`m5l2a`**, `m5l2b`, **`m5l2a` again**, `m5l2c`) |
| Reached from | [`m5l1b-drull_ruins1`](m5l1b-drull_ruins1.md) (first visit); [`m5l2b-drull_ruins1`](m5l2b-drull_ruins1.md) (second visit, spawn spot `m5l2b-to-m5l2a`) |
| Leads to | [`m5l2b-drull_ruins1`](m5l2b-drull_ruins1.md) (first visit, east exit); [`m5l2c-drull_ruins1`](m5l2c-drull_ruins1.md) (second visit, west exit). Both are `trigger_changelevel` entities |
| Script | `maps/m5l2a-drull_ruins1.scr` and the shared `global_*` scripts |
| ArenaVM status | First visit can be finished: `scripts/drives/ef2/m5l2a-drull_ruins1.drive` (December 2026). The second visit works too, from the lift to the west exit and on to `m5l2c` (tested with a player who can't die; no route recorded). |

## Branches

This map is a hub entered twice. One game variable, `game.statusM5L2CUnlocked`, decides which
visit it is. `m5l2b` sets it to 1 when the player uses the console in its final room
(`useConsoleFinalRoom`).

| | First visit (variable unset) | Second visit (variable 1) |
|---|---|---|
| Set-up thread | `init` | `initSecondTime` (from `main`, or from `checkEntrance`, a volume around the second player start) |
| Player start | Unnamed start at (0, 72, 1120), top of the start lift | `m5l2b-to-m5l2a` at (0, 1600, -128) |
| East exit to `m5l2b` (`levelExitTrigger`, (3400, -544, 200)) | Open | Disabled |
| West door `doorMainRoomWest` and the way to `m5l2c` | Locked | Unlocked and opened |
| `secondEntranceDoor1` | Locked | Unlocked |
| Objectives | `FindScientists` shown; others added as they happen | `DestroyTurrets`, `SealGasVents`, `DeactivateTripWires` shown and completed at once; `ReuniteWithTeam` shown |

So the order the player actually goes through is fixed: `m5l2a` (east), `m5l2b`, `m5l2a` (west),
`m5l2c`. The west exit is not reachable on the first visit, and the east exit is closed on the
second.

## What happens

**First visit.**

1. The team rides the start lift down (`sequenceLiftStartRoom_Down`) into a room of Idryll
   symbols.
2. **Turrets.** Security comes on and four ceiling turrets fire (`sequenceStartRoomActivateTurrets`).
   `DestroyTurrets` is shown. Each turret has a 250-health trigger; when all four are gone
   (`turretsDeathCheck`) `DestroyTurrets` completes and the south door opens.
3. **Gas chamber.** A scene (`cinematicGasChamber1Start`) traps the team as blast doors close and
   gas fills a chamber; `SealGasVents` is shown. Chell runs between the vents scanning
   (`gasChamberChellRun`) while the player seals them; each vent is a set of weld points
   (`panel*_weld*`, `global_weld.scr`). When every unit reports finished
   (`sequenceGasChamber1GasMonitor`), the gas stops, the blast doors open and `SealGasVents`
   completes.
4. **Exit east.** `levelExitTrigger` to `m5l2b-drull_ruins1`, arriving at `m5l2a-to-m5l2b`.

**Second visit.** The team is placed in the main room, aliens (a chewer and two lurkers,
`mainroomWest_spawn2..4`) are waiting, and walking into `secondInitAiTrigger` wakes them and
completes `ReuniteWithTeam` (`secondInitAiOn`). The team stops at an Idryll mural
(`mainroomWest_mural1View`), then the player goes west through `drull_smalldoor1` to the
`trigger_changelevel` `m5l2a-to-m5l2c`.

The script also drives a west-room lift with a call volume that needs all three teammates
(`mainroomWest_lift1Ready`, `liftWestRoom_Move`), but the entities it names
(`mainroomWest_liftcallvolume1`, `buttonLiftWestRoom_green`, `liftWestRoom`) are not in the map,
so that code appears to be unused. The entity thread `drull_smalldoor1_ns` is not defined in any
script.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Kourban, Telsia, Chell | `char/hazardteam_kourban.tik`, `hazardteam_telsia.tik`, `hazardteam_chell.tik` | Away team, with context dialogue |
| Munro | `char/hazardteam_munro.tik` | Scene stand-in |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit (first visit) | `levelExitTrigger` at (3400, -544, 200), map `m5l2b-drull_ruins1`, spawn spot `m5l2a-to-m5l2b` | Disabled on the second visit |
| Exit (second visit) | `m5l2a-to-m5l2c` at (-3936, 420, 456), map `m5l2c-drull_ruins1` | Behind the west door, locked on the first visit |
| Secret weapon | `secretStaffTrigger1` (`trigger_secret`) at (1696, 0, 96) | A staff room reached by a rune puzzle (`secretRuneCheck`, ten floor runes) and a five-target secret door (`secretDoorCheck`); `secretStaffRecieved` sets `game.secretWeapon_IdryllStaff` |
| Secret | Five shootable buttons in a wall at (-2208, -692), `secretWallCheck` | When all five are hit the wall slides 448 units. `initSecondTime` binds the buttons to the wall and spawns a `trigger_secret` and a `gs_idrull-capship` from `secretSpawner`, so this secret appears to belong to the second visit |

## ArenaVM status

- December 2026: the first visit played through by a drive. The four turrets bob 448 units up and down, and the
  lift's frame shields the southern two from its north side. Welding needs the phaser; Chell stands in front of
  vents as she scans them, so some welds want a second pass. The notes below are from before the welds took harm.
- `--arena-visit-check m5l2a-drull_ruins1` (first visit; staged, not a play-through) showed
  `FindScientists`, played the gas-chamber scene, showed `DestroyTurrets` and `SealGasVents`,
  walked through the four turret triggers and completed `DestroyTurrets` at 62 s. It stopped at
  108 s with 14 triggers left and 130 threads waiting, most of them weld helpers: the gas vents
  were not sealed.
- The second visit depends on `game.statusM5L2CUnlocked` and on arriving at spawn spot
  `m5l2b-to-m5l2a`. ArenaVM carries `game.` variables between levels and honours spawn spots
  (November 2026), so the second visit runs: played through to its west exit in December 2026.

## Sources

Read from the player's own data: the level script, the map's entity lump (read from the BSP), and
the objective and dialogue text under `loc/eng/`. ArenaVM behaviour from `src/arena/viewer.rs`,
`src/arena/script/world.rs` and `src/bsp.rs`. No dialogue or script bodies are copied here.
