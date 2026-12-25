# Borg sphere, part 3: Telsia (`m1l1c-borg_sphere`)

| | |
|---|---|
| Part of | [Mission 1](mission-01.md), Borg sphere, third map |
| Reached from | [`m1l1b-borg_sphere`](m1l1b-borg_sphere.md), through its `trigger_changelevel` |
| Leads to | [`m1l2a-borg_sphere`](m1l2a-borg_sphere.md); the script spawns and fires a `trigger_changelevel` at the end of `cinematic_ending` |
| Script | `maps/m1l1c-borg_sphere.scr`, with `maps/m1/m1_forcefields.scr`, `maps/m1/m1_deathCinematic.scr` and the `global_*` scripts |
| ArenaVM status | Played through in the real loop to `m1l2a` (`scripts/drives/ef2/m1l1c-borg_sphere.drive`, November 2026). |

## What happens

Munro and Chell continue without Chang, who was beamed out in `m1l1b`. The I-Mod stays broken
(`$world.addbroken( "i-mod" )` in `main`). The player starts with the **FindTelsia** objective.

1. **Start lift.** The first lift (`StartLiftCallVolume`) only moves with Chell standing in it.
2. **Approach.** A trigger before Telsia's room (`seq_telsia_warning`) sets up the drones around it.
   Distribution nodes and power couplings along the way are paired: destroying distribution node 2
   or power coupling 3 drops `forcefield_green9`, and node 3 or coupling 4 drops `forcefield_green10`.
   Coupling 2 drops `forcefield_green8`.
3. **Telsia found** (`seq_telsiaFound`). Forcefields close behind the player (`forcefield_green6`,
   `_7`). Telsia is working at a Borg information terminal; it rejects her, retracts, and three
   drones (`borg_2_7` to `_9`, in turret mode) attack her. FindTelsia completes and **SaveTelsia**
   starts.
4. **Save Telsia** (`seq_telsiaunderattack`). Telsia gets a boss health bar at 450. Borg
   reinforcements beam in, and Telsia and then Chell call for the distribution node to be found
   when her health drops to 100. Destroying distribution node 1 (`dis_node1_trigger`, at
   (2730, -1164, -77)) before her health runs out counts as the rescue: the bar is removed, she is
   made immortal and `game.mission1_telsia_survived` is set to 1. Destroying power coupling 1 also
   destroys node 1 if it is still intact. If her health runs out first she is beamed away and the
   mission fails with `TelsiaKilled`.
5. **Regroup.** Destroying power coupling 1 removes `forcefield_green6` and, if Telsia was saved,
   enables `seq_telsia_afterattack_rescued_trigger`, which plays a script-camera scene of the three
   reuniting (`cinematicTelsiaSaved`). SaveTelsia completes, Telsia follows the player, and the
   **MainLift** objective is shown.
6. **End lift.** The end-of-hallway lift's call volume needs Chell and Telsia aboard
   (`requiredentity`: the entity names Chell and the script adds Telsia). Near the main lift,
   `seq_ending_events` completes MainLift. `cinematic_ending` shows the three riding the main lift up
   750 units, then changes level to `m1l2a-borg_sphere`.

Because failing to save Telsia ends the mission, every completed run sets
`game.mission1_telsia_survived` to 1 here. `m1l2a`, `m1l2b` and `m1l2c` each have a check that
would remove Telsia if it were 0, but in all three the check is inside a block comment, so the
variable has no effect.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chell | `char/hazardteam_chell-voyager.tik` | Teammate from the start; needed for the start lift |
| Telsia | `char/hazardteam_telsia-voyager.tik` | Under attack at the terminal; follows once saved |
| Tuvok | `char/starfleet_tuvok-voyager.tik` | Radio voice |
| Chang | `char/hazardteam_chang-voyager.tik` | Placed hidden with AI off; not used |
| Munro, Telsia and Chell stand-ins | `cinematic_munro`, `cinematic_telsia`, `cinematic_chell` | Ending lift scene |

## Enemies

