# Other maps

Four maps that are neither campaign levels nor multiplayer arenas. Three are bonus maps on the
main menu's Secrets page (`loc/Eng/ui/menu_secrets.urc`), each unlocked by the number of secrets
found (cvar `g_secretCount`); the fourth appears to be a developer leftover. The other bonus maps
on that page have their own notes: [`secret1`](secret1.md), [`secret2`](secret2.md),
[`secret3`](secret3.md).

The visit-check results below are from `--arena-visit-check`, a staged check that moves the player
trigger to trigger; it is not a play-through.

## `blackbox`

| | |
|---|---|
| What it is | Appears to be a developer test or placeholder: a single box textured `common/black`, with only a `worldspawn` and an `info_player_start` |
| Reached from | Nothing found. No script, menu, level definition (`global/leveldefs.txt`) or other text file in the game data names it |
| Script | None |
| Visit check | Refuses: `ArenaVM: no script`. `--arena-check` loads it (24 vertices, 6 surfaces, 2 entities) |

## `ef2_minigame2`

| | |
|---|---|
| What it is | A bonus mini-game ("Secret map 3" on the Secrets page, unlocked at 35 secrets). The player plays as Korban (`char/dm_kourban.tik`) with a bat'leth, in the rain, seen through fixed cameras that follow the player (`setCamera1..4` triggers switch between them). After `firstCombatRoom_start`, enemies beam in at random points, faster as time goes on, until a 120 s timer runs out after the last speed-up; pickups beam in throughout. Objective `minigameObjective` |
| Reached from | Secrets page (`map ef2_minigame2`); listed in `global/leveldefs.txt` |
| Script | `maps/ef2_minigame2.scr` |
| Characters | A lurker, chewer, basher, predator and a crate monster (`char/secret-cratemonster.tik`) are placed; more are spawned by 21 `func_spawn` entities |
| Visit check | Shows the objective, walks the camera triggers and `firstCombatRoom_start`, then stops at 52 s with 6 triggers left. The waiting threads are the spawn loops (`randomSpawn`, `randomPickerTimerThread`, `doItemSpawn`). Pickups use `spawnnow` on models with no skeleton, named from inside `models/` (`item/ammo_large.tik`), which ArenaVM refused until November 2026, so `doItemSpawn` kept retrying; they now spawn, are drawn and can be picked up. There is no exit; the game appears to end it when time runs out or the player dies (not established) |
| ArenaVM status | Playable in part (November 2026): with a camera cued and the player not frozen, the player is drawn in their model (running or standing), fights, and has the HUD; the cameras `watch` the player and the triggers switch them (`ARENAVM_WALK="2 30"` walks through the first switch at 5 s). Movement is relative to the player's own facing, not the camera's; the script's `forceMoveType secret` isn't known. Pickups beam in, are drawn and can be picked up |

## `zoo1`

| | |
|---|---|
| What it is | A bonus gallery ("Secret map 4", unlocked at 45 secrets; level name `$$Zoo1$$`). Fourteen picture panels (`script_object`s such as `stalker_pic`, `commander_pic`) are made targetable and given archetypes, so scanning one with the tricorder appears to show a caption for it. The player gets only the tricorder (`globalLoadout_zoo1`) |
| Reached from | Secrets page (`map zoo1`); listed in `global/leveldefs.txt` |
| Script | `maps/zoo1.scr` |
| Exit | `trigger_useonce` at (52, 980, 205) runs `end_level`, which sends `disconnect` |
| Visit check | Walks into `end_level` at 0.1 s (it is the only trigger), then stops at 45 s with no triggers or threads left. `end_level` ran, but the check doesn't count `disconnect` as a level end |
| The "empty space" | The player stands on the floor (feet at z 80), but the room is filled about 46 units deep with the map's fog volume `textures/common/graybluefog` (`fogparms .02 .02 .05 24`: near-black blue, opaque within 24 units), so from eye height the floor shows as a dark void and the gallery as a lit balcony above it. That is what the data says; how dense the original drew it is not compared. Walking works |
| What it needs | Scanning a picture with the tricorder (its `scanstart` fire mode) to show the archetype's `Description1..3` from `gameplay.gdb` (strings `$$StalkerSecretPicDesc1$$` and so on). The scan isn't implemented, so the gallery can be walked but tells nothing (November 2026) |

## `testMorph`

| | |
|---|---|
| What it is | A bonus character gallery ("Secret map 6", unlocked at 70 secrets; level name `$$Zoo2$$`). Twenty-one story characters stand in a room with AI off: the Hazard Team, Picard, Tuvok, Katarina, Krindo, Kleeya, the Romulan commanders, the informant, Oolpax, the Klingon mercenary boss and others. Using one plays a line of theirs (`commonPlaydialog1..21`). The map name suggests it began as a facial-morph test |
| Reached from | Secrets page (`map testmorph`); listed in `global/leveldefs.txt` |
| Script | `maps/testMorph.scr`; uses the `zoo1` loadout |
| Exit | `trigger_useonce` at (924, -150, 50) by a Klingon door panel runs `end_level`, which sends `disconnect` |
| Visit check | Walks into `end_level` at 0.1 s, then stops at 45 s with no triggers left and 21 threads waiting: one `globalCommon_OnUse` per character, waiting to be used, as expected |
| ArenaVM status | Use speaks only for the character faced: from (192, -420) facing Munro plays only `mp_munro1`, facing Telsia only `mp_telsia2` (`ARENAVM_LOOK`, `ARENAVM_USE`, `ARENAVM_TRACE_SOUND`, November 2026). Eye level: no character has a `scale` key and their definitions say `scale 1`; Munro's mesh stands about 95 units, and the player's eye at 88 (assumed; no `viewheight` exists in the data) lines up with the characters' eyes and puts the far heads on the horizon in a capture, so it is consistent with the data. A held weapon and the 75 degree view may make it feel low; not compared with the original |

## Sources

Read from the player's own data at run time: the maps' entities, the level scripts, the menu files
and `global/leveldefs.txt`. No dialogue or script bodies are copied here.
