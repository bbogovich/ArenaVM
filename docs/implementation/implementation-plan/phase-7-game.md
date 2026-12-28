# Phase 7 — Game

Version 0.8.0 to 0.9.5 (current; 0.9.0 was planned for Phase 8, [DEV-14](../deviations/index.md#dev-14-version-090-used-before-phase-8)). **First pass done; hand-test fixes continuing.**

## Delivers

Player weapons and damage, HUD and `.urc` menus, inventory, objectives, saves, campaign flow.

## Hand test

Play a mission start to finish, then the campaign.

## As built

| Version | Item | Where |
|---|---|---|
| 0.8.0 | Main menu, weapons with viewmodels, clips, pools, hits, projectiles, pickups, armour, death and retry, HUD and menus, objectives, saves, inventory carried | `src/arena/script/arsenal.rs`, `src/arena/ui.rs`, `src/arena/script/savestate.rs`, `src/arena/script/objectives.rs` |
| 0.8.1 | Xbox controller for play and menus | `src/input.rs`, `src/arena/viewer.rs` |
| 0.8.2 | Inline models in place; transparent surfaces drawn; dialog text; crouch, ladders, script fades | `src/bsp.rs`, `src/render_fx.rs`, `src/arena/viewer.rs` |
| 0.8.3 | Commands to a name reach every entity with it; solid props; triggers test the whole body; speech said twice plays once | `src/arena/script/world.rs`, `src/arena/script/acting.rs` |
| 0.8.4 | Ladders hold; falling damage; terminals; use triggers from arm's length; Windows-1252 text; rebindable keys; menu sounds | [features](../features/index.md) |
| 0.8.5 | Menus as the game's own; lifts carry; pain and landing sounds; Use answers what the player faces; body 92 and eye 88 (assumed); music stops on leaving; overlay and dump; per-game docs | [features](../features/index.md) |
| 0.8.6 | Lifts carry by their real shape | [lifts](../features/lifts.md) |
| after 0.8.6 (`ce446af`) | `game.` variables last the whole game: carried and saved | [game variables](../features/game-variables.md) |
| after 0.8.6 (`1ffd7d8`) | Level changes arrive at their spawn spot and run its thread; `--map name$spot` | [spawn spots](../features/spawn-spots.md) |
| after 0.8.6 (`9e535cd`) | Death threads, group death threads and `spawnnow` from scripts; spawner keys | [death threads and spawning](../features/death-threads.md) |
| after 0.8.6 (`53d498d`) | Target chains that loop back on themselves stop | [level scripts](../architecture/level-scripts.md#triggers) |
| after 0.8.6 (`3801d26`) | `do … while` compiles | [level scripts](../architecture/level-scripts.md#compiling) |
| after 0.8.6 (`7e1b76e`) | `triggerondeath`, `killtarget`, `followpath` for things; `ARENAVM_AIM`; the gate runs training 1–4, `m0-intro` and `credits` to their exits | [death threads and spawning](../features/death-threads.md), [testing](../testing.md) |
| after 0.8.6 (`ad04fa1`) | Branching dialogue on the game's `branchdialog` screen; `ARENAVM_CHOICE` | [branching dialogue](../features/branching-dialogue.md) |
| after 0.8.6 (`4650e3f`) | Scene cameras keep the 4:3 height on wide windows; `ARENAVM_TRACE_VIEW` | [script cameras](../features/script-cameras.md) |
| after 0.8.6 (`c5d0a79`) | Frame rate, frame time and draw counts in the overlay and dump; `ARENAVM_TRACE_FRAME` | [performance](../features/performance.md) |
| after 0.8.6 (`07060d2`) | Models in menu `RenderModel` widgets: the starfield and ship, the controls preview | [menu models](../features/menu-models.md) |
| after 0.8.6 (`0404192`) | Each level's loading screen while it loads | [loading screens](../features/loading-screens.md) |
| 0.8.7 (`b1e3ac6`) | Version for the work above; app `ArenaVM-ef2-0.8.7` built locally | [packaging](../build/packaging.md) |
| after 0.8.7 (`41bf7d0`) | The hands play the weapon's own clips: put away, raise, held and charged fire, reload, no-ammunition beam; `exit` events; `ARENAVM_GIVE` list, `ARENAVM_SWITCH`, `ARENAVM_GOD`, `ARENAVM_TRACE_WEAPON` | [weapon animations](../features/weapon-animations.md) |
| after 0.8.7 (`17f8def`) | Weapon and explosion sounds from their definitions; `ARENAVM_TRACE_SOUND`, `ARENAVM_FIRE=2` | [weapon sounds](../features/weapon-sounds.md) |
| after 0.8.7 (`b03b4dd`) | Beams, muzzle flashes, impacts, trails, explosions and marks from the definitions | [weapon effects](../features/weapon-effects.md) |
| after 0.8.7 (`ca3e78e`) | Tricorder view modes; `viewmode` entities; `ARENAVM_FIRE_AT` | [tricorder view modes](../features/tricorder-view-modes.md) |
| after 0.8.7 (`ff7879c`) | Shields (`BasicArmor`) picked up | [pickups](../features/pickups.md) |
| after 0.8.7 (`e26a6f3`) | Energy terminals give ammunition; terminals refill (`dispenser_regenrate`) | [dispensers](../features/dispensers.md) |
| after 0.8.7 (`1bedc2a`) | Golden starships collected into `g_secretCount`; the Secrets screen opened by its own `cvarvisibility` and `cvarcheckdisable` tests; `trigger_secret` counted | [secrets](../features/secrets.md) |
| after 0.8.7 (`bde9ede`) | Levels played through fixed cameras: the player drawn, fighting, with the HUD; `watch`; camera switching; `ARENAVM_WALK` | [fixed-camera levels](../features/fixed-camera-levels.md) |
| after 0.8.7 (`051c2d7`) | Secret maps 4 to 6 checked; `ARENAVM_TRACE_SOUND` prints lines spoken | [implementation status](../implementation-status.md#the-secret-maps) |
| after 0.8.7 (`360c147`) | Scripts' sound loops last until stopped, and are saved | [audio](../architecture/audio.md#looping-sounds-from-scripts) |
| 0.8.8 (`2419813`) | Version for the work above; app `ArenaVM-ef2-0.8.8` built locally | [packaging](../build/packaging.md) |
| after 0.8.8 (`425d449`) | `ARENAVM_DRIVE` and `--arena-floor-map`: training 1 to 3 played to their exits in the real loop; `isplayeronground`; driven ladder climbing; puzzles from map keys, the failed-thread fix; the tricorder scan and its captions; shot hit margins; `turntoangle` past 180; `spawnnow` of items with no skeleton; the visit check visits puzzles and takes mission 1 to `m2l1` | [drive routes](../features/drive-routes.md), [puzzles and tricorder scanning](../features/puzzles-scanning.md) |
| after 0.8.8 (`33c204b`) | A waiting conversation choice and the tricorder view modes kept in saves; the skill level scales harm to the player | [saves](../features/saves.md), [skill levels](../features/skill-levels.md) |
| after 0.8.8 (`f8f4d3a`, `ae0249c`) | Training 1's crouch-jump crates and training 3's night-vision cave driven with no teleport (route faults, not engine faults) | [drive routes](../features/drive-routes.md) |
| after 0.8.8 (`09d4e3d`) | Items and static models made in play drawn; `ef2_minigame2`'s pickups spawn in the real loop | [rendering](../architecture/rendering.md#models-made-in-play) |
| after 0.8.8 (`3b6cc31`) | Shots, beams, the scan and sight pass clip brushes that aren't solid | [collision and movement](../architecture/collision-movement.md#shots-and-clip-brushes) |
| after 0.8.8 (`e212c35`) | Scenes skipped with Esc or the drive's `skip` | [scene skipping](../features/scene-skipping.md) |
| after 0.8.8 (`ce059f9`) | `m1l1a` driven in the real loop to Chell's release; stops at a forcefield whose coupling wasn't found in sight | [drive routes](../features/drive-routes.md) |
| 0.8.9 (`df6b579`) | Models whose definition is `ghost` or `notsolid` aren't solid; `--arena-sight-check`; `m1l1a` driven to its exit through the conduit hole and crawlway | [collision and movement](../architecture/collision-movement.md#placed-models-solidity), [workflows](../workflows/index.md#finding-where-a-player-can-shoot-a-target-from) |
| 0.8.9 (`8f87d91`, `8a7088c`) | Touch triggers' spawnflags 1 and 8 (inferred); damage triggers with no health go at the first hit; `m1l1b` driven to its exit | [level scripts](../architecture/level-scripts.md#triggers) |
| 0.8.9 (`2c72701`) | `m1l1c` driven through the Telsia rescue to the end-of-hallway lift; the way to the main lift not yet found | [drive routes](../features/drive-routes.md) |
| 0.8.9 (`0f63681`) | Version for the work above; local app `dist/ArenaVM-ef2-0.8.9.app` (built) | [packaging](../build/packaging.md) |
| 0.9.0 (`67f11ee`) | The controls screen's player preview centred: the rotate offset raises the model (assumed reading) | [menu models](../features/menu-models.md) |
| 0.9.0 (`7d1539a`) | Night vision from `global/viewmodes.txt`: full bright, `hud/nightvision`, view-mode shaders as a full-screen quad, saved; `ARENAVM_NIGHTVISION` | [night vision](../features/night-vision.md) |
| 0.9.0 (`e85bff1`, `6703a32`) | A default key for every controls-screen command and a command for every pad button but Start, all assumed; an old `bindings.cfg` kept | [default controls](../features/default-controls.md) |
| 0.9.0 (`3947729`, `c8c725d`, `be65fb2`, `bf08712`) | Characters ride lifts; a repeated `moveto` stops at its goal; collision rebuilt before characters move; call volumes wait for their `requiredentity`; teammates step out of the player's way | [characters on lifts](../features/characters-on-lifts.md) |
| 0.9.0 (`463cf5b`) | `--arena-route-check`; the drive's `fire … crouch` | [drive routes](../features/drive-routes.md) |
| 0.9.0 (`b55f4df`, `a8a73cd`) | `m1l1c` to its exit, then `m1l2a`, `m1l2b`, `m1l2c`, `m1l3` and `m2l0` driven: mission 1 played through in the real loop to `m2l1-sfa` | [drive routes](../features/drive-routes.md) |
| 0.9.0 (`74c2911`) | Version for the work above; local app `dist/ArenaVM-ef2-0.9.0.app` | [packaging](../build/packaging.md) |
| after 0.9.0 (`cda5733`) | Aim and the sniper rifle's zoom stages with the `zoomhud` scope; holster; pause with `pausehud`; lean (assumed figures); full-screen HUDs over the world; `ARENAVM_PRESS` | [aim and zoom](../features/aim-zoom.md), [lean, holster and pause](../features/lean-holster-pause.md) |
| after 0.9.0 (`75ee751`, `9b80be6`, `83d2152`) | The Academy's turbolifts; the drive's `go … scene`; `m2l1` driven to `m2l2`; `m2l2`'s first lift opens | [drive routes](../features/drive-routes.md) |
| after 0.9.0 (`4b6d8cc`, `ca64ba5`, `2d3e1ae`) | Enterprise visit 1 driven from deck 8 into the holodeck lesson | [drive routes](../features/drive-routes.md) |
| after 0.9.0 (`15e583d`) | `m2l2` driven to the barracks junction panel; the barracks wave kills the player there | [implementation status](../implementation-status.md) |
| 0.9.1 (`8b4af99`) | Version for the work above (from `cda5733` to `f9a3fd6`); local app `dist/ArenaVM-ef2-0.9.1.app`, built from `f9a3fd6` | [packaging](../build/packaging.md) |
| after 0.9.1 (`5940b9d`, `574e002`) | Enemies fire at the data's rate and spread; `groupattack` and `setnodeid`; visit 1's holodeck lesson played and back to deck 8 | [enemy combat](../features/enemy-combat.md) |
| after 0.9.1 (`af83148`) | `m2l2` driven to `ent-deck8` with no god mode: mission 2 plays through in the real loop; the drive's fire only with something in sight under `ARENAVM_AIM`; `ARENAVM_TRACE_PRINT`; `@file` paths from the launch folder; `;` in drive comments | [drive routes](../features/drive-routes.md) |
| after 0.9.1 (`22fdee4`) | Frame time clamped to 0 to 0.1 s, turning takes no negative or NaN step; crash reports (`<home>/ef2/crash-<time>.txt`); `ARENAVM_CRASH_AT` | [crash reports](../features/crash-reports.md) |
| after 0.9.1 (`c0ccc52`) | Levels left by a script level change kept and restored (assumed rule); `map` command; saves keep waiting threads and kept levels; `ARENAVM_LOAD`, the drive's `save`; Enterprise visit 1 driven from `m2l2` to `m3l1a-forever` | [levels kept across level changes](../features/kept-levels.md) |
| after 0.9.1 (`0af9468`) | `m3l1a-forever` reached, not driven past its first room (the cargo bay's door panel behind crates) | [implementation status](../implementation-status.md) |
| 0.9.2 (`d4db4b4`) | Version for the work above; local app `dist/ArenaVM-ef2-0.9.2.app`, built from `d4db4b4` | [packaging](../build/packaging.md) |
| after 0.9.2 (`ee84af6`) | The player falls by a level's `physicsvar` gravity, kept in saves | [level gravity](../features/gravity.md) |
| after 0.9.2 (`4fb4bb2`, `7eb72a5`) | Doors with spawnflag 32 wait for a script to close them (inferred); brushes start as their `notsolid` and `hide` keys say; a door's leaves open together (spawnflag 4 apart, assumed); pushable characters give way to the player (not verified in a real run) | [doors](../features/doors.md), [pushing characters aside](../features/pushing-characters.md) |
| after 0.9.2 (`23839b1`, `006d78a`, `8f0a71b`) | `m3l1a` and `m3l1b` driven to their exits; `m3l2` driven to the bridge (`RetrieveLogs` done), where the route stopped until `ece5ff1` (below) | [drive routes](../features/drive-routes.md) |
| after 0.9.2 (`7f46d71`) | `useentity`: the player in `m6-exterior`'s turret, limits and weapon from its model definition, `lock`, saved; checked with teleports and god mode only | [turrets](../features/turrets.md) |
| 0.9.3 (`04bf04d`) | Version for the work above; local app `dist/ArenaVM-ef2-0.9.3.app`, built from `04bf04d` | [packaging](../build/packaging.md) |
| after 0.9.3 (`9060cfa`) | A cinematic object restored from a save reads its `.cin` again (`m3l2`'s transporter scene after a load) | [saves](../features/saves.md) |
| after 0.9.3 (`ece5ff1`) | `m3l2` driven to its end by the crouch-height tunnels: mission 3 plays through in the real loop into Enterprise visit 2 | [drive routes](../features/drive-routes.md) |
| after 0.9.3 (`1380a29`) | The turret's model turns with the view; `disableinventory` blocks the weapon keys (unit tests only) | [turrets](../features/turrets.md) |
| after 0.9.3 (`3e10cb3`, `38f7dc8`) | `rotateX`/`rotateZ` about the entity's own axes; Enterprise visit 2 driven into `m4l1a`; flying creatures fall to the floor (assumed speed); `getAngles` 0 to 360; script-turned brushes collide turned; `m4l1a`'s route stops in the shuttle bay | [scripted turns](../features/scripted-turns.md), [characters left in the air](../features/falling-characters.md) |
| 0.9.4 (`9da9435`) | Version for the work above; local app `dist/ArenaVM-ef2-0.9.4.app`, built from `9da9435` | [packaging](../build/packaging.md) |
| after 0.9.4 (`5e4bff7`, `ad05f01`, `cb55b46`, `e99c0bd`, `2bf6b77`, `31d1730`, `35fee47`) | Push triggers and breakable brushes; player and monster clips for characters; the tilted-floor sweep; bound things carried through their own turns; origin-brush doors; `suicide`, `hurt`, `kill`; the phaser's `regenammo`; the player walking out of a character; the drive ending on the player's death; `m4l1a` driven to its exit into `m4l1b`. Also recorded: the `m1l1a` and `m1l1b` drives stop part way, at `9da9435` too | [push triggers](../features/push-triggers.md), [character clips and bodies](../features/character-clips.md), [drive routes](../features/drive-routes.md) |
| after 0.9.4 (`5fd1a84`, merged `bbf1629`) | `mwc_setposition` honoured by moving menu widgets (the prologue's pages); no captions over a script's screen (assumed) | [moving menu widgets](../features/menu-widget-motion.md) |
| after 0.9.4 (`6eead51`, merged `e7d5ef8`) | The tricorder's sounds: the item out when Use works a puzzle (inferred), a clip's `loopsound` looping while its clip plays, self-handing clips going round, late frame events at the clip's end (inferred), loop lines in `ARENAVM_TRACE_SOUND` | [clip sounds](../features/clip-sounds.md) |
| after 0.9.4 (`37f91fa` to `44f2e2d`, merged `46c4db7`) | `ARENAVM_TRACE_ACTORS`/`_STATES`; held-up walkers rest; walks stop 40 units from the player (assumed); pushed teammates step sideways; work clips for `wait` (4 s assumed); patrols without pauses; player-clip forcefields pass characters; held weapons fade with their holder | [AI movement](../features/ai-movement.md), [trace hooks](../features/trace-hooks.md) |
| 0.9.5 (`a74249e`) | Version for the work above; local app `dist/ArenaVM-ef2-0.9.5.app`, built from `a74249e` | [packaging](../build/packaging.md) |
| after 0.9.5 (`36bdad3`, `e19ae80`, `1863f06`, `4abea66`, `b3e5bbc`) | The `m1l1a` and `m1l1b` stops shown to be runs with `ARENAVM_AIM` set, not a regression; `m1l1a`'s route clear of a wall corner; a pushed teammate clear of the player's box; a player saved on a moving platform saved where it goes; mission 1's drives played as one game (the phaser once the plasma runs out); `m4l1b` played to its control room; an intermittent stop at `m1l1c`'s end lift recorded | [drive routes](../features/drive-routes.md), [saves](../features/saves.md) |
| after 0.9.5 (`eaeb098` to `2fc2c6c`) | Rules read from the game DLL: named actor flags, `OTHER_DIED`, the cone of fire, `torsoAimAndFireWeapon`'s arguments, `Work`'s end, sight's field of view and range, the eye at 85; the drive's `aim <targetname>` and every route aiming by name; riders up to 8 units over a platform (assumed); `fakeplayer`, `addrequireddamagemod`; statements the compiler can't read left out | [sight](../features/sight.md), [named actor flags](../features/actor-flags.md), [the player's stand-in](../features/player-stand-in.md), [drive routes](../features/drive-routes.md) |

At 0.9.7 (`7f62fbd`) every level of missions 1 to 11 plays through by a recorded route
([implementation status](../implementation-status.md)). The rest of this section is the record as
of `2fc2c6c`.

Result: **mission 1 plays through in the real loop** since `a8a73cd` (0.9.0), from `m1l1a` to
`m2l1-sfa` by drive routes of player actions, with no teleports and no god mode; `m1l3`'s boss is
fought with the aiming hook and falls too easily (adaptive armour isn't modelled), and only one
branch order is driven. No mission has been played through by hand. Everything else is checked
piece by piece. As of `7e1b76e` the opening runs without hands from the training levels through
`m0-intro` into `m1l1a`, and the credits run to their end. Since `425d449` training 1 to 3 are
played to their exits in the real loop from player actions (with no teleports since
`ae0249c`), and the staged visit check takes mission 1 from `m1l1a` to `m2l1-sfa`. Since
`df6b579` and `8a7088c` the real loop plays `m1l1a` and `m1l1b` to their exits, since `2c72701`
`m1l1c` to the end-of-hallway lift, and since `b55f4df` and `a8a73cd` the rest of mission 1. Since
`9b80be6` `m2l1` plays to `m2l2`, which since `af83148` is driven to `ent-deck8` with no god mode, so
**mission 2 plays through in the real loop** too (with the aiming hook); since `574e002` the first
Enterprise visit's holodeck lesson plays to its end and back to deck 8, and since `c0ccc52` the
whole visit plays chained from `m2l2` into `m3l1a-forever`. Since `23839b1` and `006d78a` `m3l1a`
and `m3l1b` play to their exits, and since `ece5ff1` `m3l2` to its end, so **mission 3 plays
through in the real loop**; since `3e10cb3` Enterprise visit 2 plays from there into `m4l1a`.
Since `35fee47` `m4l1a` is driven to its exit into `m4l1b`; `m4l1b`, `m4l2b` and Enterprise
visit 3 are not driven, so mission 4 is not played through. The `m1l1a` and `m1l1b` stops
recorded at `9da9435` and `a74249e` were runs with `ARENAVM_AIM` set, which these routes can't use
(`36bdad3`); run without it they reach their exits, and since `4abea66` mission 1 plays through as
one game. See [implementation status](../implementation-status.md) and
`docs/games/ef2/KNOWN_ISSUES.md` on the `arenavm` branch.
