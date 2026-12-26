# Drull ruins: the crash site (`m8l1a-drull_ruins2`)

| | |
|---|---|
| Part of | Mission 8 (Drull ruins), level 1 of 4. See [Mission 8](mission-08.md) |
| Reached from | [`m7l2c-attrexian_colony`](m7l2c-attrexian_colony.md), whose script spawns a `trigger_changelevel` to this map |
| Leads to | [`m8l1b-drull_ruins2`](m8l1b-drull_ruins2.md), through the map's `trigger_changelevel` at (232, 3456, 10) |
| Script | `maps/m8l1a-drull_ruins2.scr`, with global scripts for loadout, maths, cinematic effects and accelerated movement |
| ArenaVM status | Plays from start to finish on the real game loop, by the recorded route `scripts/drives/ef2/m8l1a-drull_ruins2.drive`, with a player who can die. Not played by hand. |

## What happens

**Opening.** `main` fades to black, letterboxes, hides the player, makes them non-solid and freezes
them, and moves them to (11076, -7896, -702), close to the map's `info_player_start` at
(11056, -7928, -726). It then runs `cinematicIntro_SpaceFlyIn`:

1. A Federation shuttle (`shuttleSpace_*`) flies past the camera in space, scaled up and down as it
   follows its path.
2. The armature cinematic `m8-shuttlecrash` shows the Hazard Team inside the shuttle. The cabin
   shakes, and a lightning strike hits the shuttle (`cinematicIntro_SpaceFlyIn_LightningStrike`,
   sparks and smoke).
3. `cinematicIntro_Crash`: in rain, the damaged shuttle flies past two cameras with lightning
   flashes.
4. The armature cinematic `m7m8_crash` plays with the crashed shuttle shown in the swamp.

The end thread `cinematicArm_PostCrash_ArmEnd` (also the skip thread) makes the player solid and
visible, turns them toward the wreck (`crashedShuttle`), sets the world's fog and rain, returns
control and selects the `FieldAssaultRifle`. It does not warp the player, so the player stays at
the point `main` chose.

**Objective.** `initPlayer` loads `m8l1-drull_ruins2` and shows `FindEntrance`, with the marker on
`entranceDoor1`. A dialogue thread (`openingDialogue`) in which the crew talk over the wreck exists
but is commented out; the crew's lines appear to have moved into the cinematics.

**Route.** The level is a long outdoor walk through the swamp to the ruins, with Idryll rebels on
the way. The script and the map's triggers run these events:

| Event | Trigger | What it does |
|---|---|---|
| Mortar barrage | `mortarPositionSequence1` at (5752, -11680, 2216) | A mortar launcher (`mortarLaunchPos1`) fires at three targets. Damaging `mortarTargetPos1` runs `blockPath1`: a tower (`fallingTower1`) topples across the path |
| First beam-in | `triggerBeamIn1`, two triggers named `beamIn_1_trigger` | After 2 s, three rebels (`idryll_soldier1..3`) transport in and attack. A mortar then tracks a moving target along `mortarMovingTargetPath1` until all three are dead |
| Ambush follow-up | Group death of soldiers 1 to 3 (`idryllAmbush1`) | The mortar fires at three more targets. Damaging targets 4 and 6 drops parts of two bridges (`destroyBridge1`, `destroyBridge2`) |
| Second and third beam-ins | `triggerBeamIn2` at (1080, -11972, -496), `triggerBeamIn3` at (236, -648, -460) | More rebels transport in |
| Snipers and soldiers | `activateIdryllSniper1`, `activateIdryllSoldier1..5`, `triggerSniper3` | Wake placed rebels and snipers |
| Exit | `trigger_exit` at (232, 3192, 12), then the `trigger_changelevel` at (232, 3456, 10) | Changes level to `m8l1b-drull_ruins2`. The script never completes `FindEntrance`; `m8l1b` loads the same objective list and shows it again |

The three threads that wait for mortar damage (`setupMortarSequence1..3`) pause until `onDamage`
fires. A gas cloud (`triggerGasCloud`, a `trigger_hurt`) sits at (-1280, -6432, -540).
The crashed shuttle's doors are locked (`doorLocked` plays a refusal sound).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Munro | `char/hazardteam_munro.tik` (`munro`) | Placed for the cinematics |
| Sydney, Korban, Chang, Jurot | `char/hazardteam_sydney.tik`, `char/hazardteam_kourban.tik`, `char/hazardteam_chang.tik`, `char/hazardteam_jurot.tik` | Crew placed in the shuttle (`shuttlesydney`, `shuttlekorban`, `shuttlechang`, `shuttlejurot`); all five team members are cast in both cinematics |
| Idryll rebels | `char/idryll-m8-rebel-gauntlet-shield-*.tik`, `char/idryll-m8-elite-gauntlet-shield-*.tik` | Enemies. `idryll_soldier4`, `5`, `11` and `12` are removed by the script "for performance" |
| Idryll gunners | `char/idryll-m8-rebel-gunner-*.tik` | Snipers (`idryll_sniper1..4`), tendency `snipeenemy`, vision 3072 |
| Idryll mortar crews | `char/idryll-m8-rebel-mortar-*.tik` | `idryll_mortar01..07`, vision 2048 |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` (11056, -7928, -726), moved by the script to (11076, -7896, -702) | |
| Exit | `trigger_changelevel` at (232, 3456, 10) | To `m8l1b-drull_ruins2`. No `spawnspot` is set; `m8l1b` has one `info_player_start` |
| Secret | `trigger_secret` at (-1740, -1152, 48) | Counts a secret area |
| Collectibles | `secret1` at (-3069, -12391, -104) and `secret2` at (-1096, -1108, -40), both `secret_goldenstarship_Idryll` | Golden starships. `seqsecret1` at (-3056, -12392, -52) and `seqsecret2` at (-1080, -1104, -32) show them |

## ArenaVM status

- **Played through** by the recorded route on 25 December 2026, with auto-aim, also with a player who can die (three of three, once the route snipes the two mortars at the bay from beyond their sight).
  It skips the opening scene.
- **The way west.** The fallen tower closes the short way, and the second bridge's pier (`bridgeDebris2`)
  the only other one. The pier goes once the first three rebels are dead and the mortar has hit
  `mortarTargetPos6`, about 17 s later. Until December 2026 the mortar's shells flew straight and fell
  short, so that never happened.
- **Start position.** The player used to open the level flying, with no room to stand. They now stand on
  the ground at (11076, -7896, -748) and can walk off; which change fixed it was not looked into.
- `--arena-visit-check m8l1a-drull_ruins2` (a staged check that moves the player from trigger to
  trigger, not a play-through): `FindEntrance` was shown, then the check stopped at 45 s with 18
  triggers left and 7 threads waiting. Three were the opening cinematic's threads
  (`cinematicIntro_Crash` and two effect threads), so the opening was still playing; the others
  were the damage waits for the mortar targets.
- `--arena-script-check` with `ARENAVM_TRACE`: the opening cinematic plays (from 14 s). Commands not
  yet implemented here: `weather`, `canshakecamera`, and camera `pause`/`continue`. The shuttle's
  scaling (`scale`, 380 calls) is left for later phases, so the fly-by shuttle does not grow and
  shrink.

## Sources

Read from the player's own data: the level script, the map's entity lump, the armature cinematic
definitions `cins/m8-shuttlecrash.cin` and `cins/m7m8_crash.cin`, and the objective list. No
dialogue or script bodies are copied here.
