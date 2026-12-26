# Mission 7: The colony sewers (`m7l1b-attrexian_colony`)

| | |
|---|---|
| Part of | Mission 7 (Attrexian colony), level 2 of 5. See [Mission 7](mission-07.md) |
| Reached from | [`m7l1a-attrexian_colony`](m7l1a-attrexian_colony.md), through the street into the sewer |
| Leads to | [`m7l2a-attrexian_colony`](m7l2a-attrexian_colony.md), by the use trigger at the top of the exit shaft |
| Script | `maps/m7l1b-attrexian_colony.scr`, with `global_tricorderRoute`, `global_archetype` and `maps/m7/m7l1b_dialog.scr` |
| ArenaVM status | Played through from its start by a recorded route, with a player who can die (3 of 6 plays, 26 December 2026). |

## What happens

Munro goes through the sewers apart from the team, who are only seen at a distance until the reunion. Objectives (from `m7l1b-attrexian_colony`):
**RescueTrappedAttrexians** and **ReuniteWithTeam** at the start.

Roughly west to east, as the layout and triggers suggest:

1. **Start and generator room.** An intro scene (`sewerIntro`). The generator room door's button
   breaks when used (`sewerGeneratorDoor1_buttonBreak1`); **RestorePower** is solved at
   `sewerGeneratorButton1` (a `puzzle_object`, tricorder route puzzle), which also speeds up the
   big fans and can shred an alien in front of one (`sewerBigFan1_alien1Explode`). Rocks then fall
   behind the player (`sewerCollapse1`).
2. **Team sighting 1** (`sewerTeamSighting1`, near the generator room). Jurot, Korban and Chang are
   seen behind bars, fight an alien that drops in, then run off and are hidden.
3. **Trapped Attrexians** (`sewer_attrexians_behind`, `sewer_attrexians_door_explode`,
   `sewer_attrexians_door_down_dialog`). Lifesigns behind bars; a door is blown open and an armature
   cinematic (`m7l1b_rescue`) plays. **RescueTrappedAttrexians** completes; **FindElderlyIdryll** and
   **FindExitToSurface** are shown. The four colonists (`attrexian_lost1..4`) must survive; a death
   fails the mission with `CivilianKilled`.
4. **Team sighting 2** (`sewerTeamSighting2`, catwalks near the basher pit).
5. **Basher pit.** A bridge collapses into a pit with a basher alien (`pitBasherCollapse`); a ladder
   is lowered with `pitBasher_ladderButton1`.
6. **Team sighting 3 and reunion** (`sewerTeamSighting3`, then `sewerTeamSighting3_AiOn` at
   (5320, -768, 288)). The team joins Munro and follows him; **ReuniteWithTeam** completes, the game
   autosaves, and the gate button `afterBasherGateDoor1` at (5588, -120, 208) becomes usable. It opens
   the gate `t348` (`func_door` at (5632, -64, 194)).
7. **Exit.** A collapse closes the way back (`sewerCollapseExit`, **FindExitToSurface** done), a ladder
   is lowered (`sewerCollapseExit_ladderButton1`), and the `trigger_use` at (4216, 572, 944), thread
   `levelExit`, changes level to `m7l2a-attrexian_colony`.

## The team's appearances in the sewer

Four functions, `sewerTeamSighting1_alien1Killthread`, `sewerTeamSighting2`, `sewerTeamSighting3` and
`sewerTeamSighting3_AiOn`, share a typo in the game's script: the call that turns off Korban's AI (his
targetname here is `klingon`) reads `ai_off);`. ArenaVM leaves that one statement out and runs the rest
(assumed: how Ritual's own compiler got past it is not known).

| Function | Trigger | What it does |
|---|---|---|
| `sewerTeamSighting1_alien1Killthread` | Death thread of the alien in sighting 1 | The team runs off after the fight |
| `sewerTeamSighting2` | `trigger_once` at (5536, 832, 36) | The team runs past on the catwalks |
| `sewerTeamSighting3` | `trigger_once` at (5824, -272, 224) | The team appears after the basher pit |
| `sewerTeamSighting3_AiOn` | `trigger_once` at (5320, -768, 288) | The team rejoins: completes **ReuniteWithTeam**, autosaves, and makes the panel `afterBasherGateDoor1` usable, which opens gate `t348` |

The gate's `spawnflags` are 128 (opened by something else), so neither walking up to it nor using it
opens it: only the panel does.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Jurot, Korban, Chang | `char/hazardteam_jurot.tik`, `_kourban` (targetname `klingon`), `_chang` | Seen three times, then rejoin |
| Munro | `char/hazardteam_munro.tik` (`fake_munro`) | Cinematic stand-in |
| Attrexian colonists | `char/attrexian-m7-noweapon-colonist-*.tik` (`attrexian_lost1..4`) | Rescued; must survive |

Enemies: cruiser turrets (`char/alien-type2b-cruiser-turret.tik`, eight placed), the pit basher
(`char/alien-type1c-basher.tik`), lurkers spawned from `func_spawn` spawners, and the secret crate
monster.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_use` at (4216, 572, 944), thread `levelExit` | Spawns a `trigger_changelevel` to `m7l2a-attrexian_colony`. A `trigger_exit` at (4004, 616, 976) marks the area |
| Gate | `afterBasherGateDoor1` / `t348`, at (5632, -64, 194) | See above |
| Mission failure | `attrexian_killThread` | A colonist dies (set with script `killthread`) |
| Secrets | Five `trigger_secret` volumes | Golden starships `secret_goldenstarship_excelsior` at (3888, -972, 132) and `secret_goldenstarship_ecentaur` at (4768, 1020, 0) |
| Crate monster | Five `trigger_useonce` crates, thread `crateMonsterAccessCheck` | Using all of them prints a countdown and opens `secretCrateMonsterEntrance1`; behind it is a boss built from crates (`char/secret-cratemonster.tik`, 2600 health) |

## ArenaVM status

Staged runs in the real loop on 23 December 2026 (jumping to each place, player unharmed):

- The team runs past at sighting 2, rejoins at sighting 3, **ReuniteWithTeam** completes, and the panel
  then opens the gate. Before the team is back the panel does nothing and the gate holds. Until that
  day the gate stopped nobody: its bars are curved surfaces, which moving things didn't have solid.
- The rescue scene plays to its end and completes **RescueTrappedAttrexians**.
- The exit leads to `m7l2a`.

Played from its start to the exit by `scripts/drives/ef2/m7l1b-attrexian_colony.drive` on 25 December 2026,
4 of 4, with auto-aim and a player who can't die (hurt 1100 to 1500); one who can die, and stops to fight
and steps out of the way of shots, came through 3 of 6 on 26 December. The hall
by the sewer, with a ledge along it and four aliens in it, takes 50 to 100 health, and one player fell off the ledge.

- The trapped colonists' door opens when the crate beside it (`sewer_attrexians_crate`) is shot. Its blast
  takes up to 29 health from 130 units away: shoot it from (3736, 130) or further. The
  scene that follows holds the player still for about 45 seconds.
- The basher in the pit has to be killed before the ladder: left alive, it knocks a climbing player
  off. The Attrexian rifle does it (34 hits).

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/script/`. No dialogue or script
bodies are copied here.
