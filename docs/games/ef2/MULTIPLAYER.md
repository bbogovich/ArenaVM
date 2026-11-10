# Multiplayer maps

**ArenaVM does not support Elite Force II's multiplayer (Multimatch) yet.** The maps below load
and draw, but there is no server, client, bots or game-mode rules. See
[ARENAVM.md](../../../ARENAVM.md#known-gaps).

The game has 14 multiplayer maps, all named `dm_*` (13 in `pak10.pk3`, `dm_firstcontact` in
`locpak2.pk3`). No other multiplayer maps were found in the data.

## Maps

"Declared" is the `gametype` list in the map's `maps/<map>.mni` file, which the game reads to
offer the map. "Entities suggest" is what the map's own entities support:

- **Team spawns**: `info_player_deathmatch` with `spawnpoint_type` `red`/`blue` (and
  `specialty-red`/`specialty-blue`, for the specialty classes).
- **CTF**: `item_ctf_redflag`, `item_ctf_blueflag` and their `item_ctf_flagbase-*`; **one flag**:
  `item_ctf_oneflag` and `item_ctf_flagbase-one`.
- **Bomb**: `item_mp_diffusion_bomb` and `item_mp_diffusion_bombplace-red/blue`.
- **Control points**: `item_mp_controlpoint-alpha/beta/gamma/delta`.

Every map has plain `info_player_deathmatch` spawns, so every map can host free-for-all play.

| Map | Title (`.mni`) | Declared | Entities suggest | Spawns (team) | Description |
|---|---|---|---|---|---|
| `dm_attrexian1` | Attrexian Assault | Holomatch, TeamHolomatch | Control points (3) | 14 | Mid-size arena; 11 weapon spawn bases, regeneration, strength and speed power-ups |
| `dm_borgurvish` | Borg Colony | Holomatch, TeamHolomatch | Control points (4) | 14 | Borg-sphere set pieces and poison gas; 4 teleport destinations |
| `dm_bridwag` | Outpost Aurora | Holomatch, TeamHolomatch | Control points (3) | 9 | Small map with many armour pickups and a strength power-up |
| `dm_ctf_station` | Xantara Station | Holomatch, CaptureTheFlag, BombDiffusion | CTF, one flag, bomb, control points (3) | 118 (58 red/blue, 18 specialty) | The largest team map; 18 teleport destinations |
| `dm_firstcontact` | Hostile Takeover | Holomatch | Free-for-all only | 16 | Enterprise and Borg set pieces, many doors (from its classnames) |
| `dm_gullie` | Ruins of Riva | Holomatch | Free-for-all only | 13 | Small ruins map; invisibility, protection and regeneration power-ups |
| `dm_idryll2` | Detention Facility | TeamHolomatch, Holomatch | Control points (3) | 15 | Has a `DeathQuad` rune and five power-ups |
| `dm_kirk` | Shock Training | Holomatch | Free-for-all only | 10 | Smallest map by geometry; an `AmmoRegen` rune, planet sky |
| `dm_kw` | Draxis Warehouse | Holomatch, TeamHolomatch | Control points (2) | 30 | Warehouse with many doors |
| `dm_quarterdeck` | Quarter Deck | Holomatch | Free-for-all only | 10 | Enterprise interior set pieces; strength and speed power-ups |
| `dm_sewer` | Liquifried | Holomatch | Free-for-all only | 16 | Sewer map with steam effects; its `.mni` also lists the one-flag and power-struggle modifiers, but it has no flag entities |
| `dm_t2_new` | Romulan Training Ground | Holomatch, CaptureTheFlag, BombDiffusion | CTF, one flag, bomb, control points (4) | 106 (44 red/blue, 18 specialty) | Team map with 18 teleport destinations |
| `dm_t4mobius` | Mobius Shrine | Holomatch, TeamHolomatch, CaptureTheFlag, BombDiffusion | CTF, one flag, bomb, control points (3) | 40 (12 red/blue, 18 specialty) | Most entities of any map (2,274); 26 weapon spawn bases, 14 teleport destinations |
| `dm_trophonius` | Base Trophonius | Holomatch, TeamHolomatch | Control points (3) | 11 | Base map with all five power-up types |

The `.mni` files also list modifiers (instant kill, action hero, handicap, weapon score, control
points, elimination, and on some maps power struggle, one flag and specialties) and suggested bot
line-ups. Descriptions above come from entity classnames only; none of these maps was looked at
in the window for these notes.

## ArenaVM status

- `--arena-check` loads all 14: every map parses, and all but a few materials resolve
  (`dm_ctf_station` 345 of 347, `dm_quarterdeck` 205 of 208, `dm_t2_new` 282 of 284,
  `dm_t4mobius` 265 of 267; the rest complete).
- The maps' small scripts (`maps/dm_*.scr`) are compiled with the rest, but no visit check was
  run: there is no multiplayer game for them to run in.
- The Multimatch menus (`menu_multimatch.urc` and the `mp_*.urc` HUDs) are in the data; what
  ArenaVM does when they are opened was not checked.

## Sources

Read from the player's own data at run time: each map's entity lump and `.mni` file, and
`--arena-check` output. No game text beyond map titles is copied here.
