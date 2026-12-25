# Borg sphere 2a: the jamming node (`m1l2a-borg_sphere`)

| | |
|---|---|
| Part of | Mission 1, Borg sphere, map 4 of 7 (`m1l1a`, `m1l1b`, `m1l1c`, `m1l2a`, `m1l2b` and `m1l2c` in either order, `m1l3`) |
| Reached from | [`m1l1c-borg_sphere`](m1l1c-borg_sphere.md), by script |
| Leads to | [`m1l2b-borg_sphere`](m1l2b-borg_sphere.md) or [`m1l2c-borg_sphere`](m1l2c-borg_sphere.md), the player's choice of two `trigger_changelevel` exits |
| Script | `maps/m1l2a-borg_sphere.scr`, with `maps/m1/m1_forcefields.scr`, `maps/m1/m1_deathCinematic.scr` and the shared `global_*` scripts |
| ArenaVM status | Played through in the real loop to `m1l2b` by the west exit (`scripts/drives/ef2/m1l2a-borg_sphere.drive`, November 2026). |

## What happens

The away team (Munro, Chell, Telsia) rides a lift up into a new section of the sphere in a
skippable opening scene (`IntroCinematic`). Munro checks in with Voyager: Chang, hurt on the
previous map, is being treated aboard, and the team is heading for the generators of the
dampening field that holds Voyager. Chang and his stand-in are removed at start.

At level start the script resets the branch flag `game.m1l2_SecondLevelComplete` to 0 and sets
all four objectives of the `m1l2-borg_sphere` objective list (`FindImod`, `FindGenerator1`,
`FindGenerator2`, `FindGenerator3`) to shown. The objectives are drawn by `initializeObjectives`,
which is the start point's `thread`.

The i-mod is marked broken (`$world.addbroken("i-mod")`) until the player destroys the first
distribution node, which the dialogue says is jamming the team's weapons:

- `DisNode1` at about (-1092, -1504, 412) has three shootable parts: the node, its plasma conduit
  and its power cup. Damaging any one runs `DisNode1_Destroyed`, which completes `FindImod`,
  repairs the i-mod, switches Chell and Telsia to i-mods, removes the forcefield
  `DisNode1_Field` and enables the `Group2_Spawn1` trigger. It also fires `DisNode1GroupEvent`,
  a `trigger_groupevent` that disables Borg group 1.
- A second node, `disNode2` at (1052, 2753, 398), fires `DisNode2GroupEvent` when shot, which
  disables Borg group 2.
- A yellow forcefield (`forcefield_modulate_1`) is lowered by holding the tricorder to its wall
  panel `forceFieldPanel_1` for 7 seconds (`yellowForcefieldDown`).

Near each exit a high trigger warps Chell and Telsia to waypoints beside it
(`StartWaypointTeleport`, `StartWaypoint2Teleport`), apparently so the team arrives together.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chell | `char/hazardteam_chell-voyager.tik` | Teammate, immortal; carries the tricorder |
| Telsia | `char/hazardteam_telsia-voyager.tik` | Teammate, immortal |
| Tuvok | `char/starfleet_tuvok.tik` | Voice over the comm |
| Munro | `char/hazardteam_munro.tik` | Comm-line speaker; the player model is set to `models/char/munro_voyager.tik` |
| Intro stand-ins | `munroDummy`, `chellDummy`, `telsiaDummy` | Opening scene only |
| `munro_assimilate` | `char/hazardteam_munro-assimilate.tik` | Used by the death scene |

## Enemies

9 Borg drones are placed and 12 `func_spawn` spawners beam more in (groups 1 and 2). Group 1
starts hibernating and is woken by the `Group1_Activate` trigger.

## Branches

The map has two exits, one at each end, and nothing in the script gates one against the other:

| Exit | Where | Goes to | Spawn spot |
|---|---|---|---|
| West | `trigger_changelevel` at (-608, 2336, 416) | `m1l2b-borg_sphere` | `m1l2a-to-m1l2b` |
| East | `trigger_changelevel` at (1536, 3616, 448) | `m1l2c-borg_sphere` | `m1l2a-to-m1l2c` |

Each has a `trigger_exit` next to it. Whichever map the player enters first, the other one is
reached from it later; see [`m1l2b-borg_sphere`](m1l2b-borg_sphere.md#branches) for the whole
branch.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exits | See Branches | Player's choice |
| Gate | `DisNode1_Field` at (464, 966, 592) | Removed when the first node is destroyed. It appears to stand between the start and both exits |
| Gate | `forcefield_modulate_1` at (-292, -1186, 608) | Tricorder panel, 7 seconds |
| Terminals | Health at (1408, 2592, 376), energy at (61, -1531, 376) | |
| Secrets | None | No `trigger_secret` or collectible in the entity lump |

## ArenaVM status

- November 2026, real game loop (`scripts/drives/ef2/m1l2a-borg_sphere.drive`, entered from `m1l1c`'s
  drive, no teleports, no god mode): south from the start, the yellow forcefield's panel answers
  to Use held within 128 units for its 7 s, and the room beyond leads west to distribution node
  1; its plasma conduit is shot from (-960, -1440) and FindImod completes (the objectives are
  shown at that point). Back north past where `DisNode1_Field` stood, through the doors and the
  big room to the west exit into `m1l2b` (about 75 s). The Borg met on the way were idle.
- `--arena-visit-check m1l2a-borg_sphere` (a staged check that moves the player from trigger to
  trigger, not a play-through): stopped at 69 s with 4 triggers left and 2 threads waiting,
  `disnode1_plasma_wait` and `globalcommon_ondamage`. Both wait for the player to shoot a node
  (`DisNode1` and `disNode2`), which the check doesn't do. No objective was shown.
- The visit check only walks into `trigger_once`, `trigger_multiple` and use triggers, so it
  can't take either `trigger_changelevel` exit on this map.
- ArenaVM ignores `spawnspot` and does not appear to run a start point's `thread`, so
  `initializeObjectives` doesn't run at start here. That fits no objective showing in the check.
- Not implemented and counted by the script check: `watch`. `addbroken` works since December 2026:
  the i-mod malfunctions until the node is destroyed.
- Script trace: `ARENAVM_TRACE=m1l2a-borg_sphere`; one camera cued, no fighting in 90 s.

## Sources

Read from the player's own data: the map's entities (read from the BSP's entity lump), the level
script, `global/objectiveslist.txt`, and the dialogue under `loc/Eng/dialog/`. No dialogue or
script bodies are copied here.
