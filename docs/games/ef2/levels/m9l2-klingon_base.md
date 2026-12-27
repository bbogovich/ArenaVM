# Klingon base: the boss arena (`m9l2-klingon_base`)

| | |
|---|---|
| Part of | Mission 9 (Klingon base), level 3 of 3. See [Mission 9](mission-09.md) |
| Reached from | [`m9l1b-klingon_base`](m9l1b-klingon_base.md), arriving at the `info_player_start` named `m9l1b-to-m9l2` (1152, 512, 0) |
| Leads to | [`ent-deck1_bridge`](ent-deck1_bridge.md), after the closing cinematic. Sets `game.globalMissionEnterprise` to 7 |
| Script | `maps/m9l2-klingon_base.scr` (about 4,600 lines, mostly boss logic), with global scripts for loadout, maths, cinematic effects, accelerated movement and archetypes |
| ArenaVM status | Plays through from the intro to the bridge (25 December 2026) by the recorded route `scripts/drives/ef2/m9l2-klingon_base.drive`, three of three, with a player who can't die. One who can won 8 of 10 (26 December 2026), fighting from the south corridor, going round until the boss falls and using the one health console in the ten seconds the rig is down; at any other time the rig comes to hover over whoever stops there. |

## What happens

The whole level is one boss fight in a circular docking arena with four airlocks.

1. **Intro.** The player is frozen. The armature cinematic `m9l2_klingboss` shows Omag and the
   Klingon mercenary boss with a crane rig and a shuttle. A side thread
   (`cinematicArm_Intro_OmagAirlock`) cycles airlock 4's warning lights and doors during it. The end
   thread shows the boss rig (`boss_rig`, a crane the boss controls), returns control, shows
   `DefeatKlingonBoss` with the marker on the rig, retracts the dock and starts two think loops
   (`bossThink_StateEvalLoop`, `bossThink_AttackEvalLoop`).
2. **The rig.** The rig rotates around the arena's centre (`boss_rig_mover`) and attacks with a
   scanning beam (`arenaScan_*`, damage to the player inside the beam), flame bursts from wall
   doors (`arenaFlameburst_*`: 10 health every half second within 392 units of the centre, brought on by 20 counts
   spent within 400 of it, so the corridors are the place to fight from), and airlocks that open under the player (`arenaAirlock_*`). Shots take
   its armour (250) and its health (2,400) alike. When the armour is gone it breaks down
   (`bossAI_EnterRepairState`) for ten seconds, or until it takes more than 20 further harm, and only then can
   the vent be used on it, through two switches. `switchMoveBoss_Trigger` at
   (1152, 941, 64) drives the rig toward the vent while it is broken down
   (`bossGet_PlayerCanPosition`; the lamp `switchMoveBoss_IndicatorLight` over it is lit then), and `switchActivateVent_Trigger` at (1152, 1358, 60) fires the
   vent (`arenaVent_Fire`), which recharges afterwards. The burning vent
   does 500 harm, once, while the rig sits over `bossVentSpot`. After a stage change the rig comes back
   with only 10 armour. Shot before it is itself again, it breaks down without the script taking notice, so
   the lamp stays dark until the next time.
3. **Phases.** The rig's state machine runs `bossAI_EnterPhase2`, `3` and `4` as its stage rises.
   Each phase change plays a short scene (`cinematicStageChange_*`) and sets new timings for the flame
   bursts and scan beam; phase 2 adds the scan attack, phase 3 turns flame bursts off (the airlock attack
   for phase 3 is switched off in the script). At phase 4 the rig is finished and the boss gets up
   on foot (`cinematicStageChange_LurokGetup`): the marker moves to `boss_merc`.
4. **On foot.** The boss (`boss_merc`) fights the player directly with a tetryon weapon. Its death
   (`bossThink_MercDeath`) completes `DefeatKlingonBoss`. Munro, Picard and Sydney then speak over
   the radio (placed actors `munro`, `picard`, `sydney`), each line checked against the player
   still being alive.
5. **End.** The armature cinematic `m9l2_munro` plays with Munro and the boss, and the arena's
   airlock door opens. The end thread changes level to `ent-deck1_bridge` with mission number 7.

Falling into any of the four open airlock shafts fires `cinematicDeathAirlock` (triggers at
(480, 480, -576), (1824, 480, -576), (1824, 1824, -576), (480, 1832, -576)): Munro is blown into
space and the mission fails.

## Characters

| Character | TIKI | Role |
|---|---|---|
| Klingon boss, rig | `char/klingon_boss-crane.tik` (`boss_rig`), `char/klingon_tc-boss-crane.tik` (`boss_rig_cinematic`) | Phase 1 to 3 |
| Klingon boss, on foot | `char/klingon_merc-boss.tik` (`boss_merc`, and `cinematicMerc` for the scenes) | Phase 4. Script thread names call him Lurok |
| Munro, Picard, Sydney | `char/hazardteam_munro.tik`, `char/starfleet_picard.tik`, `char/hazardteam_sydney.tik` | Radio voices after the fight |
| Omag | In the intro cinematic only | |

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Start | `info_player_start` `m9l1b-to-m9l2` (1152, 512, 0) | |
| Exit | Script, `cinematicArm_End_ArmEnd` | To `ent-deck1_bridge`, mission number 7 |
| Fail | `cinematicDeathAirlock`, four triggers | Falling into an airlock |
| Unused | `trigger_useonce` at (-63, 3764, -240), thread `RestoreLiftPower` | The script has no thread of that name |

No secrets or golden starships in this map.

## ArenaVM status

- `--arena-visit-check m9l2-klingon_base` (staged: the player is moved from trigger to trigger;
  not a play-through): the first trigger it moved the player into was one of the airlock death
  triggers, during the intro. The check stopped at 45 s with 4 triggers left and 7 threads
  waiting: the intro's airlock and dock-retract moves (`cinematicArm_Intro_OmagAirlock`,
  `arenaBossDock_CinematicRetract`, three accelerated moves) and the two switch-use waits. No
  mission failure was reported. The staged check does not use the switches or fight, so it says
  little about the boss.
- `--arena-script-check` with `ARENAVM_TRACE`: the intro cinematic plays from 2 s; 3 characters
  were fighting at the end; the standing player took no damage in 90 s. That was before
  December 2026, when the rig neither saw all round (`fov 360`) nor had its two arms. Since then a
  test run shows it fighting from the end of the intro, its arms shooting (10 a hit): a player who
  stands still is dead 5 s later.
- Played in December 2026: breakdown, both switches, the burn, all three stage changes with their scenes,
  the boss on foot (600 health, seven shotgun blasts) and the closing scene.
  A bolt that hits bursts at the player's eyes and whitens most of the screen for about a second; the
  effect's data is followed, but it hasn't been compared with the game. The rig's own gun
  (`StationaryFireCombat`: aim, then fire for 1.5 to 2 s) lands 5 or 6 bullets of 0.5 in that time.

## Sources

Read from the player's own data: the level script, the map's entity lump, the boss rig's state
machine, the cinematic definitions `cins/m9l2_klingboss.cin` and `cins/m9l2_munro.cin`, and the
objective list. No dialogue or script bodies are copied here.
