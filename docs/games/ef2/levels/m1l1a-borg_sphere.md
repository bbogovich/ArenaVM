# Borg sphere, part 1: Chell (`m1l1a-borg_sphere`)

| | |
|---|---|
| Part of | [Mission 1](mission-01.md), Borg sphere, first map |
| Reached from | [`m0-intro`](m0-intro.md), whose script spawns a `trigger_changelevel` to this map when it ends |
| Leads to | [`m1l1b-borg_sphere`](m1l1b-borg_sphere.md), through a `trigger_changelevel` entity |
| Script | `maps/m1l1a-borg_sphere.scr`, with `maps/m1/m1_forcefields.scr`, `maps/m1/m1_deathCinematic.scr` and the `global_*` scripts (tricorder, loadout, cinematic effects) |
| ArenaVM status | Played to the exit in the real loop with no teleports (`scripts/drives/ef2/m1l1a-borg_sphere.drive`, November 2026): the opening is skipped, the node and coupling 2 are shot, the lift is ridden, Chell is freed, and power coupling 1 is shot from inside its shaft, reached by crawling through the hole the plasma conduit leaves (see below). |

## What happens

1. **Opening cutscene** (`cinematic_intro`). On Voyager's transporter pad Tuvok sends the Hazard
   Team over to a Borg sphere; the transporter operator reports interference. On arrival the team is
   split up: Munro lands with Chang, and Chell reports over the radio that she is trapped behind
   forcefields. Shortly after, walking into `activate_borg_1_3_hibernate` runs `seq_teamstatus`, in
   which Telsia reports that she is scouting the generators. The cutscene is staged with script cameras
   rather than a `.cin` file; its fixed waits alone add up to about 72 seconds, plus dialogue.
   When it ends (`cinematic_intro_skipthread`) the player gets the I-Mod and the **FindChell**
   objective (objectives file `m1l1-borg_sphere`).
2. **Upper level.** Drones stand in alcoves or work at nodes and, per Tuvok's briefing, appear to
   ignore the team until provoked (`settendency` hibernate/work/patrol). Destroying distribution
   node 2 (`dis_node2_trigger`) runs `borgGroup1Dead`, which turns the lift arrow green and makes the
   lift's use trigger (`liftUse_Trigger`) usable. The lift's call volume (`liftCall_Trigger`) also
   requires Chang to be standing in it. Using it plays a short lift cutscene and takes the pair down.
3. **Boss glimpse.** A cone trigger (`trigger_bossPreview1`) shows the Borg boss (`borgBoss1`)
   walking along a path and watching the player, then removes it.
4. **Find Chell.** Seeing Chell (`trigger_seqFindChell`) sends her to the forcefield. She is held
   behind a yellow forcefield and a green one, with two dormant drones beside her (`borg_chell_1`,
   `borg_chell_2`) that wake if the nearby plasma conduit (`plasma1`) is shot.
   - Yellow forcefield: a `puzzle_object` (`forceFieldPanel_1`) used with the tricorder for
     5 seconds runs `yellowForcefieldDown`, which drops the field and completes FindChell. Chell joins
     the roster.
   - Green forcefield: shooting power coupling 1 removes `forcefield_green3`. A second coupling
     (`powerCoupling2`) removes `forcefield_green1` and wakes drone group 1.
5. Once the green field is down, the trigger `seq_chell_letsgo_trigger` becomes active; walking into
   it shows the **FindTelsia** objective. The way on leads to the exit.

Destroying distribution node 1 sets off `dis_node1_event`; Chell comments that the drones nearby
have shut down, so the nodes appear to power the local drones.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Chang | `char/hazardteam_chang-voyager.tik` | With Munro from the start; script makes him immortal |
| Chell | `char/hazardteam_chell-voyager.tik` | Trapped; joins after the yellow field is dropped |
| Telsia | `char/hazardteam_telsia-voyager.tik` | Seen in the intro only; met in `m1l1c` |
| Tuvok, transporter tech | `char/starfleet_tuvok-voyager.tik`, `char/starfleet_crew-female-voyager.tik` | Intro cutscene |
| Munro | `char/hazardteam_munro-voyager.tik` | Intro and lift cutscene stand-ins; the player model is set to `models/char/munro_voyager.tik` |
| Borg boss | `char/borg_boss.tik` (`borgBoss1`, 1000 hp) | Walk-past preview only |

## Enemies

