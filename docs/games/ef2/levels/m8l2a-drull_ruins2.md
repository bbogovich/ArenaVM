# Drull ruins: Krindo's choice (`m8l2a-drull_ruins2`)

| | |
|---|---|
| Part of | Mission 8 (Drull ruins), level 3 of 4. See [Mission 8](mission-08.md) |
| Reached from | [`m8l1b-drull_ruins2`](m8l1b-drull_ruins2.md), after Munro is captured |
| Leads to | [`m8l2b-drull_ruins2`](m8l2b-drull_ruins2.md), through the map's `trigger_changelevel` at (-8648, 3104, 128) with spawn spot `m8l2a-to-m8l2b` |
| Script | `maps/m8l2a-drull_ruins2.scr`, with `maps/m8/m8_drullDoors.scr`, `m8_alienCombat.scr`, `m8_forcefields.scr` and global scripts |
| ArenaVM status | Plays through from start to exit by the recorded route `scripts/drives/ef2/m8l2a-drull_ruins2.drive`, with a player who can die (25 December 2026). |

## What happens

**Opening and the choice.** The player starts at `info_player_start` (-3173, 5072, 777), frozen
and letterboxed, facing Krindo. `introCinematic` has Krindo walk up, then opens the branching
dialogue `m8l2bHostageChoice` (defined in `loc/eng/dialog/m8l2a-drull_ruins2.blg`). Krindo asks
Munro about a hostage trade; there are two answers:

| Answer key | Thread | Result |
|---|---|---|
| `$$VitalMember$$` | `failedBranch` | A short scene in which Krindo walks away, then `missionfailed( "ChoseWrong" )` |
| `$$TradeHostages$$` | `cinematicArm_InigorDeath_Start` | The story continues |

**Inigor.** The second answer plays two armature cinematics, `m8l2-fatherintro` and then
`m8l2-father`, with Krindo and Inigor (shown on a viewscreen that breaks into static). The cinematic
names suggest Inigor is Krindo's father and dies here. The intro cell's forcefield
(`forcefieldIntroCell`) is shut down. The end thread warps Munro and Krindo out of the cell,
returns control, loops a sound (`drull_destruct.wav`) on the player, sends a lift down (`liftDown1`),
and shows the objective `ProtectKrindo` on Krindo.

**Escape.** Krindo travels with the player through the collapsing complex. He is given 300
health, may not be killed by the player, and his death runs `missionFail`. The small Drull doors
(`drull_smalldoor` in `m8_drullDoors.scr`) open in three stages when their trigger is entered;
the code that once made Krindo walk through them is commented out. Events on the way:

| Event | Trigger | What it does |
|---|---|---|
| Door unlock | `door1_unlock_sequence` at (-4192, 2116, 112) | Waits until no aliens are left (`leftToKill`), then opens three small doors |
| Chewers | `controlChewerSet1` at (-5444, 1816, 112) | Two chewer aliens arrive in "fake attack" mode, then wake |
| Basher | `basherAttackSequence1` at (-2820, 4300, 100) | A walkway explodes and a basher alien is launched up onto it (`globalFlyin_SpawnLaunch`) |
| Walkway | `walkwayDestroySequence2` at (-5440, -780, 62) | Another walkway section breaks; a forcefield flickers off |
| Tunnel drop | `seqtunneldrop` at (-8000, -1000, 156) | A tunnel section tilts and falls away; a second forcefield (`forcefield_2`) and its clip are removed |
| Autosave | `autosave` at (-2612, 4568, 100) | `globalCommon_Autosave` |

Twelve background aliens (`launchAlien1..12`) are repeatedly shown, launched 2048 units up and
hidden again at random intervals (`randomAlienLaunch`), as scenery. Several `trigger_hurt` volumes
sit at the bottom of the shafts.

The level ends at the `trigger_exit` (-8304, 3088, 128) and `trigger_changelevel` (-8648, 3104, 128)
to `m8l2b-drull_ruins2`.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Krindo | `char/krindo-noweapon.tik` (`krindo`) | Escort. Mission fails if he dies |
| Inigor | `char/inigor-noweapon.tik`, placed in the map; the script also spawns a hidden `inigor` | In the cinematics |
| Munro | `models/char/hazardteam_munro.tik`, spawned hidden | Stand-in for the failed-choice scene |
| Dead Idryll | `char/idryll-m8-rebel-dead-*.tik` | Posed bodies (`dead_idryll_1..5`) |
| Aliens | `alien-type1c-basher.tik` and chewers, spawned by the script and spawners | Enemies |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` (-3173, 5072, 777) | |
| Exit | `trigger_changelevel` at (-8648, 3104, 128) | To `m8l2b-drull_ruins2`, spawn spot `m8l2a-to-m8l2b` (an `info_player_start` in `m8l2b`) |
| Fail | `failedBranch`, `missionFail` | Wrong answer to the hostage question; Krindo's death |
| Ladder | `trigger_ladder` at (-8000, 2138, -160) | |
| Secret | `trigger_secret` at (-8026, -2494, -264) | Counts a secret area |
| Collectible | `secret_goldenstarship_Idryll` at (-8296, -2540, -312) | Golden starship |

## ArenaVM status

- Played through (December 2026), giving Krindo the second answer (`ARENAVM_CHOICE=2`). After the walkway
  blows up, its debris is crossed on the right edge (x -2660), with a jump at y 3640. The falling tunnel
  leaves a root to walk down, from about (-8150, -320) to (-8012, 1304, -320); the ladder at (-8000, 2138)
  is climbed from its north side. The energy and health consoles are below.
- `--arena-visit-check m8l2a-drull_ruins2` (staged: the player is moved from trigger to trigger;
  not a play-through): one trigger was visited, then the check stopped at 45 s with 29 triggers
  left and 12 threads waiting, all of them the background alien launchers. That was before the
  branching dialogue worked.
- `not_allowed_to_kill` (both on Krindo) is left out: the level's own script already fails the mission
  when Krindo dies. `putawayweapon`, `disableuseweapon` and
  `turntowardsentity` work as in the original (`0x102bb438`, `0x102ae968`, `0x100c49dc`; on the player the
  last does nothing in either). The trace also reports 31 commands aimed at
  entities the map does not have; which ones was not checked.

## Sources

Read from the player's own data: the level script and its `maps/m8/` includes, the map's entity
lump, the branch dialogue file `loc/eng/dialog/m8l2a-drull_ruins2.blg` (answer keys only), the
cinematic definitions `cins/m8l2-fatherintro.cin` and `cins/m8l2-father.cin`, and the objective
list. No dialogue or script bodies are copied here.
