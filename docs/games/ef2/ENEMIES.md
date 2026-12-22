# Elite Force II: enemies

Every hostile character type in the single-player game: its TIKI, master state machine, weapon,
health and the levels it appears in. Friendly and neutral characters are in
[CHARACTERS.md](CHARACTERS.md).

How to read the tables:

- **TIKI** is under `models/char/`. A `*` stands for the numbered or male/female variants.
- **State machine** is the TIKI's `masterstatemap`, under `ai/`. The behaviour packages it switches
  to are registered with `registerpackage` and resolved through `global/BehaviorPackages.txt`
  (`ai/<Faction>/BPck/P_*.st`).
- **Weapon** is the `useactorweapon` name; its file is `models/actorweapons/*.tik`. Aliens and bugs
  have no actor weapon: their attacks are animations.
- **Health**: "TIKI" is the `health` key in the TIKI and its includes; "gdb" is the `health` field of
  the character's `archetype` in `global/gameplay.gdb`. They often differ. Which one the original
  uses is not established; the `processgameplaydata` command in the aidata TIKIs suggests the gdb
  value is applied (inferred). ArenaVM uses the gdb value, else the TIKI's, else 100; a map key or
  a script's `health` still overrides it.
- **Levels** come from the entity lumps (placed or `func_spawn` / `script_model` with a `char/`
  model), script spawns (`globalCommon_SpawnActor`, `.modelname(...)`, spawn helpers) and cinematic
  casts. `ent-deck8` entries are the chess-piece models in the IGM 8 secret room, not fights.

## Borg (mission 1)

| Type | TIKI | State machine | Weapon | Health TIKI / gdb | Levels |
|---|---|---|---|---|---|
| Borg drone | `borg_drone-female`, `-female2..5`, `-male`, `-male2..5` | `BrgDrn/MS_BrgDrn.st` (packages idle, deactivate, attack, core) | none (melee) | 50 / 80 | m1l1a, m1l1b, m1l1c, m1l2a, m1l2b, m1l2c, m1l3 |
| Borg boss | `borg_boss.tik` | `BrgBos/MS_BrgBos.st` (stages 1–4, disabled, crippled) | none listed | 1000 / 1000 | m1l1a (scene), m1l3 |

Drones use `armor "AdaptiveArmor"` and `deathEffect TransportOut-Borg`. `func_spawn` entities in
m1l2b and m1l3 name `char/borg_drone-male-claw.tik`, `-female-claw.tik` and
`-female-clamphand.tik`; those files are not in the data.

## Exomorphs (the alien creatures)

The loading texts call them Exomorphs; the scan strings call each "Hostile Alien".

