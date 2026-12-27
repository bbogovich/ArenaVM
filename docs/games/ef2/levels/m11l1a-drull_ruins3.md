# Drull Ruins 3, part 1 (`m11l1a-drull_ruins3`)

| | |
|---|---|
| Part of | [Mission 11](mission-11.md), level 1 of 4 |
| Reached from | [`ent-deck7a`](ent-deck7a.md) on the last Enterprise visit (`maps/igm8/ent-deck7a-mission8.scr` spawns a `trigger_changelevel` to this map) |
| Leads to | [`m11l2a-drull_ruins3`](m11l2a-drull_ruins3.md), through a `trigger_changelevel` the script spawns at the end of the closing scene |
| Script | `maps/m11l1a-drull_ruins3.scr`, with `maps/m11/m11l1a_dialog.scr`, `m11_groupSpawn.scr`, `m11_beamInAmmo.scr` and the global scripts |
| ArenaVM status | Plays through from start to exit by a recorded route, with a player who can die (2 of 4 plays, 26 December 2026). |

## What happens

A lava-world level fought against Romulan rebels, with Korban as an immortal teammate.

1. The level opens on a fly-by of the Enterprise (`EntIntro`, camera path `m11l1a_EntPath`) with
   the stardate shown, then the `.cin` scene `m11l1a_chell` (`m11l1a_chelldeath`), about 41
   seconds. Objective `FindEntrance` is shown.
2. Munro and Korban push through the ruins. Rebel groups appear by trigger (groups 100, 101,
   200, 300, 400–404), several of them beaming in with a Romulan transporter effect
   (`AIShowGroup`).
3. Six sniper towers (1, 2, 4, 5, 6, 7; tower 3 was cut, per a comment in the script) can be shot
   down. Each has two damage triggers of 1000 health (`towerNRemove`); `collapseTower` plays the
   collapse, kills that tower's snipers and, for tower 2, also blows the barricade door. A
   targeting marker shows over a tower while the player is within 2000 units of it.
4. Killing group 300 runs `ActivateQuad`: an elite quadruped (`char/alien-type3-quad-elite.tik`)
   breaks through a door, waiting until the player faces it.
5. A trigger near (-2546, -3086, 334) plays the `m11l1a_korbandeath` scene; Korban is removed from
   the level and groups 600–602 beam in.
6. A trigger at (5768, 264, 224) (`blockCave`) seals the cave behind the player and starts a wave
   fight: group 666, then 667.
7. When group 667 is dead, `commanderBattle` stages a scene of an alien commander rising on a
   platform, then starts the fight and shows objective `DefeatAlienCommander`.
8. The commander's death thread, `finalCinematic`, completes the objective and plays the closing
   scenes: Romulan warbirds decloak, the `.cin` `m11l1_romgen` plays, Picard and allied Romulans
   appear, and Munro opens the entrance door with the tricorder and runs inside. The script then
   spawns a `trigger_changelevel` to `m11l2a-drull_ruins3`.

Weapons, started directly: tricorder, phaser, burst rifle, Attrexian lightning gun, grenade
launcher, tetryon gatling, photon burst and sniper rifle, with the structural-integrity and
air-strike view modes (`globalLoadout_m11l1a_drull_ruins3`).

## Characters

| Character | TIKI | Role |
|---|---|---|
| Korban | `char/hazardteam_kourban.tik` | Teammate, immortal, with context dialogue |
| Romulan rebels | `char/romulan-m11-rebel-*.tik` (pistol, rifle, grenade, photon lance, sniper) | Enemies, about 55 placed, mostly in numbered groups |
| Elite quadruped | `char/alien-type3-quad-elite.tik` | Spawned by `quadSpawner` in `ActivateQuad` |
| Alien turret | `char/alien-type2b-cruiser-turret.tik` | Spawned by `tower1Part8` when tower 1 falls |
| Alien commander | `char/alien-type5-commander.tik` (`commander`) | Boss. Placed hidden on `commanderPlat` at (6528, -2752, 256), scaled 1.5, AI off until the fight |
| Allied Romulans | `romulanTeam` (group 777), `romulanRebelTeam` (group 888) | Hidden until the closing scenes |
| Picard, Romulan commander | `char/starfleet_picard.tik`, `char/romulan_stx-commander.tik` | Closing scenes only |

`precacheBasher` and `precacheQuad` are placed far outside the level only to load those models;
`main` removes them.

## Exits, gates and secrets

| What | Where | Notes |
|---|---|---|
| Exit | Script, `endFinalCinematicBattle` | Spawns and fires a `trigger_changelevel` to `m11l2a-drull_ruins3`. Only reached from the commander's death thread |
| `trigger_exit` | (5212, 244, 156) | Marks the end area |
| Entrance door | `entranceDoor`, locked in `init` | Unlocked only in the closing scene |
| Cave door | `puzzle_object` `caveDoorPuzzle` (tricorder, 2 s) or shoot `caveDoorTrigger` (300 health) | Either opens the cave |
| Barricade door | `puzzle_object` `barricadeDoorPuzzle` (tricorder, 2 s), shoot `barricadeDoorTrigger` (300 health), or bring down tower 2 | Any of these opens it. Tower 7 also targets `spawnBarricadeWaveTrigger`, which fires `romulanSpawner3/4/6`; the map has no entities of those names |
| Secret weapon | Trigger at (-4420, -6052, 2) | `secretWeaponFound` gives the Romulan rad gun and sets `game.secretWeapon_RomulanExperimental` |
| Secrets | Five `trigger_secret` | Four sit by the golden starships; the `ecentaur` one is behind a structural-integrity rock (`secretRock1`) at (2022, 1639, -133). The fifth is at (-4980, -2864, 136) |
| Golden starships | `secret_goldenstarship_excelsior`, `_ecentaur`, `_constitution`, `_akira` | Collectibles |
| Ammunition | `beamInFedAmmo` triggers | Federation ammunition beams in at `federationSpawnerN` |

## ArenaVM status

- `scripts/drives/ef2/m11l1a-drull_ruins3.drive` plays the whole level through the real game loop, 2 of 4 plays with a
  player who can die: the opening, the barricade shot open, Korban's scene, the western ridge, the elite quadruped's
  hall, the cave door shot open, both waves of the last arena, the commander, and on to `m11l2a`.
- **The way.** Two platforms over the lava sink under the player (`func_sinkobject`), slowly at first (some 7 units in the first
  half second, 110 in three), and stay where they are left; jump onto the first from the
  ledge to its north. The cave door, once shot open, keeps one of its two leaves: the way through is on the left (its
  script removes only `caveDoors`, not `caveDoors0`).
- **The last arena.** The second wave ends only when the grenadier in tower 6 at (5892, -1860, 528) is dead; they can be hit
  from (6000, -1200). The commander has 2,500 health. Three large Idryll crates at the arena's north end fill the
  Attrexian rifle, which does it. A player who can die, standing still, lasted 14 seconds against the commander; the
  route fights it beside the health console at (7073, -1787), six seconds' fire and three at the console in turn.
- The closing scenes play out whole, or can be skipped. Allied Romulans and rebels fight round the place where the
  player stands, who can't be hurt while a stand-in plays their part.
- The Federation ammunition beams in and can be picked up.
- The towers' brushes aren't solid (spawn flag 1), and their snipers stand on them all the same: a character at rest
  keeps the ground it started on.
- Not looked at: the towers' collapse, the tricorder puzzles and the secrets.

## Sources

Read from the player's own data at run time: the map's entities, the level script, and the
objective and dialogue text under `loc/eng/`. No dialogue or script bodies are copied here.
