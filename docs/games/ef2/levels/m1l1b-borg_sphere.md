# Borg sphere, part 2: Chang (`m1l1b-borg_sphere`)

| | |
|---|---|
| Part of | [Mission 1](mission-01.md), Borg sphere, second map |
| Reached from | [`m1l1a-borg_sphere`](m1l1a-borg_sphere.md), through its `trigger_changelevel` |
| Leads to | [`m1l1c-borg_sphere`](m1l1c-borg_sphere.md), through a `trigger_changelevel` entity |
| Script | `maps/m1l1b-borg_sphere.scr`, with `maps/m1/m1_forcefields.scr`, `maps/m1/m1_deathCinematic.scr` and the `global_*` scripts |
| ArenaVM status | Played to the exit in the real loop with no teleports (`scripts/drives/m1l1b-borg_sphere.drive`, November 2026): RescueChang done, `m1l1c` loads at 215 s. |

## What happens

1. **Chang is taken.** The level opens on a `.cin` cinematic (`cins/m1l1b_chang.cin`, about 41 seconds in
   ArenaVM) in which a Borg arm seizes Chang. When it ends (`cinematicArm_AbductChang_ArmEnd`) Munro
   and Chell are placed together, the script marks the I-Mod as broken for the rest of the level
   (`$world.addbroken( "i-mod" )`) and Chell remarks on it, and the first drone group turns
   aggressive.
2. **Locate Chang.** When the first drone group dies (`groupdeaththread` on `borg_1_1_hibernate`) or
   distribution node 1 is destroyed, a radio exchange with Tuvok and Telsia runs
   (`postAbductChang_dialog`) and the **RescueChang** objective is shown.
3. **Elevator down.** Walking into `seq_chang_elevator_start` sends Chell to a console
   (`seq_chang_elevator_chell1`). The big elevator (`elevator_seq_chang`) descends 2560 units only
   after the player is on it and Chell has reached that console.
4. **Find Chang.** At the bottom, `cinematic_chang_find_trigger` plays a short script-camera scene:
   Chang is in an assimilation alcove (`chang_assimilate`) and urges Munro to leave him. Afterwards a
   boss health bar shows Chang's state: `changLifeCounter` takes 5 from his 200 health every
   2 seconds, about 80 seconds in all. If it runs out the mission fails with `ChangKilled`.
5. **Rescue.** Walking into `stop_changLifeCounter` stops the countdown and Chang is beamed out.
   Destroying a power coupling removes the green forcefield `forcefield_green2` and makes
   `trigger_seq_chang_rescued` usable, which completes RescueChang and wakes a guard drone
   (`borg1_changroom`).
6. **Forcefield.** Once two drone groups (`borg_4_*`) are dead while fewer than two couplings are
   destroyed, Chell asks for the forcefield to come down (**TakeDownForcefield**). Destroying both
   power couplings removes `forcefield_green1`, completes the objective if Chell had given it, and makes the elevator call
   volume (`elevator_seq_munro_callvolume`) usable.
7. **Back up.** The elevator rises with Chell, Tuvok confirms Chang is safe, Munro sets the next
   goal of finding Telsia, and the exit trigger (`m1l1b_exittrigger`) is enabled.

`M1l1b_find`, a second cinematic, is created by the script but never started.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chell | `char/hazardteam_chell-voyager.tik` | Teammate for the whole level; works the elevator console |
| Chang | `char/hazardteam_chang-voyager.tik`, then `char/hazardteam_chang-assimilate.tik` (`chang_assimilate`) | Taken in the opening cinematic; rescued in the alcove |
| Tuvok, Telsia | `char/starfleet_tuvok-voyager.tik`, `char/hazardteam_telsia-voyager.tik` | Radio voices |
| Munro | `char/hazardteam_munro-voyager.tik`; `munro_assimilate` | Cutscene stand-in; the assimilated model appears to serve the death camera |

## Enemies