| Type (scan name) | TIKI | State machine | Health TIKI / gdb | Levels |
|---|---|---|---|---|
| Lurker | `alien-type1a-lurker.tik` (+ `-autopsy`, `_cinematic`, `-igm`, `-esrb*`) | `Lurk/MS_Aln_Lurk_Seek.st` | — / 60 | m3l1a, m3l1b, m3l2, m4l1a, m4l1b, m4l2b, m5l1b, m5l2a, m5l2b, m5l2c, m7l1a, m7l1b, m7l2a, m7l2b, m7l2c, m8l2a, m8l2b, secret1, secret3, ef2_minigame2 |
| Chewer | `alien-type1b-chewer.tik` | `Chew/MS_Aln_Chew_Seek.st` | 220 / 220 | m4l1a, m4l1b, m4l2b, m5l2a, m5l2b, m5l2c, m7l1a, m7l1b, m7l2a, m7l2b, m7l2c, m8l2a, m8l2b, ef2_minigame2 |
| Basher | `alien-type1c-basher.tik` | `Bash/MS_Aln_Bash_Seek.st` | — / 500 | m4l1b, m4l2b, m5l2c, m7l1a, m7l1b, m7l2b, m7l2c, m8l2a, m8l2b, m11l1a, m11l3a, secret3, ef2_minigame2 |
| Cruiser turret | `alien-type2b-cruiser-turret.tik` | `Crus/MS_Aln_Crus_Turret.st` | — / 120 | m7l1a, m7l1b, m7l2a, m7l2b, m7l2c, m11l1a, m11l3a |
| Quadruped | `alien-type3-quad.tik` | `Quad/MS_Aln_Quad.st` | — / 1625 | m5l2b, m5l2c, m7l1a, m7l2a, m7l2c, m8l2a, m11l3a |
| Quadruped elite | `alien-type3-quad-elite.tik` | `Quad/MS_Aln_Quad.st` | — / 1625 (archetype `Quadraped`) | m11l1a, m11l3a |
| Stalker | `alien-type4-predator.tik` (classname `char_alien_stalker`) | `Pred/MS_Aln_Pred.st` | 40 / 1800 | m8l2b, m11l3a, ef2_minigame2 |
| Commander | `alien-type5-commander.tik` | `Cmdr/MS_Aln_Cmdr.st` | — / 2500 | m11l1a, m11l3a |
| Crab | `alien-type6-crab.tik` | `Crab/MS_Aln_Crab_Seek.st` | — / 60 | m11l3b |
| Snake (final boss) | `alien-type6-snake.tik` (classname `char_alien_boss_snake`) | `Snak/MS_Aln_Snak.st` | 3000 / 3500 | m11l3b |
| Crab boss | `alien-type6-quad.tik` (archetype `CrabBoss`) | `CrbBos/MS_CrbBos_Seek.st` | 1000 / 1000 | secret2 |
| Crate monster | `secret-cratemonster.tik` | `Pred/MS_Aln_PredGrunt.st` | 40 / 1800 (archetype `Predator`) | m7l1b, ef2_minigame2 |

## Bugs and the Leviathan (Idryll worlds)

| Type | TIKI | State machine | Health TIKI / gdb | Levels |
|---|---|---|---|---|
| Bug male | `bug_male.tik` | `BugMal/MS_BugMal.st` | — / 140 | m5l1b |
| Bug female | `bug_female.tik` | `BugFem/MS_BugFem.st` | — / 200 | m5l1b |
| Bug queen | `bug_queen.tik` | `BugQen/MS_BugQen.st` | 2000 / 2000 | m5l1b |
| Small bug | `bug_small.tik` | `BugNrm/P_BugNrm.st` | 10 / 5 | m5l1a, m5l1b |
| Small explosive bug | `bug_small-explosive.tik` | `BugExp/P_BugExp.st` | 10 / 5 | m5l1b |
| Leviathan | `m8-drull_leviathan.tik` | `Levi/MS_Levi.st` | — / 500 | m8l1b |

## Idryll rebels

| Type | TIKI | State machine | Weapon | Health gdb | Levels |
|---|---|---|---|---|---|
| M6 rebel, pistol and shield | `idryll-m6-rebel-pistol-shield-*` | `IdrM6/MS_IdrM6_Rebel_PistolShield.st` | `IdryllM6RebelPistolShield` | 80 | m6-deck8, m6-deck16 |
| M6 rebel, rifle | `idryll-m6-rebel-rifle-noshield-*` | `IdrM6/MS_IdrM6_Rebel_RifleNoShield.st` | `IdryllM6RebelRifle` | 80 | m6-deck8, m6-deck1, m6-exterior |
| M6 rebel, rifle and shield | `idryll-m6-rebel-rifle-shield-*` | `IdrM6/MS_IdrM6_Rebel_RifleShield.st` | `IdryllM6RebelRifleShield` | 80 | m6-deck8, m6-deck1 |
| M6 elite, rifle and shield | `idryll-m6-elite-rifle-shield-*`, `idryll-m6-elite-defender-m1` | `IdrM6/MS_IdrM6_Elite_RifleShield.st` | `IdryllM6EliteRifleShield` | 90 (defender 75) | m6-deck8, m6-deck1 |
| M6 saboteur | `idryll-m6-saboteur-gauntlet-*` | `IdrM6/MS_IdrM6_Saboteur_GauntletShield.st` | `IdryllSaboteurGauntlet` | 120 | m6-exterior |
| M8 rebel, gauntlet | `idryll-m8-rebel-gauntlet-shield-*` | `IdrM8/MS_IdrM8_Rebel_GauntletShield.st` | `IdryllRebelGauntletWithShield` | 75 | m8l1a, m8l1b |
| M8 elite, gauntlet | `idryll-m8-elite-gauntlet-shield-*` | `IdrM8/MS_IdrM8_Elite_GauntletShield.st` | `IdryllEliteGauntletWithShield` | 75 | m8l1a, m8l1b |
| M8 gunner | `idryll-m8-rebel-gunner-*` | `IdrM8/MS_IdrM8_Rebel_Gunner.st` | `IdryllMGun` | 75 | m8l1a, m8l1b |
| M8 mortar | `idryll-m8-rebel-mortar-*` | `IdrM8/MS_IdrM8_Rebel_Mortar.st` | `IdryllMortar` | 40 | m8l1a, m8l1b |

