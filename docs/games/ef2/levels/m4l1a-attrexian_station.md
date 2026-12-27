# Attrexian station 1a: shuttle bay to the lift (`m4l1a-attrexian_station`)

| | |
|---|---|
| Part of | Mission 4, Attrexian station, map 1 of 3 (`m4l1a`, `m4l1b`, `m4l2b`) |
| Reached from | The Enterprise, visit 2: `maps/igm2/ent-deck7b-mission2.scr` spawns the change of level |
| Leads to | [`m4l1b-attrexian_station`](m4l1b-attrexian_station.md), through a `trigger_changelevel` entity at the top of the end lift |
| Script | `maps/m4l1a-attrexian_station.scr`, with `maps/m4/m4l1a_dialog.scr`, `maps/m4/m4l1a_intro.scr` and the shared `global_*` scripts |
| ArenaVM status | Reached in the real loop from Enterprise visit 2 (November 2026); driven in the real loop from start to exit (`scripts/drives/ef2/m4l1a-attrexian_station.drive`), no teleports. |

## What happens

`M4EntIntro` (from `m4l1a_intro.scr`) shows the Enterprise at the mining station, then
`cinematic_intro` lands Munro alone in the station's shuttle bay. Its end shows `CommandCenter`
and `FindDallasCrew` and starts the shuttle-bay fight.

