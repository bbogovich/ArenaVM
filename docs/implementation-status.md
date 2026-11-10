# Implementation status

What is built, per phase, as of `arenavm` at `0f63681` (engine version 0.8.9, 2026-11-10). The
source of truth for results is `ARENAVM.md` on the code branch; this page restates it with the
measured figures and groups the known gaps.

## Per phase

| Phase | App | Status | Result |
|---|---|---|---|
| [0 Fork](implementation-plan/phase-0-fork.md) | `ArenaVM-alice-0.1.0` | Done | Alice validates 36 maps; the bundle tool works |
| [1 Disc and world](implementation-plan/phase-1-disc-and-world.md) | `ArenaVM-ef2-0.2.0` | Done | All 85 maps load and draw from raw disc contents. After 0.8.6: skies from the script's sky camera with the sky room's models, `farplane` fog (`481551e`); one buffer upload per draw flush through a vendored macroquad and PVS culling for waving surfaces, several times faster on macOS (`8c969d5`, `daac0ba`) |
| [2 Models](implementation-plan/phase-2-models.md) | `ArenaVM-ef2-0.3.0` | Done | Props and characters placed and animated |
| [3 Extractor](implementation-plan/phase-3-extractor.md) | `ArenaVM-ef2-0.4.0` | Done for X1, X2 | Checked in Blender 5.2; not yet in Godot |
| [4 Walk](implementation-plan/phase-4-walk.md) | `ArenaVM-ef2-0.5.0` to `0.5.2` | Done, with gaps | Player stands and walks on 83 of 85 maps; terrain; doors; music and ambient sound. 0.5.1: no double-drawn baked props; vertex light overbright. 0.5.2: own head meshes |
| [5 Scripts](implementation-plan/phase-5-scripts.md) | `ArenaVM-ef2-0.6.0` | Done for the world | All 245 scripts compile (4 functions in one fail); 84 of 85 levels run theirs. After 0.8.6: `do … while`; looping target chains stop. After 0.8.8: puzzles read from the map's keys and their failed thread fixed, `isplayeronground` (`425d449`); scripts read the skill level (`33c204b`); `skipthread`, and scenes skipped with Esc (`e212c35`). In 0.8.9: a trigger with no health marked `destructible` or `triggerondamage`, by the map or a script, goes at the first hit (`8a7088c`) |
| [6 Actors](implementation-plan/phase-6-actors.md) | `ArenaVM-ef2-0.7.0` | First pass | Live skeletons, faces, lip-sync, cinematics; 1,054 characters with state machines; enemies patrol, notice, approach, fire. After 0.8.6: every character can die; death and group death threads; `spawnnow`; morph files read, so lip-sync works for every character (`62df245`, confirmed by hand); characters fade (`1473278`); characters follow node paths (`578ec73`); the transporter beam is drawn (`e24fcb9`). After 0.8.7: `entry` and `exit` clip events (`17f8def`, `41bf7d0`); characters' shots shown by their weapon's effects (`b03b4dd`). After 0.8.7, in 0.8.8: characters take health and vision from their archetype in `global/gameplay.gdb` (`2c54ed7`; the Stalker 1800, not 40). After 0.8.8: a `turntoangle` past 180 finishes; spawners make items with no skeleton (`425d449`); models with no skeleton made in play drawn, spawner paths read from inside `models/` (`09d4e3d`); characters see and shoot through clip brushes that aren't solid (`3b6cc31`); `getstage` and `SnipeEnemy` (`9a95dae`, not yet run in a level). After 0.8.8, in 0.8.9: characters set off touch triggers flagged for them, spawnflag 8 (`8f87d91`) |
| [7 Game](implementation-plan/phase-7-game.md) | `ArenaVM-ef2-0.8.0` to `0.8.9` | First pass, hand-test fixes continuing | Opens on the game's menu; weapons, pickups, armour, death and retry, HUD, menus, objectives, saves, inventory carried; controller; ladders, falling damage, terminals, lifts, rebindable keys, overlay and dump. After 0.8.6: `game.` variables carried and saved; spawn spots and start threads; `triggerondeath`, `killtarget`, `followpath` for things; branching dialogue on the game's choice screen (`ad04fa1`); scene cameras framed at the 4:3 height (`4650e3f`); frame rate and draw counts in the overlay, `ARENAVM_TRACE_FRAME` (`c5d0a79`); models in menus (`07060d2`); loading screens (`0404192`). 0.8.7 (`b1e3ac6`, app `dist/ArenaVM-ef2-0.8.7.app` built locally) packages the above. After 0.8.7: the hands play the weapon's own clips (`41bf7d0`); weapon and explosion sounds from their definitions (`17f8def`); beams, muzzle flashes, impacts, trails, explosions and marks (`b03b4dd`); tricorder view modes (`ca3e78e`); shields picked up (`ff7879c`); energy terminals give ammunition and terminals refill (`e26a6f3`); golden starships collected, counted in `g_secretCount`, and the Secrets screen opened by its own `cvarvisibility` and `cvarcheckdisable` tests (`1bedc2a`); levels played through fixed cameras: the player drawn, `watch`, cameras switched (`bde9ede`); secret maps 4 to 6 checked (`051c2d7`); script sound loops (`360c147`). 0.8.8 (`2419813`, app `dist/ArenaVM-ef2-0.8.8.app` built locally) packages them. After 0.8.8: `ARENAVM_DRIVE` and `--arena-floor-map`, training 1 to 3 played to their exits in the real loop, driven ladder climbing, the tricorder scan with captions, shot hit margins, the visit check through mission 1 (`425d449`); a waiting choice and the view modes saved, the skill level applied (`33c204b`); training 1 and 3 driven with no teleport (`f8f4d3a`, `ae0249c`); items made in play drawn (`09d4e3d`); shots pass clip brushes that aren't solid (`3b6cc31`); scenes skipped with Esc or the drive's `skip` (`e212c35`); `m1l1a` driven in the real loop to Chell's release (`ce059f9`). 0.8.9 (`0f63681`; local app `dist/ArenaVM-ef2-0.8.9.app`) packages them with: models whose definition is `ghost` or `notsolid` not solid, `--arena-sight-check`, and `m1l1a` driven to its exit (`df6b579`); touch triggers' spawnflags 1 (not the player) and 8 (characters), inferred (`8f87d91`); damage triggers with no health that are `destructible` or `triggerondamage` set off by the first hit, and `m1l1b` driven to its exit (`8a7088c`); `m1l1c` driven through the Telsia rescue to the end-of-hallway lift (`2c72701`) |
| [8 Modding](implementation-plan/phase-8-modding.md) | — | Not started | Provenance stamp in exports only |
| [9 More games](implementation-plan/phase-9-more-games.md) | — | Not started | `IBSP` v46 layout implemented, never run on real data |

