# Elite Force II: known issues

Gaps found while writing the level notes (November 2026), grouped by what they block. Most were
found by reading the scripts and ArenaVM's source and by the staged checks, not by playing, so
treat "blocks" as "the scripts suggest it blocks". The engine-wide list is in
[ARENAVM.md](../../../ARENAVM.md#known-gaps).

## Blocks the campaign

| Gap | Effect | Where |
|---|---|---|
| `useentity`, `getstage`, `snipeenemy` missing | Specific scenes and enemies don't act | m6-exterior, m11l3b, secret2, sniper levels |
| m7l1b's script has a typo in four functions, which don't compile | The team reunion and the gate after the basher pit | m7l1b |

## Gameplay

| Gap | Effect |
|---|---|
| Every surface layer in view is a draw call | Busy views of secret1 (over a thousand calls) run near 40 fps at Retina resolution; training3 runs near 90 |
| Tricorder minigames, scan | Puzzles are solved by holding Use. The tricorder opens and plays its scan clips, and its alternate fire steps through the view modes the level gives (tinted view; `viewmode` entities show only in theirs), but the scan, radar and screen skins do nothing, and view modes aren't kept in saves |
| Charged weapons | The grenade launcher and disruptor play their charge clips while held and fire when let go, but the charge time doesn't change the shot |
| Weapon effects | Beams, muzzle flashes, impacts, projectile trails, explosions and marks are drawn from the weapon, projectile and explosion definitions. Dynamic lights and swipes aren't; model temporary effects are drawn as sprites; grenades and torpedoes show only their trails |
| Skies | Sky rooms, their models and the script's sky camera are drawn, with `$world.farplane` fog. `skyalpha` and other render effects aren't run; maps that hide the sky behind `textures/common/sky` with no sky camera (m5l1a's opening) show black there |
| Transporter effect | The beam is drawn over the fading character with the game's `transport` shaders; which shader a kind (`Federation`, `Idryll`...) uses is matched by name, and the beam sound and particles aren't played |

## Reported by hand testing, not yet investigated

- ent-deck11 visit 3, Telsia's scene (from about 9.6 s, her lines from `cam2`): the shot looked down
  past the top of Munro's head. Scene cameras were cropped top and bottom on wide windows (fixed:
  the field of view now keeps the 4:3 height). What remains is the data: `cams/cam_igm3_deck11_2.cam`
  puts the camera at z 93, about Munro's head height (his mesh reaches 95), and he stands almost on
  its line to Telsia, so the shot is still over his head. Not compared with the original game.
- Secret map 3 (`ef2_minigame2`, the third button on the Secrets screen) didn't answer movement
  or look. The player did move: the level is played through fixed cameras that the script cues
  without freezing the player, and ArenaVM drew no player body, didn't turn the camera to `watch`
  the player, and didn't switch cameras because `getLastActivatingEntity` and `getTargetName`
  (which scripts compare with `"$player"`) didn't answer. Fixed (see OTHER_MAPS.md); its pickups
  still don't beam in (`spawnnow`).
- Secret map 4 (`zoo1`) starts the player over empty space: it is the map's own dense fog volume
  over the floor (see OTHER_MAPS.md). The gallery needs the tricorder scan to show its captions,
  which isn't implemented.
- Secret map 5 (`secret3`): the tetryon's muzzle flash, beam and impacts draw (package 4 effects,
  checked with captures, November 2026).
- Secret map 6 (`testmorph`): Use speaks only for the faced character; eye level is consistent
  with the characters' size in the data (see OTHER_MAPS.md).

Each level note has its own status section with what its staged check showed.