All Idryll actor weapons fire projectiles (`projectile/projectile_idryll_*.tik`). None of these
TIKIs sets `health`; ArenaVM gives them their gdb figure.

## Mercenaries and Klingons (mission 9, weapons training)

| Type | TIKI | State machine | Weapon | Health gdb | Levels |
|---|---|---|---|---|---|
| Klingon merc, bat'leth | `klingon-m9-merc-batleth-*` | `KlnM9/MS_KlnM9_Merc_Batleth.st` | `batleth` (melee) | 80 | m9l1a, m9l1b, ent-training_weap4 |
| Klingon merc, knife | `klingon-m9-merc-knife-*` | `KlnM9/MS_KlnM9_Merc_Batleth.st` | `knife` (melee) | 80 | m9l1a, m9l1b |
| Klingon merc, disruptor | `klingon-m9-merc-disruptor-*` | `KlnM9/MS_KlnM9_Merc_Disruptor.st` | `KlingonDisruptorRifle` (projectile) | 80 | m9l1a, m9l1b, ent-training_weap3, ent-training_weap4 |
| Human merc, pistol | `human-m9-merc-pistol-f*` | `HmnM9/MS_HmnM9_Merc_Pistol.st` | `MercPistol` (projectile) | 30 | m9l1b, ent-training_weap1 |
| Human merc, shotgun | `human-m9-merc-shotgun-m*`, `human-training-shotgun-m1` | `HmnM9/MS_HmnM9_Merc_Shotgun.st` (training one uses the pistol map) | `MercShotgun` (5 pellets, 4 damage, range 960) | 30 | m9l1b, ent-training_weap1, 2, 4 |
| Andorian merc, grenade | `andorian-m9-merc-grenade-m*` | `AndM9/MS_AndM9_Merc_Grenade.st` | `AndorianGrenadeLauncher` | 80 | m9l1a, m9l1b, ent-training_weap2, 4 |
| Andorian merc, rocket | `andorian-m9-merc-rocket-m*` | `AndM9/MS_AndM9_Merc_Rocket.st` | `AndorianPhotonBurst` | 80 | m9l1a, m9l1b, ent-training_weap3, 4 |
| Lurok, Klingon merc boss | `klingon_merc-boss.tik` | `KBKln/MS_KBKln.st` | `KlingonBossTetryon` (0.5 per bullet, range 2500) | 600 | m9l1a, m9l2 |
| Klingon boss rig (crane) | `klingon_boss-crane.tik`, `klingon_tc-boss-crane.tik`; arms `klingon_boss-crane_arm-*` | `KBRig/MS_KBRig_Stage1.st`; arms `KBArm` | `TetryonGatlingGun` | 2400 / 2400 | m9l2 |

`klingon-m2-soldier-batleth-*` (`KlnM2/MS_KlnM2_Soldier_Batleth.st`, `actortype friend`) exist but
no level places or spawns them.

## Romulans