**No whole mission has been played through by hand or in the real loop.** Everything is
implemented but checked piece by piece and with captures; expect scripts that wait for something
not implemented. Since `425d449` the staged visit check reaches every mission 1 exit, and
training 1 to 3 play to their exits in the real loop from player actions, with no teleports since
`ae0249c`. Since `df6b579` and `8a7088c` the real loop plays `m1l1a` and `m1l1b`, mission 1's first
two maps, to their exits; since `2c72701` it plays `m1l1c` through the Telsia rescue to the
end-of-hallway lift, short of its exit. Mission 1 past that, and mission 2, aren't driven.

### Levels that reach their exit without hands

As of `0f63681` (`df6b579` took the `m1l1a` route to its exit, `8a7088c` added the `m1l1b` route
and `2c72701` the `m1l1c` one; `f8f4d3a` and `ae0249c` removed the drive routes' teleports,
`ce059f9` added the `m1l1a` route; `425d449` added the drive routes and mission 1; before,
unchanged since `578ec73`), from the commit messages and level notes on the code branch:

| Run | Levels | Notes |
|---|---|---|
| Gate: `ARENAVM_VISIT_FIGHT=1 --arena-visit-check` | `ent-training1` to `ent-training4`, `m0-intro`, `credits` | Part of `scripts/check.sh` |
| Real game loop, `ARENAVM_DRIVE=@scripts/drives/ent-training1.drive --map ent-training1` | `ent-training1` (to `ent-training2` at about 115 s) | Since `425d449`; no teleports since `f8f4d3a` (the crouch-jump crates are climbed). Not in the gate |
| Real game loop, `ARENAVM_DRIVE=@scripts/drives/ent-training2.drive --map ent-training2` | `ent-training2` (to `ent-training3` at 75 s) | Since `425d449`; no teleports. Not in the gate |
| Real game loop, `ARENAVM_DRIVE=@scripts/drives/ent-training3.drive --map ent-training3` | `ent-training3` (to `ent-training4`) | Since `425d449`; no teleports since `ae0249c` (the night-vision walkway is walked). Not in the gate |
| Real game loop, `ARENAVM_DRIVE=@scripts/drives/m1l1a-borg_sphere.drive --map m1l1a-borg_sphere` | `m1l1a` (to `m1l1b-borg_sphere` at 136 s; FindChell completed at 52 s) | Since `df6b579`, which made the spark emitters by the conduit hole unsolid; no teleports, no god mode. Power coupling 1 is shot from inside its shaft, reached by crawling. From `ce059f9` to then the route stopped at `forcefield_green3`. Not in the gate |
| Real game loop, `ARENAVM_DRIVE=@scripts/drives/m1l1b-borg_sphere.drive --map m1l1b-borg_sphere` | `m1l1b` (to `m1l1c-borg_sphere` at 215 s; RescueChang completed at 143 s) | Since `8a7088c`; needed `8f87d91` (Chell sets off her console trigger) and `8a7088c` (conduits' damage triggers with no health). No teleports, no god mode. Not in the gate |
| Real game loop, `ARENAVM_DRIVE=@scripts/drives/m1l1c-borg_sphere.drive --map m1l1c-borg_sphere` | `m1l1c` to the top of the end-of-hallway lift (SaveTelsia completed, MainLift shown at 114 s, lift top at 163 s); does **not** reach the exit | Since `2c72701`; no teleports, no god mode. The way past `forcefield_green9` and `_10` to the main lift isn't found; no engine fault is known to block it. Not in the gate |
| `ARENAVM_VISIT_FIGHT=1 ARENAVM_VISIT_LEVELS=8 --arena-visit-check m1l1a-borg_sphere` | Every mission 1 map: `m1l1a` through `m1l2c`, `m1l2b` and `m1l3` (to `m2l0-sfa` at 127 s into `m1l3`), then `m2l0-sfa` to `m2l1-sfa` | Since `425d449` (puzzles, `turntoangle`, the exits tried last). Staged, not a play-through |
| `ARENAVM_VISIT_FIGHT=1 --arena-visit-check` | `secret1`, `secret3`, `m6-deck1_bridge_redalert` (to `m6-exterior`) | Not in the gate |
| `--arena-fight-check` | `ent-training_weap1` to `_weap4` | End with a level change |
| Real game loop, `ARENAVM_AIM=1 ARENAVM_FIRE=1 --map ent-training4` | `ent-training4` through `m0-intro` into `m1l1a` | Both target waves shot |
| Real game loop, `--map credits` | `credits` | Disconnects to the menu at 266.5 s |
| `--arena-visit-check m5l1b-drull_ruins1` | Runs to 128 s | Before `53d498d` it overflowed its stack |
| `--arena-visit-check m9l1b-klingon_base` | `m9l1b` (exit at 32 s) | Since `578ec73`: a character runs its four node paths |
| `--arena-visit-check ent-deck11`, `m8l2a-drull_ruins2` | Conversation choices answered (at 33 s and 18 s) and the visits go on | Since `ad04fa1`; not stated whether they reach their exits |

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
| 6 | `testmorph` | Use speaks only for the character faced; eye level 88 is consistent with the characters' size in the data (assumed eye height) |

## Known gaps

Grouped from `ARENAVM.md`. "Assumed" and "inferred" values are marked as they are in the code.

### Player and world

| Gap | Detail |
|---|---|
| Body and eye heights assumed | Standing 92, crouched 54, eye 88. The player model is about 98 units tall; the tutorial's duck pipes leave 66. Speeds and jump come from `game.cfg`. |
| Ladder climb speed | 150, a guess |
| Falling damage assumed | Quake 3's thresholds (10 above 775, 5 above 633); EF2's own are in the executable |
| Prop solidity | Vertex-animated props are a box round their resting mesh; skeletal props aren't solid. Since `df6b579` a definition that is `ghost` or `notsolid` on spawning (effect emitters) makes its model unsolid; otherwise the definition's `setsize` isn't used |
| Touch triggers | Since `8f87d91` spawnflag 1 keeps the player out and 8 lets characters set one off (both **inferred** from the maps); bits 4, 16 and 32 aren't read |
| Call volumes | A lift's call volume doesn't wait for its `requiredentity` (`m1l1c`'s start lift goes down without Chell) |
| Doors | `spawnflags` 64 taken to mean "opens on approach" (inferred); 63 of 751 doors don't test as blocking when closed (not checked whether by design) |
| Two maps | `m8l1a-drull_ruins2` has no room at its start (opens flying); `m6-deck16_engineering` leaves the player in the air after a short walk. Causes unknown |
| Transporter effect | Characters fade over 1.5 s (assumed) inside the beam; which shader a kind uses is matched by name (inferred); no beam sound or particles |

### Game

| Gap | Detail |
|---|---|
| Puzzles | Holding Use within 128 units, or the tricorder's scan, solves after `puzzleobject_timetouse`; the tricorder minigames (`tri_keypad`, `tri_route`, `tri_mod`) don't run, the hold solves them |
| Conversation choices | Run on the game's choice screen; a choice waiting when a save is made is kept and asked again since `33c204b` |
| Weapons | Charge clips play but the charge time doesn't change the shot; no spread patterns, zoom, knockback or rare idle clips (`changeidle`); pool size 400 is provisional |
| Skill level | Applied since `33c204b`: `SkillLevel-PlayerDamage` scales harm to the player; falls not scaled (**assumed**); scripts read `skill`; nothing else in the data names a skill effect |
| Shot hit tests | A shot meeting a shootable volume within 48 units past a wall hits it (**assumed**, `425d449`) |
| Weapon effects | Drawn from the definitions since `b03b4dd`; dynamic lights (`tagdlight`), swipes, beam segments and jitter, and `uselasttrace` aren't; model temporary effects are sprites; grenades and torpedoes show only their trails. Sprite size, `scalerate`, `dofade` and the 10 s mark life are assumed |
| Tricorder | View modes step and tint the view since `ca3e78e` (the tint shader matched by name, inferred), saved since `33c204b`; the scan finds puzzles and archetypes and shows their captions since `425d449` (range 640 and the boxes round shapeless things **assumed**); radar and screen skins do nothing; minigames don't run |
| Terminals | Health, armour and, since `e26a6f3`, ammunition; `dispenser_instant` taken to mean one press runs to full (inferred) |
| Secrets | Collected and counted since `1bedc2a`; counting across every game is **assumed** (the original's rule is in its executable); `secretsfound` taken to mean `trigger_secret` areas (inferred); the concept-art `Secret` objects are shown nowhere |
| Gameplay database | `health`, `visiondistance`, the scan's descriptions (`425d449`) and `SkillLevel-PlayerDamage` (`33c204b`) are applied; `fov`, `playerhatemodifier`, pain chances and weapon objects aren't. The burst rifle's bullet does 13 by its definition, 15 by the database; which the original uses is open |
| Fixed-camera levels | Movement relative to the player's facing, not the camera's (`forceMoveType` not known) |
| Spawned models with no skeleton | Drawn since `09d4e3d`, as placed models are; not solid |
| Scene skipping | Esc (or Start) skips a scene whose script gave a `skipthread` since `e212c35`; the key is **assumed** (the data names none) |
| Driving the real loop | Routes for training 1 to 3, `m1l1a` and `m1l1b` to their exits with no teleports; `m1l1c` to the end-of-hallway lift (`2c72701`): the route round `forcefield_green9` and `_10` (power coupling 3 and distribution node 2 are in sight only from south of green9, by `--arena-sight-check`) isn't found. Mission 1 past `m1l1c` and mission 2 aren't driven. Doors close 3 s after opening, so a late or angled approach sticks |
| Menus | Video and audio settings do nothing; sticks fixed to left/right; menu models unlit and shown behind every screen that includes them; loading screen chosen by shortening the map name (inferred); simple save and load lists; no multimatch |
| Saves | Not during scenes; state machines restart on load; motion in progress finishes at once; a thing following a path (`followpath`) is not saved mid-path |

### Characters

| Gap | Detail |
|---|---|
| Tuning | Health and vision distance from the archetype since `2c54ed7`; accuracy (a fixed 50%) provisional |
| AI first pass | Snipers' `SnipeEnemy` runs since `9a95dae` (its arguments' reading **assumed**). Strafing, cover, dodging, alarms, leaps and teleports hold position. Conditions about bone damage, damage type, incoming fire or being in the way are false, so pain reactions, cover and some bosses don't work |
| Shots | Instant, from chest height, fixed 50% accuracy, shown by the weapon's own effects (a line if it has none); no projectiles or grenades. Since `3b6cc31` sight and shots pass clip brushes that aren't solid |
| Paths | Characters walk node paths at their clip's pace along node origins; `blindlyfollowpath`'s flag isn't read |
| Group death thread | When members were told different threads, the last one told wins (inferred) |
| Aiming | The whole body and head turn; arms don't aim up or down |
| Clip effects | Effect events run through `fx` since `b03b4dd` for every model on a skeleton, characters and props as well as weapons (`ARENAVM.md` corrected to say so in `e26a6f3`); attached models and render effects on clips don't run |
| Vertex-animated props | Switch clips with no events |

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
| Sound | A script's `loopsound` loops until stopped since `360c147`, at one volume (assumed; volume and range arguments unused); `stopsound` can't cut short a one-shot sound; a clip's `loopsound` event plays once; speech isn't positioned |

### Scripts

| Gap | Detail |
|---|---|
| Unimplemented commands | Listed by `--arena-script-check`. Per `KNOWN_ISSUES.md`: `useentity` (the player taking over a turret), which `m6-exterior`'s second stage needs. `getstage` and `SnipeEnemy` were added in `9a95dae` but not yet run in a level that uses them (`branchdialog` runs since `ad04fa1`) |
| One script | Four functions in `m7l1b-attrexian_colony.scr` don't compile; cause unknown |

### Extractor and platforms

| Gap | Detail |
|---|---|
| Exports | No vertex colours; hidden surface variants exported; no Godot `.tscn`; no RoQ export; not checked in Godot |
| `--no-data` app | Folder chooser untested |
| Windows | Not compiled or run since the fork |
| `IBSP` v46 | Not run on real data |

Per-game gaps, by what they block, are in `docs/games/ef2/KNOWN_ISSUES.md` on the `arenavm`
branch.