17 Borg drones (`char/borg_drone-*.tik`) in named groups (`borg_1_*`, `borg_2_*`, `borg_chell_*`,
`beamInBorg1`/`2`, which `beamInTrigger1` beams in). Most start passive and turn aggressive on
script events: a conduit or coupling being shot, or a group trigger.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_changelevel` at (2656, -464, 160), map `m1l1b-borg_sphere` | No targetname, so the script never gates it; a `trigger_exit` at (2640, -816, 160) marks the area. `m1l1b` starts at the same x, y |
| Lift | `liftUse_Trigger` / `liftCall_Trigger` | Needs `borgGroup1Dead` (distribution node 2 destroyed, or the group around `borg_1_1_hibernate` killed) and Chang in the call volume |
| Tricorder panel | `forceFieldPanel_1` at (1295, -2260, 124) | 5-second tricorder use; ArenaVM solves held puzzles after their set time |
| Collectible | `secret_goldenstarship_akira` at (2148, -1376, 148) | Golden starship |
| Death | `m1_playerDeathCinematic` | On the player's death a camera (`m1_deathcam`) plays, then the mission fails with `MunroAssim`. The map holds an assimilated Munro model (`munro_assimilate`); the death camera appears to show it |

Loadout from a new game (`globalLoadout_m1l1a_borg_sphere`): tricorder, phaser, compression rifle,
I-Mod, and the structural-integrity view mode. Health 100, armour 50.

## ArenaVM status

- November 2026, real game loop driven by `ARENAVM_DRIVE=@scripts/drives/ef2/m1l1a-borg_sphere.drive`
  (no teleports): Esc (the drive's `skip`) skips the opening through its `skipthread`, FindChell
  shows at 8 s; the phaser destroys distribution node 2 from the hall (which runs
  `borgGroup1Dead`) and power coupling 2 from (351, -1180), which drops `forcefield_green1`
  across the hall. A moveclip brush stands in front of the coupling, and ArenaVM's shots stopped
  on player clips until then (fixed: shots now pass clips that aren't solid). The lift's use
  trigger plays the lift scene and takes the player down; the tricorder held on the panel from
  (1265, -2180) drops the yellow field and completes FindChell at 52 s; the player walks past
  Chell's cell to `seq_chell_letsgo_trigger`.
- Power coupling 1 (`powercoupling1_trigger` at (1414, -1477, 173)), which removes
  `forcefield_green3`, sits in a shaft that no standing place outside has a line of sight to (checked
  with `--arena-sight-check`). The way in is the player's: shooting the plasma conduit by Chell's
  cell (`plasma1_trigger`) removes `plasma1_destroy3` and leaves a crouch-high hole into a tunnel;
  it leads east and north to a tube room (the junction with the structural-integrity crack and the
  golden starship), whose floor runs west, crouch-high under the corridor, past the grate and along a
  crawlway into the bottom of the shaft. The coupling is shot from (1490, -1500, 0). ArenaVM blocked
  the hole: the effect emitters there (`SFX_sparks_*`, shown again when the conduit blows) were solid
  boxes round their mesh, though their definitions make them `ghost` (fixed: a model whose definition
  is `ghost` or `notsolid` is not a solid prop). The drive then crawls back, walks through where the
  green field stood and on to the `trigger_changelevel`, and `m1l1b-borg_sphere` loads.
  The drive is run without `ARENAVM_AIM`, which would turn its aimed shots to the nearest drone.
  Its step after the hall passes the lift corridor's west wall at x 940: at x 900 it grazed the
  wall's corner and the player could stand there 30 s (November 2026).

- November 2026: the forcefield panel is a placed `puzzle_object` whose solved thread is a map
  key; ArenaVM read puzzle threads only from script commands, so nothing ran
  `yellowForcefieldDown` and FindChell never completed. Fixed. In the real loop, standing at
  (1295, -2180) and holding the tricorder's fire on the panel completes FindChell after its 5 s.
- November 2026, `ARENAVM_VISIT_FIGHT=1 --arena-visit-check m1l1a-borg_sphere` (staged: it
  teleports to triggers and kills enemies and targets directly): the opening scene runs to 125 s
  (the check now waits through a running scene), `FindChell` and `FindTelsia` are shown, the
  couplings, conduits and nodes are shot, and the check walks into the exit to
  `m1l1b-borg_sphere` at 138 s. The player start's own thread (`initializeObjectives`) now runs on
  arrival. `FindChell` is not marked done in this staged run because the check doesn't hold the
  tricorder to the yellow forcefield panel. The notes below are from before.
- `--arena-visit-check m1l1a-borg_sphere` (a staged check, not a play-through) stopped at 48 s with
  15 triggers left. It reached four triggers (`activate_borg_1_3_hibernate`, `bossPreview1`,
  `activate_borg_2` and one unnamed) while the intro thread `cinematic_intro` was still running; no
  objective was shown. The intro is longer than the check's patience, so the rest of the level was
  not exercised.
- `ARENAVM_TRACE` script check (90 s): Chang and the intro stand-ins stay in their cutscene clips
  for the whole run, consistent with the intro not having finished by 90 s. Some hibernating drones
  show state `CORE/CORE_FAILED` in their state machines.
- Not hand tested.

## Sources

Read from the player's own data: the map's entities (read from the BSP; the scratchpad `.ent`
extract was missing about a fifth of them), the level script and its includes, and the dialogue
text under `loc/Eng/dialog/`. No dialogue or script bodies are copied here.
