# Elite Force II: items, terminals, secrets and puzzles

Pickups, wall terminals, collectibles, secrets and puzzle objects in the single-player levels.
Counts are from the regenerated entity lumps (`ef2data/ents/*.ent`); amounts are from the item and
terminal TIKIs. Weapons and the tricorder's view modes are in [WEAPONS.md](WEAPONS.md).

## Pickups

| Item | Classname | TIKI | TIKI `classname` | Gives |
|---|---|---|---|---|
| Small hypospray | `item_health_small-hypospray` | `models/item/health_small-hypospray.tik` | `Health` | 25 health |
| Large hypospray | `item_health_large-hypospray` | `models/item/health_large-hypospray.tik` | `Health` | 50 health |
| Small shield | `item_armor_small-shield`, `item_sp_armor_small-shield` | `armor_small_shield.tik`, `sp_armor_small_shield.tik` | `BasicArmor` | 10 armour |
| Medium shield | `item_armor_medium-shield` | `armor_medium_shield.tik` | `BasicArmor` | 50 armour |
| Large shield | `item_armor_large-shield`, `item_sp_armor_large-shield` | `armor_large_shield.tik`, `sp_armor_large_shield.tik` | `BasicArmor` | 100 armour |
| Plasma cell, small / large | `item_ammo_plasma-small` / `-large` | `ammo_small.tik` / `ammo_large.tik` | `AmmoEntity`, `name Plasma` | 10 / 50 |
| Federation ammo, small / large | `item_ammo_fed-small` / `-large` | `ammo_fed_small.tik` / `ammo_fed_large.tik` | `AmmoEntity`, `name Fed` | 50 / 150 |
| Idryll ammo, small / large | `item_ammo_idryll-small` / `-large` | `ammo_idryll_small.tik` / `ammo_idryll_large.tik` | `AmmoEntity`, `name Idryll` | 50 / 150 |

The loadout script's own armour constants (`ARMOR_SMALL` 50, `ARMOR_MEDIUM` 100, `ARMOR_LARGE`
150) differ from the pickups; they are used only by the test loadout. Powerups, holdables, runes,
CTF and `item_mp_*` items occur only in the multiplayer maps.

Besides the placed items, two scripts spawn items: `maps/m11/m11_beamInAmmo.scr` (small and large
Fed ammunition) and `ef2_minigame2.scr` (ammunition, hyposprays and a large shield).

## Health and energy terminals

Wall terminals have TIKI `classname Dispenser`. Every one in the data has
`dispenser_maxamount 200`, `dispenser_rate 40` and `dispenser_instant`; there are no armour
terminals.

| Terminal | Classname(s) | `dispenser_type` / subtype | Extra |
|---|---|---|---|
| Borg health / energy | `enviro_borg-sphere_terminal_health` / `_energy` | `health` / `ammo` `Plasma` | `dispenser_regenrate 5` |
| Enterprise health / energy | `enviro_enterprise_health-console` / `energy-console` | `health` / `ammo` `Plasma` | |
| Attrexian health / energy console / energy dispenser | `enviro_attrexian_health-console`, `energy-console`, `energy-dispenser` | `health`; `ammo` `Plasma`; `ammo` `Idryll` | |
| Idryll (ruins 1, 2, 3) | `enviro_drull{1,2,3}_console_health-console`, `energy-console`, `energy-dispenser` | `health`; `ammo` `Plasma`; `ammo` `Idryll` | the `-boss` variants in ruins 3 have `dispenser_regenrate 5` |
| Klingon health / energy | `enviro_klingon_health-console` / `energy-console` | `health` / `ammo` `Plasma` | |
| Romulan health / energy | `enviro_romulan_health-console` / `energy-console` | `health` / `ammo` `Plasma` | |

## Golden starships

Hidden golden ship models, TIKI `models/item/gs_*.tik` (`classname SecretItem`,
`archetype goldenStarShip`, scale 0.05), placed as `secret_goldenstarship_<ship>`. Ten ship
shapes: Akira, Centaur, Constitution, Excelsior, Galaxy, Idryll capital ship, Intrepid, Nebula,
Romulan warbird, Sovereign. The single-player levels place **75**. Per level they are in the
table below.

