# Revision history

The site's own change log. Code history is on the `arenavm` branch (`git log arenavm`).

| Date | Code checked against | Change |
|---|---|---|
| 2026-11-10 | `arenavm` at `ce446af` (0.8.6 plus `game.` variables) | First version of the site: home, getting started, build setup and packaging, testing, implementation plan (index and Phases 0–9), architecture (overview and 16 subsystem pages), code map, features as built (12), implementation status, deviations, workflows. |
| 2026-11-10 | `arenavm` at `7e1b76e` (0.8.6 plus five commits) | New feature pages: game variables, spawn spots, death threads and spawning. Updated: testing (gate's visit step, `ARENAVM_VISIT_LEVELS`, `ARENAVM_VISIT_FIGHT`, `ARENAVM_AIM`, `--map name$spot`, test counts), level scripts (`do … while`, loop guard, arrival, deaths and spawners, headless checks), game loop (arrival, `$spot` kept), saves (arrival thread dropped on load), actors (death and spawning), implementation status, Phases 5 and 7, deviations (inferred behaviours), code map, home. |
| 2026-11-10 | `arenavm` at `0404192` (0.8.6 plus eighteen commits) | New feature pages: performance and draw batching, skies and sky cameras, menu models, transporter beam, loading screens. Updated: testing (`ARENAVM_TRACE_FRAME`, `--view-from`, the gate at `0404192`), deviations (DEV-13, the vendored macroquad; inferred beam shader, loading screen and sky camera choices; assumed beam strength), development environment and packaging (`vendor/macroquad`, `[patch.crates-io]`), rendering (sky pass, beams, culling and draw counts), interface (menu models, loading screens), game loop (what it hands the renderer, frame counters, loading screens), level scripts (sky camera, farplane, beams), saves, developer overlay, fading, menus and settings, implementation status, Phases 1, 6 and 7, code map, home. |
| 2026-11-10 | `arenavm` at `578ec73` (0.8.6 plus ten commits) | New feature pages: lip-sync and face morphs, fading, branching dialogue, script cameras. Updated: testing (`ARENAVM_LOOK`, `ARENAVM_FOV`, `ARENAVM_CAPTURE_EVERY`, `ARENAVM_CHOICE`, `ARENAVM_TRACE_VIEW`, `ARENAVM_TRACE_FACE`, test counts), actors (morph files, lip rows, character paths, fading), models, rendering (entity fades), interface (choice screen), level scripts (scene cameras, fades, conversation choices), game loop (4:3 scene framing, new hooks), death threads, implementation status, Phases 6 and 7, deviations (assumed values, inferred behaviours), code map, home. |
| 2026-11-10 | `arenavm` at `2419813` (0.8.8) | New feature pages: pickups, secrets and the Secrets menu, gameplay database, fixed-camera levels; dispensers rewritten for ammunition terminals and refilling. Updated: testing (`ARENAVM_WALK`, `ARENAVM_TRACE_SOUND`'s `dialog` and `loop` lines, the `--frames` last line, test counts, the gate at `2419813`), arsenal (`BasicArmor`, `Pickup::Secret`, `Dispenser` fields), actors (archetype health and vision, the player's body; the clip-effects note resolved), models (`gameplay.rs`), interface (`cvarvisibility`, `cvarcheckdisable`, `disabledfgcolor`, setting-linked labels, `add_secrets`), level scripts (`watch`, `played_through_camera`, `getLastActivatingEntity`, `getTargetName` with `$`, `trigger_secret`, loops), game loop, saves (`secrets`, `secret_areas`, `loops`), audio (script loops), deviations (assumed: secrets across games, loop volume; inferred behaviours; open: burst rifle damage), implementation status (0.8.8, the secret maps), Phases 6 and 7, packaging, code map, home. |
| 2026-11-10 | `arenavm` at `33c204b` (0.8.8 plus two commits) | New feature pages: puzzles and tricorder scanning, skill levels, drive routes. New workflow: playing a level through the real loop with a drive route. Updated: testing (`ARENAVM_DRIVE`, the drive routes in `scripts/drives/`, `--arena-floor-map`, the visit check's puzzles and exits, test counts, the gate at `33c204b`), implementation status (levels that reach their exit: training 1 to 3 in the real loop, mission 1 in the visit check; the secret maps; known gaps), collision and movement (driven movement, `isplayeronground`, the floor map), level scripts (puzzle keys, the failed-thread fix, `setsize`, `archetype`, settings, `spawneffectname`, the visit check), arsenal (scan, hit margins, harm scaled by skill), saves (`branch`, `view_modes`, `view_mode`), interface (`skill`, scan captions), game loop (the drive), actors (`turntoangle`, spawned items), deviations (assumed: scan range and boxes, the shot margin, unscaled falls; inferred puzzle, scan, spawn-effect and setting behaviours), feature pages (ladders, use selection, saves, branching dialogue, tricorder view modes, gameplay database, death threads, fixed-camera levels, falling damage, weapon animations, menus), Phases 5 to 7, code map, home. |
| 2026-11-10 | `arenavm` at `ce059f9` (0.8.8 plus nine commits) | New feature page: scene skipping. Updated: drive routes (no teleports in training 1 and 3, the `m1l1a` route and where it stops, the `skip` step, floor-map resolution), workflows (`skip`, floor-map resolution, clip brushes and moveclip pillars, following the level's way, ending a route rather than teleporting), testing (drive routes table, `skip`, the gate at `ce059f9`, test counts), implementation status (levels driven, `m1l1a`, the secret maps, known gaps: spawned models drawn, `getstage`/`SnipeEnemy`, `useentity`), deviations (assumed: the skip key, `SnipeEnemy`'s arguments; inferred: clip brushes and shots, `models/` paths, repeated TIKI surfaces, when a skip runs; open: `m1l1a`'s power coupling 1), collision and movement (shots and clip brushes, `shot_sweep`), rendering (models made in play, `add_prop`, `placement_batches`), models (paths from inside `models/`, surface skins in a `setup` block), level scripts (`skipthread`, `show_prop`, `new_props`), actors (`getstage`, `SnipeEnemy`, sight through clips, spawned models drawn), arsenal (`shot_sweep`), game loop (Esc skips, props dressed), saves (props re-shown on load), death threads, fixed-camera levels, Phases 5 to 7, code map, home. |
| 2026-11-10 | `arenavm` at `0f63681` (0.8.9) | New workflow: finding where a player can shoot a target from, with `--arena-sight-check`; drive-writing rules (no `;` in drive files, absolute `@` paths, weapon slots by how the level was entered, explicit waypoints for jumps). Updated: drive routes (`m1l1a` to its exit, the `m1l1b` and `m1l1c` routes, the sight check, how `@` paths and `;` are read), testing (the sight check, `ARENAVM_PROPS`, the `m1l1b` and `m1l1c` routes, the gate at `0f63681`), implementation status (0.8.9, levels that reach their exit in the real loop: `m1l1a`, `m1l1b`, `m1l1c` in part; known gaps: prop solidity, touch-trigger flags, call volumes, driving), deviations (inferred: spawnflags 1 and 8, damage triggers with no health, `ghost` models, the activator; open: `m1l1c`'s green9 and green10, `requiredentity`; resolved: `m1l1a`'s power coupling 1), packaging (0.8.9), collision and movement (placed models' solidity, the sight check), models (solidity from the definition), level scripts (touch-trigger flags, damage triggers, `sight_check`), workflows, Phase 7, code map, home. |
| 2026-11-10 | `arenavm` at `ca3e78e` (0.8.7 plus four commits) | New feature pages: weapon animations, weapon sounds, weapon effects, tricorder view modes. Updated: testing (`ARENAVM_GIVE` as a list, `ARENAVM_FIRE=2`, `ARENAVM_FIRE_AT`, `ARENAVM_SWITCH`, `ARENAVM_GOD`, `ARENAVM_TRACE_WEAPON`, `ARENAVM_TRACE_SOUND`, test counts, the gate at `ca3e78e`), arsenal (three modes, the hands' clips, effects and sounds, view modes), actors (clip events: `entry`, `exit`, blocks, emitters; characters' shots), rendering (weapon effects, `draw_effects`), audio (sounds from definitions, aliases), level scripts (view modes, `World::fx`), game loop, deviations (assumed effect numbers; inferred clip-event, sound, effect and view-mode behaviours), implementation status (0.8.7), Phases 6 and 7, packaging, code map, home. |
| 2026-11-10 | `arenavm` at `74c2911` (0.9.0) | New feature pages: night vision, default controls (keyboard and Xbox controller tables), characters on lifts. Updated: implementation status (0.9.0; mission 1 plays through in the real loop to `m2l1-sfa`; the levels-reaching-exit table gains a real-loop column, with `m1l1c` to `m2l0` driven; known gaps: call volumes resolved, bosses' adaptive armour, controls, night vision, AI conditions), drive routes (the mission 1 routes, `fire … crouch`, `report n`, the route check, chaining), testing (the route check, `ARENAVM_NIGHTVISION`, the routes table, test counts, the gate at `74c2911`), deviations (DEV-14, 0.9.0 before Phase 8; assumed: every default key, the controller layout, the rotate offset's reading, the in-the-way distances; the eye at 88 still assumed; open: adaptive armour; resolved: `m1l1c`'s green9 and green10, `requiredentity`; inferred: night vision ungated, `useFullBright` and `sendWhenNotInMode`, view-mode quad, `requiredentity` adding names, lift node priority, `moveto` from a move's end), packaging (0.9.0 built; 0.8.9 built), workflows (route check, crouched fire, chaining, lifts with teammates, hooks), interface (defaults, `read_over_defaults`, rotate offset), rendering (view modes: full bright and the screen quad, `Shape::Quad`), actors (lifts and the player's way, `Nav::lift_node`), level scripts (call volumes, riders, `moveto`, night vision and `viewmodes.txt`, `route_check`), game loop, bindings, lifts, menu models, tricorder view modes, Phases 7 and 8, plan index, code map, home. |
| 2026-11-10 | `arenavm` at `f9a3fd6` (0.9.0 plus eleven commits) | New feature pages: aim and zoom; lean, holster and pause (with `ARENAVM_PRESS`); lip-sync extended for a line's expressions (cleared and layered, `ARENAVM_MORPH`, `ARENAVM_TRACE_SHAPES`, the mouth shapes checked). Updated: implementation status (mission 2 under way: `m2l1` to `m2l2`, `m2l2` to its barracks panel, Enterprise visit 1 into the holodeck lesson; known gaps: weapons, controls, driving, bosses, tuning, faces, touching scripted models), drive routes (the `m2l1`, `m2l2` and deck 8 routes, `go … scene`, the engine gaps they found), testing (`ARENAVM_PRESS`, `ARENAVM_MORPH`, `ARENAVM_TRACE_SHAPES`, the shape report, the new routes, test counts, the gate at `f9a3fd6`), deviations (assumed: lean figures, zoom stages and time, the touch box, expression layering; inferred: map keys as entity variables, moving trigger volumes, `vec_x`, script origins and bound turning, bound entities' own moves, `waitforplayer`, scripted-model touch, `level_ai`, full-screen HUDs and filter images, the zoom's fov; open: adaptive armour checked again), game loop (pause, lean, zoom, `Presses`), arsenal (aim, zoom and holster), interface (HUD screens), rendering (the player's view), actors (`level_ai`, expressions, shape report), level scripts (component reads, map keys, moving triggers and touched models, bound entities and turning lift cabs, `waitforplayer`, `level_ai`), collision (turned inline models), saves (`bound_turn`), workflows (`go … scene`, a dead player in a drive), default controls, weapon animations, Phases 5 to 7, plan index, code map, home. |

## Engine releases covered

| Version | Commit | Summary |
|---|---|---|
| 0.1.0 – 0.5.1 | `9fb4742` | Fork; EF2 world, models, extractor, walking (one commit; `Cargo.toml` reads 0.5.1) |
| 0.5.2 | `9394bca` | Each character's own head mesh |
| 0.6.0 | `d2c152f` | Level scripts: compiler, VM, world |
| 0.7.0 | `c6631e3` | Characters: live skeletons, cinematics, state machines |
| 0.8.0 | `5e44047` | Weapons, HUD, menus, objectives, saves |
| 0.8.1 | `8bb1a24` | Xbox controller |
| 0.8.2 | `efe532f` | First tutorial run fixes |
| 0.8.3 | `0f5f94b` | Name groups, solid props, body triggers |
| 0.8.4 | `fae65f6` | Ladders hold, falls hurt, terminals heal, keys rebind |
| 0.8.5 | `11618b4` | Menus as the game's own, lifts, overlay and dump, per-game docs |
| 0.8.6 | `07d8591` | Lifts carry by their real shape |
| — | `ea019f5` | SpecItOut manifest and gate |
| — | `ce446af` | `game.` variables last the whole game |
| — | `1ffd7d8` | Level changes arrive at their spawn spot and run its thread; visit check follows levels |
| — | `9e535cd` | Death threads, group death threads and `spawnnow` from scripts; fight and visit checks fight |
| — | `53d498d` | Target chains that loop back on themselves stop |
| — | `3801d26` | `do … while` compiles |
| — | `7e1b76e` | Opening plays from training through `m1l1a`; credits to their end; `triggerondeath`, `killtarget`, `followpath`; `ARENAVM_AIM`; gate extended |
| — | `62df245` | Morph files whose untouched vertices are `-1` load: lip-sync for every character |
| — | `1473278` | Characters and models fade by their opacity; transporter fades (1.5 s, assumed) |
| — | `ad04fa1` | Branching dialogue on the game's choice screen; `ARENAVM_CHOICE` |
| — | `4650e3f` | Scene cameras framed on the 4:3 height; `ARENAVM_TRACE_VIEW` |
| — | `578ec73` | Characters follow node paths (`followpath`, `blindlyfollowpath`) |
| — | `c5d0a79` | Frame rate and draw counts in the developer overlay and dump; `ARENAVM_TRACE_FRAME` |
| — | `8c969d5` | Each flush's geometry uploaded once: macroquad vendored and patched (training3 65.3 → 13.6 ms) |
| — | `daac0ba` | Waving and sprite surfaces culled by visibility and widened bounds (secret1 start 26.3 → 8.4 ms) |
| — | `481551e` | Elite Force II skies from the script's sky camera, with the sky room's models; `farplane` fog |
| — | `ac76418` | Merge of `perf-training3` (`c5d0a79`, `8c969d5`, `daac0ba`) |
| — | `07060d2` | TIKI models in menu `RenderModel` widgets |
| — | `e24fcb9` | The transporter beam over characters beaming in and out |
| — | `0404192` | Each level's loading screen while it loads |
| 0.8.7 | `b1e3ac6` | Version for the commits to `0404192` (packages 1 to 3 and the draw-call fix); app `ArenaVM-ef2-0.8.7` built locally in `ArenaVM/dist` |
| — | `41bf7d0` | The hands play the weapon's own clips: put away, raise, held and charged fire, reload, no-ammunition beam; `exit` events; weapon hooks |
| — | `17f8def` | Weapon and explosion sounds from their definitions; `entry` once; numbered aliases; `ARENAVM_TRACE_SOUND` |
| — | `b03b4dd` | Weapon beams, muzzle flashes, impacts, trails, explosions and marks from the definitions (`fx.rs`) |
| — | `ca3e78e` | Tricorder view modes: alternate fire steps through them, tinting the view; `viewmode` entities; `ARENAVM_FIRE_AT` |
| — | `ff7879c` | Shields picked up: the `BasicArmor` item class; health and armour on the `--frames` last line |
| — | `e26a6f3` | Energy terminals give their ammunition (`dispenser_subtype`); `dispenser_regenrate`; `ARENAVM.md`: clip effects run on every skeletal model |
| — | `1bedc2a` | Golden starships (`SecretItem`) collected into `g_secretCount`; `cvarvisibility`, `cvarcheckdisable`, `disabledfgcolor`, setting-linked labels; `trigger_secret` counted |
| — | `2c54ed7` | Gameplay databases read (`src/arena/gameplay.rs`): archetype health and vision distance |
| — | `bde9ede` | Levels played through fixed cameras: the player drawn, `watch`, cameras switched (`getLastActivatingEntity`, `getTargetName` with `$`); `ARENAVM_WALK` |
| — | `051c2d7` | Secret maps 4 to 6 checked and recorded; `ARENAVM_TRACE_SOUND` prints lines spoken |
| — | `360c147` | A script's `loopsound` loops until `stoploopsound` or `stopsound`; loops saved |
| 0.8.8 | `2419813` | Version for the commits to `360c147` (weapons, items, secrets and the secret maps); app `ArenaVM-ef2-0.8.8` built locally in `ArenaVM/dist` |
| — | `425d449` | Training 1 to 3 played to their exits in the real loop (`ARENAVM_DRIVE`, `--arena-floor-map`); `isplayeronground`; driven ladder climbing; puzzles from map keys and the failed-thread fix; the tricorder scan and captions; shot hit margins; `turntoangle` past 180; `spawnnow` of items with no skeleton; the visit check through mission 1 |
| — | `33c204b` | A waiting conversation choice and the tricorder view modes kept in saves; the skill level scales harm to the player; scripts read `skill` |
| — | `f8f4d3a` | Training 1's crouch-jump crates climbed in the drive, no teleport (the route, not the engine, was at fault) |
| — | `ae0249c` | Training 3's night-vision cave crossed in the drive on its beam walkway, no teleport |
| — | `09d4e3d` | Models with no skeleton made in play drawn and restored from saves; spawner `modelname` read from inside `models/`; a surface named twice in one `setup` block keeps its first shader |
| — | `3b6cc31` | Weapon, beam, scan and characters' sight and shot traces pass clip brushes that aren't solid (`shot_sweep`) |
| — | `e212c35` | `skipthread`: scenes skipped with Esc (assumed) or the drive's `skip` |
| — | `9a95dae` | `getstage` answers the state machine's stage; the `SnipeEnemy` behaviour (arguments assumed) |
| — | `ce059f9` | `m1l1a` driven in the real loop to Chell's release; stops at power coupling 1's forcefield |
| — | `df6b579` | Models whose definition is `ghost` or `notsolid` aren't solid; `--arena-sight-check`; `m1l1a` driven to its exit |
| — | `8f87d91` | Touch triggers: spawnflag 8 lets characters set one off, 1 keeps the player out (inferred) |
| — | `8a7088c` | A trigger with no health marked `destructible` or `triggerondamage` goes at the first hit; `m1l1b` driven to its exit |
| — | `2c72701` | `m1l1c` driven through the Telsia rescue to the end-of-hallway lift (docs and a route only) |
| 0.8.9 | `0f63681` | Version for the commits to `2c72701` (real-player routes through training and into mission 1); app `ArenaVM-ef2-0.8.9` built locally in `ArenaVM/dist` |
| — | `3947729` | Characters carried by lifts and other script movers; a repeated `moveto` stops at its goal; the drive's `report n`; character positions and mesh heights in the dump |
| — | `67f11ee` | Menu models raised by their rotate offset: the controls screen's player preview centred (assumed reading) |
| — | `507db27` | Merge of `preview-fix` (`67f11ee`) |
| — | `be65fb2` | Call volumes wait for everyone their `requiredentity` names; `PLAYER_IN_CALL_VOLUME`, `GotoLiftPosition` by helper-node priority |
| — | `7d1539a` | Night vision from `global/viewmodes.txt`: its key, full bright, `hud/nightvision`; view-mode shaders as a full-screen quad; saved; `ARENAVM_NIGHTVISION` |
| — | `e85bff1` | A default key for every command on the controls screen (assumed); an old `bindings.cfg` keeps its keys |
| — | `6703a32` | Controller defaults in the layout of console shooters |
| — | `ff30b57` | Merge of `input-defaults` (`7d1539a`, `e85bff1`, `6703a32`) |
| — | `c8c725d` | Collision rebuilt before characters move: footing on a moving lift where it is now |
| — | `463cf5b` | `--arena-route-check`; the drive's `fire … crouch` |
| — | `b55f4df` | `m1l1c` driven to its exit; `m1l2a` and `m1l2b` driven through to `m1l2c` |
| — | `a8a73cd` | `m1l2c`, `m1l3` and `m2l0` driven, reaching `m2l1-sfa` |
| — | `bf08712` | `IN_THE_WAY` and `MoveFromConeOfFire`: teammates step out of the player's way (distances assumed) |
| 0.9.0 | `74c2911` | Version for the commits to `bf08712`: mission 1 plays through in the real loop; app `ArenaVM-ef2-0.9.0` built locally in `ArenaVM/dist` |
| — | `cda5733` | Lean, aim, holster and pause acted on: the weapon's zoom and the sniper rifle's stages with the `zoomhud` scope, `pausehud`, lean (assumed figures); full-screen HUDs over the world, filter-blend HUD images; `ARENAVM_PRESS` |
| — | `75ee751` | The Academy's turbolifts: unset entity variables read map keys (`uservar`), trigger volumes move with their entity, `vec_x` |
| — | `9b80be6` | Script origins at their map angles; bound entities turn with their parent and collide turned (saved); the drive's `go … scene`; `m2l1` driven to `m2l2` |
| — | `83d2152` | A bound entity follows its own script move: `m2l2`'s lift doors open |
| — | `4b6d8cc` | `waitforplayer` waits for the level's first frame: deck 8's visit objectives load |
| — | `ca64ba5` | The player touches scripted models with a touch thread (16 units round, assumed); deck 8 visit 1 driven into the holodeck lesson |
| — | `2d3e1ae` | `level_ai(0)` holds every character's AI |
| — | `15e583d` | `m2l2` driven to the barracks junction panel (route and docs only) |
| — | `c07ec7f` | A spoken line's expressions cleared at the next whole one, `MORPH_Base` and the line's end, lid and brow ones layered (assumed); `ARENAVM_MORPH`, `ARENAVM_TRACE_SHAPES` (on the `face-check` branch, from `74c2911`) |
| — | `8f639c3` | Merge of `face-check` (`c07ec7f`) |
| — | `f9a3fd6` | `KNOWN_ISSUES.md`: no adaptive armour rules in the data (docs only) |

Version numbers per commit are read from `Cargo.toml` at each commit; the earlier commits
on the branch (to `3169f5c`) are LookingGlass-Mac's macOS port, and before that Looking Glass.