| Type | TIKI | State machine | Weapon | Health gdb | Levels |
|---|---|---|---|---|---|
| M2 rebel, pistol | `romulan-m2-rebel-pistol-*` | `RomM2/MS_RomM2_DisruptorPistol.st` | `RomulanDisruptor` | 40 | m2l2, m11l1a, m11l2a |
| M2 rebel, rifle | `romulan-m2-rebel-rifle-*` | `RomM2/MS_RomM2_DisruptorRifle.st` | `RomulanDisruptorRifle` | 50 | m2l2, m11l1a, m11l2a |
| M10 soldier, pistol | `romulan-m10-soldier-pistol-*` | `RomM10/MS_RomM10_Soldier_DisruptorPistol.st` | `RomulanDisruptor` | 25 | m10l2a |
| M10 soldier, rifle | `romulan-m10-soldier-rifle-*` | `RomM10/MS_RomM10_Soldier_DisruptorRifle.st` | `RomulanDisruptorRifle` | 25 | m10l2a |
| Informant boss | `romulan_informant-boss.tik` | `InfBos/MS_InfBos.st` | `RomulanInfoRifle` | 300 (gdb object `RomulanInformantBoss`) | m10l2b |
| Empty Crown rebel, pistol | `romulan-m11-rebel-pistol-*`, `romulan_stx-commander`, `romulan_rebel-female2`, `romulan_tng-female` | `RomM11/MS_RomM11_Rebel_DisruptorPistol.st` | `RomulanDisruptor` | 75 | m11l1a, m11l2a, m10l2b, m12-end, secret3 |
| Empty Crown rebel, rifle | `romulan-m11-rebel-rifle-*` | `RomM11/MS_RomM11_Rebel_DisruptorRifle.st` | `RomulanDisruptorRifle` | 70 | m11l1a, m11l2a |
| Empty Crown sniper | `romulan-m11-rebel-sniper-*` | `RomM11/MS_RomM11_Rebel_Sniper.st` | `RomulanSniperRifle` (25, range 16000) | 100 | m11l1a, m11l2a |
| Empty Crown grenadier | `romulan-m11-rebel-grenade-*` | `RomM11/MS_RomM11_Rebel_Grenade.st` | `RomulanHandgrenade` | 100 | m11l1a, m11l2a |
| Empty Crown photon | `romulan-m11-rebel-photon-m` | `RomM11/MS_RomM11_Rebel_Photon.st` | none set | 150 | m11l1a, m11l2a |

The M10 outpost guards and commander are `Friend` while the player is disguised; they are listed
in [CHARACTERS.md](CHARACTERS.md). `romulan-handgrenade.tik` (`RomulanHandgrenade`) sets no fire
mode, and the M11 photon rebel has no `useactorweapon`; how those two attack is not established.

## ArenaVM AI status

ARENAVM.md, "AI is a first pass": behaviours with no stand-in hold position; conditions about
things that don't exist yet are false; bullets are instant lines from about chest height, and an
actor weapon that names a projectile launches it; vision range is provisional (`VISION` 1500 units
unless a state machine or the archetype sets it); arms don't aim.

How often and how well they fire comes from the data (November 2026): `torsoAimAndFireWeapon`
plays the volley the gameplay database's `Hold<weapon archetype>` object describes (pre-fire,
aim until the time is up and the shot is clear, `ShotCount` shots or `FireTime`, post-fire), a weapon fires no faster than its own
`shoot` clip runs, and the behaviour's four arguments (fire blind, aim only, repeat, fail without a clear shot) are
read as the DLL does (DLL_TASKS T-01); a bullet strays up to the hold's `spreadx`/`spready` units across and up over the weapon's range
(from the DLL, December 2026: the mercenaries' shotgun up to 17 degrees each way, where an assumed
scale had given 3; projectiles don't stray). Measured with `ARENAVM_TRACE_WEAPON`: in `ent-training_weap1` the shotgun mercenary
`enemy1` fired 243 shots in 12 s before (20 a second) and 41 after (bursts of five 0.2 s apart,
about 1.7 s between bursts); at m2l2's barracks panel the Romulans' fire fell from about 9 shots a
second between them to about 1.2.

Melee fighters (December 2026): bat'leth and knife fighters ask how many of their group already
attack their enemy before closing in, and that question used to be answered wrongly, so they held
back. `DoAttack` with no clip named plays the weapon's own swing (`Melee` in its `Hold` object,
`batleth_combo`, one of its numbered clips at random), whose `melee` events do the harm; reading the
empty name that way comes from the data (derived).