34 Borg drones (`char/borg_drone-*.tik`), mostly hibernating in alcoves and woken by triggers
(`activate_borg_*`, `seq_telsia_wakeup1` to `3`, `seq_underattack4` and `5`), plus reinforcements
that beam in from spawners (`seq_telsia_underattack_spawner1` to `3`) during the attack on Telsia.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `cinematic_ending`, from a `trigger_once` at (3612, -3424, 128) | Spawns `trigger_endlevel` (`trigger_changelevel`, map `m1l2a-borg_sphere`) and fires it. A `trigger_exit` at (3830, -3424, 128) marks the end |
| Start | `info_player_start` at (6192, -2656, 80) | Near `m1l1b`'s exit. It names a thread `initializeObjectives` that this script does not define; the script calls `setupObjectives` itself |
| Lifts | `StartLiftCallVolume` (needs Chell), `EndHallwayLiftCallVolume` (needs Chell and Telsia) | |
| Fail states | `TelsiaKilled`, `MunroAssim` | |
| Secrets | None found | No `trigger_secret` or golden starship in the entities |

## ArenaVM status

- November 2026, real game loop (`scripts/drives/ef2/m1l1c-borg_sphere.drive`, no teleports, no god
  mode): the start lift takes the player down, the corridors lead to `seq_telsiaFound` (FindTelsia
  done, SaveTelsia shown at 40 s) and `forcefield_green6`/`_7` close. Distribution node 1 can only
  be shot from the west side of Telsia's room, reached round by the west corridor (x 2125); hitting
  it saves Telsia. The plasma conduit `plasma6` opens a crouch way north to power coupling 1 at the
  end of its tubes, which drops green6; walking back to `seq_telsia_afterattack_rescued_trigger`
  plays the reunion scene, SaveTelsia completes and MainLift shows (114 s). Power coupling 2 (by
  Telsia's terminal) drops `forcefield_green8`, which shuts the corridor to the end-of-hallway lift,
  and the lift takes the player up (163 s).
- Past the end-of-hallway lift (November 2026, same drive): the lift's call volume waits for
  Chell and Telsia, who take about 20 s to gather on its helper nodes. Green9 is not the way
  back but the way on: the top of the lift leads west and south into the room where power
  coupling 3 and distribution node 2 sit on the west wall, both south of green9 (coupling 3
  is hit from (1125, -3948)). With green9 down the corridor runs north to the upper deck over the
  corridors already walked; distribution node 3 and power coupling 4 are shot from the upper
  floor of the room south of Telsia's ((3623, -2281) and (3296, -2363)), green10 drops, and the
  way east past it leads round to the bridge to the main lift. `seq_ending_events` completes
  MainLift (231 s) and `cinematic_ending` changes level to `m1l2a`. No engine fault blocked the
  route; Package 8 had taken green9 for a gate behind the player.
- At the top of the end lift Chell and Telsia stand on its helper nodes, in the player's way out
  west. They now step aside when the player is close in front of them (`IN_THE_WAY`,
  `MoveFromConeOfFire`, November 2026); the drive also leaves by the lift's north edge.
- Call volumes wait for their `requiredentity` (fixed November 2026): the start lift goes down
  with Chell standing on it and carries her, and the end-of-hallway lift waits for Chell and
  Telsia (the script adds both names), who walk to its helper nodes when the player stands in it.

- `--arena-visit-check m1l1c-borg_sphere` (staged, not a play-through): showed FindTelsia at 2.8 s
  and ended the level to `m1l2a-borg_sphere` at 24.6 s after visiting 16 triggers. It did **not**
  visit `seq_telsiaFound`, `dis_node1_trigger`, power coupling 1 or the regroup trigger: the
  `cinematic_ending` trigger has no name, so nothing in the script gates it, and the check moves the
  player there directly. In play the lifts and forcefields appear to be what holds the player back,
  so this result says nothing about the Telsia sequence.
- `ARENAVM_TRACE` script check: Chell idles at a node by the start for the whole 90 s.
- The Telsia rescue depends on the drones damaging her. ArenaVM's AI is a first pass (fixed
  accuracy, instant shots), so how long she lasts is not representative.
- Not hand tested.

## Sources

Read from the player's own data: the map's entities (read from the BSP; the scratchpad `.ent`
extract was missing about 30% of them, including the whole hazard team), the level script and its
includes, and the dialogue text under `loc/Eng/dialog/`. No dialogue or script bodies are copied
here.
