# Mission 7: The colony gates (`m7l1a-attrexian_colony`)

| | |
|---|---|
| Part of | Mission 7 (Attrexian colony), level 1 of 5. See [Mission 7](mission-07.md) |
| Reached from | [`m6-exterior`](m6-exterior.md), at the end of mission 6 |
| Leads to | [`m7l1b-attrexian_colony`](m7l1b-attrexian_colony.md), by a `trigger_changelevel` in the sewer under the street |
| Script | `maps/m7l1a-attrexian_colony.scr`, with `maps/m7/m7l1a_dialog.scr` and the global scripts |
| ArenaVM status | Plays from the landing pad to the next level on the real game loop, by the recorded route `scripts/drives/ef2/m7l1a-attrexian_colony.drive`, 2 of 2 with a player who can die (25 December 2026), by way of the consoles before the city bridge. Not played by hand. |

## What happens

Night, rain and lightning; a colony under attack by exomorphs (aliens). Objectives come from
`m7l1a-attrexian_colony`; **AssistAttrexians** is shown at the start.

1. **Landing** (`cinematicIntro`). Sydney sets the Hazard Team (Munro, Jurot, Chang, Korban) down on a
   landing pad and flies off again (`cinematicIntro_shuttleTakeOff`, `shuttleFly_Departure`).
2. **City gate** (`cityEntrance_Dialog`, **GainAccess**). The gate is clamped shut. Shooting the
   clamp's stress fracture (`cityEntrance_StressFracture_OnDamage`) is part of it; the security
   system needs a panel in the landing-pad tower and the gate panel used together
   (`cityEntrance_OutterDoor_OnUse`). Chewer aliens fly in and destroy the bridge behind the team
   (`bridgeExplode_Blow`).
3. **Man trap** (`openCityManTrap`). Aliens break out of grates; a second door is broken, and
   **RestorePowerToDoor** sends Munro through a vent (`cityManTrap_EntranceGrill_*`,
   `cityManTrap_ExitGrill_*`) while Chang holds the area.
4. **Streets.** Attacks on a bridge and in the streets (`cityBridge_Attack`,
   `cityStreet_LurkerGroup*`, `sequenceBreakingNeon`), meteor strikes (`cometCrash1..3`).
5. **City engineer** (`sequenceCityEngineer`, **LocateAttrexianEngineer**). A service technician
   follows Munro and works the inner door switch with him on a count (`cityEngineer_DoorSwitch_*`).
   His death, or any rescued colonist's, fails the mission with `CivilianKilled`
   (`attrexian_killThread`). Completing it shows **HelpTrappedAttrexians**.
6. **Trapped colonists** (`citySewer_FoundAttrexians`). Two injured Attrexians; Jurot treats one, and
   the other leads the way and unlocks a door (**FollowAttrexianToSewer**, `citySewer_UnlockDoor`).
   A quad alien kills her in a cinematic (`citySewer_QuadCinematic`).
7. **Quad fight** (`citySewer_QuadAlienImpact`). The quad (`char/alien-type3-quad.tik`) crashes into
   the street and fights. Crates it runs into explode (`citySewer_boxGroupDestroy`).
8. **Into the sewer.** When the quad dies, **EnterSewer** is shown, a pipe swings and a structural
   fracture appears (`cityQuadPipe_PipeFracture`, seen with the tricorder's structural-integrity
   mode). Shooting it drops the pipe through the street, opening the way down, and makes the
   `levelExit_triggerExit` triggerable.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Jurot, Chang, Korban | `char/hazardteam_jurot.tik`, `_chang`, `_kourban` | Team, mostly AI-off between set pieces |
| Sydney | `char/hazardteam_sydney.tik` | Shuttle pilot |
| Picard | `char/starfleet_picard.tik` | Intro briefing |
| Attrexians | `char/attrexian-m7-*` (`attrex_power_router1`, `attrex_unlocker1`, `attrex_unlocker2`, security) | Engineer, trapped colonists, guards |

Enemies: lurkers and chewers (`alien-type1a`, `type1b`), a basher (`alien-type1c-basher.tik`), and the
quad (`alien-type3-quad.tik`). Many fly in from `func_spawn` launchers via `global_flyin`.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_changelevel` at (-1299, 1472, 207), map `m7l1b-attrexian_colony` | Below the street; reached once the pipe has opened it. `trigger_exit` `levelExit_triggerExit` at (-1304, 1488, 604) is enabled at the same moment |
| Mission failure | `attrexian_killThread` | A civilian ally dies |
| Secrets | Eight `trigger_secret` volumes | Golden starships `secret_goldenstarship_Idryll` at (216, 4868, -48) and `secret_goldenstarship_akira` at (-1708, 6816, 704), each beside a secret volume; a secret wall (`secretWall1_explode`) with a door puzzle (`puzzle_object` `secretWall1_door1Puzzle` at (-2692, 3832, 496)) |
| Pushers | `trigger_pushany` volumes, e.g. at (-1820, 2752, 484) | |

## ArenaVM status

- `--arena-visit-check m7l1a-attrexian_colony` (a staged check, not a play-through) stopped at 156 s
  with 29 triggers left and 16 threads waiting, most of them `globalCommon_OnUse` and
  `globalCommon_OnDamage` (waiting for something to be used or shot). The check visits the nearest
  trigger each time, so it took the level out of story order; it showed **AssistAttrexians**, marked
  **FollowAttrexianToSewer** done at 51 s, and reached the gate dialog (**GainAccess**) last.
- December 2026, staged on the real game loop (the player placed there, unable to die): the scene where
  the quad kills the guide and its crash into the street both play; shot dead, it shows **EnterSewer**.
  In another run, with its death thread started by hand, shooting the pipe's fracture opened the
  street and the way down led to `m7l1b`. An older version of this note said `killthread` was ignored
  and the exit couldn't be reached.
- At the time of that check `followcombatrange`, `setbloodmodel`, `endpath`, `key`, `openportal`,
  `playerviewangles`, `watch` and `weather` were counted as not implemented (`weather` has been since).
- December 2026: played through on the real game loop by the recorded route, three times out of three with a
  player who can't die (hurt 385 to 510). One who can die fell to the aliens in the street
  before the bridge until the route stopped at the consoles there; since then 2 of 2 reached the sewer. The two-person door switch works when the
  player's half follows the engineer's by about 2.5 s; a shot at the trapped colonists' door before the
  engineer is met lets the aliens in to them, which fails the mission.
- Once the bridge is blown, the way on is a drop from its edge (-1440, 9950, 212) on to the big pipe
  below (top about -152, from y 9740 south). Step off slowly: at a run the head can meet the far half of
  the bridge (y 9776, underside 192), and the player slides off the pipe's end into the pit.
- Not tested by hand.
- December 2026, staged (the attack trigger switched on in a save): the two flying chewers reach the
  bridge and `bridgeExplode_Blow` runs, with its blasts and earthquake. Before, nothing blew it up.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/script/`. No dialogue or script
bodies are copied here.
