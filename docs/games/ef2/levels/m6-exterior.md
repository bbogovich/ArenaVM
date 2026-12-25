# Mission 6: The Enterprise hull (`m6-exterior`)

| | |
|---|---|
| Part of | Mission 6 (Enterprise under attack), level 5 of 5. See [Mission 6](mission-06.md) |
| Reached from | [`m6-deck1_bridge_redalert`](m6-deck1_bridge_redalert.md) |
| Leads to | [`m7l1a-attrexian_colony`](m7l1a-attrexian_colony.md) directly, with no Enterprise visit between the missions |
| Script | `maps/m6-exterior.scr`, with `maps/m6/m6-exterior_globals.scr`, `_cinematics.scr`, `_stage1.scr`, `_stage2.scr`, `global_acceleratedMovement` and `global_cinematicFX` |
| ArenaVM status | Can be finished: `scripts/drives/ef2/m6-exterior.drive` (December 2026), by a player who can die, from the hatch to mission 7. |

## What happens

Munro is in an environment suit (`models/char/munro_evosuit.tik`, with a breathing loop) on the
outside of the saucer. The script sets world gravity to 80 (`physicsvar`).

1. **Intro** (`cinematicIntro`). Munro starts in a Jefferies tube under a hull hatch, with a ladder
   (`trigger_ladder` at (-19968, 12900, 943)). Using the hatch (`trigger_useonce` at
   (-19934, 12897, 1009), thread `cinematicIntro_BlowHatch`) blows it off into space.
2. **Stage 1: saboteurs** (`beginStage1`, trigger at (-19964, 12856, 1124)). **ClearHullOfSaboteurs**
   with a 160-second timer (`m6SabotageTimer`); Tuvok warns 30, 60 and 120 seconds in. Idryll
   saboteurs in three groups guard three sabotage devices behind shields. Each device is a
   `puzzle_object` (`group1Puzzle` to `group3Puzzle`, tricorder, 5 s to use) whose solved thread,
   `disableDevice`, drops its shield and clips and sends the device drifting off the hull. When the
   timer runs out, `cinematicDeathBrig` shows the team captured and the mission fails. Killed Idryll
   float away and beam out (`IdryllFloatAway`, called from their state machine).
3. **Turret** (`cinematicEndStage1`). With all three devices off, an auxiliary photon cannon rises out
   of a hatch.
4. **Stage 2: the command ship** (`beginStage2`). The player is put in the turret
   (`$player.useentity( $turret )`, then the turret is locked) and must disable the Idryll command
   ship's weapons, warp drive and engines (`idryll_weapons`, `idryll_warpdrive`, `idryll_engines`)
   without destroying it: hits on the hull itself drain its health (`capShipHit`) and destroying it
   fails the mission with `YouDestroyedCapitalShip`. Four fighters attack meanwhile; the hull's
   health is shown as a boss bar on `$bob`, and when it is gone the next hit plays
   `missionFailedCinematic` (the Enterprise exploding).
5. **End** (`endStage2Cinematic`). **DisableIdryllCommandShip** completes, Picard congratulates Munro,
   Munro beams out and a shuttle leaves (`m6ext_shuttle`). `transitionToM7` changes level to
   `m7l1a-attrexian_colony`.

Going more than 5500 units (XY) from `playableRangeOrigin` makes Munro drift off into space and
fails the mission with `YouFloatedIntoSpace` (`playerRangeCheck`); a warning HUD shows from 4700.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Munro | `char/hazardteam_evosuit-munro.tik` | Cinematic stand-in |
| Tuvok, Picard, Barclay | spawned by the script (`models/char/starfleet_tuvok.tik` etc.) | Voices over the comm |
| Brig scene | `deathMunro`, `deathChell`, `deathJurot`, `deathChang`, `deathTelsia`, `deathSydney`, two guards | Failure cinematic only |

Enemies: Idryll saboteurs, `char/idryll-m6-saboteur-gauntlet-m1.tik` (nine placed); Idryll fighters
`f1` to `f4` and the command ship in stage 2.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `transitionToM7` | Spawns `trigger_endlevel` with map `m7l1a-attrexian_colony` and fires it |
| Mission failure | `stage1Timer`, `playerRangeCheck`, `capShipHit`, `damageSurface`, `playerOnDeath` | Out of time, floated away, command ship destroyed, Enterprise destroyed, killed |

No secrets or collectibles in the entity lump.

## ArenaVM status

- `--arena-visit-check m6-exterior` (a staged check, not a play-through) walked into the hatch and
  `beginStage1`, showed **ClearHullOfSaboteurs** at 13 s, and stopped at 58 s with no triggers left
  and three threads waiting: `stage1Timer`, `playerRangeCheck` and a `sweepBeam` loop. The three
  sabotage devices are puzzle objects, not triggers, so the check did not visit them.
- `physicsvar` sets the player's gravity (November 2026), including this level's own changes.
  `handlesdamage` and `gethealth` work for script objects (December 2026, unit test only), so the
  command ship's components stay at no health for the script to change. `maxbosshealth` is counted
  as not implemented; the script uses it for the health bars in stage 2.
- `useentity` is implemented (November 2026). Checked in the real loop with teleports and
  `ARENAVM_GOD` (not a play-through): the three sabotage devices solved by holding Use complete
  `ClearHullOfSaboteurs`, the end-of-stage scene skips, and `beginStage2` puts the player in the
  turret, locked, with the Enterprise cannon's view and `DisableIdryllCommandShip` shown. The
  stage 2 fight itself was not played. Since then the turret's model turns with the view and its
  `disableinventory` blocks weapon changes (unit tests only).
- Played from start to end in December 2026 (`scripts/drives/ef2/m6-exterior.drive`): three times
  of three in one go, in about 4 minutes, ending with 17 to 58 health. What the level asks of the
  player, seen in those runs:
  - Each device stands in a wall of `clipall` (`group1Clip2` to `group3Clip2`, curved surfaces with
    no brushes) that stops the player and their shots and is open at the top, 176 units up. In this
    gravity a jump rises about 660 units and lasts 8 s, so the way in is over the top.
  - The saboteurs' shield attack (`damageenemy` in their clip) takes 7 health from their enemy
    wherever they are, through the wall too, but they only start it within 900 units. The sniper
    rifle kills in one shot from further off.
  - They are `immortal` and never quite die: at 1 health their state machine has `IdryllFloatAway`
    make them `notsolid` and float them off. Shots went on hitting them, and shielded those behind,
    until shots learnt to pass characters made `notsolid`.
  - Each of the command ship's three parts takes 10 cannon shots and is open to them for about 2 s
    a pass (6 shots landed in one).
  - The enemy's photons must be shot down. Each fighter's takes 25 of the Enterprise's 1000 health and each of the
    command ship's 100, and left alone they end the mission in about 80 s, before a part that
    outlasted its first pass comes round again. Killing the fighters didn't help: they go on firing after their last life, as the script has it.
    With the photons shot down between passes the Enterprise wasn't hit once (three runs of three). Before
    late December 2026 the photons fell short and none of this mattered.
- Not tested by hand.

## Sources

Read from the player's own data at run time: the map's entities, the level scripts and the dialogue
text under `loc/eng/`. Engine behaviour was read from `src/arena/`. No dialogue or script bodies are
copied here.