Teammates turn on the player only after eight hits at least 0.75 s apart (`TURN_AGAINST_PLAYER` in
their state machines), which also fails the mission 8 s later (`failmission`). Until December 2026
one stray shot was enough: `ATTACKED_BY_PLAYER` stayed set, where the game clears it at each state
change (gamex86.dll `0x100e9004`, Read).

Alerting and position (November 2026): `groupattack` (in the human and Klingon mercenaries'
machines, among others) now tells the rest of the character's `setgroupid` group of its enemy,
and characters keep to the helper nodes of their own `setnodeid`. In `ent-training_weap1` that
brings the three shotgun mercenaries to the player once the first engages (their combat package
closes in), while the three pistol mercenaries hold their own combat nodes and must be found, as
the map's node sets suggest the lesson intends.

### What each state machine uses that has no stand-in

Produced by scanning every `.st` under each `ai/<Faction>/` folder (with includes) against the
behaviour and condition names `engine/src/arena/script/brain.rs` handles. "Hold" = a behaviour
that runs as hold-position. "False" = a condition that always answers false. `holdposition` itself
is left out, because holding is what it means.

| Folder | Used by | Behaviours that just hold | Conditions always false | Notes |
|---|---|---|---|---|
| `BrgDrn` | Borg drones | `hibernate`, `watch` | `IS_AGGRESSIVE`, `VALID_HIBERNATE_NODE_IN_RANGE` | Alcove exit and "turret mode" branches run since the named actor flags (November 2026). |
| `BrgBos` | Borg boss | `watch` | — | Fights through its four stages, teleports included (December 2026). Its disabled and crippled stages, reached through the script's `disable` and `cripple`, haven't been played. |
| `Lurk` | Lurker | — | — | |
| `Chew` | Chewer | — | — | |
| `Bash` | Basher | — | — | |
| `Crus` | Cruiser turret | — | — | Nothing missing by name. |
| `Quad` | Quadrupeds | — | — | |
| `Pred` | Stalker, crate monster | — | — | |
| `Cmdr` | Commander | `leaptoenemy` | — | No leaps. |
| `Crab` | Crab | — | — | |
| `CrbBos` | Crab boss (secret2) | — | — | |
| `Snak` | Snake boss | — | — | Nothing missing by name; its flame attacks are clip effects, which don't run. |
| `BugMal`, `BugFem`, `BugQen` | Bugs | — | — | |
| `BugNrm`, `BugExp` | Small bugs | `leaptoenemy` | — | Small bugs never leap at the player. |
| `Levi` | Leviathan | — | — | |
| `IdrM6` | M6 Idryll | — | `ENEMY_CAN_SEE_CURRENT_NODE` | No cover. |
| `IdrM8` | M8 Idryll | — | — | The raised shield stops hits from the front until its armour is gone (December 2026, seen in m8l1a); the shatter isn't watched. |
| `KlnM9` | Klingon mercs | — | `ENEMY_CAN_SEE_CURRENT_NODE`, `NOISE_HEARD` | |
| `HmnM9` | Human mercs | — | `NOISE_HEARD` | |
| `AndM9` | Andorian mercs | — | `NOISE_HEARD` | |
| `NasM9` | Nausicaan | — | `NOISE_HEARD` | Blocks the player's bat'leth swings (December 2026, not yet watched). |
| `KBKln` | Lurok | — | `NOISE_HEARD` | |
| `KBRig` | Klingon boss rig | — | — | Its shield, damage and repair stages follow its armour (December 2026, not yet watched). Its two arms are characters of their own, hung from its bones (`attachactor`), and shoot when it tells them to (seen in m9l2, December 2026). |
| `RomM2` | M2 Romulans | — | `ENEMY_CAN_SEE_CURRENT_NODE` | |
| `RomM10` | M10 Romulans | `investigate`, `usealarm` | `ENEMY_CAN_SEE_CURRENT_NODE`, `NOISE_HEARD` | Alarms aren't raised. |
| `RomM11` | Empty Crown | — | `ENEMY_CAN_SEE_CURRENT_NODE` | `SnipeEnemy` (snipers): the sniper faces its enemy for the first argument's seconds, then fires once. The second argument is when the aim stops following (derived); the last three move the aim aside by up to twice their value on each axis, so the first shot can miss on purpose (gamex86.dll `0x10046744`; December 2026). |
| `InfBos` | Informant boss | `usealarm` | `REGION_DAMAGED` | |

