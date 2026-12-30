# Features as built

Each feature as it exists in the code, in five parts: **What** it does, **How** it works,
**Where** the code is, **Why** it was built that way, and **How to test** it. Facts are checked
against `arenavm` at `7f62fbd` (0.9.7); a commit or version named on a page says when a thing came in; anything inferred or assumed is marked so.

| Feature | Phase | Version | Page |
|---|---|---|---|
| Per-game profiles | 0, 7 | 0.1.0, extended to 0.8.5 | [game-profiles](game-profiles.md) |
| EF2 map loading | 1 | 0.2.0, fixes to 0.8.2 | [map-loading](map-loading.md) |
| Menus and settings | 7 | 0.8.0 to 0.8.5 | [menus-settings](menus-settings.md) |
| Moving menu widgets and captions over script screens (`mwc_setposition`; captions hidden, assumed) | 7 | `5fd1a84` (merged `bbf1629`) | [menu-widget-motion](menu-widget-motion.md) |
| Bindings and controls | 7 | 0.8.1, 0.8.4, `e85bff1` | [bindings](bindings.md) |
| Default controls (keyboard and Xbox controller) | 7 | `e85bff1`, `6703a32`; lean, aim, holster and pause acted on since `cda5733` | [default-controls](default-controls.md) |
| Aim and zoom | 7 | `cda5733` | [aim-zoom](aim-zoom.md) |
| Lean, holster and pause; `ARENAVM_PRESS` | 7 | `cda5733` | [lean-holster-pause](lean-holster-pause.md) |
| Developer overlay and debug dump | 7 | 0.8.5 | [developer-overlay](developer-overlay.md) |
| Crash reports and the frame-time guard (`ARENAVM_CRASH_AT`) | 7 | `22fdee4` | [crash-reports](crash-reports.md) |
| Developer trace hooks for characters, sounds and drives (`ARENAVM_TRACE_ACTORS`, `ARENAVM_TRACE_STATES`, loop lines, held-up and death lines) | 6, 7 | `37f91fa`, `6eead51`, `5e4bff7`, `2bf6b77` | [trace-hooks](trace-hooks.md) |
| Ladders | 7 | 0.8.2, 0.8.4, `425d449` | [ladders](ladders.md) |
| Falling damage | 7 | 0.8.4 | [falling-damage](falling-damage.md) |
| Level gravity (`physicsvar`) | 4, 5 | `ee84af6` | [gravity](gravity.md) |
| Doors (toggle doors, leaves opened together, brushes' `notsolid` and `hide` keys, origin-brush doors) | 4, 5 | 0.5.0; `4fb4bb2`, `7eb72a5`, `ad05f01` | [doors](doors.md) |
| Push triggers and breakable brushes (`trigger_push`, `func_explodeobject`; speed assumed) | 4, 5 | `5e4bff7` | [push-triggers](push-triggers.md) |
| Character clips and bodies (player and monster clips, player-clip models, the player inside a character, tilted floors) | 4, 6 | `5e4bff7`, `9c18211`, `cb55b46`, `31d1730` | [character-clips](character-clips.md) |
| Pickups | 7 | 0.8.0, `ff7879c` | [pickups](pickups.md) |
| Elite Force's weapons, items and display | 9 | issue #43 | [elite-force-weapons](elite-force-weapons.md) |
| Elite Force's characters | 9 | issue #42 | [elite-force-characters](elite-force-characters.md) |
| Elite Force's fights | 9 | issue #44 | [elite-force-fights](elite-force-fights.md) |
| Dispensers (health, armour and ammunition terminals) | 7 | 0.8.4, `e26a6f3` | [dispensers](dispensers.md) |
| Lifts and riders | 7 | 0.8.5, 0.8.6 | [lifts](lifts.md) |
| Characters on lifts (riders, call volumes, stepping aside) | 6, 7 | `3947729`, `c8c725d`, `be65fb2`, `bf08712`; riders up to 8 units over a platform since `aa96a4e` | [characters-on-lifts](characters-on-lifts.md) |
| Pushing characters aside (`pushable`) | 6 | `7eb72a5`; off the player's line first since `83c54d7`; clear of the player's box since `e19ae80` | [pushing-characters](pushing-characters.md) |
| AI movement: following, working and patrols (held-up walkers rest, walks stop 40 units from the player, assumed; work clips, ending as the game DLL's `Work` since `aa96a4e`; patrols without pauses; held weapons fade) | 6 | `83c54d7`, `9c18211`, `082c2ca` (merged `46c4db7`) | [ai-movement](ai-movement.md) |
| Turrets (`useentity`, stationary vehicles) | 7 | `7f46d71`; model turned with the view and `disableinventory` since `1380a29` | [turrets](turrets.md) |
| Scripted turns (`rotateX`/`rotateZ` about the entity's own axes, `getAngles` 0 to 360, script-turned brushes colliding turned, bound things carried through their own turns) | 5 | `3e10cb3`, `38f7dc8`, `ad05f01` | [scripted-turns](scripted-turns.md) |
| Characters left in the air (flying creatures fall to the floor, speed assumed) | 6 | `38f7dc8` | [falling-characters](falling-characters.md) |
| Enemy combat (fire volleys, spread, group attack, node sets) | 6 | `5940b9d`, `574e002`; `torsoAimAndFireWeapon`'s arguments since `7a16948` | [enemy-combat](enemy-combat.md) |
| Sight and the cone of fire (150-degree field of view, 1536 units, rechecked every 0.2 to 0.3 s, from the game DLL) | 6 | `2fc2c6c`; the cone of fire and `notarget` `eaeb098` | [sight](sight.md) |
| Named actor flags and `OTHER_DIED` (`setactorflag`, `disable`, `cripple`, `flags +notarget`, `cannotuse`) | 6 | `eaeb098` | [actor-flags](actor-flags.md) |
| The player's stand-in (`fakeplayer`, `model` on a character) | 5, 6 | `2fc2c6c` | [player-stand-in](player-stand-in.md) |
| Use selection | 7 | 0.8.4, 0.8.5 | [use-selection](use-selection.md) |
| Saves | 7 | 0.8.0, `ce446af`, `33c204b`; kept levels, waiting threads, `ARENAVM_LOAD` and the drive's `save` since `c0ccc52`; cinematic objects' files read again on load since `9060cfa` | [saves](saves.md) |
| Levels kept across level changes (dropped after `noIntermission`, assumed; the `map` command) | 5, 7 | `c0ccc52`, `814ec67` | [kept-levels](kept-levels.md) |
| Game variables | 7 | `ce446af` | [game-variables](game-variables.md) |
| Spawn spots | 7 | `1ffd7d8` | [spawn-spots](spawn-spots.md) |
| Death threads and spawning (`suicide`, `hurt`, `kill`) | 6, 7 | `9e535cd`, `7e1b76e`, spawned items drawn since `09d4e3d`; `suicide` `ad05f01`, `hurt`/`kill` `e99c0bd` | [death-threads](death-threads.md) |
| Lip-sync, expressions and face morphs | 6 | 0.7.0, `62df245`; expressions cleared and layered since `c07ec7f` (merged `8f639c3`) | [lip-sync](lip-sync.md) |
| Fading | 5, 6 | 0.8.2, `1473278` | [fading](fading.md) |
| Branching dialogue | 6, 7 | `ad04fa1`, saved since `33c204b` | [branching-dialogue](branching-dialogue.md) |
| Compiled level scripts | 9 | #9 | [compiled-level-scripts](compiled-level-scripts.md) |
| Brushes that move by themselves (stasis doors, platforms, trains, timers) | 9 | #93 | [moving-brushes](moving-brushes.md) |
| Things scripts switch and step through (teleporters' glow, beams, hidden guns, models' frames) | 9 | #113 | [things-switched-by-scripts](things-switched-by-scripts.md) |
| Script cameras | 5 | 0.6.0, `4650e3f` | [script-cameras](script-cameras.md) |
| Performance and draw batching | 1, 7 | `c5d0a79`, `8c969d5`, `daac0ba` | [performance](performance.md) |
| Skies and sky cameras | 1, 5 | `481551e` | [skies](skies.md) |
| Menu models | 7 | `07060d2`, rotate offset `67f11ee` | [menu-models](menu-models.md) |
| Transporter beam | 6 | `e24fcb9`; held weapons fade with their holder since `082c2ca` | [transporter-beam](transporter-beam.md) |
| Loading screens | 7 | `0404192` | [loading-screens](loading-screens.md) |
| Weapon animations | 7 | `41bf7d0` | [weapon-animations](weapon-animations.md) |
| Weapon sounds | 7 | `17f8def` | [weapon-sounds](weapon-sounds.md) |
| Clip sounds and the tricorder's scan (clip `loopsound` loops, self-handing clips, late frame events, the item out on Use, inferred) | 6, 7 | `6eead51` (merged `e7d5ef8`) | [clip-sounds](clip-sounds.md) |
| Weapon effects | 6, 7 | `b03b4dd` | [weapon-effects](weapon-effects.md) |
| Tactical display: radar and identification frame | 7 | issue #47 | [tactical-display](tactical-display.md) |
| Tricorder view modes | 7 | `ca3e78e`, saved since `33c204b`, full-screen tint `7d1539a` | [tricorder-view-modes](tricorder-view-modes.md) |
| Night vision | 7 | `7d1539a` | [night-vision](night-vision.md) |
| Puzzles and tricorder scanning | 5, 7 | `425d449` | [puzzles-scanning](puzzles-scanning.md) |
| Secrets and the Secrets menu | 7 | `1bedc2a` | [secrets](secrets.md) |
| Gameplay database | 6 | `2c54ed7` | [gameplay-database](gameplay-database.md) |
| Fixed-camera levels | 5, 7 | `bde9ede` | [fixed-camera-levels](fixed-camera-levels.md) |
| Skill levels | 7 | `33c204b` | [skill-levels](skill-levels.md) |
| Scene skipping | 5, 7 | `e212c35` | [scene-skipping](scene-skipping.md) |
| Films a level's script plays (Bink) | 5, 6, 7 | issue #70 | [films](films.md) |
| Drive routes (real-loop play), the floor map, the sight check and the route check | 7 | `425d449`, no teleports since `ae0249c`, `m1l1a` in `ce059f9` (to its exit in `df6b579`), `m1l1b` in `8a7088c`, `m1l1c` in `2c72701` (to its exit in `b55f4df`), `m1l2a` and `m1l2b` in `b55f4df`, `m1l2c`, `m1l3` and `m2l0` in `a8a73cd`, `m2l1` in `9b80be6` (`go … scene`), `ent-deck8` visit 1 in `ca64ba5`, `m2l2` to the barracks panel in `15e583d` and to `ent-deck8` in `af83148`, visit 1's lesson and return in `574e002`, the whole of visit 1 into `m3l1a-forever` and the `save` step in `c0ccc52`, `m3l1a` to its exit in `23839b1`, `m3l1b` in `006d78a`, `m3l2` to the bridge in `8f0a71b` and to its end in `ece5ff1`, Enterprise visit 2 into `m4l1a` in `3e10cb3`, `m4l1a` to its exit in `35fee47`; the drive ends when the player dies since `2bf6b77`; the `m1l1a` and `m1l1b` stops recorded at `9da9435` and `a74249e` were runs with `ARENAVM_AIM` set (`36bdad3`); mission 1 played as one game in `4abea66`; the `aim <targetname>` step in `3d8aa2a`, kept on target in `aa96a4e`, used by every route in `11c70b1`; sight check `df6b579`; route check `463cf5b` | [drive-routes](drive-routes.md) |
| Extractor | 3 | 0.4.0 | [extractor](extractor.md) |
| State-machine conditions, ranges, turn speeds, choice of enemy and fighting spots from the game DLL | 6 | `dca06ad` to `c8e7190` | [decision-rules](decision-rules.md) |
| Strafing, warnings, shield armour, melee reach, sniping and leaping | 6 | `9a90bb8`, `8fe790c`, `29a24d9`, `34de4cc` | [dodging-blocking](dodging-blocking.md) |
| The Borg adapt to the player's weapons; `damagemodifier` | 6 | `6ba659b`, `d0652fc` | [adaptive-armour](adaptive-armour.md) |
| Enemy and creature projectiles, scripted launches, charged and bouncing grenades, stray bullets | 6, 7 | `b2f9cec`, `7a5c1e2`, `4c6e449`, `544a3a9` | [projectiles](projectiles.md) |
| Noise, alarms, alcoves and attack orders | 6 | `0bac2d0`, `8a5f722` | [noise-alarms](noise-alarms.md) |
| Use answers and remarks in a fight | 6 | `d3a2029` | [talk](talk.md) |
| Attached parts, the Borg boss, behaviour packages, health bars and gauges | 6, 7 | `18e0295` to `e1ef7b8` | [bosses](bosses.md) |
| Blasts, earthquakes, exploding crates and view kick | 7 | `975a20a`, `54ffd97`, `77b415a` | [blasts-quakes](blasts-quakes.md) |
| Dissolving, fading and sinking bodies | 6 | `f97ebcf` | [remains](remains.md) |
| Effects from scripts, spawners and maps, chunks, flares, attached models | 5, 7 | `9ba4c2a` to `9d2d7e5` | [effects](effects.md) |
| Named light groups and moving lights | 1, 5 | `c2e4fb5`, `b978631` | [lights](lights.md) |
| `$world.weather`, from the game's client module | 5 | `c36e9bd` | [weather](weather.md) |
| Screens showing what their cameras see | 1, 5 | `338f707`, `7dd2e77` | [viewscreens](viewscreens.md) |
| The game's B-spline, node tilt and zoom, turning, timed moves | 5 | `2f4c03d`, `5bbe7ac`, `636c87b` | [paths-and-cameras](paths-and-cameras.md) |
| Spawnflags, hurt volumes, entry and exit, tripwires | 5 | `8f1d2c5`, `fd919be` | [triggers](triggers.md) |
| `func_fulcrum`, `func_sinkobject`, riders | 4, 5 | `6f281c8`, `5148303` | [platforms](platforms.md) |
| Curves, props, terrain holes, moving things' clips | 4 | `73b7b3e` to `5b91676` | [solidity](solidity.md) |
| Height, width, steps and Use reach | 4, 7 | `b143f54`, `f0e9d43`, `7820b11` | [player-body](player-body.md) |
| `info_grav_pathnode` pulling the player | 4, 5 | `f5762db` | [gravity-paths](gravity-paths.md) |

The architecture behind them is under [architecture](../architecture/index.md). Game content
(what the levels, menus and items are) is described in `docs/games/ef2/` on the `arenavm`
branch.