Not counted there: each Enterprise deck (7a, 7b, 7c, 8, 11) has a `func_spawn` named
`secretSpawner` with a golden ship model, which no script triggers (the IGM 1 script that might
have has the line commented out); m3l1a has two `func_spawn` ship models used for a scripted
"starfish" effect, and m3l2 a `script_model` of the Sovereign (`transporterSecretStarshipModel`).
What they unlock is in the data: the Secrets screen (`menu_secrets.urc`) shows the count from the
setting `g_secretCount` and greys out each secret map below 10, 20, 35, 45, 60 and 70 ships, and
the main menu shows its Secrets button from 1. How the original counts is in the executable;
ArenaVM counts each ship once, by level and place, across every game played (see ARENAVM.md).

## Secrets

- **`trigger_secret`**: 81 brush triggers across the single-player levels (table below). Two run
  a thread (`secretLurkerRunts` in m5l2b is one). They mark found secret areas; ArenaVM counts
  each once and shows the level's found and total on the objectives and level-exit screens
  (`playerstat secretsfound`, `secretstotal`), taken to mean these areas rather than the ships.
- **Secret weapons**: I-Mod, Idryll staff and Romulan rad gun, kept through `game.secretWeapon_*`
  variables; see [WEAPONS.md](WEAPONS.md).
- **Secret levels**: the Secrets screen loads, in its order, `secret1`, `secret2`,
  `ef2_minigame2`, `zoo1`, `secret3` and `testmorph`, unlocked by golden starships (above).
- **Concept-art pictures**: 14 `Secret` objects in `global/gameplay.gdb`
  (e.g. `StalkerSecretPic`, `AttrexianRifleSecretPic`) with scan text about the game's design.
  Where they are shown is not established.
- **Deck 8 secret room**: IGM 8 unlocks `secretDoor` and seats Picard and a Romulan at a chess
  board with alien pieces (`setupSecretRoom`).
- **Keypad codes**: deck 7a's tricorder keypads (`tricorderPuzzelUsedMunro`, `...Jurot`) end in a
  "secret" message (`$$WowSecret$$`).

## Per level

Health S/L = small/large hyposprays. Armour S/M/L = small/medium/large shields (including the
`item_sp_*` versions). Terminals count health and energy separately. Levels with none of these
are left out.