Order of play, from the script and the trigger wiring (roughly; several sections are linked only
by the map's layout):

1. **Shuttle bay.** A wave battle (`shuttleBayWaveBattle`, spawn group `ShuttleBayGroupOne`) with
   lurkers that fly in (`swarmLurker*`), then a jump route out (`jumpPuzzle`). Steam vents on the
   route (`steamJimmy1..3`) can be shut off with the tricorder puzzle `steamPuzzle` (5 s hold).
   Grated floors drop under the player (`grateFall1`, `grateFall2`) and a crane explodes
   (`craneExplosion`).
2. **Damaged hallways.** Ceiling blasts, dust and a body pulled into a hole (`dustDribble1..3`).
3. **Power room.** Lurkers attack (`powerRoomAttack`); an Attrexian cowering in a corner
   (`cowergus1`) recovers if the three lurkers eating near him are killed. The tricorder puzzle
   `cartPuzzle` runs `RestoreCartPower`, which completes `RestoreCartPower` and shows
   `ActivateCart`.
4. **Cart.** `CartSwitchTrigger` starts the cart (`CartOperation`), completing `ActivateCart`. A
   chewer bursts out and derails it through a heavy door (`cartDerail`).
5. **Attrexians in trouble.** A chewer mauls an Attrexian seen through a broken door
   (`attrexian_mauled`, `attrexian_mauled2`); two Attrexians hold a barricade against aliens
   (`attrexian_barricade`). When the attackers die, a scene (`cinematicArm_WeaponsDude_Start`) shows
   `HelpAttrexian` and the armed Attrexian `weapon_dude` starts following the player, with a boss
   health bar.
6. **Decompression.** A hallway breaches (`hallway_decompression_start`): a 35 s air-supply HUD
   gauge counts down while chewers and wall spawns attack. Reaching the use trigger
   `hallway_decompression_stop` lowers a blast shield and stops it; otherwise the player is hurt
   in steps and killed.
7. **Weapons locker.** The Attrexian opens a locker and a warehouse door while waves attack
   (`trigger_begin_weapons_locker_sequence`, `trigger_begin_unlock_sequence`). This completes
   `HelpAttrexian` and shows `GetBackAttrexian`. Picking up the Attrexian rifle here
   (`attrexianWeaponFound`) sets `game.attrexianWeaponFound`, which changes a line of the closing
   scene in `m4l1b`.
8. **Return.** Back at the hallway, `attrexian_followStop` plays a scene, completes
   `GetBackAttrexian` and runs a call with the Hazard Team (`hazardTeamDialog`).
9. **Exit.** The use trigger `elevatorTrigger` closes the lift and raises it 864 units
   (`elevator_transition`) into the `trigger_changelevel` `changeLevel`.

If the Attrexian dies (`weaponDudeDead`), the current objective of the two is marked failed, but
the mission continues: the door he would have opened is unlocked and his follow trigger enabled.

## Characters

| Character | TIKI | Role |
|---|---|---|
| `weapon_dude` | `char/attrexian-m4-pistol-leadplayer-colonist-m.tik` | Escorted Attrexian |
| Other Attrexians | `char/attrexian-m4-*.tik` (`attrexian_barricade`, `doomedAttrexian`, `chewyAttrexian`, `cowergus1`, `fatass`) | Scripted victims and bystanders |
| Chell, Chang, Jurot, Sydney | `char/hazardteam_*-cinematic.tik` / `hazardteam_sydney.tik` | Placed at (-4100..-4288, 8224, -160); scene stand-ins |

## Enemies

Lurkers (`char/alien-type1a-lurker.tik`) and chewers (`char/alien-type1b-chewer.tik`), placed and
spawned in waves through `globalSpawnWave_Start` groups (`ShuttleBayGroupOne`, `wallSpawnSeqOne..
Three`, `warehouseSpawnWaveOne`, `warehouseSpawnWaveTwo`).

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | `trigger_changelevel` `changeLevel` at (1376, 6464, 608), map `m4l1b-attrexian_station` | Reached by riding the end lift up; a `trigger_exit` sits at (1376, 6464, 256) |
| Fail | Air-supply timer, 35 s | Kills the player if the blast shield isn't reached |
| Puzzles | `steamPuzzle`, `cartPuzzle` | Tricorder puzzles |
| Secret | `trigger_secret` at (-3200, 8720, -448) | Behind `secretDoor`, a door that breaks when shot, near the steam puzzle |
| Secret | `trigger_secret` at (2448, 10432, 128) | Behind `secret_exploder` (health 400), near the weapons locker |
| Secret | `trigger_secret` at (3200, 8704, 544) | In a hidden side-scrolling area: `SideScrollerStartTrigger` puts the player in third person with weapons put away and a camera that scrolls along a corridor (`SideScrollerStart`), until `SideScrollerEndTrigger` returns them. Six golden starships stand along it at x 3176: `gs_idrull-capship`, `gs_galaxy`, `gs_excelsior1`, `gs_centaur`, `gs_constitution`, `gs_akira` |

## ArenaVM status

- November 2026, real game loop, arriving from `scripts/drives/ef2/ent-deck1-visit2.drive`: the
  Enterprise and landing scenes play (the second can't be skipped in the drive; it runs about
  60 s), `CommandCenter` and `FindDallasCrew` show, and the bay wave starts. The flying lurkers
  hung in the air where their flight ended, and the fallen brace barely moved (its loop reads
  `getAngles` and expects 0 to 360); both fixed. The lurkers that come down are killed with
  `ARENAVM_AIM`. Two spawned in cubbies behind grates (-3200, 11456) and (-3968, 8576) stayed
  in their wait state: the cubby floors are push triggers that throw them at a grate, whose
  thin trigger breaks it (`func_explodeobject`), and a player clip across the opening stops the
  player only. None of the three was done; all are now (November 2026), and the cubby lurker
  comes out into the bay.
- The way out of the bay, as driven: from the floor north of the stack (-4280, 9080) jump up
  the crates at x -4440 to -4200 (tops about -454, -422, -390, -368 west, then -342, -300, -270
  along y 8810), stop on the tilted beam (-4262, 8810), then jump onto the fallen brace by its hinge (-4160, 8830, about -226). Walk
  east down the brace onto the bent catwalk (-4075 to -3900, rising to -195) and along the
  catwalk at y 8912. The steam vents hurt in passing (15 a touch). Each falling grate (1 s after
  its trigger, 0.75 s to fall) is crossed with one running jump over the hole in it: from
  (-3605, 8915) and from (-3335, 8865), then a second jump off grate 2 as it drops, onto the
  walkway at x -2900. The player sometimes stopped dead on the tilted grate (fixed). Kept
  as a scratch drive for now.
- From the walkway (November 2026, real loop): door 3's panel (-2704, 9888), the hallway east,
  door 2's panel (-2100, 9932), on east through the door at x -880 to the corridor at x -612,
  south to the power room's door (-690, 9508) and the cart puzzle (held Use, 6 s), which
  restores the cart's power. The cart switch (-1134, 10138) brings the cart to the turntable;
  the player jumps onto it (standing on its rim: the tub inside is only 2 units wider than the
  body) and rides it south until it derails. The cart's body stopped following the cart when
  the script tipped it, leaving the rider behind (fixed). Then south along the track, east
  through the room at y 7600, north up the corridor at x -612 to the ladder (-416, 8960), and
  along the upper floor (z 64) to the barricade (-664, 7584). Its Attrexian's `suicide` did
  nothing (fixed), and the door at x -880 (`jimmyjuicer`) never opened (fixed: its model has
  an origin brush). The weapon dude's scene plays and shows `HelpAttrexian`. Health ran low
  (35) on the way; the phaser does most of the killing, and it never recharged (fixed: its
  `regenammo`).
- The escort: stand in `escort_trigger` (-1024, 8224) once the weapon dude waits by it; after
  the wall spawn and 10 s the locked door opens. North up the hallway into the decompression
  room and straight to its stop panel (-856, 9312): at the hallway's end go
  round the officer, whom the script puts at the pipes by the door (-954, 9161), by (-1004, 9150) and (-990, 9205)
  to the wall beside the panel (-934, 9290), keeping east of the push triggers that blow toward the breach
  (x -1344 to -912, up to 3000 units a second; whether they push the player in the original is
  not known), and press Use: from x -946 it didn't reach before 27 December 2026, when Use got its true reach. The weapon dude ran into the
  player's body there and held them fast (fixed), and the air supply running out did nothing,
  as `hurt` and `kill` weren't commands (fixed: it now kills the player).
- The weapons locker and the exit: east along the upper floor to the locker trigger (336,
  10432), where wall and warehouse waves come while the weapon dude works the locker; holding
  that spot with the phaser completes `HelpAttrexian`. The drive then heals at the health
  console (2064, 10240; Use, then hold) and takes the Idryll ammunition there, since the waves
  leave the player near 30 health and the way back has more lurkers (at 30 the player died on
  the way). Back west and south to the barricade room, where `attrexian_followTrigger` plays
  the return scene; then south through the indecision door, east along the corridor at y 6470
  to the lift door's panel (1068, 6376), into the lift and Use on its panel (1536, 6464, bound
  to the lift, which the script raised 160 units at the start). The lift rises into
  `m4l1b-attrexian_station`. `GetBackAttrexian` is never listed (not looked into).
