# Mission 7: The factory (`m7l2b-attrexian_colony`)

| | |
|---|---|
| Part of | Mission 7 (Attrexian colony), level 4 of 5. See [Mission 7](mission-07.md) |
| Reached from | [`m7l2a-attrexian_colony`](m7l2a-attrexian_colony.md), through the factory entrance |
| Leads to | [`m7l2c-attrexian_colony`](m7l2c-attrexian_colony.md), from the factory's upper level |
| Script | `maps/m7l2b-attrexian_colony.scr`, with `global_weld`, `global_tricorderRoute`, `global_flyin` and `global_archetype` |
| ArenaVM status | Plays from start to finish on the real game loop, by the recorded route `scripts/drives/ef2/m7l2b-attrexian_colony.drive`, with a player who can die (4 of 4 plays, 26 December 2026). Not played by hand. |

## What happens

An abandoned factory, climbed floor by floor. Objectives (from `m7l2-attrexian_colony`): entering
completes **EnterFactory** and shows **ExploreFactory**; **FindElderlyIdryll** stays open.

1. **First floor.** Aliens mill about in the distance and then attack
   (`factoryLevel1AlienSpawnWave1`). A flame-jet corridor (`factoryLevel1FlamePuzzle1`, three
   `trigger_hurt` flames) has to be timed; `trigger_push` volumes along it appear to be conveyors.
2. **Lift power.** **RestoreLiftPower** is a tricorder route puzzle on `factoryElevatorTricorderButton1`
   at (960, -5936, 264); the layout depends on skill. Solving it powers the lift, turns the flames off,
   starts the machinery and autosaves. It also arms the trigger that breaks the floor open.
3. **Basement.** The floor gives way (`factoryLevel1brokenfloor1_explode`) and the basement door locks
   behind the player. Aliens charge one at a time under a giant piston that the player can drop from a
   button (`insidefactoryPower_giantPistonofDoom1_*`); each death brings the next, five in all. A
   later attack in the dark is meant for night vision (`factoryBasementAttack1`).
4. **Second floor.** A gauntlet of giant pistons (`factoryLevel2giantpistonofdoomPuzzle1`), a moving
   arm, and four alien waves, the last with an exploding catwalk. In the lift, a floor panel can be
   shot out (`factory_elevator_floorpanel_*`), and a switch in the shaft opens the second-floor lift
   door (`factory_elevator_floor2_shaftswitch_onuse`).
5. **Third floor.** An ambush in a hallway where a blast puts the lights out
   (`factoryLevel3Hallway1_*`). A dying Attrexian engineer is found (`cinematicWoundedEngineer`, armature
   cinematic `m7l2b_dyingattrex`).
6. **Gas chamber** (`gasChamber_start`). The doors lock and gas fills the room
   (`gasChamber_hurttrigger`). An Attrexian is seen choking behind a window. Three leaking panels must
   be welded shut by firing at them (`globalWeld_SetupWeldUnit`; the weld pieces need phaser or
   vaporize damage). With all three sealed (`sequenceGasChamber1GasMonitor`), the gas clears and the
   doors unlock.
7. **Exit.** A switch (`end_door_switch`) opens a door (`end_door`) for eight seconds; it appears to
   be the last one. Beyond it, the `trigger_changelevel` `t449` at
   (880, -6768, 1904) changes level to `m7l2c-attrexian_colony`.

The engineer's death is set to fail the mission with `CivilianKilled` (`attrexian_killThread`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Wounded engineer | `char/attrexian-m7-cin-worker-m.tik` | Cinematic; left dead afterwards |
| Gas chamber colonist | `char/attrexian-m7-noweapon-colonist-f.tik` (`gasChamberAttrexian`, `gasChamberAttrexianDead`) | Dies in the gas |
| Munro | `char/hazardteam_munro.tik` (`cinematicMunro`) | Cinematic stand-in |

Enemies: chewers, lurkers and two cruiser turrets; most aliens arrive from `func_spawn` spawners and
fly-in launchers.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_changelevel` `t449` at (880, -6768, 1904), map `m7l2c-attrexian_colony` | A `trigger_exit` at (960, -6560, 1632) marks the area |
| Gate | Gas chamber doors `gasChamber_door1..3` | Unlock when all three weld units report finished |
| Secrets | Four `trigger_secret` volumes | Golden starships `secret_goldenstarship_nebula` at (-120, -5188, 1488) and `secret_goldenstarship_intrepid` at (1208, -5188, 1680) |

## ArenaVM status

- `--arena-visit-check m7l2b-attrexian_colony` (a staged check, not a play-through) completed
  **EnterFactory**, showed **ExploreFactory**, walked through the floors, the wounded-engineer
  cinematic (about 40 s) and the gas chamber triggers, and reached the exit at 80 s.
- The tricorder route puzzle is one of the minigames ArenaVM replaces with holding F.
- Played through by the recorded route on 25 December 2026, 3 of 3, with auto-aim and a player who can't
  die (hurt 824 to 1073): the flame corridor, the lift power, the basement, the lift shaft, the pistons
  and catwalk, the third-floor ambush, the gas chamber and the exit. The phaser welds the three leaks and
  the doors unlock.
- The second-floor pistons are crossed over the plates they come down on, while they are up, with three
  running jumps; the gaps between are over a deadly pit. Big pipes close the way beside them for a body of
  the original's width (the route used a ledge there while ArenaVM's player was narrower).
  Each piston rises for 3 s, holds for 2 and slams down; the seven moves come round every 21 s, and only one
  of the first piston's three rises is followed by the second and third in turn. The route waits for that one,
  and starts each jump by the height of the piston ahead: 4 of 4 from a save, unhurt.
- The route leaves the basher that comes out of the lift shaft on the third floor alive.
- Not tested by hand.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/script/`. No dialogue or script
bodies are copied here.
