# Drull ruins: the stalker (`m8l2b-drull_ruins2`)

| | |
|---|---|
| Part of | Mission 8 (Drull ruins), level 4 of 4. See [Mission 8](mission-08.md) |
| Reached from | [`m8l2a-drull_ruins2`](m8l2a-drull_ruins2.md), through that map's `trigger_changelevel` |
| Leads to | [`ent-deck8`](ent-deck8.md), after the shuttle scene. Sets `game.globalMissionEnterprise` to 6. The script also names `m8l1b-drull_ruins2`, but only in commented-out lines (see Branches) |
| Script | `maps/m8l2b-drull_ruins2.scr`, with `maps/m8/m8_drullDoors.scr`, `m8_alienCombat.scr` and global scripts |
| ArenaVM status | Plays through from start to exit by the recorded route `scripts/drives/ef2/m8l2b-drull_ruins2.drive`, by way of its health and energy consoles. A player who can die finished 2 of 4 plays (25 December 2026). |

## What happens

The player arrives at the `info_player_start` named `m8l2a-to-m8l2b` (-8648, 3104, 0), the spawn
spot `m8l2a`'s exit names. `main` loads `m8l2-drull_ruins2` and shows `ProtectKrindo` again. In this map Krindo is
immortal and stands at a console (`ent-curvedconsole-gesture`), so the objective appears to be
carried over rather than a real risk here.

1. **Lower ruins.** Small Drull doors, a lift (`liftUp1` at (-10516, 2970, 148), and a
   `puzzle_object` `lift_control1`), and a darkened room (`seqlightsoff` shakes the screen and sets two
   bashers, `lowerBasher1` and `2`, to allow falling). A second, small lift is called from a use trigger (`smallLiftDown`).
2. **Basher door.** `seqbasherdoor` at (-9888, 2952, 2456) breaks a door open and sends a basher
   (`basher_10`) at the player. Its death (`openSmallDoor7`) enables the next door.
3. **End room.** Two chewers (`alienEndRoom1`, `alienEndRoom2`) wait in "fake attack" mode. When
   both are dead (`gameEndRoomCleared`), the big door and the predator scene's trigger are enabled.
4. **The stalker.** Entering `triggerCinematicArm_Predator_Start` at (-4792, 1832, 2368) plays the
   armature cinematic `m8l2-pred` with Munro, Krindo and the stalker alien. Afterwards
   `triggerBattleBegin` fades the stalker in, makes it targetable and gives it a boss health bar
   (1801).
5. **End lift.** The stalker's death (`triggerPredatorDeath`, its `killthread` key) removes the clip
   around the end lift, lowers the lift, and sends Krindo onto it. The lift's call volume runs
   `endLiftUp`, which waits until the player stands within 32 units of the lift's centre, then
   holds the player and raises the lift 2368 units.
6. **Shuttle.** At the top, `levelTransition` at (-5752, 1840, 3456) runs `cinematicShuttleFly`: a
   shuttle flies off, and the skip thread spawns a `trigger_changelevel` to `ent-deck8` and sets
   `game.globalMissionEnterprise` to 6.

## Branches

There is one live exit, to `ent-deck8`. `levelTransition` still contains three commented-out lines
that would set `game.enable_m8l1a_cinematic` to 1 and change level back to `m8l1b-drull_ruins2`,
where a scene of Munro and Krindo running to a shuttle would play before `m8l1b` itself changed
level to `ent-deck8`. Those lines do not run, so the mission does not return to `m8l1b`.

## Secret: the rune panel

A wall of ten rune triggers (`secretRune1_trigger` to `secretRune10_trigger`, upper row at z 160
and lower row at z 32 around x -11944 to -12150) runs `secretRuneCheck`. Runes 1, 4 and 8 in that
order solve it: rune 1 turns the panel from red to yellow, rune 4 to green, and rune 8 runs
`secretRunePassed`. Any other rune, or a right rune out of order, resets it (`secretRuneFailed`).
The passing thread opens `secretRune_door` and spawns a sparkle effect.
Walking into the trigger at (-12303, 2429, 100) runs `secretStaffRecieved`: the player gets the
Idryll staff (`models/weapons/worldmodel-drull-staff.tik`) and `game.secretWeapon_IdryllStaff` is
set, so later levels hand it out through `globalLoadout_SecretWeapon`.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Krindo | `char/krindo-noweapon.tik` (`krindo`) | Immortal in this map; joins the end lift |
| Stalker | `char/alien-type4-predator.tik` (`predator`, class `char_alien_stalker`) | Boss. Invisible and untargetable until the cinematic ends (archetype `PredatorNoRadar`, then `Predator`) |
| Chewers | `char/alien-type1b-chewer.tik` | `alienChewer_1` and the two end-room aliens |
| Basher | `char/alien-type1c-basher.tik` (`basher_10`) | Behind the broken door |
| Dead Drull | `deadDrull_1..7` | Posed bodies |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` `m8l2a-to-m8l2b` (-8648, 3104, 0) | |
| Exit | Script, `cinematicShuttleFly_Skipthread` | To `ent-deck8`, mission number 6 |
| Gates | Basher death; end-room clear; stalker death | Each enables the next door or lift |
| Secret | `trigger_secret` at (-12368, 2336, 100) | Counts a secret area |
| Secret weapon | Rune panel, then (-12303, 2429, 100) | Idryll staff |
| Collectibles | `secret_goldenstarship_Idryll` at (-12408, 2500, -24); `secretStaffShip`, a `secret_goldenstarship_akira` at (-12328, 2429, 24) | Golden starships; the second sits by the staff pickup |

## ArenaVM status

- Played through (December 2026). The small lift is called from on it: stand on the platform at (-8280, 1840)
  and press the panel at (-8316, 1911). Way from the end room to the stalker: south round the end lift, by
  (-5756, 1400). The stalker's scene starts within x -4920 to -4664; its 1,800 health lasts about 50 s against
  the Attrexian rifle. The end lift comes down for Krindo and can be boarded from the north or the south.
  The rune secret wasn't tried.
- `--arena-visit-check m8l2b-drull_ruins2` (staged: the player is moved from trigger to trigger;
  not a play-through): `ProtectKrindo` shown; the doors, lights-off room, rune panel, staff pickup,
  basher door, small lift and autosave triggers ran. The check stopped at 68 s with 15 triggers
  left and no script thread waiting. The remaining steps are gated by kills (the basher, the
  end-room chewers, the stalker), which the staged check does not perform, so this appears to be
  the expected stopping point.
- The staged check reached the staff trigger directly and entered the rune panel only once, so it
  does not show whether the rune secret opens.
- `--arena-script-check` with `ARENAVM_TRACE`: 16 characters and props, 7 with state machines. Only
  `closeportal` is reported as not implemented.

## Sources

Read from the player's own data: the level script and its `maps/m8/` includes, the map's entity
lump, the cinematic definition `cins/m8l2-pred.cin`, and the objective list. No dialogue or script
bodies are copied here.
