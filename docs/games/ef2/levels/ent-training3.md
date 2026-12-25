# Training 3: tricorder, phaser and view modes (`ent-training3`)

| | |
|---|---|
| Part of | Holodeck training, level 3 of 4 |
| Reached from | [`ent-training2`](ent-training2.md), through its thread `area2End` |
| Leads to | [`ent-training4`](ent-training4.md), through the script thread `area3_End` |
| Script | `maps/ent-training3.scr`, with `maps/training/global_training.scr` |
| ArenaVM status | Plays start to exit in the real game loop (`ARENAVM_DRIVE`, November 2026), with no teleports. The tricorder scans: the crystals, the modulation console and the scan objects answer it. |

## What happens

The player starts at (256, -2368, -84) with only the structural-integrity view mode. Tuvok
appears at `tuvokWarpToPos1` and the lessons run in order:

1. **Console.** `consoleT3`: use the bridge console (`area1bridge_button`, archetype
   `TrainingPanel`). The bridge `area1bridge` slides 352 units south over 7 seconds and the clip
   wall `clipWall` is removed; the objective completes when the bridge stops.
2. **Tricorder scan.** Crossing the bridge (`area3tricorderScanTraining`, once the player is on
   the ground) gives the tricorder and switches on the `scanObject` puzzle objects (tricorder,
   1 second each) by giving them a size. Solving one runs `scanCrystalComplete`, which removes all
   of them and completes `tricorderT3`.
3. **Blip.** `blipT3` is shown, Tuvok walks to his next marks, and the objective completes and the
   forcefield `area3_clipMovement1` drops once he has done so. The player doesn't act.
4. **Night vision.** `area3nightVisionTraining` shows `nightvisionT3`. It completes when the player
   reaches the next lesson's trigger. The script gives the night-vision mode only later, in step 7.
5. **Modulate.** `area3modulateTraining` shows `consoleModulateT3`. A tricorder puzzle object at
   (-2626, -2084, 68) (3 seconds) runs `removeLaser`, which removes the beam field `laserShield1`
   and its clip.
6. **Phaser.** `area3shootPlasmaTraining` gives the phaser and shows `destroyConduitT3`. Shooting
   the plasma conduit `plasmaConduit1` swaps it for its damaged model, plays an explosion and a
   plasma jet, and removes the red beams `laserShield2` and their clip.
7. **Structural integrity.** `area3filterModeTraining` adds the "none" and night-vision view modes
   and shows `integrityT3`. Five cracks in the rock (`structuralCrack`..`structuralCrack3`) each
   have a shootable `trigger_once` (health 25) that breaks a `func_explodeobject` and runs
   `incrementRockCounter`. The fifth one runs `area3_End`.
8. **End.** `area3_End` fades the holodeck grid in around the player and changes level to
   `ent-training4`.

Tuvok warps ahead between lessons (`tuvokWarpToPos1`..`5`). 18 crystal formations
(`archetype_crystalFormation1`..`18`, archetype `TrainingCrystalFormation`) are placed through the
level as things to scan.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Tuvok (`tuvok`) | `char/starfleet_tuvok-training.tik` | Placed at (260, -1636, -88). Instructor |
| Tuvok (`tuvokDummy`) | `char/starfleet_tuvok-training.tik` | Placed hidden with AI off at (-1088, -2368, 801); the script plays lines on it |

No enemies.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script thread `area3_End` | Reached from the fifth crack. The map's own `area3_EndTrigger` at (-1792, -4088, 400) is made untriggerable at the start and never re-enabled |
| Gates | `clipWall`, `area3_clipMovement1`, `laserShield1`, `laserShield2` | Removed by the console, the blip lesson, the modulate puzzle and the conduit in turn |
| Fall catchers | `trigger_teleport` at (256, -1952, -608) and (-1792, -1216, -480) | Return the player to `area2destination2` (256, -2288, -88) and `area2destination3` (-704, -448, 64) |
| Secrets | None | No `trigger_secret` or golden starship in this map |

## ArenaVM status

- November 2026, real game loop driven by `ARENAVM_DRIVE=@scripts/drives/ef2/ent-training3.drive`:
  the console, the tricorder scan of a crystal (aim and hold fire), the blip lesson, the
  modulation console (scanned for its 3 s), the plasma conduit (shot with the phaser) and the five
  cracks (shot) each complete their objective, and `area3_End` changes level to `ent-training4`.
  `isplayeronground`, which every lesson thread waits on, was missing until then, so no lesson
  past the console could start in the real loop.
- November 2026: night vision works (the `nightvision` key, N by default): the cave is drawn at
  full brightness under the green `hud/nightvision` screen; checked with captures at (-1632, -1722)
  with and without `ARENAVM_NIGHTVISION`.
- November 2026: the night-vision cave is crossed as a player would, with no teleport. The way
  over the chasm is ordinary world brushes 32 units thick (top at z 8), not a `viewmode` entity:
  diagonal beams from about (-800, -900) south-west to a pillar near (-1650, -1700), a platform
  west of it reached by a jump up from the rock below, a strip north along x -2000 with an 80
  unit gap (y -1448 to -1368) to jump, the north ledge west, and a strip south to the
  `area3modulateTraining` trigger. The earlier drive tried a straight line and gave up at the
  pillar; `--arena-floor-map` at 50 units a cell is too coarse to show the beams (20 shows them).
- November 2026: the cracks are `trigger_once` volumes with `health` and `triggerondeath`; they go
  off when shot (not when touched), run `incrementRockCounter` and remove their `killtarget`
  crack. The visit check now needs `ARENAVM_VISIT_FIGHT=1` to shoot them, and then ends to
  `ent-training4` at 19 s. Not run through in the real game loop: that would need the player moved
  through every lesson. The notes below are from before.
- `--arena-visit-check ent-training3` (a staged check, not a play-through) visits the lesson
  triggers and the crack triggers, shows `consoleT3`, completes `integrityT3` and ends to
  `ent-training4` at about 21 seconds. The check walks into the crack triggers; in play they are
  shot.
- Tricorder puzzles are solved by holding the use key for their time, not by the tricorder
  minigame (see [ARENAVM.md](../../../../ARENAVM.md#known-gaps)). Tricorder view modes are not
  drawn, so the structural-integrity lesson can't show the cracks as the game does.
- Not hand-tested on 0.8.4.

## Sources

Read from the player's own data at run time: the map's entities, the level script, and the
objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
