# Implementation status

What is built, per phase, as of `arenavm` at `2fc2c6c` (engine version 0.9.5 plus twelve commits,
2026-11-22). The
source of truth for results is `ARENAVM.md` on the code branch; this page restates it with the
measured figures and groups the known gaps.

## Per phase

| Phase | App | Status | Result |
|---|---|---|---|
| [0 Fork](implementation-plan/phase-0-fork.md) | `ArenaVM-alice-0.1.0` | Done | Alice validates 36 maps; the bundle tool works |
| [1 Disc and world](implementation-plan/phase-1-disc-and-world.md) | `ArenaVM-ef2-0.2.0` | Done | All 85 maps load and draw from raw disc contents. After 0.8.6: skies from the script's sky camera with the sky room's models, `farplane` fog (`481551e`); one buffer upload per draw flush through a vendored macroquad and PVS culling for waving surfaces, several times faster on macOS (`8c969d5`, `daac0ba`) |
| [2 Models](implementation-plan/phase-2-models.md) | `ArenaVM-ef2-0.3.0` | Done | Props and characters placed and animated |
| [3 Extractor](implementation-plan/phase-3-extractor.md) | `ArenaVM-ef2-0.4.0` | Done for X1, X2 | Checked in Blender 5.2; not yet in Godot |
| [4 Walk](implementation-plan/phase-4-walk.md) | `ArenaVM-ef2-0.5.0` to `0.5.2` | Done, with gaps | Player stands and walks on 83 of 85 maps; terrain; doors; music and ambient sound. 0.5.1: no double-drawn baked props; vertex light overbright. 0.5.2: own head meshes. In 0.9.3: a level's `physicsvar` gravity for the player (`ee84af6`); doors with spawnflag 32 stay open until a script closes them (inferred), brushes start as their `notsolid` and `hide` map keys say (`4fb4bb2`); a door's leaves sharing a name open together, spawnflag 4 keeping a leaf alone (assumed, `7eb72a5`). In 0.9.4: a brush a script turned blocks as it is turned (only bound ones did before, `38f7dc8`). In 0.9.5: player clips stop the player only and monster clips characters only, an inline model of player clip only lets characters through (`5e4bff7`, `9c18211`); the player can walk away from, not further into, a character it is inside (`cb55b46`, `31d1730`); a move along a slightly tilted face is no longer stopped dead by rounding (`5e4bff7`); push triggers throw or blow the player and characters (speed 1000 without one, **assumed**) and breakable brushes break when fired (`5e4bff7`); doors whose model has an origin brush open on approach (`ad05f01`) |
| [5 Scripts](implementation-plan/phase-5-scripts.md) | `ArenaVM-ef2-0.6.0` | Done for the world | All 245 scripts compile (since `2fc2c6c` no function fails; four statements in `m7l1b` are left out); 84 of 85 levels run theirs. After 0.8.6: `do … while`; looping target chains stop. After 0.8.8: puzzles read from the map's keys and their failed thread fixed, `isplayeronground` (`425d449`); scripts read the skill level (`33c204b`); `skipthread`, and scenes skipped with Esc (`e212c35`). In 0.8.9: a trigger with no health marked `destructible` or `triggerondamage`, by the map or a script, goes at the first hit (`8a7088c`). After 0.8.9, in 0.9.0: call volumes wait for everyone their `requiredentity` names, a script's `requiredentity` adding names (`be65fb2`); a repeated `moveto` stops at its goal (`3947729`); `global/viewmodes.txt` read (`7d1539a`). After 0.9.0: entity variables a script hasn't set read the map's key of that name (`uservar1` to `4`), trigger volumes move with their entity, `vec_x` reads a vector's component (`75ee751`); script origins start at their map angles, bound entities turn with their parent and collide turned (kept in saves) (`9b80be6`); a bound entity follows its own script move (`83d2152`); `waitforplayer` waits for the level's first frame (`4b6d8cc`); scripted models with a touch thread and no volume are touched by the player (16 units round, assumed; `ca64ba5`); `level_ai(0)` holds every character's AI (`2d3e1ae`). After 0.9.1: the entity command `map` sets a level change's map (`c0ccc52`). In 0.9.3: `physicsvar("gravity", n)` (`ee84af6`); `useentity` and `lock`/`unlock` on a vehicle (`7f46d71`); `pushable` (`7eb72a5`). In 0.9.4: `rotateXup`/`down` and `rotateZup`/`down` turn an entity about its own pitch and roll axes, as its `angles` key would, not the world's (`3e10cb3`); `getAngles` reads 0 to 360 (`38f7dc8`); a cinematic object restored from a save reads its `.cin` again (`9060cfa`). In 0.9.5: `trigger_push`/`trigger_pushany`, `func_explodeobject`/`func_explodingwall`, characters setting off triggers with their whole body (`5e4bff7`); a bound entity's own scripted move or turn made on its parent, which goes on carrying it, and `suicide` (`ad05f01`); `hurt` and `kill`, the player included (`e99c0bd`); `globalwidgetcommand … mwc_setposition` for moving menu widgets (`5fd1a84`). After 0.9.5: `fakeplayer` and `removefakeplayer` make and remove a stand-in for the player, and `model` given to a character changes its body (`2fc2c6c`; [the player's stand-in](features/player-stand-in.md)); `addrequireddamagemod` lets only the listed means of death harm an entity, checked before its `ondamage` (**assumed** place; `2fc2c6c`); a statement the compiler can't read is left out, to its `;`, and the rest of its function compiles, so `m7l1b`'s four sewer-sighting threads now compile (**assumed**: how the original's compiler gets past such a slip isn't known; `2fc2c6c`) |
| [6 Actors](implementation-plan/phase-6-actors.md) | `ArenaVM-ef2-0.7.0` | First pass | Live skeletons, faces, lip-sync, cinematics; 1,054 characters with state machines; enemies patrol, notice, approach, fire. After 0.8.6: every character can die; death and group death threads; `spawnnow`; morph files read, so lip-sync works for every character (`62df245`, confirmed by hand); characters fade (`1473278`); characters follow node paths (`578ec73`); the transporter beam is drawn (`e24fcb9`). After 0.8.7: `entry` and `exit` clip events (`17f8def`, `41bf7d0`); characters' shots shown by their weapon's effects (`b03b4dd`). After 0.8.7, in 0.8.8: characters take health and vision from their archetype in `global/gameplay.gdb` (`2c54ed7`; the Stalker 1800, not 40). After 0.8.8: a `turntoangle` past 180 finishes; spawners make items with no skeleton (`425d449`); models with no skeleton made in play drawn, spawner paths read from inside `models/` (`09d4e3d`); characters see and shoot through clip brushes that aren't solid (`3b6cc31`); `getstage` and `SnipeEnemy` (`9a95dae`, not yet run in a level). After 0.8.8, in 0.8.9: characters set off touch triggers flagged for them, spawnflag 8 (`8f87d91`). After 0.8.9, in 0.9.0: characters ride lifts and other script movers (`3947729`) and find their footing on where a lift is now (`c8c725d`); `PLAYER_IN_CALL_VOLUME` and `GotoLiftPosition` by helper-node priority (`be65fb2`); `IN_THE_WAY` and `MoveFromConeOfFire`, distances assumed (`bf08712`). After 0.9.0: a spoken line's expressions last until the next whole one, `MORPH_Base`/`exp_Base` or the line's end, lid and brow ones layered on top (assumed), with `ARENAVM_MORPH` and `ARENAVM_TRACE_SHAPES` (`c07ec7f`, merged `8f639c3`; the mouth shapes themselves checked and found right); AI held while a script says `level_ai(0)` (`2d3e1ae`); these are in 0.9.1 (`8b4af99`). After 0.9.1: characters fire as the gameplay database's `Hold<weapon archetype>` objects say (aim, pre-fire, `ShotCount` or `FireTime`, post-fire), no faster than the weapon's own `shoot` clip, with the hold's spread as aim error (0.0002 radians a unit, assumed) and bullets that hit when they meet a 32 by 92 box about the target (assumed), shotgun pellets each their own (`5940b9d`; a mercenary's 243 shots in 12 s became 41); `groupattack` tells a character's group of its enemy, and characters keep to the helper nodes of their own `setnodeid` (`574e002`). In 0.9.3: characters the player walks into give way if `pushable` and not enemies (inferred; distance and speed assumed; not verified in a real run, `7eb72a5`). In 0.9.4: a character left in the air with its AI on (a flying creature landing where its flight ended) falls to the floor below at 600 units a second (assumed, `38f7dc8`). In 0.9.5: a clip's `loopsound` loops while its clip plays, a clip handing on to itself goes round without being left, and frame events past a clip's end fire at its end (**inferred**) (`6eead51`); `ARENAVM_TRACE_ACTORS` and `ARENAVM_TRACE_STATES` (`37f91fa`); held-up walkers rest instead of walking on the spot, a character's own walk stops 40 units from the player (**assumed**), a pushed teammate steps off the player's line (`83c54d7`); `work` plays the node's clip for its `wait` (4 s with none, **assumed**), patrols walk on without pausing at each node (**inferred**; at a chain's end the walker stands, **assumed**) and player-clip forcefields let characters through (`9c18211`); a held weapon fades and goes with its holder (`082c2ca`). These were found by hand-testing `m1l1a` and checked by hand walks there, not by its drive. After 0.9.5: a pushed teammate steps on until the two bodies' boxes no longer meet across the player's line, measured along each axis (`e19ae80`); the game DLL (`gamex86.dll`, read statically, never run) now gives several rules ([deviations](deviations/index.md#values-taken-from-the-game-dll)): named actor flags (`setactorflag`, `setturretmode`, `disable`, `cripple`, `in_alcove`, `notifyothersatdeath`, `flags +x/-x`), `OTHER_DIED`, `ACTOR_FLAG`, `notarget` and `cannotuse`, and the cone of fire (5 degrees, 128 units) (`eaeb098`; [named actor flags](features/actor-flags.md)); `torsoAimAndFireWeapon`'s four arguments, pre-fire before aiming and aiming until the shot is clear (`7a16948`; [enemy combat](features/enemy-combat.md)); a character rides a platform whose top is up to 8 units under its feet (**assumed** gap), `Work` ending as the DLL says (with no node `wait` it works on for ever) with the node's entry and exit threads, prop boxes with the definition's origin offset (`aa96a4e`); sight within 75 degrees either side of the body's facing and 1536 units, rechecked every 0.2 to 0.3 s (`2fc2c6c`; [sight and the cone of fire](features/sight.md)) |
| [7 Game](implementation-plan/phase-7-game.md) | `ArenaVM-ef2-0.8.0` to `0.9.5` | First pass, hand-test fixes continuing | Opens on the game's menu; weapons, pickups, armour, death and retry, HUD, menus, objectives, saves, inventory carried; controller; ladders, falling damage, terminals, lifts, rebindable keys, overlay and dump. After 0.8.6: `game.` variables carried and saved; spawn spots and start threads; `triggerondeath`, `killtarget`, `followpath` for things; branching dialogue on the game's choice screen (`ad04fa1`); scene cameras framed at the 4:3 height (`4650e3f`); frame rate and draw counts in the overlay, `ARENAVM_TRACE_FRAME` (`c5d0a79`); models in menus (`07060d2`); loading screens (`0404192`). 0.8.7 (`b1e3ac6`, app `dist/ArenaVM-ef2-0.8.7.app` built locally) packages the above. After 0.8.7: the hands play the weapon's own clips (`41bf7d0`); weapon and explosion sounds from their definitions (`17f8def`); beams, muzzle flashes, impacts, trails, explosions and marks (`b03b4dd`); tricorder view modes (`ca3e78e`); shields picked up (`ff7879c`); energy terminals give ammunition and terminals refill (`e26a6f3`); golden starships collected, counted in `g_secretCount`, and the Secrets screen opened by its own `cvarvisibility` and `cvarcheckdisable` tests (`1bedc2a`); levels played through fixed cameras: the player drawn, `watch`, cameras switched (`bde9ede`); secret maps 4 to 6 checked (`051c2d7`); script sound loops (`360c147`). 0.8.8 (`2419813`, app `dist/ArenaVM-ef2-0.8.8.app` built locally) packages them. After 0.8.8: `ARENAVM_DRIVE` and `--arena-floor-map`, training 1 to 3 played to their exits in the real loop, driven ladder climbing, the tricorder scan with captions, shot hit margins, the visit check through mission 1 (`425d449`); a waiting choice and the view modes saved, the skill level applied (`33c204b`); training 1 and 3 driven with no teleport (`f8f4d3a`, `ae0249c`); items made in play drawn (`09d4e3d`); shots pass clip brushes that aren't solid (`3b6cc31`); scenes skipped with Esc or the drive's `skip` (`e212c35`); `m1l1a` driven in the real loop to Chell's release (`ce059f9`). 0.8.9 (`0f63681`; local app `dist/ArenaVM-ef2-0.8.9.app`) packages them with: models whose definition is `ghost` or `notsolid` not solid, `--arena-sight-check`, and `m1l1a` driven to its exit (`df6b579`); touch triggers' spawnflags 1 (not the player) and 8 (characters), inferred (`8f87d91`); damage triggers with no health that are `destructible` or `triggerondamage` set off by the first hit, and `m1l1b` driven to its exit (`8a7088c`); `m1l1c` driven through the Telsia rescue to the end-of-hallway lift (`2c72701`). 0.9.0 (`74c2911`; local app `dist/ArenaVM-ef2-0.9.0.app`) packages, after 0.8.9: the player preview centred by the menus' rotate offset (`67f11ee`, assumed reading); night vision from `global/viewmodes.txt` on its own key, full bright under `hud/nightvision`, view-mode shaders as a full-screen quad, saved (`7d1539a`); a default key for every command on the controls screen, all assumed, with an old `bindings.cfg` kept (`e85bff1`); every controller button but Start bound, console-shooter layout (`6703a32`); characters on lifts, call volumes and teammates stepping aside (above); `--arena-route-check` and the drive's `fire … crouch` (`463cf5b`); `m1l1c` to `m2l0` driven to their exits (`b55f4df`, `a8a73cd`), so **mission 1 plays through in the real loop** to `m2l1-sfa`. After 0.9.0: aim zooms to the weapon's `setzoomfov` with the `zoomhud` scope, the sniper rifle's `setzoomstage`/`endzoom` stages, holster, pause with `pausehud`, lean (24 units, 12°, 0.2 s, assumed), full-screen HUDs drawn over the world, filter-blend HUD images, `ARENAVM_PRESS` (`cda5733`); the drive's `go … scene` and `m2l1-sfa` driven to `m2l2-sfa` (`9b80be6`); Enterprise visit 1 driven from deck 8 into the holodeck lesson (`ca64ba5`); `m2l2-sfa` driven to the barracks junction panel (`15e583d`); adaptive armour checked again and its rules confirmed absent from the data (`f9a3fd6`). 0.9.1 (`8b4af99`; local app `dist/ArenaVM-ef2-0.9.1.app`, built from `f9a3fd6`) packages them. After 0.9.1: Enterprise visit 1's holodeck lesson played to its end and back to deck 8 (`574e002`); `m2l2-sfa` driven to `ent-deck8` with no god mode, so **mission 2 plays through in the real loop**; the drive's `fire` with `ARENAVM_AIM` pulls the trigger only with something in its sights, `ARENAVM_TRACE_PRINT` shows what scripts print, an `@file` drive is read from the folder the command was given in, and a `;` inside a drive comment no longer splits it (`af83148`). After 0.9.1, in 0.9.2: the frame time clamped to 0 to 0.1 s and turning taking no negative or NaN step, after a "min > max" panic once in `m2l2` (likely cause, not reproduced); a panic in the real loop writes `<home>/ef2/crash-<time>.txt` with the panic, a backtrace and the debug dump's text kept each second; `ARENAVM_CRASH_AT` (`22fdee4`); levels left by a script level change kept and restored on return unless a `game.` variable their setup read (and didn't clear) has changed (**assumed** rule), the script command `map`, saves keeping waiting threads and kept levels, `ARENAVM_LOAD` and the drive's `save`, and Enterprise visit 1 driven from `m2l2` through deck 8, the lesson, deck 7a and the bridge to `m3l1a-forever` (`c0ccc52`); `m3l1a` reached but not driven past its first room (`0af9468`). 0.9.2 (`d4db4b4`; local app `dist/ArenaVM-ef2-0.9.2.app`, built from `d4db4b4`) packages them. After 0.9.2: the player falls by a level's `physicsvar` gravity, kept in saves (`ee84af6`); toggle doors and brushes' map keys (`4fb4bb2`); `m3l1a-forever` driven to its exit (`23839b1`); `m3l1b-forever` driven to its exit, no engine change (`006d78a`); door leaves opened together and pushable characters (`7eb72a5`); `m3l2-forever` driven to the bridge, `RetrieveLogs` done, and stopped there (`8f0a71b`); `useentity` puts the player in a stationary vehicle such as `m6-exterior`'s turret: limits and weapon from its model definition, `lock`, saved; the turret's model doesn't turn with the view and weapon switching isn't blocked (`7f46d71`). 0.9.3 (`04bf04d`; local app `dist/ArenaVM-ef2-0.9.3.app`, built from `04bf04d`) packages them. After 0.9.3: a cinematic object restored from a save reads its file again, so `m3l2`'s transporter scene no longer freezes behind a black fade after a load (`9060cfa`); `m3l2-forever` driven to its end, so **mission 3 plays through in the real loop** into Enterprise visit 2 (`ece5ff1`); the turret's model turns with the view and `disableinventory` blocks weapon switching, unit-tested only (`1380a29`); `rotateX`/`rotateZ` moves about the entity's own axes and Enterprise visit 2 driven into `m4l1a-attrexian_station` (`3e10cb3`); flying creatures left in the air fall to the floor (600 units a second, assumed), `getAngles` from 0 to 360, script-turned brushes colliding turned (`38f7dc8`). 0.9.4 (`9da9435`; local app `dist/ArenaVM-ef2-0.9.4.app`, built from `9da9435`) packages them. After 0.9.4: push triggers, breakable brushes, clip rules for characters and the tilted-floor sweep (`5e4bff7`); bound things carried through their own turns, origin-brush doors and `suicide` (`ad05f01`); the phaser's `regenammo` and the player walking out of a character (`cb55b46`); `hurt` and `kill` (`e99c0bd`); the drive ending when the player dies (`2bf6b77`); walking only away from an overlapped character (`31d1730`); `m4l1a` driven to its exit into `m4l1b` (`35fee47`); the prologue's `mwc_setposition` and no captions over a script's screen (`5fd1a84`, assumed); the tricorder's sounds, the puzzle's item brought out on Use (inferred) (`6eead51`); the AI movement fixes above. 0.9.5 (`a74249e`; local app `dist/ArenaVM-ef2-0.9.5.app`, built from `a74249e`) packages them. After 0.9.5: the `m1l1a` and `m1l1b` drives' recorded stops explained as a test-setup error, not a regression (`36bdad3`, below); a player saved on a moving platform is saved where it will carry them (`1863f06`); mission 1's drives played as one game, with the phaser once the plasma runs out (`4abea66`); the drive's `aim <targetname>` step, keeping the view on its target, and every route's shots and tricorder uses aimed by name (`3d8aa2a`, `aa96a4e`, `11c70b1`); the player's eye at 85, the game DLL's default view height (`2fc2c6c`) |
| [8 Modding](implementation-plan/phase-8-modding.md) | — | Not started | Provenance stamp in exports only |
| [9 More games](implementation-plan/phase-9-more-games.md) | — | Not started | `IBSP` v46 layout implemented, never run on real data |

!!! note "Correction: mission 1's drives did not regress"
    Until this revision the site said the `m1l1a` and `m1l1b` drives stopped part way at
    `9da9435` and `a74249e` (`m1l1a` at the lift, `m1l1b` at `forcefield_modulate_3`), a
    regression under investigation. It was a test-setup error (`36bdad3`): those runs had
    `ARENAVM_AIM=1` set, which turns the view to the nearest enemy and fires only with one in its
    sights, so the shots these routes aimed with `face` (distribution node 2, the conduits, the
    tricorder on its panel) never landed; 0.9.2 stops at the same places with it. Run as their
    headers say, without it, both reach their exits on 0.9.5 (fresh home folder, alone and with
    four runs at once). The route headers now say so. `m1l1a` also stood 30 s at `go 900 -950`,
    a waypoint that grazed a wall's corner; the route now passes at x 940.

**Mission 1 plays through in the real loop** (since `a8a73cd`, version 0.9.0): drive routes of
player actions, with no teleports and no god mode, take it from `m1l1a` through `m1l1b`, `m1l1c`,
`m1l2a`, `m1l2b`, `m1l2c` and `m1l3` to `m2l0-sfa` and on to `m2l1-sfa`. Since `4abea66` the
drives also play **as one game**, each level's after the last from `m1l1a`: the plasma weapons ran
dry in `m1l1c` (nothing on the way refills them, and a game played from the start gets no
loadout's), so from power coupling 3 on the routes shoot with the phaser; `m1l1a` to `m1l2c` then
played into `m1l3` (two runs, the second from a save before generator 2's cup), and `m1l3` and
`m2l0` into `m2l1`. Since `11c70b1` the routes' shots and tricorder uses aim at their targets by
name, checked by mission 1 played as one game into `m1l3`. One stop is **not explained**
(`b3e5bbc`): in one of four runs played on from `m1l1a` into `m1l1c`, the end-of-hallway lift
didn't rise within the drive's 35 s wait (its call volume waits for Chell and Telsia); it hasn't
recurred in three traced runs since. Three qualifications:
the branch is taken in one order only (`m1l2b` first, `m1l2c` second); `m1l3`'s boss is fought with
the aiming hook (`ARENAVM_AIM`) and falls in about 15 s, because its adaptive armour isn't modelled;
and no mission has been played through **by hand**. Everything else is checked piece by piece and
with captures; expect scripts that wait for something not implemented. Training 1 to 3 play to
their exits in the real loop (no teleports since `ae0249c`), and the staged visit check reaches
every mission 1 exit (since `425d449`).

**Mission 2 plays through in the real loop** (since `af83148`): `m2l0-sfa` and `m2l1-sfa` play
through to `m2l2-sfa` (`a8a73cd`, `9b80be6`), and `m2l2-sfa` is driven from its start to
`ent-deck8` with no god mode: the barracks junction panel and its spawn waves, the second lift,
the great hall's waves and Picard's scene (skipped), changing level at 454 s of play on 100
health. It took enemies firing at the data's rate (`5940b9d`) and the drive holding fire with
nothing in its sights, so the level's plasma lasts; the eleven-strong wave that had seemed to kill
the player is four waves of one to three, each waiting for the last to die. The same
qualifications as mission 1 apply: `m2l2` is fought with the aiming hook, `m2l1` answers its
choice with `ARENAVM_CHOICE`, and nothing has been played by hand.

**Enterprise visit 1** is driven from deck 8 into the holodeck lesson (`ca64ba5`, `2d3e1ae`),
and since `574e002` the lesson plays to its end and returns to deck 8, where the holodeck
objective completes (73 s, run from the lesson's own start with no god mode). Started with
`--map ent-deck8`, the visit waits in its arrival scene, which needs the game variables m2l2's end
sets. **Since `c0ccc52` visit 1 plays through in the real loop, chained from `m2l2`** with no god
mode: back on deck 8 as it was left after the lesson (levels left by a script level change are
kept, by an **assumed** rule; [levels kept across level changes](features/kept-levels.md)), the
lift to deck 7a for Jurot and Chell, the lift to the bridge and Picard's scene into
`m3l1a-forever`. It also needed the script command `map` (the turbolifts) and saves that keep
threads waiting to start.

**Mission 3 plays through in the real loop** (since `ece5ff1`). `m3l1a-forever` plays from
visit 1's arrival to its exit (`23839b1`): the cargo bay's door panel is reached over the diagonal
crate stack from the west, and the turbolift shaft crossed in one low-gravity jump, which needed
the level's `physicsvar` gravity (`ee84af6`); the team follows into the airlock since its doors
wait for the script and its clip starts not solid (`4fb4bb2`). `m3l1b-forever` plays to its
turbolift into `m3l2` with no engine change (`006d78a`). `m3l2-forever` is driven from its
turbolift (both door leaves now open, `7eb72a5`) past Franklin's scene to the bridge, whose scene
completes `RetrieveLogs` (`8f0a71b`), and since `ece5ff1` on to its end: the way to the
transporter room is a crouch-height tunnel (about 70 units high) on the north side of the broken
hall at x -1384, through crew quarters and down a second tunnel to the force fields' button; the
transporter console's scene completes `RescueCrew` and starts the 180 s timer; the rescue phase
runs back through the side door the hall's collapse blows open, the quarters and the north
corridor to the bridge, and the level changes to `ent-deck1_bridge` with about 107 s of the timer
left (one run from the level start, no teleports or god mode). The earlier stop was the route not
crouching, not an engine fault; the one engine fix it needed is that a cinematic object restored
from a save reads its `.cin` again (`9060cfa`), without which the transporter scene froze the
player behind a black fade after a load. The same qualifications apply: `m3l1b` and `m3l2` are
fought with the aiming hook, and nothing has been played by hand.

**Enterprise visit 2 plays through in the real loop** (since `3e10cb3`), driven from `m3l2`'s
end: the debrief (skipped), the turbolift to deck 7b, the bay lift, three talks with Chell, up the
shuttle's rear ramp to its console, where holding Use stands in for the modulation minigame and
completes `IGM2RepairShuttle` (about 21 s of the 80 s countdown used), and the departure into
`m4l1a-attrexian_station`. The ramp could be climbed only once `rotateXdown` turned it about its
own pitch axis rather than the world's x axis ([scripted turns](features/scripted-turns.md)). A
regression run from `m3l2`'s start save plays `m3l2`, visit 2 and into `m4l1a` without a teleport
(`38f7dc8`).

**Mission 4: `m4l1a` plays to its exit; mission 4 is not played through.** Since `35fee47`
`scripts/drives/ef2/m4l1a-attrexian_station.drive` (with `ARENAVM_AIM`, no teleports) plays
`m4l1a-attrexian_station` from the start of the shuttle-bay fight to the lift into
`m4l1b-attrexian_station`: the bay (lurkers, the crate stack, the fallen brace, the catwalk and
its falling grates), the hallways, the cart puzzle and ride, the barricade, the escort, the
decompression (its stop panel reached about 8 s into the 35 s), the weapons locker
(`HelpAttrexian`; healing at the east console), the return scene and the lift. It was checked as
two runs, from the bay save to the weapon dude's scene and from there into `m4l1b`; the fights
are not the same twice, and the player arrives with 10 to 60 health so far. On the way
`38f7dc8` made flying lurkers fall to the floor ([characters left in the
air](features/falling-characters.md)) and the fallen brace's loop run; then the cubby lurkers
came out once push triggers, breakable brushes and characters' clip rules worked (`5e4bff7`,
[push triggers and breakable brushes](features/push-triggers.md), [character clips and
bodies](features/character-clips.md)), the player stopped stalling on the tilted grate
(`5e4bff7`), the cart's body kept carrying its rider through its scripted tip, the barricade's
`suicide` killed and the origin-brush `jimmyjuicer` door opened (`ad05f01`), the phaser
recharged (`cb55b46`), the player could leave a character standing in them (`cb55b46`,
`31d1730`), and the air supply could kill (`e99c0bd`). The crates were never the problem: the
route was. `GetBackAttrexian` is never listed (not looked into). **`m4l1b`, `m4l2b` and
Enterprise visit 3 have no drive routes.** `m4l1b` was played in the real loop from a save on its
opening lift (with `ARENAVM_AIM`, no teleports, not yet a route) through the hallways to the
control room, where `LaunchPod` shows; the pod launch trigger on the upper level wasn't reached
and the 35 s timer ran out (`4abea66`, level note). The save had kept the player mid-ride over
the empty shaft, which `1863f06` fixed.

**`m1l1a` hand test on 0.9.4.** Walking the player round Chang and the drones by hand found
teammates running on the spot and ending up inside the player, drones cycling their state
machines every think and walking into a player-clip forcefield, and the team's weapons left
floating after the beam-out; all fixed in the `ai-movement` branch (merged `46c4db7`;
[AI movement](features/ai-movement.md)), checked by hand walks and unit tests, not by the
`m1l1a` drive. After 0.9.5 the walk back up the first corridor was held up 5 s by Chang, pushed
26 units aside and no further; touching is now measured along each axis (`e19ae80`; [pushing
characters aside](features/pushing-characters.md)). `m0-intro`'s prologue text no longer overlaps (`5fd1a84`;
[moving menu widgets](features/menu-widget-motion.md)).

**`m6-exterior`'s turret** is taken over since `7f46d71`, checked in the real loop only with
teleports and god mode (not a play-through): the three sabotage devices complete
`ClearHullOfSaboteurs` and `beginStage2` puts the player in the locked turret with the
Enterprise cannon ([turrets](features/turrets.md)). Since `1380a29` the turret's model turns with
the view and its `disableinventory` blocks weapon switching; both are unit-tested only, not seen
in a run. The stage 2 fight was not played.

### Levels that reach their exit without hands

As of `2fc2c6c` (`36bdad3` showed that the `m1l1a` and `m1l1b` stops `35fee47` recorded were runs made with `ARENAVM_AIM` set, and took `m1l1a`'s route clear of a wall corner; `4abea66` played mission 1's drives as one game; `3d8aa2a` and `11c70b1` made the routes' shots aim by name; at `a74249e`, `35fee47` added the `m4l1a` route; at `9da9435`, `ece5ff1` took the `m3l2` route to its end and `3e10cb3` added the visit 2 route into `m4l1a`; at `04bf04d`, `23839b1` added the `m3l1a` route, `006d78a` the `m3l1b` route and `8f0a71b` the `m3l2` route, to the bridge only; at `d4db4b4`, `c0ccc52` took the visit 1 route, chained from `m2l2`, through deck 7a and the
bridge into `m3l1a-forever`; at `af83148`, `af83148` took the `m2l2` route to `ent-deck8` and `574e002` the deck 8 visit 1
route through the lesson and back; at `f9a3fd6`, `9b80be6` added the `m2l1` route, `ca64ba5` the deck 8 visit 1 route and
`15e583d` the `m2l2` route, none of them in the gate; at `74c2911`, `a8a73cd` added the `m1l2c`, `m1l3` and `m2l0` routes; `b55f4df` took the `m1l1c`
route to its exit and added `m1l2a` and `m1l2b`; `df6b579` took the `m1l1a` route to its exit,
`8a7088c` added the `m1l1b` route and `2c72701` the first `m1l1c` one; `f8f4d3a` and `ae0249c`
removed the drive routes' teleports, `ce059f9` added the `m1l1a` route; `425d449` added the drive
routes and mission 1; before, unchanged since `578ec73`), from the commit messages and level notes
on the code branch. **Real loop** says whether the level reaches its exit in the real game loop
from player actions (a drive route or the shooting-gallery hook) rather than in a staged check;
the drive routes are run with `ARENAVM_DRIVE=@scripts/drives/ef2/<map>.drive`, and none is in the gate.

| Run | Levels | Real loop | Notes |
|---|---|---|---|
| Gate: `ARENAVM_VISIT_FIGHT=1 --arena-visit-check` | `ent-training1` to `ent-training4`, `m0-intro`, `credits` | Staged | Part of `scripts/check.sh` |
| Drive `ent-training1.drive`, `--map ent-training1` | `ent-training1` (to `ent-training2` at about 115 s) | Yes | Since `425d449`; no teleports since `f8f4d3a` (the crouch-jump crates are climbed) |
| Drive `ent-training2.drive`, `--map ent-training2` | `ent-training2` (to `ent-training3` at 75 s) | Yes | Since `425d449`; no teleports |
| Drive `ent-training3.drive`, `--map ent-training3` | `ent-training3` (to `ent-training4`) | Yes | Since `425d449`; no teleports since `ae0249c` (the night-vision walkway is walked) |
| Drive `m1l1a-borg_sphere.drive`, `--map m1l1a-borg_sphere` | `m1l1a` (to `m1l1b-borg_sphere` at 136 s; FindChell completed at 52 s) | Yes, run without `ARENAVM_AIM` | Since `df6b579`, which made the spark emitters by the conduit hole unsolid; no teleports, no god mode. Power coupling 1 is shot from inside its shaft, reached by crawling. From `ce059f9` to then the route stopped at `forcefield_green3`. The stop at the lift recorded at `9da9435` and `a74249e` was a run with `ARENAVM_AIM` set (`36bdad3`); since `3d8aa2a` its four shots `aim` at their targets by name |
| Drive `m1l1b-borg_sphere.drive`, `--map m1l1b-borg_sphere` | `m1l1b` (to `m1l1c-borg_sphere` at 215 s; RescueChang completed at 143 s) | Yes, run without `ARENAVM_AIM` | Since `8a7088c`; needed `8f87d91` (Chell sets off her console trigger) and `8a7088c` (conduits' damage triggers with no health). No teleports, no god mode. The stop at `forcefield_modulate_3` recorded at `9da9435` and `a74249e` was a run with `ARENAVM_AIM` set (`36bdad3`) |
| Drive `m1l1c-borg_sphere.drive`, `--map m1l1c-borg_sphere` | `m1l1c` (MainLift shown at 114 s, completed at 231 s; to `m1l2a-borg_sphere`) | Yes | Since `b55f4df`; needed `3947729` (Chell carried by the start lift, which stops at its goal), `be65fb2` (the end lift waits for Chell and Telsia) and `bf08712` (they step out of the way at the top). `forcefield_green9` is the way on, not a gate. From `2c72701` to then the route ended at the top of the end-of-hallway lift. No teleports, no god mode |
| Drive `m1l2a-borg_sphere.drive`, chained from `m1l1c` | `m1l2a` (FindImod done; to `m1l2b-borg_sphere` by the west exit at about 75 s) | Yes | Since `b55f4df`; no teleports, no god mode. Weapon slots assume entry from `m1l1c`. The east exit to `m1l2c` isn't driven |
| Drive `m1l2b-borg_sphere.drive`, from `m1l2a` | `m1l2b` as the first branch map (generators 1 and 2 at 102 s and 197 s; to `m1l2c-borg_sphere` at about 260 s) | Yes | Since `b55f4df`; needed `c8c725d` (Chell and Telsia ride the 1856-unit main lift) and `463cf5b` (generator 1's power cup is hit only crouched). The second visit (to `m1l3`) isn't driven |
| Drive `m1l2c-borg_sphere.drive`, chained from `m1l2b` | `m1l2c` as the second branch map (generator 3 at 90 s; to `m1l3-borg_boss`) | Yes | Since `a8a73cd`; no teleports, no god mode. Started directly, the second visit isn't set up and the field blocks the corridor. The first visit (from `m1l2a`) isn't driven |
| `ARENAVM_AIM=1`, drive `m1l3-borg_boss.drive`, chained from `m1l2c` | `m1l3` (boss dead in about 15 s; to `m2l0-sfa`) | Yes, with the aiming hook | Since `a8a73cd`. The boss's adaptive armour isn't modelled, so the arena's nodes and panels are never needed; not yet the game's fight |
| Drive `m2l0-sfa.drive`, chained from `m1l3` | `m2l0` (both scenes skipped; to `m2l1-sfa`) | Yes | Since `a8a73cd` |
| `ARENAVM_CHOICE=1`, drive `m2l1-sfa.drive` | `m2l1` (both turbolifts, the Tuvok scene skipped, the headmaster, Telsia's call and the courtyard scene; to `m2l2-sfa`) | Yes | Since `9b80be6`; needed `75ee751` (map `uservar` keys, moving trigger volumes, `vec_x`) and `9b80be6` (the lecture hall cab turned on its pivot, colliding turned). The broken-turbolift errand is switched off by the level's own script |
| `ARENAVM_AIM=1`, drive `m2l2-sfa.drive` | `m2l2` (`RepairDoorBarracks` and `EscapeFacility` completed, Picard's scene skipped; to `ent-deck8` at 454 s, health 100) | Yes, with the aiming hook | Since `af83148`, no god mode; needed `83d2152` (the first lift's bound doors), `5940b9d` (enemies' fire rate) and `af83148`'s fire only with something in sight. From `15e583d` to then the route ended at the barracks panel |
| `ARENAVM_AIM=1`, drive `ent-deck8-visit1.drive`, `--map ent-deck8` | `ent-deck8` visit 1 (arrival and Korban's scene skipped, `IGM1VisitArmory` completed, the rifle touched; to `ent-training_weap1`) | Yes, with the aiming hook | Since `ca64ba5`; needed `4b6d8cc` (the visit's objectives load) and `ca64ba5` (the rifle on its stand can be touched) |
| The lesson part of the same drive, `--map ent-training_weap1` with the rifle given | All six mercenaries die; to `ent-deck8` at 73 s, where `igm1holodeck` completes | Yes, with the aiming hook | Since `574e002`, no god mode: the shotgun mercenaries come once `groupattack` tells their group, and the route hunts the pistol mercenaries at their own nodes. From `2d3e1ae` to then only the nearest fell. The whole visit from `--map ent-deck8` waits in the arrival scene (it needs `m2l2`'s variables) |
| `ARENAVM_AIM=1`, `m2l2-sfa.drive` and `ent-deck8-visit1.drive` as one drive, `--map m2l2-sfa` | `m2l2`, then visit 1 whole: `ent-deck8`, the lesson, deck 8 as it was left, `ent-deck7a` (`IGM1VisitLockers`, `IGM1VisitBreifing`, counter 5), `ent-deck1_bridge`, Picard's scene skipped; to `m3l1a-forever` | Yes, with the aiming hook | Since `c0ccc52`, no god mode; needed levels kept across level changes (assumed rule), the `map` command and saves keeping waiting threads |
| `ARENAVM_LOAD=auto`, drive `m3l1a-forever.drive`, from `m3l1a`'s arrival save | `m3l1a` (cargo bay panel, the shaft jump, `RestoreGravity`, the airlock; to `m3l1b-forever`, about 5 minutes of play) | Yes | Since `23839b1`, no teleports; needed `ee84af6` (low gravity) and `4fb4bb2` (airlock doors and clip). The save used predates `4fb4bb2`, so it was run with the clip and door state as the map keys now give them. From `0af9468` to then the route stopped at the cargo bay's door panel |
| `ARENAVM_AIM=1`, drive `m3l1b-forever.drive`, from `m3l1b`'s arrival | `m3l1b` (the lounge, the tubes, engineering's console, the Picard scene skipped, the turbolift power; to `m3l2-forever`, about 4 minutes of play) | Yes, with the aiming hook | Since `006d78a`, no teleports, no god mode, no engine change. The lounge's far door arms about 30 s after its scare starts (not explained) |
| `ARENAVM_AIM=1`, drive `m3l2-forever.drive`, from `m3l2`'s start | `m3l2` (Franklin's scene, the bridge scene skipped, `RetrieveLogs`; the crouch tunnels to the force fields' button, the transporter scene, `RescueCrew`; the run back through the blown side door, `RescueChell`; to `ent-deck1_bridge` with about 107 s of the 180 s timer left) | Yes, with the aiming hook | Since `ece5ff1`, no teleports, no god mode; needed `7eb72a5` (the turbolift's two leaves) and `9060cfa` (the transporter scene after a load). From `8f0a71b` to then the route stopped on the bridge |
| `ARENAVM_AIM=1`, drive `ent-deck1-visit2.drive`, from `m3l2`'s end | `ent-deck1_bridge` visit 2 (debrief skipped, `IGM2GoToShuttleBay`), `ent-deck7b` (Chell, the shuttle repair by holding Use, `IGM2RepairShuttle` with about 21 s of the 80 s countdown used, the departure skipped); to `m4l1a-attrexian_station` | Yes, with the aiming hook | Since `3e10cb3`; needed `3e10cb3`'s turn about the ramp's own axis. Run from a save on arriving from `m3l2`; at `38f7dc8` a regression run from `m3l2`'s start save played `m3l2`, visit 2 and into `m4l1a` without a teleport |
| `ARENAVM_AIM=1`, drive `m4l1a-attrexian_station.drive`, after the visit 2 drive (or from the bay save) | `m4l1a` (the bay fight and climb, the catwalk, the cart, the barricade, the escort, the decompression, the weapons locker, `HelpAttrexian`, the return scene; to `m4l1b-attrexian_station`) | Yes, with the aiming hook | Since `35fee47`, no teleports; checked as two runs (bay save to the weapon dude's scene, then into `m4l1b`). Needed `38f7dc8`, `5e4bff7`, `ad05f01`, `cb55b46`, `e99c0bd`, `31d1730`. Arrives with 10 to 60 health; heals at the east console |
| `ARENAVM_VISIT_FIGHT=1 ARENAVM_VISIT_LEVELS=8 --arena-visit-check m1l1a-borg_sphere` | Every mission 1 map: `m1l1a` through `m1l2c`, `m1l2b` and `m1l3` (to `m2l0-sfa` at 127 s into `m1l3`), then `m2l0-sfa` to `m2l1-sfa` | Staged | Since `425d449` (puzzles, `turntoangle`, the exits tried last). Takes the branch in the other order (`m1l2c` first) |
| `ARENAVM_VISIT_FIGHT=1 --arena-visit-check` | `secret1`, `secret3`, `m6-deck1_bridge_redalert` (to `m6-exterior`) | Staged | Not in the gate |
| `--arena-fight-check` | `ent-training_weap1` to `_weap4` | Staged | End with a level change |
| `ARENAVM_AIM=1 ARENAVM_FIRE=1 --map ent-training4` | `ent-training4` through `m0-intro` into `m1l1a` | Yes, with the aiming hook | Both target waves shot |
| `--map credits` | `credits` | Yes | Disconnects to the menu at 266.5 s |
| `--arena-visit-check m5l1b-drull_ruins1` | Runs to 128 s | Staged | Before `53d498d` it overflowed its stack |
| `--arena-visit-check m9l1b-klingon_base` | `m9l1b` (exit at 32 s) | Staged | Since `578ec73`: a character runs its four node paths |
| `--arena-visit-check ent-deck11`, `m8l2a-drull_ruins2` | Conversation choices answered (at 33 s and 18 s) and the visits go on | Staged | Since `ad04fa1`; not stated whether they reach their exits |

### The secret maps

From `ARENAVM.md`, `KNOWN_ISSUES.md` and `OTHER_MAPS.md` at `ce059f9`, in the Secrets screen's
order ([secrets](features/secrets.md)):

| Button | Map | State |
|---|---|---|
| 1 | `secret1` | Reaches its exit in the visit check with fighting; busy views near 40 fps at Retina resolution |
| 2 | `secret2` | The visit check stops at 50 s waiting for the first fighter to be hit three times; the level note (`secret2.md`) records the fighters as neither firing nor flying their paths. Not hand-tested recently |
| 3 | `ef2_minigame2` | Playable in part since `bde9ede`: played through fixed cameras, the player drawn running or standing, fighting, with the HUD; cameras watch the player and switch at the triggers. Movement is relative to the player's facing. Since `425d449` its pickups spawn and can be picked up; since `09d4e3d` they are drawn, in their own skin (checked with a capture; [fixed-camera levels](features/fixed-camera-levels.md)) |
| 4 | `zoo1` | Walks; the "empty space" at the start is the map's own dense fog volume over the floor. The gallery's pictures show their captions while the tricorder's fire is held on them (since `425d449`, checked with a capture; [puzzles and tricorder scanning](features/puzzles-scanning.md)) |
| 5 | `secret3` | Reaches its exit in the visit check; the tetryon's muzzle flash, beam and impacts draw (captures, `051c2d7`) |
| 6 | `testmorph` | Use speaks only for the character faced; the eye level, then an assumed 88, was found consistent with the characters' size in the data (85 since `2fc2c6c`, from the game DLL; not rechecked here) |

## Known gaps

Grouped from `ARENAVM.md`. "Assumed" and "inferred" values are marked as they are in the code.

### Player and world

| Gap | Detail |
|---|---|
| Body heights assumed | Standing 92, crouched 54. The player model is about 98 units tall; the tutorial's duck pipes leave 66. Speeds and jump come from `game.cfg`. Since `2fc2c6c` the eye is 85, the game DLL's `sv_defaultviewheight` default (no longer assumed) |
| Ladder climb speed | 150, a guess |
| Falling damage assumed | Quake 3's thresholds (10 above 775, 5 above 633); EF2's own are in the executable |
| Prop solidity | Vertex-animated props are a box round their resting mesh; skeletal props aren't solid. Since `df6b579` a definition that is `ghost` or `notsolid` on spawning (effect emitters) makes its model unsolid; otherwise the definition's `setsize` isn't used |
| Touch triggers | Since `8f87d91` spawnflag 1 keeps the player out and 8 lets characters set one off (both **inferred** from the maps); bits 4, 16 and 32 aren't read |
| Call volumes | Resolved in `be65fb2`: a call volume waits for everyone its `requiredentity` names, and teammates walk to the lift's helper nodes. That a script's `requiredentity` adds a name rather than replacing the list is **inferred** |
| Body and eye heights (characters) | Since `3947729` checked against characters: Chell's feet within 2 units of the player's floor, her mesh 91 units tall, Tuvok's 97, against an eye then assumed at 88; since `2fc2c6c` the eye is 85, from the game DLL |
| Doors | Since `ad05f01` a door whose model has an origin brush opens on approach (its bounds from its brushes). `spawnflags` 64 taken to mean "opens on approach" (inferred); since `4fb4bb2` 32 means "stays open until a script closes it" (inferred) and brushes' `notsolid` and `hide` keys are applied at start; since `7eb72a5` leaves sharing a name open together unless spawnflag 4 (assumed). 63 of 751 doors don't test as blocking when closed (not checked whether by design). Saves made before `4fb4bb2` keep the old door and clip state ([doors](features/doors.md)) |
| Gravity | Since `ee84af6` the player falls by a level's `physicsvar` gravity; characters, shots and falling things keep the usual fall, and other physics variables are ignored ([level gravity](features/gravity.md)) |
| Pushing characters | Since `7eb72a5` a `pushable` non-enemy character the player walks into gives way (**inferred**; how far **assumed**); since `83c54d7` it steps off the player's line first, at the player's speed; since `e19ae80` until the two boxes no longer meet across the line, measured along each axis; seen in hand walks in `m1l1a` ([pushing characters aside](features/pushing-characters.md)) |
| Push triggers and breakable brushes | Since `5e4bff7`; a pusher's speed without one is 1000 (**assumed**) and its spawnflags aren't read (everything is pushed, **assumed**); whether `m4l1a`'s decompression pushers push the player in the original isn't known; breakable brushes' debris, `dmg` and earthquake aren't done; a thrown character isn't saved ([push triggers and breakable brushes](features/push-triggers.md)) |
| Clips for characters | Since `5e4bff7` player clips stop the player only and monster clips characters only (Alice keeps its rules); since `9c18211` an inline model of player clip only lets characters through; since `cb55b46`/`31d1730` a character the player is inside holds the player only against moves further in ([character clips and bodies](features/character-clips.md)) |
| Turrets | Since `7f46d71` `useentity` puts the player in a stationary vehicle; since `1380a29` its model turns with the view (the whole model, so a turret with a separate base would turn its base too) and `disableinventory` blocks weapon switching, both unit-tested only. Checked in `m6-exterior` with teleports and god mode only ([turrets](features/turrets.md)) |
| Characters left in the air | Since `38f7dc8` a character with its AI on and a floor below falls to it at 600 units a second (**assumed**); one with no floor below, bound, walking or moved by a script stays put ([characters left in the air](features/falling-characters.md)) |
| Two maps | `m8l1a-drull_ruins2` has no room at its start (opens flying); `m6-deck16_engineering` leaves the player in the air after a short walk. Causes unknown |
| Transporter effect | Characters fade over 1.5 s (assumed) inside the beam; which shader a kind uses is matched by name (inferred); no beam sound or particles |

### Game

| Gap | Detail |
|---|---|
| Puzzles | Holding Use within 128 units, or the tricorder's scan, solves after `puzzleobject_timetouse`; the tricorder minigames (`tri_keypad`, `tri_route`, `tri_mod`) don't run, the hold solves them. Since `6eead51` the puzzle's item (by name or `typeName`) comes out and scans while Use is held (**inferred**) |
| Conversation choices | Run on the game's choice screen; a choice waiting when a save is made is kept and asked again since `33c204b` |
| Weapons | Charge clips play but the charge time doesn't change the shot; no spread patterns, knockback or rare idle clips (`changeidle`); pool size 400 is provisional. Zoom works since `cda5733`: look speed isn't slowed while zoomed, how the original steps the zoom stages isn't in the data (**assumed**), and 0.2 s is assumed for a zoom with no `setzoomtime`. Since `cb55b46` `regenammo` refills a weapon's first mode while it isn't fired (the phaser); `regentime` in `gameplay.gdb` isn't read |
| Skill level | Applied since `33c204b`: `SkillLevel-PlayerDamage` scales harm to the player; falls not scaled (**assumed**); scripts read `skill`; nothing else in the data names a skill effect |
| Shot hit tests | A shot meeting a shootable volume within 48 units past a wall hits it (**assumed**, `425d449`) |
| Weapon effects | Drawn from the definitions since `b03b4dd`; dynamic lights (`tagdlight`), swipes, beam segments and jitter, and `uselasttrace` aren't; model temporary effects are sprites; grenades and torpedoes show only their trails. Sprite size, `scalerate`, `dofade` and the 10 s mark life are assumed |
| Tricorder | View modes step and tint the view since `ca3e78e` (the tint shader matched by name, inferred), saved since `33c204b`; the scan finds puzzles and archetypes and shows their captions since `425d449` (range 640 and the boxes round shapeless things **assumed**); radar and screen skins do nothing; minigames don't run |
| Terminals | Health, armour and, since `e26a6f3`, ammunition; `dispenser_instant` taken to mean one press runs to full (inferred) |
| Secrets | Collected and counted since `1bedc2a`; counting across every game is **assumed** (the original's rule is in its executable); `secretsfound` taken to mean `trigger_secret` areas (inferred); the concept-art `Secret` objects are shown nowhere |
| Gameplay database | `health`, `visiondistance`, the scan's descriptions (`425d449`), `SkillLevel-PlayerDamage` (`33c204b`) and the `Hold` objects for characters' fire (`5940b9d`) are applied; `fov`, `playerhatemodifier`, pain chances and the weapon objects' own figures aren't. The burst rifle's bullet does 13 by its definition, 15 by the database; which the original uses is open |
| Fixed-camera levels | Movement relative to the player's facing, not the camera's (`forceMoveType` not known) |
| Spawned models with no skeleton | Drawn since `09d4e3d`, as placed models are; not solid |
| Scene skipping | Esc (or Start) skips a scene whose script gave a `skipthread` since `e212c35`; the key is **assumed** (the data names none) |
| Driving the real loop | Routes for training 1 to 3 and all of mission 1 (`m1l1a` to `m2l0`, reaching `m2l1-sfa`) with no teleports since `a8a73cd`; `m2l1` to `m2l2` since `9b80be6`; `m2l2` to `ent-deck8` (`af83148`) and deck 8's visit 1 through the holodeck lesson and back (`574e002`), both with the aiming hook. Only one branch order (`m1l2b` first) is driven; `m1l3` uses the aiming hook. Since `c0ccc52` visit 1 runs chained from `m2l2` into `m3l1a-forever`; since `23839b1` and `006d78a` `m3l1a` and `m3l1b` are driven to their exits, and since `8f0a71b` `m3l2` to the bridge and since `ece5ff1` to its end, so mission 3 plays through; since `3e10cb3` Enterprise visit 2 is driven into `m4l1a`, and since `35fee47` `m4l1a` to its exit into `m4l1b`; `m4l1b`, `m4l2b` and visit 3 have no routes. The `m1l1a` and `m1l1b` stops recorded at `9da9435` and `a74249e` were runs with `ARENAVM_AIM` set, which breaks routes that aim by `face` or `aim` (`36bdad3`); run without it they reach their exits. Since `4abea66` mission 1's drives play as one game (the phaser once the plasma runs out); since `3d8aa2a` and `11c70b1` the routes' shots and tricorder uses `aim` at their targets by name. In one of four runs played on into `m1l1c`, its end lift didn't rise in time (`b3e5bbc`, not explained). Since `2bf6b77` a drive whose player dies prints the step and ends (before, it waited on the mission-failure screen). Doors close after their `wait` (3 s without one) unless flagged to wait for a script, so a late or angled approach sticks |
| Bosses | Adaptive armour (`armor "AdaptiveArmor"`) isn't modelled and its rules aren't in the data: `m1l3`'s boss falls to the i-mod in about 15 s and its nodes are never needed (`KNOWN_ISSUES.md`). Checked again in `f9a3fd6`: the boss's definitions, its aidata, the `.st` state machines, `gameplay.gdb` and the `m1l3` script hold only the bare `armor` line. Since `eaeb098` the rules are known from the game DLL (damage per means of death builds towards 300, `g_armoradaptionlimit`; the phaser and rifle means adapt; the adaptation lasts between levels; DLL task T-06), but not built. The boss's `disable` and `cripple` stages can now be reached through the named flags, not yet played |
| Controls | Every default key and the controller layout are **assumed** (no default bindings on the discs, `e85bff1`, `6703a32`); only the multiplayer commands aren't acted on. Since `cda5733` lean, aim, holster and pause work: lean's 24 units, 12 degrees and 0.2 s are **assumed**; the player's own state machine (`global/munro_torso.st`, which stops held fire while leaning) isn't run; holstering isn't saved |
| Night vision | Since `7d1539a`: full bright and the game's screen shader; not gated by any script (**inferred**); the key is **assumed** |
| Menus | Video and audio settings do nothing; sticks fixed to left/right; menu models unlit and shown behind every screen that includes them; `rendermodelrotateoffset` added to the offset (**assumed** reading, `67f11ee`); loading screen chosen by shortening the map name (inferred); simple save and load lists; no multimatch. Since `5fd1a84` moving widgets start from `mwc_setposition`, and spoken lines aren't captioned over a screen a level script opened (**assumed**) |
| Saves | Not during scenes; state machines restart on load; motion in progress finishes at once, and since `1863f06` a player standing on a moving platform is saved where it will carry them; a thing following a path (`followpath`) is not saved mid-path. Since `c0ccc52` saves keep threads waiting to start and the kept levels; since `ee84af6`, `7eb72a5` and `7f46d71` the level's gravity, characters' `pushable` and the vehicle the player is in; since `9060cfa` a cinematic object made by `createcinematic` reads its `.cin` again on load (the save holds only its name) |
| Levels returned to | Since `c0ccc52` a level the scripts leave is kept and comes back as it was left; when it is set up afresh instead (a `game.` variable its setup read has changed) is **assumed**. A level left during a scene isn't kept; any other change of map drops the kept levels |
| Crashes | A "min > max" panic seen once in `m2l2` at 99.8 s wasn't reproduced; the frame time is clamped since `22fdee4` (likely cause), and a panic in the real loop now writes a crash report ([crash reports](features/crash-reports.md)) |

### Characters

| Gap | Detail |
|---|---|
| Tuning | Health and vision distance from the archetype since `2c54ed7`. Since `5940b9d` fire rate and spread come from the weapon's `Hold` object and its own `shoot` clip (one mercenary's 20 shots a second became about 3, in bursts); the spread's unit (0.0002 radians) and the 32 by 92 target box are **assumed**. Since `7a16948` `torsoAimAndFireWeapon`'s four arguments are read as the game DLL does (fire blind, aim only, repeat, fail without a clear shot), pre-fire comes before aiming and aiming ends only on a clear shot. Skill doesn't change enemies |
| Faces | Since `c07ec7f` a line's expressions are cleared by the next whole expression, `MORPH_Base`/`exp_Base` and the line's end; that lid- and brow-only expressions layer on top is **assumed**. The mouth shapes were checked and are right (bone-frame offsets, sign, indexing, timing; no jaw bone); the common `c-t` shape lifting the lips is the original's own animation |
| Touching scripted models | A model with a touch thread and no trigger volume is touched against its `setsize` box, or 16 units round its origin (**assumed**, `ca64ba5`) |
| AI first pass | Since `574e002` `groupattack` tells the character's `setgroupid` group of its enemy, and `setnodeid` keeps a character to its own helper nodes (**inferred**). Snipers' `SnipeEnemy` runs since `9a95dae` (its arguments' reading **assumed**). Since `be65fb2` and `bf08712` `PLAYER_IN_CALL_VOLUME`, `GotoLiftPosition`, `IN_THE_WAY` and `MoveFromConeOfFire` run (96 units and 60 degrees **assumed**; the DLL's `IN_THE_WAY` rule is known, DLL task T-07, not yet done). Since `eaeb098` named actor flags, `OTHER_DIED`, `ACTOR_FLAG`, `TURRET_MODE`, `DISABLED`, `CRIPPLED`, `IN_ALCOVE` and the cone of fire follow the game DLL ([named actor flags](features/actor-flags.md)); since `2fc2c6c` sight has the DLL's field of view and range ([sight and the cone of fire](features/sight.md)). Strafing, cover, dodging, alarms, leaps and teleports hold position. Conditions about bone damage, damage type or incoming fire are false, so pain reactions, cover and some bosses don't work |
| Shots | Bullets instant, from chest height, aimed with the hold's spread and hitting a box about the target (since `5940b9d`; before, a fixed 50%), shown by the weapon's own effects (a line if it has none); a weapon that names a projectile launches it, shown by its trail. Since `3b6cc31` sight and shots pass clip brushes that aren't solid |
| Paths | Characters walk node paths at their clip's pace along node origins; `blindlyfollowpath`'s flag isn't read |
| Group death thread | When members were told different threads, the last one told wins (inferred) |
| Aiming | The whole body and head turn; arms don't aim up or down |
| Clip effects | Effect events run through `fx` since `b03b4dd` for every model on a skeleton, characters and props as well as weapons (`ARENAVM.md` corrected to say so in `e26a6f3`); attached models and render effects on clips don't run |
| Vertex-animated props | Switch clips with no events |
| Movement near the player | Since `83c54d7` a character's own walk stops 40 units from the player (**assumed**), a held-up walker rests; since `9c18211` `work` plays the node's clip, and since `aa96a4e` it ends as the game DLL's `Work` does: with the clip for a `waitforanim` node, after the node's `wait`, and otherwise never (the 4 s assumed before is gone), running the node's entry and exit threads; animation lists aren't read (no map node uses them). A patrol walks on without pausing (**inferred**), standing at its chain's end (**assumed**). Found and checked by hand in `m1l1a` ([AI movement](features/ai-movement.md)) |

### Rendering and sound

| Gap | Detail |
|---|---|
| Multitexture | Single-texture path; a few decorative scrolling layers missing |
| Model lighting | Placed models at full brightness; the light grid isn't read |
| Fog | Two maps have more than two fog volumes; the largest two are drawn |
| Viewscreens | Those showing another camera or a character stay black |
| Scene framing | Fov kept at the 4:3 height; letterbox bars 0.14 each (assumed). One reported shot still looks over a character's head, following from its camera data; not compared with the original |
| Frame rate | Each layer of each surface in view is its own draw call, its vertices rewritten on the CPU every frame. Views with over a thousand draw calls (parts of secret1) run near 40 fps at Retina resolution; training3 near 90 |
| Skies | `skyalpha` and other render effects aren't run; the sky room isn't fogged; maps hiding the sky behind `textures/common/sky` with no sky camera (m5l1a's opening) show black. secret1 and secret2 have no sky in their data |
| Sound | A script's `loopsound` loops until stopped since `360c147`, at one volume (assumed; volume and range arguments unused); `stopsound` can't cut short a one-shot sound; since `6eead51` a clip's `loopsound` loops while its clip plays (not saved), and only a projectile's or explosion's plays once; frame events past a clip's end fire at its end (**inferred**); the STX tricorder's `pre_fire` isn't played; speech isn't positioned |

### Scripts

| Gap | Detail |
|---|---|
| Unimplemented commands | Listed by `--arena-script-check`. `useentity` runs since `7f46d71` and `physicsvar` (gravity only) since `ee84af6`; `flags`, `setactorflag` and the other flag commands since `eaeb098`, `fakeplayer`/`removefakeplayer` and `addrequireddamagemod` since `2fc2c6c`. The game DLL task queue (`DLL_TASKS.md`, `57d7231`) lists those still accepted but not carried out: `projectileattackentity`, `nodamage`, `notouch`, `sendeventtogroup`, `checkforspace`, the talk and dialog modes, light styles; `m6-exterior`'s `handlesdamage` and `maxbosshealth` (stage 2's health bar and command ship) are still counted. `getstage` and `SnipeEnemy` were added in `9a95dae` but not yet run in a level that uses them (`branchdialog` runs since `ad04fa1`) |
| One script | Since `2fc2c6c` the four sewer-sighting functions of `m7l1b-attrexian_colony.scr` compile: each has a statement the compiler couldn't read (a stray `)`), which is now left out, to its `;`, with the rest of the function kept (how the original copes is **assumed**). `m7l1b` hasn't been played since |

### Extractor and platforms

| Gap | Detail |
|---|---|
| Exports | No vertex colours; hidden surface variants exported; no Godot `.tscn`; no RoQ export; not checked in Godot |
| `--no-data` app | Folder chooser untested |
| Windows | Not compiled or run since the fork |
| `IBSP` v46 | Not run on real data |

Per-game gaps, by what they block, are in `docs/games/ef2/KNOWN_ISSUES.md` on the `arenavm`
branch.
