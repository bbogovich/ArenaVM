# Mission 7: The colony sewers (`m7l1b-attrexian_colony`)

| | |
|---|---|
| Part of | Mission 7 (Attrexian colony), level 2 of 5. See [Mission 7](mission-07.md) |
| Reached from | [`m7l1a-attrexian_colony`](m7l1a-attrexian_colony.md), through the street into the sewer |
| Leads to | [`m7l2a-attrexian_colony`](m7l2a-attrexian_colony.md), by the use trigger at the top of the exit shaft |
| Script | `maps/m7l1b-attrexian_colony.scr`, with `global_tricorderRoute`, `global_archetype` and `maps/m7/m7l1b_dialog.scr` |
| ArenaVM status | Not playable to the end. Four functions of the script do not compile, and they include the one that opens the gate after the basher pit. |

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

## The four functions that do not compile

`--arena-script-check` reports `sewerTeamSighting1_alien1Killthread`, `sewerTeamSighting2`,
`sewerTeamSighting3` and `sewerTeamSighting3_AiOn` as not compiling, at lines 6139, 6167, 6213 and
6241. Those line numbers count the included global scripts; in `m7l1b-attrexian_colony.scr` itself
the lines are 976, 1004, 1050 and 1078.

**Cause.** Each of the four has the same typo in the game's script: the call that turns off Korban's
AI (his targetname here is `klingon`) is missing its opening parenthesis, `ai_off)` instead of
`ai_off()`. ArenaVM's compiler rejects the whole function, so all four do nothing. How Ritual's own
compiler handled the line is not known; the level is finishable in the original game, which suggests
it accepted it.

**What they cover.** All four are the team's appearances in the sewer:

| Function | Trigger | Effect when missing |
|---|---|---|
| `sewerTeamSighting1_alien1Killthread` | Death thread of the alien in sighting 1 | The team does not run off after the fight. It is also set with a script `killthread`, which ArenaVM ignores anyway |
| `sewerTeamSighting2` | `trigger_once` at (5536, 832, 36) | The team does not appear on the catwalks |
| `sewerTeamSighting3` | `trigger_once` at (5824, -272, 224) | The team does not appear after the basher pit |
| `sewerTeamSighting3_AiOn` | `trigger_once` at (5320, -768, 288) | **ReuniteWithTeam** never completes, there is no autosave, and `afterBasherGateDoor1` stays unusable, so gate `t348` stays shut |

The last row is the blocking one. The script suggests the player cannot get from the basher pit to
the exit in ArenaVM, unless gate `t348` opens some other way; its `spawnflags` are 128, not the 64
that ArenaVM treats as opening on approach.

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
| Gate | `afterBasherGateDoor1` / `t348` | See above |
| Mission failure | `attrexian_killThread` | A colonist dies (set with script `killthread`, so not in ArenaVM) |
| Secrets | Five `trigger_secret` volumes | Golden starships `secret_goldenstarship_excelsior` at (3888, -972, 132) and `secret_goldenstarship_ecentaur` at (4768, 1020, 0) |
| Crate monster | Five `trigger_useonce` crates, thread `crateMonsterAccessCheck` | Using all of them prints a countdown and opens `secretCrateMonsterEntrance1`; behind it is a boss built from crates (`char/secret-cratemonster.tik`, 2600 health) |

## ArenaVM status

- The four functions above do not compile.
- `--arena-visit-check m7l1b-attrexian_colony` (a staged check, not a play-through) showed
  **ReuniteWithTeam**, **RescueTrappedAttrexians** and **RestorePower**, completed none of them, and
  stopped at 75 s with 44 triggers left. It walked into `sewer_attrexians_door_down_dialog` at 30 s;
  the rescue cinematic's end thread, `sewer_attrexians_door_down_dialog_SkipThread`, was still
  waiting on a timer 45 s later. Why it did not finish was not established.
- `attach` is counted as not implemented (eight calls), so the crate monster's parts are not
  attached to it.
- Not tested by hand.

## Sources

Read from the player's own data at run time: the map's entities, the level script and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/script/`. No dialogue or script
bodies are copied here.