- `scripts/drives/ef2/m4l1a-attrexian_station.drive` is the whole level, pieced together from the
  runs between saves above. Checked as two runs: from the bay save to the weapon dude's scene,
  and from there to the lift into `m4l1b`. The fights are not the same twice; the drive
  ends early if the player dies.
- December 2026: the door north of `escort_trigger` opens by itself only for characters; the
  player presses its panel, on either side. With that in the route, and without the storeroom
  (only the escort opens it), four of four runs from the escort reached `m4l1b`, though he died
  in three. The whole route then finished in one go, three of three.
- December 2026: the walking fix lets every alien reach the player, so the route now throws the
  rifle's grenades at the bay and at the big ones waiting in corridors, and uses the burst rifle
  from the crawlway on. From the bay save, 4 of 6 runs with different random numbers reached
  `m4l1b`; the other two died to the six aliens of `warehouseSpawnWaveTwo` on the way back from
  the locker. The weapon dude's scene waits for every alien at the barricade: one can be left
  attacking the Attrexian there, who can't die, out of sight round the corner.
- 26 December 2026: four whole plays of four reached `m4l1b` with a player who can die. Once the window breaks, the rush
  of air carries the player out to `kill_player` unless the panel at (-856, 9312) is pressed in time: go straight to it,
  and leave the chewer that comes in through the door until afterwards. Stopping to shoot it cost two plays of two.
- `--arena-visit-check m4l1a-attrexian_station` (staged, not a play-through) stopped at 45 s with
  48 triggers left. The player was still frozen: `cinematic_intro` was waiting for a line of
  dialogue to finish. The Enterprise scene plus this intro hold over 24 s of fixed waits and five
  dialogue waits, so the check's 45 s idle limit likely ran out during normal intro playback; the
  traced script check shows the stand-in Munro walking at 40 to 45 s.
- The side-scroller secret (December 2026): the player's body is shown and turns the way it runs, seen
  in captures of its start. The script's `fov(30)` frames it tightly, floor out of view; the
  original's client code has no other view for it, but this wasn't compared with the original. Not
  played to its end.

## Sources

Read from the player's own data: the level script and its includes, the map's entity lump (read
from the BSP), and the objective and dialogue text under `loc/eng/`. No dialogue or script bodies
are copied here.