A creature's own projectiles come from its clips' `proj tag projectile tags arc speed offset lead
spread` events (gamex86.dll `0x100c06f0`, December 2026): fired from the tag at its current enemy,
at the event's speed or else the projectile's, turned aside by `offset` degrees, and lobbed if
`arc`. `lead` aims ahead of the player only; other characters' speed isn't kept.

A streaming weapon (`loopfire`, and `every shoot` in its firing clip) fires a bullet every server
frame, 20 a second, for as long as the clip it was set firing in goes on (December 2026; that the
clip's end stops it is assumed). The tetryon guns of the Klingon boss, in the rig and on foot, and
the bridge crew's phasers in m6 are the only ones characters are given. Only the rig's is watched.

Other gaps that apply to every enemy:

- Pain reactions are mostly missing: `PAIN`-type conditions are true only after a hit, and
  bone, region and damage-type conditions are false (ARENAVM.md).
- Health and `visiondistance` come from the `archetype` in `gameplay.gdb` (the Stalker has 1800,
  not its TIKI's 40). Its `fov` is used too (December 2026):
  the whole angle, 360 meaning all round, and 150 when nothing gives one (gamex86.dll `0x101195ac`).
  Most entries say 360, so those enemies notice the player behind them; the Romulan guards have 75
  to 120. `playerhatemodifier` isn't used.
- Being hurt sets three conditions until the next state (gamex86.dll `0x100d5fb0`, December 2026):
  `SMALL_PAIN` for any hit; `PAIN` for one of `painthreshold` (20) or more, and by chance for a
  lesser one, in proportion; and `SHOW_PAIN`, which most characters flinch at. That one comes at
  most once in `setminpaintime` (1 s), always when 2.5 s have passed without it, and in between by
  the archetype's `PainChance` for the damage type. What an archetype leaves out comes from the
  general `PainChance` object: mostly 1, but 0.65 for the rifles, 0.45 for electricity and 0.02
  for the phaser. Before, every hit made
  everyone flinch.
- `globalstate` (13 files: Borg drones, lurkers, crabs, bashers, quadrupeds, the commander, the
  Leviathan, the Borg and crab bosses) is read since December 2026. Most hold only the flinch.
- `immortal` characters lose health like others but stop at 1; `nodamage` and `god` stop harm.
- `damagemodifier` scales harm by who did it (`actortype`, `targetname`, `name`, `tikiname`,
  `group`) or by its `damagetype`, since December 2026 (gamex86.dll event `0x104d8a40`); most
  friends take none from the player. Its last two arguments, for pain, aren't used. A friend shot
  by the player or its own side no longer turns on them (assumed, not read from the DLL).
- `--arena-script-check` counts AI commands from scripts that aren't implemented: `remove` (3),
  `setmyarmormultiplier` (3). `flags` (`+notarget` and the like) is handled since
  November 2026.
- Named actor flags (`setactorflag`, `setturretmode`, `disable`, `cripple`, `in_alcove`,
  `notifyothersatdeath`), `OTHER_DIED`, `ACTOR_FLAG` and the cone of fire follow the game DLL's
  rules since November 2026; see [DLL_GAP_ANALYSIS.md](DLL_GAP_ANALYSIS.md).
- The check's 90-second run left 32 characters fighting at the end, and the standing player took
  6326 damage in total, most in `ent-training_weap1` (3548) and `ent-training_weap3` (2778).

## Sources

- TIKIs `models/char/*.tik`, `models/aidata/**`, `models/actorweapons/*.tik`, with includes.
- `ai/**/*.st`, `global/BehaviorPackages.txt`, `global/gameplay.gdb`.
- Entity lumps `ef2data/ents/*.ent` (regenerated set), level scripts and includes, `cin/*.cin`.
- `loc/Eng/stringresource/globalstrings.loc` (scan names, loading texts; paraphrased).
- `--arena-script-check` output; `engine/ARENAVM.md`; `engine/src/arena/script/brain.rs`,
  `actors/mod.rs`, `script/acting.rs` (read only).
