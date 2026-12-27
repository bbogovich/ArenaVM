# Klingon base: following Omag (`m9l1b-klingon_base`)

| | |
|---|---|
| Part of | Mission 9 (Klingon base), level 2 of 3. See [Mission 9](mission-09.md) |
| Reached from | [`m9l1a-klingon_base`](m9l1a-klingon_base.md), arriving at the `info_player_start` named `m9l1a-to-m9l1b` (2208, 1504, 272) |
| Leads to | [`m9l2-klingon_base`](m9l2-klingon_base.md), through the map's `trigger_changelevel` at (-1744, 1504, -776) with spawn spot `m9l1b-to-m9l2` |
| Script | `maps/m9l1b-klingon_base.scr`, with global scripts for loadout, maths and accelerated movement |
| ArenaVM status | Plays through from start to exit by the recorded route `scripts/drives/ef2/m9l1b-klingon_base.drive`, with a player who can die (8 of 8 plays, 27 December 2026). |

## What happens

A short combat level. `init` loads `m9l1b-klingon_base` and shows `FollowOmag`. Omag is immortal,
non-solid and scripted: each `omagFollowPath0N` trigger makes him run a path ahead of the player and
then warp to the next waiting spot.

| Step | Trigger | What it does |
|---|---|---|
| Path 1 | `omagFollowPath01` at (2272, 2192, 352) | Omag runs the first path |
| First fights | `hallway_seq02` at (1248, 2672, 320) | Wakes a pistol merc and a shotgun merc. `hallway_seq01`, `03` and `05` are set up at start with staggered activation delays |
| Bridge | `bridgeCollapse` at (1400, 2952, 352) | A barrel of trilithium resin (`bridge_exploder`) blows up, the bridge breaks (`bridge_intact` swapped for `bridge_busted`) and a warehouse section tips over |
| Path 2 | `omagFollowPath02` at (1248, 2736, 320) | |
| Ambush | `hallway_seq04` at (1568, 3456, -32) | Two pistol mercs and a shotgun merc run in |
| Path 3 | `omagFollowPath03` at (496, 3536, 112) | Wakes the `hallway_seq05` group (knife, bat'leth, rifles, rocket) |
| More fights | `hallway_seq06`, `hallway_seq07` | |
| Path 4 | `omagFollowPath04` at (-336, 1920, 64) | Omag runs to his lift |
| Last wave | `hallway_seq08` at (-1232, 1920, 64) | Shotgun, bat'leth and two rocket mercs |
| Omag leaves | `omagExitLift` at (-1984, 1656, 64) | Omag's lift doors close and his lift drops 2000 units |
| Exit lift | Use `buttonLiftPlayerExit` | `liftPlayerExit_MoveDown` closes the lift doors and lowers the lift 2000 units over 10 s, down to the `trigger_changelevel` |

Crates and panels are tricorder-scannable archetypes (`MaintenancePanel`, `KlingonDoorPanel`,
`KlingonLiftPanel`, `TrilithiumResin`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Omag | `char/ferengi_oolpax.tik` (`omag`) | Guide, immortal |
| Hostile mercenaries | `char/human-m9-merc-shotgun-*.tik`, `char/human-m9-merc-pistol-*.tik`, `char/klingon-m9-merc-*.tik`, `char/andorian-m9-merc-*.tik` | 29 placed, named `hallway_seq01_*` to `hallway_seq08_*` |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` `m9l1a-to-m9l1b` (2208, 1504, 272) | |
| Exit | Use the lift button, ride down to the `trigger_changelevel` at (-1744, 1504, -776) | To `m9l2-klingon_base`, spawn spot `m9l1b-to-m9l2` |
| Ladder | `trigger_ladder` at (2288, 3928, 166) | |
| `trigger_exit` | (-1984, 1640, 64) | Marks the end area by the lifts |

No secrets or golden starships in this map.

## ArenaVM status

- Played through (December 2026). The bridge falls into a ramp down to the warehouse floor. The pit is crossed
  westward on two floating crates (`func_fulcrum`, tops level with the floor), each a full running jump away;
  they tip under the player's weight, to 60 degrees at most, so there is no stopping on them. The
  route runs in line with the middle of both: a jump that has to turn in the air falls short of the second. The
  gunman round the corner at (2280, 3768) is shot first, from (1960, 3660). The
  rocket launcher at the far end of the long hallway (`hallway_seq05_rocket1`) needs a rifle: from there the phaser
  does nothing. The last wave's two rocket launchers together do 100
  damage, so the route runs along the south wall for the lift.
- `--arena-visit-check m9l1b-klingon_base` (staged: the player is moved from trigger to trigger;
  not a play-through): `FollowOmag` was shown and all four Omag paths, the bridge collapse and
  the hallway fights ran. The check stopped at 71 s with 21 triggers left and one thread waiting,
  `globalCommon_OnUse` on the exit lift button. The staged check does not press the button, so this
  is the expected stopping point, not a script fault.
- With `blindlyfollowpath` implemented (November 2026), `ARENAVM_VISIT_FIGHT=1` and
  `ARENAVM_TRACE_FACE=omag` show Omag running each path from node to node (path 4 from (21, 2102)
  to past (-1981, 1666)); the check reached the exit to `m9l2-klingon_base` at 32 s.
- `--arena-script-check` with `ARENAVM_TRACE`: 59 characters and props, 30 with state machines.
  Only `setactivationdelay` is reported as not implemented, so the staggered starts of the
  `hallway_seq01`, `03` and `05` groups do not apply.

## Sources

Read from the player's own data: the level script, the map's entity lump, and the objective list.
No dialogue or script bodies are copied here.
