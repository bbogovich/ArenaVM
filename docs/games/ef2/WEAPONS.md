# Elite Force II: player weapons and the tricorder

All figures come from the weapon TIKIs (`models/weapons/worldmodel-*.tik`), whose `$NAME$` values
are defined in `models/weapons/weapondata.tik`, and the projectile and explosion TIKIs, whose
values are in `models/weapons/projectiledata.tik`. Single-player values only; the TIKIs carry
separate `multiplayer` lines that are left out. Loadouts are from
`maps/global_scripts/global_playerLoadout.scr`.

## Ammunition pools

Weapons draw from five shared pools (the loadout script's `AMMO_*` names). Clip-based weapons
reload from their pool.

| Pool | Used by | Refills |
|---|---|---|
| `Phaser` | Phaser (both), regenerates: `regenammo 3 .05`, only when idle | regenerates |
| `Plasma` | Compression rifle, field assault rifle, burst rifle, I-Mod, tetryon gatling gun, Romulan rad gun | `item_ammo_plasma-small` (+10), `-large` (+50); energy terminals with `dispenser_subtype Plasma` |
| `Fed` | Grenade launcher, sniper rifle, photon burst | `item_ammo_fed-small` (+50), `-large` (+150) |
| `Idryll` | Attrexian rifle, Idryll staff | `item_ammo_idryll-small` (+50), `-large` (+150); terminals with `dispenser_subtype Idryll` |
| `Disruptor` | Romulan disruptor, regenerates: `regenammo 4 .2`, only when idle | regenerates |

## Weapons

"Damage" is per bullet for `Bullet` modes, or direct hit plus splash for projectiles
(`hitdamage`; explosion `radiusdamage` within `radius`). "Ammo" is `ammorequired` per shot.

| Weapon (`name`) | World TIKI | Primary fire | Alternate fire | Clip / start ammo | Pool |
|---|---|---|---|---|---|
| Phaser (`Phaser`, `Phaser-stx`) | `worldmodel-phaser.tik` (Voyager), `worldmodel-phaser-STX.tik` | Beam (`Bullet`, `loopfire`): 3 damage, 1 ammo, range 1000 | Stronger beam: 6 damage (`vaporize`), 3 ammo, range 1000 | no clip / 200 | Phaser |
| Compression rifle (`CompressionRifle`) | `worldmodel-compressionrifle.tik` | Bullet: 40 damage, 5 ammo, range 3000, no spread | Projectile `projectile_comprifle.tik`: 80 direct, 15 splash in 225, 10 ammo | 50 / 150 | Plasma |
| Field assault rifle (`FieldAssaultRifle`) | `worldmodel-fieldassaultrifle.tik` | Shotgun: 9 pellets × 10 damage, spread 130, range 1250, 8 ammo, 0.2 s | Projectile `projectile_photonball_assaultrifle.tik`: 75 direct, 200 splash in 150, 15 ammo, 0.75 s | 50 / 200 | Plasma |
| Burst rifle (`BurstRifle`) | `worldmodel-burstrifle.tik` | Bullet: 13 damage, 1 ammo, range 2500, spread 0–130 | Projectile `projectile_burstrifle.tik`: 80 direct, 100 splash in 200, 15 ammo, 0.75 s | 30 / 150 | Plasma |
| I-Mod (`I-Mod`) | `worldmodel-IMod.tik` | Bullet: 45 damage, 5 ammo, range 2500, 0.5 s, knockback 75 | Bullet: 90 damage, 10 ammo, 1.0 s, knockback 100 | 60 / 150 | Plasma |
| Attrexian rifle (`AttrexianRifle`) | `worldmodel-attrex-rifle.tik` | Electric bullet: 15 damage, 2 ammo, range 2500, 0.15 s; spread widens while held (`spreadAnimData 4 5.0`) | Charged projectile `projectile_attrexGrenade.tik` (charge up to 2.5 s): no direct damage, leaves a gas cloud (`projectile_attrexriflegoo*`), 10 ammo | 80 / 200 | Idryll |
| Grenade launcher (`GrenadeLauncher`) | `worldmodel-grenadelauncher.tik` | Grenade `projectile_grenade.tik`, charged throw (speed 1415–3000, up to 2.5 s): 150 direct, 50 splash in 300; 70 in 200 when it goes off on the ground; 25 ammo | `triggerProjectile`: sets off grenades already fired (the scan string says remote detonation) | 75 / 200 | Fed |
| Sniper rifle (`FederationSniperRifle`) | `worldmodel-sniperrifle.tik` | Bullet: 150 damage, 30 ammo, range 16000, 2.5 s, knockback 150 | Zoom (`setzoomstage 40 10`, `setzoomfov 30`), no ammo | 30 / 150 | Fed |
| Photon burst (`PhotonBurst`) | `worldmodel-photon.tik` | Torpedo `projectile_photonball.tik`: 100 direct, 80 splash in 250, 20 ammo, 1.5 s | `controlProjectile`: steer the torpedo; while guided it hits for 80. Its ammo and projectile defines (`$PHOTON-MODE2-*$`) are not defined anywhere in the data. | 60 / 200 | Fed |
| Tetryon gatling gun (`TetryonGatlingGun`) | `worldmodel-tetryon.tik` | Bullet: 8 damage, 1 ammo, range 2500, spread 50 | Bouncing projectile `projectile_tetryon.tik`: 50 direct, no splash, 10 ammo, 0.33 s | 100 / 200 | Plasma |
| Romulan disruptor (`RomulanDisruptor`) | `worldmodel-rom-disruptor.tik`; `-romhands` variant for M10 | Bullet: 10 damage, 3 ammo, range 2500, spread 33 | Charged projectile `projectile_disruptor_scaled.tik` (up to 2.5 s, 4 charge models): 10 direct, 10 splash in 150 at charge 1; 50 ammo | no clip / 200 | Disruptor |
| Romulan rad gun (`RomulanRadGun`) | `worldmodel-rom-radgun.tik`; `-romhands` variant | Beam projectile `projectile_beam_romradgun.tik`: 1 per hit (gas), 20 ammo, 0.5 s | Projectile `projectile_secondary_romradgun.tik`: 500 direct, 500 splash in 750, 100 ammo, 2 s | 100 / 200 | Plasma |
| Idryll staff (`DrullStaff`) | `worldmodel-drull-staff.tik` | Projectile `projectile_mysticblast.tik`: 90 direct, splash radius 250, 10 ammo, 0.25 s | `Explosion` around the player `explosion-drullstaff.tik`: 7 damage in 300 (`stasis`), 20 ammo | 100 / 100 | Idryll |
| Bat'leth (`Batleth`) | `worldmodel-batleth.tik` | Melee: 10 damage (`meleeParms 20 45 96`) | Melee: 40 damage (`meleeParms 10 45 96`) | none | none |
| Enterprise cannon (`EnterpriseCannon`) | `worldmodel-enterprise.tik` | Bullet: 100 damage, range 32000, 1 ammo | Projectile `projectile_photon_defgun.tik`, 50 ammo | — / 150 each | `Enterprise`, `EnterpriseAlt`, regenerating |

The phaser also has a `MODE3` (0.1 damage, range 750, no ammo), fired by its `fire_noammo`
animation: a weak beam when the pool is empty. The mystic blast's splash damage comes from
`$MYSTICBLAST-DIRECT-DAMAGE$` in `explosion-mysticblast.tik`, which does not include
`projectiledata.tik`, so its value is undefined there.

## Where each weapon is first obtained

In story order. "Loadout" means the play-through branch of the level's `globalLoadout_<map>`
function (`game.playerHasStarted` true); a `map` command takes the other branch, which gives the
whole set for that level.

| Weapon | First obtained | Later |
|---|---|---|
| Tricorder (Voyager) | `ent-training3` script (`$player.give`) | m1l1a loadout; replaced by the STX tricorder in m2l2 |
| Phaser (Voyager) | `ent-training3` script; also `ent-training4` | m1l1a loadout; taken in m2l1 |
| Compression rifle | `ent-training4` script | m1l1a loadout; taken in m2l1; given back in m2l2 (and taken again at its end by script); m6-deck8 loadout; taken in m7l1a |
| I-Mod | m1l1a loadout | taken in m2l1; afterwards a secret weapon: found in a locker on deck 7a during IGM 1 (`imodGo` sets `game.secretWeapon_IMOD`) |
| Phaser (STX), Tricorder (STX) | m2l2 loadout | every later mission; IGM visits give back only the STX tricorder |
| Burst rifle | m2l2 loadout | m3l1a, m4l1a, m6-deck8, m7l1a, m8l1a, m9l1a, m11l1a |
| Bat'leth | m2l2 script (line 1848), taken at the end of the level | m9l1a script gives it and takes it back |
| Field assault rifle | IGM 1 holodeck (`holodeck_IGM1.scr`, given then taken) | m4l1a loadout and onward |
| Attrexian rifle | m4l2b loadout | m5l1a, m7l1a, m8l1a, m11l1a |
| Grenade launcher | IGM 4 holodeck | m6-deck8 loadout; taken in m6-exterior; m7l1a onward |
| Sniper rifle | m6-exterior loadout | taken in m7l1a; m8l1a, m11l1a |
| Photon burst | IGM 6 holodeck | m9l1a loadout, m11l1a |
| Tetryon gatling gun | IGM 7 holodeck | m11l1a loadout; secret3 |
| Romulan credentials (datapad) | m10l1 loadout (replaces the tricorder) | m10l2a, m10l2b |
| Romulan disruptor | m10l1 script (`worldmodel-rom-disruptor-romhands.tik`) | m10l2a/b in the map-command branch |
| Idryll staff (secret) | m5l2a (`secretStaffRecieved`) or m8l2b; sets `game.secretWeapon_IdryllStaff` | given at every later loadout through `globalLoadout_SecretWeapon` |
| Romulan rad gun (secret) | m10l2a (`weaponFound`, romhands version) or m11l1a (`secretWeaponFound`); sets `game.secretWeapon_RomulanExperimental` | as above |
| Enterprise cannon | m6-exterior; taken by `m6/m6-exterior_cinematics.scr`. How it is given is not established. | — |

`globalLoadout_SecretWeapon` also checks `game.secretWeapon_CompressionRifle`, but no script sets
it. Loadouts give armour or ammunition only in a few places: m2l2 +150 Plasma, m8l1a +150 Fed,
m9l1a +200 Fed. Scripts add more: m1l3 Plasma, m6-exterior +400 Fed, ent-deck8 +400 Plasma and
Fed, the weapons-training levels +200 Plasma and Fed, secret levels +200 of every pool.

## The tricorder

| | |
|---|---|
| TIKIs | `worldmodel-tricorder.tik` (Voyager), `worldmodel-tricorder-STX.tik`, `worldmodel-rom-datapad.tik` (M10 credentials). All `classname Equipment`, no ammunition. |
| Fire | Scan (`scanstart` / `scanend` on the `fire` animation). Presumably what puzzle objects and the tricorder minigames respond to (inferred, not traced in the data). |
| Alternate fire | Next view mode (`changemode` on `alternatefire`). |
| Modes offered | Tricorders: `hasmodes normal structuralintegrity tripwire enemydetect tracegas torpedostrike forcevisible`. Datapad: `normal structuralintegrity tripwire forcevisible`. |

A mode can be used only after a script makes it available (`$world.addAvailableViewMode`, through
`globalLoadout_GiveViewmode`). Each mode's HUD is in `global/viewmodes.txt`.

| Mode | Shows (from its name and HUD) | First available |
|---|---|---|
| `structuralintegrity` | Weak walls and hidden doors; scripts set entities to show only in it (`.viewmode("structuralintegrity")`, e.g. m4l1a's secret door) | every level from training on |
| `tracegas` | Gas trails | m5l1a; also m7 |
| `tripwire` | Tripwires | m5l1a; also m10 |
| `torpedostrike` | Marks a target for a torpedo strike from orbit (inferred from the name) | m11l1a, m11l1b |
| `enemydetect`, `forcevisible` | Listed in `hasmodes`; no loadout gives them | never in single player (from the scripts) |
| `phaseshift` | Defined in `viewmodes.txt`, commented out of `hasmodes` | never |
| `nightvision` | Not a tricorder mode (commented out of `hasmodes`): its own key, the `nightvision` command, toggles it at any time. `useFullBright 1` | training 3's cave; m7l2b's basement |

## ArenaVM status

From [ARENAVM.md](../../../ARENAVM.md) and the engine source (`script/arsenal.rs`, read only).

| Feature | Status |
|---|---|
| Weapons, viewmodels, clips, pools, hits, projectiles | Done (0.8.0). Fire, alternate fire and reload (`reload_normal`) work. |
| Charge-up (grenade launcher, disruptor) | Done: the charge sets the grenade's speed and picks the disruptor's projectile. The Attrexian rifle's projectile doesn't depend on it. |
| Bouncing and timed projectiles, setting off grenades | Done (`bouncetouch`, `life`, `triggerProjectile`). Steering the photon burst's torpedo isn't. |
| Spread patterns on multi-shot weapons | Not done. |
| Zoom (sniper rifle) | Not done. |
| Tricorder view modes | Done: alternate fire steps through the available modes; each tints the screen with its `hud/` shader. |
| Tricorder sounds | Done: opening on `raise`, the beeps on `fire`, the scan hum looped through `fire_idle` while fire is held and stopped (`tricord_stop`) when it is let go, the puzzle beeps on alternate fire, closing on `putaway`. Holding Use on a puzzle brings the tricorder out and scans with it, sounds and all. A tap shorter than the first beep's frame (0.25 s Voyager, 0.5 s STX) is silent, as the clip is cut when fire is let go. The STX's `pre_fire` clip (with `tri_puzz_begin`) isn't played. |
| Night vision | Done: the `nightvision` key; the world drawn at full brightness under `hud/nightvision`. |
| Muzzle flashes, impact effects, knockback | Not done. |
| Pool sizes | One provisional figure, `MAX_AMMO` 400 for every pool. |
| Weapon panel | The small ammo-type figures aren't filled in. |
| Skill level | Scales the harm the player takes (`SkillLevel-PlayerDamage`); weapons don't change with it. |
| Inventory between levels | Carried (0.8.0); loadout scripts run. |

## Sources

- `models/weapons/worldmodel-*.tik`, `shared-*.tik`, `projectile_*.tik`, `explosion-*.tik`,
  `weapondata.tik`, `projectiledata.tik`.
- `maps/global_scripts/global_playerLoadout.scr` and the level scripts that call `$player.give`,
  `$player.take`, `$player.ammo` and set `game.secretWeapon_*`.
- `global/viewmodes.txt`; `loc/Eng/stringresource/globalstrings.loc` (weapon scan strings,
  paraphrased).
- `engine/ARENAVM.md`; `engine/src/arena/script/arsenal.rs`, `script/world.rs`.