| Level | Health S/L | Armour S/M/L | Ammo Plasma/Fed/Idryll | Health terminals | Energy terminals | `trigger_secret` | `puzzle_object` | Golden starships |
|---|---|---|---|---|---|---|---|---|
| `ent-training1` | — | — | — | — | — | 1 | 1 | 1 |
| `ent-training2` | — | — | — | 1 | — | — | — | — |
| `ent-training3` | — | — | — | — | — | — | 8 | — |
| `m1l1a-borg_sphere` | — | — | — | — | — | — | 1 | 1 |
| `m1l1b-borg_sphere` | — | — | — | 1 | 1 | 1 | 2 | 2 |
| `m1l1c-borg_sphere` | — | — | — | 1 | 1 | — | — | — |
| `m1l2a-borg_sphere` | — | — | — | 1 | 1 | — | 1 | — |
| `m1l2b-borg_sphere` | — | — | — | 1 | 1 | — | 2 | — |
| `m1l2c-borg_sphere` | — | — | — | 1 | 1 | — | 1 | — |
| `m1l3-borg_boss` | — | — | — | 2 | 2 | — | 3 | — |
| `m2l2-sfa` | — | — | — | 1 | 1 | — | 1 | — |
| `m3l1a-forever` | — | 0/0/1 | — | — | — | 3 | 3 | 3 |
| `m3l1b-forever` | — | — | — | — | — | 2 | 2 | 3 |
| `m3l2-forever` | — | 0/0/1 | — | 1 | 2 | 1 | — | 3 |
| `m4l1a-attrexian_station` | — | — | 0/0/2 | 4 | 5 | 3 | 2 | 6 |
| `m4l1b-attrexian_station` | — | — | 1/0/5 | 3 | 4 | — | — | — |
| `m4l2b-attrexian_station` | — | — | 0/0/4 | 2 | 3 | 1 | 1 | — |
| `m5l1a-drull_ruins1` | — | — | — | — | — | 1 | — | 1 |
| `m5l1b-drull_ruins1` | — | — | 0/0/6 | 4 | 4 | 5 | 1 | 5 |
| `m5l2a-drull_ruins1` | — | — | 0/0/1 | 1 | 1 | 1 | — | — |
| `m5l2b-drull_ruins1` | — | 1/0/0 | 0/0/8 | 2 | 2 | 8 | 1 | 4 |
| `m5l2c-drull_ruins1` | — | 4/0/0 | 0/0/1 | 2 | 4 | 4 | — | 2 |
| `m6-deck8_redalert` | — | — | — | 3 | 3 | — | — | 2 |
| `m6-deck16_engineering` | — | — | — | 1 | 3 | — | 2 | 1 |
| `m6-deck1_bridge_redalert` | — | — | — | 1 | 1 | — | — | 1 |
| `m6-exterior` | — | — | — | — | — | — | 3 | — |
| `m7l1a-attrexian_colony` | — | 0/0/1 | 0/2/9 | 3 | 2 | 8 | 1 | 2 |
| `m7l1b-attrexian_colony` | 0/2 | 0/0/3 | 2/9/8 | 6 | 6 | 5 | 3 | 2 |
| `m7l2a-attrexian_colony` | — | — | 0/1/2 | 2 | 2 | 2 | — | 2 |
| `m7l2b-attrexian_colony` | — | — | 0/2/5 | 6 | 6 | 4 | 1 | 2 |
| `m7l2c-attrexian_colony` | — | — | 0/2/2 | 3 | 3 | 2 | — | 2 |
| `m8l1a-drull_ruins2` | 1/2 | 0/0/1 | 0/5/7 | 1 | 1 | 1 | — | 2 |
| `m8l1b-drull_ruins2` | — | — | 0/4/2 | 3 | 3 | 1 | 2 | 1 |
| `m8l2a-drull_ruins2` | — | — | 0/0/4 | 2 | 2 | 1 | — | 1 |
| `m8l2b-drull_ruins2` | — | — | 0/1/4 | 2 | 2 | 1 | 1 | 2 |
| `m9l1a-klingon_base` | — | — | — | 2 | 2 | 4 | — | 4 |
| `m9l1b-klingon_base` | — | — | — | 1 | 1 | — | — | — |
| `m9l2-klingon_base` | — | — | — | 1 | 3 | — | — | — |
| `m10l1-romulan_installation` | — | — | — | 4 | — | 4 | 5 | 5 |
| `m10l2a-romulan_installation` | — | — | — | 4 | — | 3 | 6 | 4 |
| `m10l2b-romulan_installation` | — | — | — | 2 | — | 1 | — | 1 |
| `m11l1a-drull_ruins3` | — | — | 1/0/14 | 6 | 5 | 5 | 2 | 4 |
| `m11l2a-drull_ruins3` | — | — | 0/0/5 | 4 | 5 | 4 | — | 3 |
| `m11l3a-drull_ruins3_boss` | — | — | 0/0/6 | 5 | 4 | 3 | 2 | 3 |
| `m11l3b-drull_ruins3_boss` | — | — | 0/0/4 | 5 | 5 | 1 | — | — |
| `ent-deck7a` | — | — | — | — | — | — | 12 | — |
| `ent-deck7b` | — | — | — | — | — | — | 1 | — |
| `ent-deck8` | — | — | — | 1 | 1 | — | — | — |
| `secret3` | — | — | — | 2 | 2 | — | — | — |
| `ef2_minigame2` | — | 0/0/1 | — | — | — | — | — | — |

## Puzzles

A `puzzle_object` is a usable object the player holds the use key on, usually with the tricorder
(`puzzleobject_itemtouse`), for `puzzleobject_timetouse` seconds; then its
`puzzleobject_solvedthread` runs. Other keys: `puzzleobject_itemusedthread`,
`puzzleobject_canceledthread`, `puzzleobject_failedthread`, `puzzleobject_timerHudName`. Their
threads often start one of the three tricorder minigames, from `maps/global_scripts/`:

Pressing use on one makes the player draw the item, as the `use` command would, and the item stays
in hand when the puzzle is solved, cancelled or fails (gamex86.dll `0x102d3ee8`, `0x102d3d3c`,
`0x102d3c0c`, `0x102d3adc`). In the original the item then has to be used on the puzzle; ArenaVM
does that too while use is held.

| Minigame | Script | UI | What the player does (from the script names) | Levels that run it |
|---|---|---|---|---|
| Keypad | `global_tricorderKeypad.scr` | `tri_keypad` | Enter a code of up to 9 digits; the code is set per puzzle (`globalTricorderKeypad_SetSecretCode`), sometimes randomised; a flag marks codes the player has scanned (`SetScannedCodeFlag`) | ent-deck7a (3), m6-deck16, m7l1a, m10l1, m10l2a |
| Route | `global_tricorderRoute.scr`, `global_tricorderRouteData.scr` | `tri_route` | Route power from 1–3 sources to 1–3 destinations through a grid defined row by row (`SetNextRow`) | m2l2 (preset `RouteData_Medium1`), m3l1a (3), m3l1b (2), m4l1a, m4l2b, m6-deck16, m7l1b (2), m7l2b (2 defined, 1 run) |
| Modulation | `global_tricorderMod.scr` | `tri_mod` | Match waveforms over a set number of waves (`SetNumWaves`), parameters randomised | m1l1b (2), m1l2a, m1l2b (2), m1l2c, m5l1b, m5l2b, m6-deck8, m8l1b, ent-deck7b (IGM 2) |

Counts in brackets are `..._Run` calls in the level's own script.

## ArenaVM status

From [ARENAVM.md](../../../ARENAVM.md) and the engine source (`script/arsenal.rs`,
`script/world.rs`, read only). Points marked "source" were read from the code, not seen in a run.

| Feature | Status |
|---|---|
| Health and ammunition pickups | Work (0.8.0): TIKI classnames `Health` and `AmmoEntity` are recognised. |
| Armour pickups | Armour exists (0.8.0), but `pickup_of` accepts only the classnames `armor`, `armorentity` and `shieldarmor`; the game's shields are `BasicArmor`, so they appear not to be picked up (source). |
| Health terminals | Work (0.8.4). `dispenser_instant` is taken to mean one press runs it until the player is full or it is empty. |
| Energy terminals | `dispenser_type ammo` falls through to the health branch in `tick_dispensers`, so they appear to give health rather than ammunition, and stop at 100 health (source). `dispenser_subtype` and `dispenser_regenrate` aren't read. |
| Ammunition pools | One provisional limit, 400 per pool. |
| Golden starships | Their classname is not `item_*` and `SecretItem` isn't a class `pickup_of` knows, so they appear to be placed as props that can't be collected (source). |
| `trigger_secret` | Treated as an ordinary touch trigger: it fires its thread or target, nothing is counted (source). |
| Puzzle objects | Holding the use key on one solves it after its time. One with no time to hold for starts its minigame. |
| Tricorder minigames | `tri_keypad`, `tri_route` and `tri_mod` run, from the game's own scripts. With "Play the tricorder's puzzles" off in Game Options, holding use solves them instead (3 s). |
| Branching dialogue | Runs: the game's choice screen, and the chosen option's thread. |
| Secret levels | Load with `--map`; how the original reaches them is not established. |

## Sources

- Entity lumps `ef2data/ents/*.ent` (regenerated set).
- `models/item/*.tik`, `models/enviro/*_console*.tik`, `*_dispenser*.tik`, `*terminal*.tik`.
- `maps/global_scripts/global_tricorder*.scr`, `global_playerLoadout.scr`, level scripts.
- `global/gameplay.gdb`, `global/objectiveslist.txt`, `global/leveldefs.txt`,
  `loc/Eng/stringresource/globalstrings.loc` (paraphrased).
- `engine/ARENAVM.md`; `engine/src/arena/script/arsenal.rs`, `script/world.rs`.