21 Borg drones (`char/borg_drone-*.tik`) in groups `borg_1_*` to `borg_12_*`, woken by triggers along
the route. Two triggers in the elevator shaft (`deactivate_borg3_trigger`,
`reactivate_borg3_trigger`) switch one group off on the way down and back on for the ride up.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_changelevel` at (6136, -2672, 52), map `m1l1c-borg_sphere` | Not gated by name. `m1l1b_exittrigger` (a `trigger_exit` at (6312, -2516, 200)) is made triggerable when Chang is beamed out |
| Start | `info_player_start` at (2656, -464, 80) | Same x, y as `m1l1a`'s exit |
| Tricorder panels | `forceFieldPanel_1` (5 s), `forceFieldPanel_2` (7 s, at (6967, -3784, -2437)) | Drop the yellow forcefields `forcefield_modulate_3` and `_4`. The tricorder minigame calls are commented out in the script |
| Secret | `trigger_secret` `m1l1b_secret01` at (6544, -2450, -2408) | Behind a cracked wall (`secret_wall1`, 20 hp) that shows in the structural-integrity view mode; shooting it runs `secretWallExplode` |
| Collectibles | `secret_goldenstarship_rom-warbird`, `secret_goldenstarship_sovereign` | Golden starships, near the secret |
| Fail states | `ChangKilled`, `MunroAssim` | Chang's countdown; the player's death (`m1_playerDeathCinematic`) |

Loadout from a new game: nothing new beyond the structural-integrity view mode
(`globalLoadout_m1l1b_borg_sphere` gives `WEAPON_NONE`); the player appears to keep what was carried
from `m1l1a`.

## ArenaVM status

- November 2026, real game loop (`scripts/drives/m1l1b-borg_sphere.drive`, no teleports, no god
  mode): after the opening the player is shut between the two `forcefield_green3` fields.
  Shooting the plasma conduit on the east wall (`plasmaConduit1`) opens a crouch-high way behind its
  pipes to the room with distribution node 1 and `powerCoupling3`, which drops both fields. The
  yellow field falls to the tricorder on `forceFieldPanel_1`; the elevator descends once Chell
  reaches its console. Below, the drive crosses the electrified pit on a pipe, drops the second
  yellow field with the tricorder, shoots power coupling 1 (green field into Chang's room down),
  walks into Chang's room (RescueChang done at 143 s), shoots the plasma conduit by the lift and
  crawls its tubes to power coupling 2 (the green field up top down), rides the lift back up and
  walks into the `trigger_changelevel`; `m1l1c-borg_sphere` loads at 215 s.
- Engine faults fixed on the way: Chell's console trigger (`seq_chang_elevator_chell_console`,
  spawnflags 12) answers only to characters, and ArenaVM's triggers answered only to the player
  (now spawnflag 8 lets characters set a touch trigger off, 1 keeps the player out); and the
  damage triggers on the plasma conduits have no health, only `destructible` or a script's
  `triggerondamage`, which ArenaVM didn't read, so shots did nothing (now any hit sets them off).

- `--arena-visit-check m1l1b-borg_sphere` (staged, not a play-through): the opening cinematic runs
  first, then the check visits the triggers from 43 s. RescueChang is shown at 69 s and
  TakeDownForcefield is completed at 77 s. It stopped at 123 s with 2 triggers left and 8 threads
  waiting. RescueChang was never completed, so `trigger_seq_chang_rescued` appears to be one of the
  two; the exit is the other likely one, as the level did not end.
- The waiting threads that matter are `seq_chang_elevator_start_walkchell`, still waiting on Chell to
  reach the console node, and `seq_chang_elevator_playerentered`, polling for her. In the
  `ARENAVM_TRACE` run Chell stays in a follow state and moves only about 200 units in 35 seconds, far
  from the console at (6764, -1824). In play this would leave the elevator at the top.
- The other waiting threads (`globalcommon_ondamage`, `secretwallwait`, `move_turbine`,
  `move_scanner`, `lift2_wait`) wait by design for damage or loop scenery.
- Not hand tested.

## Sources

Read from the player's own data: the map's entities (read from the BSP; the scratchpad `.ent`
extract was missing about a quarter of them), the level script and its includes, and the dialogue
text under `loc/Eng/dialog/`. No dialogue or script bodies are copied here.
