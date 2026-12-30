# Code map

Every module in `src/`, with one line on what it does. Checked against `arenavm` at `46cb5bf` (the module list against `git ls-files src`). The engine's own `ARENAVM.md` has a "Code layout" section.

Modules are grouped by who wrote them and who uses them:

1. [The arena path](#the-arena-path-srcarena-and-srcgames): ArenaVM's own code for EF2 and other games.
2. [Shared engine modules](#shared-engine-modules): Looking Glass code both paths use, some made game-aware.
3. [Inherited Alice and Looking Glass modules](#inherited-alice-and-looking-glass-modules): used only by Alice.

## The arena path: `src/arena/` and `src/games/`

| Module | File | What it does |
|---|---|---|
| `arena` | `src/arena/mod.rs` | Entry for every game but Alice: option parsing (`Args`), `command`, `maps`, `--arena-check`, `--arena-floor-map`, `--arena-sight-check`, `--arena-route-check` (since `463cf5b`) |
| `arena::drive` | `src/arena/drive.rs` | `ARENAVM_DRIVE`: routes of player actions played through the real game loop (`skip` since `e212c35`, `fire … crouch` and `report n` since `463cf5b` and `3947729`, `go … scene` since `9b80be6`; comments cut before `;` and unreadable files reported since `af83148`; `save <name>` since `c0ccc52`); prints steps, objectives and scans; the drive ends when the player dies (since `2bf6b77`); `drive: held up at` under `ARENAVM_TRACE_FEET` (since `5e4bff7`); `aim <targetname>` (since `3d8aa2a`), the view kept on its target (`tracking`, since `aa96a4e`) |
| `arena::crash` | `src/arena/crash.rs` | Crash reports: a panic hook writing the panic, a backtrace and the state report kept each second to `<home>/<game>/crash-<time>.txt` (since `22fdee4`) |
| `arena::viewer` | `src/arena/viewer.rs`, `src/arena/viewer/` | The game loop (`run` calls one step after another; the steps are in `viewer/`: `startup`, `level`, `input`, `player`, `step`, `events`, `menus`, `saves`, `draw`, `hud`, `report`, `checks`, `sweep`): player, camera (scene fov kept at 4:3 height), doors, level changes and loading screens, death, saves, menus, conversation choices, sky camera, farplane fog and beams handed to the renderer, weapon effects and the view-mode screen shader drawn as a full-screen quad, the `nightvision` key and full bright (since `7d1539a`), collision rebuilt before characters move (since `c8c725d`), the player's body and HUD in fixed-camera levels, script sound loops to the audio, secrets counted into the settings, the skill level and the player's footing handed to the world, the tricorder scan and its captions, the drive's controls, overlay with frame counters, dump, `ARENAVM_TRACE_FRAME`, lean, holster, pause and the aim command with the zoom's field of view and the `zoomhud` and `pausehud` screens (since `cda5733`), the weapon, sound, walk, night-vision and press (`ARENAVM_PRESS`) hooks; `--arena-sweep`, `--arena-walk-check`; the frame time clamped to 0 to 0.1 s, the crash hook and `ARENAVM_CRASH_AT` (since `22fdee4`); levels left by script level changes kept and restored (`return_to`), `ARENAVM_LOAD` and the drive's `save` (since `c0ccc52`); the level's gravity handed to the player (since `ee84af6`); the walking input for pushing characters (since `7eb72a5`); in a vehicle, no walking, the eye at its origin, the view clamped and Use to get out (since `7f46d71`), the vehicle's model turned with the view and the weapon keys through `player_switch_weapon` (since `1380a29`), push triggers on the player (since `5e4bff7`); `work_puzzle` while Use is held, clips' loops as loop voices (`CLIP_LOOP_IDS`) and `loop end` lines (since `6eead51`); no captions over a script's screen (since `5fd1a84`); `ARENAVM_TRACE_ACTORS` (since `37f91fa`); `frozen`/`immobile` in the feet trace (since `5e4bff7`) |
| `arena::movers` | `src/arena/movers.rs` | Doors, teleporters and level exits from the map's own keys; doors with spawnflag 32 wait for a script to close them (`DOOR_TOGGLE`, `door_wait`, since `4fb4bb2`); door bounds from the door's brushes, so origin-brush doors open on approach (since `ad05f01`) |
| `arena::gameplay` | `src/arena/gameplay.rs` | Gameplay databases (`global/*.gdb`): objects by name, values, children; characters' archetype figures |
| `arena::models` | `src/arena/models.rs` | Full TIKI dialect; which model an entity draws; skeletons with surface replacements; vertex clips; `--arena-model`; a vertex-animated prop's box includes its definition's `origin` offset, as drawn (`vertex_bounds`, since `aa96a4e`) |
| `arena::ui` | `src/arena/ui.rs` | `.urc` screens, HUD (full-screen HUDs over the world and filter-blend images since `cda5733`), the conversation choice screen (`push_choice`), loading screens (`loading_screen`), `RenderModel` widgets (`draw_model`), widgets that test settings (`cvarvisibility`, `cvarcheckdisable`), bitmap fonts, string table, settings and the secret count (`add_secrets`), Windows-1252 text; `mwc_setposition` places (`Ui::placed`, `moved`, since `5fd1a84`); screens a script opened (`Ui::scripted`) |
| `arena::rows` | `src/arena/rows.rs` | Which row of the list of saves is current and which twelve show, from the keys, the mouse and the controller; needs no window (since issue #19) |
| `arena::radar` | `src/arena/radar.rs` | The radar widget and the frame round what the player looks at (`Dial`, `Radar`, `outline`), issue #47 |
| `arena::ui_model` | `src/arena/ui_model.rs` | A TIKI model posed, skinned and drawn in a menu widget's own viewport (`View`, `Shown`); the rotate offset raises the model (since `67f11ee`) |
| `arena::bindings` | `src/arena/bindings.rs` | Primary, alternate and controller key for each game command; defaults for every controls-screen command and pad button, all assumed (since `e85bff1`, `6703a32`); `bindings.cfg` laid over them (`read_over_defaults`) |
| `arena::extract` | `src/arena/extract.rs` | The asset extractor: glTF scenes, PNG textures, audio, manifest, provenance stamp |
| `arena::gltf` | `src/arena/gltf.rs` | Small glTF 2.0 binary writer; Z-up units to Y-up metres |
| `arena::actors` | `src/arena/actors/mod.rs` | `Actor`: clip tracks, crossfades, walking, turning, head, morphs, lip-sync and a line's expressions (since `c07ec7f`), blinking, skinning; `ARENAVM_MORPH`, the shape report; `turn_towards` takes no negative or NaN step (since `22fdee4`); `pushable` (since `7eb72a5`); `Actor::thrown` (since `5e4bff7`); `Track::repeat` for clips that hand on to themselves and frame events past a clip's end (since `6eead51`); named actor flags, `type_name`, `cone_distance` (since `eaeb098`); `drawn_bounds` (since `3d8aa2a`) |
| `arena::actors::rig` | `src/arena/actors/rig.rs` | `Rig`: skeleton, clips with events, `.skm` morphs (untouched vertices `-1`), expressions, aliases, spawn commands |
| `arena::actors::fsm` | `src/arena/actors/fsm.rs` | Parses `.st` state machines and shared `.ai` parts |
| `arena::actors::nav` | `src/arena/actors/nav.rs` | Path-node graph, edges tested on first use, routes, helper nodes (kept to a character's node id since `574e002`); lift nodes by `priority` (`lift_node`, since `be65fb2`); a node's `wait` (`Node::wait`, since `9c18211`); a node's `waitforanim` and entry and exit threads (since `aa96a4e`) |
| `arena::actors::cin` | `src/arena/actors/cin.rs` | `.cin` armature cinematics and `.kfc` camera paths |
| `arena::script` | `src/arena/script/mod.rs` | `start_level`, `step` (ends a level's setup, since `c0ccc52`); `--arena-script-check`, `--arena-save-check`, `--arena-fight-check`, `--arena-visit-check` (with `ARENAVM_VISIT_LEVELS`, `ARENAVM_VISIT_FIGHT`), `--arena-path-check`, `--arena-floor-map`, `--arena-sight-check` (`sight_check`, since `df6b579`), `--arena-route-check` (`route_check`, since `463cf5b`); reads `global/viewmodes.txt` |
| `arena::script::lang` | `src/arena/script/lang.rs` | Level-script lexer and parser to bytecode; `vec_x` component reads (since `75ee751`); a statement that can't be read left out (`recovering_statement`, `Program::skipped`, since `2fc2c6c`) |
| `arena::script::vm` | `src/arena/script/vm.rs` | Cooperative threads; `Host` trait; save snapshot; script `print` shown under `ARENAVM_TRACE_PRINT` (since `af83148`) |
| `arena::script::world` | `src/arena/script/world.rs` | What scripts act on: entities, motion, triggers, camera, sky camera and farplane, fades and transporter beams (and what is fading, for drawing), tricorder view modes and night vision (`viewmodes.txt` definitions), puzzles and what the scan is on, the skill level and settings scripts read, dialogue timing, conversation choices (`.blg`), variables (level and game), arrival at a player start, deaths, secrets taken and secret areas, sound loops, cameras that `watch` and levels played through them, touch triggers characters set off (spawnflag 8) or the player can't (1), `triggerondamage`, call volumes that wait for their `requiredentity`, characters carried by script movers, `moveto` from a move's end, map keys as unset entity variables and trigger volumes that move with their entity (since `75ee751`), bound entities that turn and follow their own moves with turned colliders (since `9b80be6`, `83d2152`), `waitforplayer` after the first frame (since `4b6d8cc`), touch threads on scripted models (since `ca64ba5`), `level_ai` (since `2d3e1ae`), events; the `game.` variables a level's setup reads and the flags it clears (`setup_vars`, `setup_flags`, `setup_holds`) and the `map` command (since `c0ccc52`); `physicsvar` gravity (since `ee84af6`); brushes' `notsolid` and `hide` map keys (since `4fb4bb2`); a door's leaves opened together (since `7eb72a5`); the vehicle the player is in, `lock`/`unlock`, `leave_vehicle` (since `7f46d71`), `player_switch_weapon` (since `1380a29`); `rotateX`/`rotateZ` moves about the entity's own axes (`turned_by`, since `3e10cb3`); `getAngles` from 0 to 360 (`script_angles`) and script-turned brushes colliding turned (since `38f7dc8`); push triggers (`Push`, `push_at`) and breakable brushes (`break_apart`, `bursts`), characters' whole-body touch (since `5e4bff7`); a bound entity's own move made on its parent (`Motion::bound_from`, since `ad05f01`); `hurt`/`kill` (since `e99c0bd`); `clip_loops` (since `6eead51`); `OTHER_DIED` told (`tell_others_of_death`) and `cannotuse` (since `eaeb098`); riders up to `RIDE_GAP` over a platform (since `aa96a4e`); `ride_remaining` for saves (since `1863f06`); `fakeplayer`, `model` on a character, `addrequireddamagemod` (`Ent::required_means`) (since `2fc2c6c`) |
| `arena::script::commands` | `src/arena/script/commands/` | The commands level scripts give (since issue #16, moved out of `world.rs`): `mod.rs` has `Binding` (the script VM's `Host`; a command to a name goes to all of that name), the order the handlers are asked (arsenal, talk, acting, then these files) and `LATER`; `values.rs` (variables, settings, vectors), `triggers.rs` (waits, threads, triggers, doors, locks, puzzles), `camera.rs`, `player.rs`, `sound.rs` (music, dialogue, conversation choices), `level.rs` (sky, weather, lights, quakes, view modes, level change), `entities.rs` (finding, making, looks, size, lights), `damage.rs`, `movement.rs`, `characters.rs`, `groups.rs` (spawners and groups) |
| `arena::script::acting` | `src/arena/script/acting.rs`, `acting/` | Characters and props in play. `acting.rs` runs them each frame (`tick`, `think`); since issue #17 the rest is in `acting/`: `bodies.rs` (rigs, bodies and their parts, the map's cast, `change_body`), `spawning.rs` (the player's body and stand-in, spawners), `carrying.rs` (weapons and attached models), `speaking.rs`, `clip_events.rs`, `commands.rs` (character commands), `harm.rs` (harm and what a shot finds), `pushing.rs`, `cinematics.rs`, with tests beside their code and in `moving_tests.rs`, `minds_tests.rs`, `testing.rs`. Together: character commands (paths included); per-frame characters and cinematics; clip events; harm (scaled by the skill level); spawners (items with no skeleton included); archetype health and vision; the player's body (`tick_player_body`); placed props' boxes, none for `ghost`/`notsolid` definitions (`place_cast`, `ghost_model`); damage triggers with no health; the `pushable` command and characters pushed aside by the player (`push_aside`, since `7eb72a5`); characters left in the air falling to the floor (`FALL_SPEED`, since `38f7dc8`); `read_cinematic` (since `9060cfa`); characters thrown or blown by push triggers (`pushed_by_triggers`) and moved with `for_characters` (since `5e4bff7`); `suicide` (since `ad05f01`); a clip's `loopsound` lasting while the clip plays (`end_clip_loop`, since `6eead51`); `PERSONAL_SPACE`, `crowds`, held-up walkers resting and the push off the player's line (since `83c54d7`); held weapons faded and removed with their holder (since `082c2ca`); the behaviour in `report` (since `37f91fa`); the push measured along each axis (since `e19ae80`); `aim_centre` for the drive (since `3d8aa2a`); the player's stand-in and `change_body`, required means in `hurt_at` (since `2fc2c6c`) |
| `arena::script::brain` | `src/arena/script/brain.rs` | Runs state machines: states, conditions, behaviours, firing (volleys from `Hold`, spread and hit box since `5940b9d`; `groupattack` since `574e002`); `PLAYER_IN_CALL_VOLUME`, `GotoLiftPosition`, `IN_THE_WAY`, `MoveFromConeOfFire` (since `be65fb2`, `bf08712`); `ARENAVM_TRACE_STATES`, `Brain::behavior_name` (since `37f91fa`); a new state ends the machine's walk (since `83c54d7`); `work_at_node` (`WORK_TIME`), `extend_patrol` (since `9c18211`); named flags, `OTHER_DIED`, the cone of fire (since `eaeb098`); `torsoAimAndFireWeapon`'s arguments (`VolleyArgs`, since `7a16948`); `Work`'s end (`NodeWork`, `WORK_TIME` removed, since `aa96a4e`); sight's field of view, range and recheck (`sees`, `in_view`, `line_clear`, since `2fc2c6c`) |
| `arena::script::notices` | `src/arena/script/notices.rs` | What the game's screens tell of: things taken, new objectives, the speaker (`Screens`, `speech`, `same_level`), issue #60 |
| `arena::viewer::notices` | `src/arena/viewer/notices.rs` | Puts those screens up (`show_notices`), issue #60 |
| `arena::script::display` | `src/arena/script/display.rs` | What the player's display shows: `tick`, `blips`, `framed`, issue #47 |
| `arena::script::arsenal` | `src/arena/script/arsenal.rs` | Player weapons, the hands' clips (put away, raise, held and charged fire, reload), zoom stages and holstering (since `cda5733`), ammunition pools, clips, projectiles, tricorder view modes and scan, pickups (shields and secrets included), terminals (health, armour, ammunition); `useentity` (since `7f46d71`); `regenammo` (since `cb55b46`); `typeName`, `Arsenal::item_slot`, `work_puzzle` (since `6eead51`) |
| `arena::script::fx` | `src/arena/script/fx.rs` | Sounds and effects from weapon, projectile and explosion definitions: `( ... )` blocks, emitters, sprites, beams, quads (view-mode screens), impact marks; numbered sound aliases; `event_sound`, one-shot loopsounds for projectiles and explosions (since `6eead51`) |
| `arena::script::fx::beaming` | `src/arena/script/fx/beaming.rs` | Coming and going in a beam: sprites and shafts, a steady glow, a body seen from a moment on; beams from eyes (issue #105) |
| `arena::script::usables` | `src/arena/script/usables.rs` | Brush things that are there or not (`Classes::toggled`, the first Elite Force's `func_usable`, #48): `World::set_there` puts one there or away, a use turns it over; flag 1 starts it away, flag 8 keeps it (assumed) |
| `arena::script::vehicle` | `src/arena/script/vehicle.rs` | A stationary vehicle (`useentity`): its view limits, weapon and `disableinventory` read from the model definition, the view clamped to them (since `7f46d71`), the model's turn for a view (`turned`, since `1380a29`) |
| `arena::script::fixtures` | `src/arena/script/fixtures.rs` | Placed models with a box that stop the player or shots, break, or change when used, as a game says (`Rules::fixtures`): `Fixture`, `Version`, and what harm and use do ([collision and movement](architecture/collision-movement.md#fixtures), issue #50) |
| `arena::script::fx::wreck` | `src/arena/script/fx/wreck.rs` | What a thing that breaks gives off: thrown pieces (models or sprites) that fall, bounce and go away, capped with the other particles; the game says what (`Fixture::wreck`) (issue #67) |
| `arena::script::turrets` | `src/arena/script/turrets.rs` | Fixtures that aim and fire, as a game says (`Fixture::turret`): whom they notice (as fighters do), turning arm and head, shots, on and off, saved; what is heard as they turn and when their barrels play (issues #66, #87) |
| `arena::script::shot_look` | `src/arena/script/shot_look.rs` | A shot drawn from the images its game names: sprites on it and a tail behind (issue #91) |
| `arena::script::flare` | `src/arena/script/flare.rs` | Lens flares, from `global/lensflare1.txt` |
| `arena::script::ground` | `src/arena/script/ground.rs` | A search over the ground, to plan a drive's way when the path nodes don't lead |
| `arena::script::lights` | `src/arena/script/lights.rs` | Named light groups that scripts switch ([lights](features/lights.md)) |
| `arena::script::noise` | `src/arena/script/noise.rs` | Noises that characters hear ([hearing and alarms](features/noise-alarms.md)) |
| `arena::script::platforms` | `src/arena/script/platforms.rs` | Tipping and sinking platforms ([platforms](features/platforms.md)) |
| `arena::script::quake` | `src/arena/script/quake.rs` | Earthquakes and blasts ([blasts](features/blasts-quakes.md)) |
| `arena::script::remains` | `src/arena/script/remains.rs` | What becomes of the dead ([remains](features/remains.md)) |
| `arena::script::riding` | `src/arena/script/riding.rs` | Characters riding lifts, doors and what scripts move ([feature](features/lifts.md)) |
| `arena::script::talk` | `src/arena/script/talk.rs` | Answers to Use, and remarks ([talk](features/talk.md)) |
| `arena::script::weather` | `src/arena/script/weather.rs` | Rain and snow ([weather](features/weather.md)) |
| `arena::script::objectives` | `src/arena/script/objectives.rs` | Objectives from `global/objectiveslist.txt` |
| `arena::script::savestate` | `src/arena/script/savestate.rs` | Saved games as data (secrets, sound loops, a waiting choice, view modes and night vision included); save folders; since `c0ccc52` also kept levels, flags and threads waiting to start; the level's gravity, characters' `pushable` and the vehicle (since `ee84af6`, `7eb72a5`, `7f46d71`); cinematic objects' `.cin` read again on load (since `9060cfa`); actors' named flags and cone distance (since `eaeb098`); sizes, boxes, pickups, fades and trigger states, and the save check's `differences` (since issue #14); entities' required means (since `2fc2c6c`) |
| `games` | `src/games/mod.rs` | Game profiles and detection from the map format |
| `games::ef2` | `src/games/ef2/mod.rs` | Elite Force II's profile and the few rules that are its own and not in its data |
| `games::ef1` | `src/games/ef1/mod.rs` | Elite Force's profile, and how its data is told from other `IBSP` data |
| `arena::script::arms` | `src/arena/script/arms.rs` | `Arms`: the functions a game gives for its own weapons, items and display (issue #43) |
| `arena::viewer::hand` | `src/arena/viewer/hand.rs` | The weapon in the hand, made of rigid parts (issue #43) |
| `arena::script::figures` | `src/arena/script/figures.rs` | Characters made of rigid parts: standing, turning, walking, harm, and all a saved game keeps of them (issue #42) |
| `arena::viewer::figures` | `src/arena/viewer/figures.rs` | Draws them (issue #42) |
| `arena::viewer::startfilm` | `src/arena/viewer/startfilm.rs` | The film a game shows at a player's start, before the list of maps (issue #94) |
| `games::ef1::weapons`, `items`, `hand`, `display` | `src/games/ef1/` | Elite Force's weapons and items from their tables, its stations, the hand and the display ([feature](features/elite-force-weapons.md)) |
| `games::ef1::controls` | `src/games/ef1/controls.rs` | The keys its `default.cfg` binds, for the commands ArenaVM acts on |
| `games::ef1::ibi` | `src/games/ef1/ibi.rs` | Reads compiled level scripts, and counts what they hold (`--arena-level-script-check`) |
| `games::ef1::icarus` | `src/games/ef1/icarus.rs` | Runs them: tasks, waits, signals, loops, conditions, variables; knows no level |
| `games::ef1::posing` | `src/games/ef1/posing.rs` | How long a script waits for an animation it asked for (issue #104) |
| `games::ef1::arriving` | `src/games/ef1/arriving.rs` | How each side's characters come and go, what a script's events show, and the Borg's eye (issues #69, #105) |
| `games::ef1::level::greeting` | `src/games/ef1/level/greeting.rs` | The line the player says to one of his side before he is answered (issue #105) |
| `games::ef1::level` | `src/games/ef1/level.rs` | What they and the map's targets do to the level (`Rules::level_scripts`) |
| `games::ef1::characters` | `src/games/ef1/characters.rs` | What they ask of characters; what isn't done is counted (issues #9, #42) |
| `games::ef1::people` | `src/games/ef1/people.rs` | Who a map's characters are, from the game's lists: size, health, parts, clips; the census of them ([feature](features/elite-force-characters.md)) |
| `arena::script::fighters` | `src/arena/script/fighters.rs` | Characters of rigid parts who fight: senses, sides, pursuit, attacks, shields, what is told to scripts; a turret that is on is someone to fight (issue #87) |
| `arena::script::cover` | `src/arena/script/cover.rs` | The places a map has for a fight: which one a fighter takes to shoot from or to hide at, when it leaves, who goes to look for an enemy out of sight (issue #80) |
| `arena::script::spreading` | `src/arena/script/spreading.rs` | From which side each of those who go after the same enemy comes (issue #80) |
| `arena::script::leaving` | `src/arena/script/leaving.rs` | Takes a character away once the player can't see where it is (issue #80) |
| `games::ef1::fighting` | `src/games/ef1/fighting.rs` | What each of Elite Force's kinds carries, what it does in their hands, their senses, and what scripts set of it ([feature](features/elite-force-fights.md)) |
| `games::ef1::leaders` | `src/games/ef1/leaders.rs` | Characters told to follow a leader or to go away: the script settings and behaviours that say so (issue #80) |
| `games::ef1::level::bringing` | `src/games/ef1/level/bringing.rs` | How characters come into a level, what they were told as they were called (issue #113), and scripts learn that a walk is over (issue #42) |
| `games::ef1::level::going` | `src/games/ef1/level/going.rs` | Stasis doors, platforms, trains, timers and brushes that bob, turn or swing ([feature](features/moving-brushes.md)) |
| `games::ef1::level::fixits`, `fliers` | `src/games/ef1/level/` | The Etherians' menders and fireflies (issue #98) |
| `games::ef1::level::touching` | `src/games/ef1/level/touching.rs` | Whom a trigger is for (issue #111) |
| `games::ef1::level::jumping` | `src/games/ef1/level/jumping.rs` | A character put at a place at once (issue #98) |
| `games::ef1::level::devices`, `frames` | `src/games/ef1/level/` | Teleporters' glow, beams without anybody, hidden guns, and the frames of placed models ([feature](features/things-switched-by-scripts.md), issue #113) |
| `games::ef1::level::ending`, `widening` | `src/games/ef1/level/` | The scripts of the dead and the gone end; characters as wide as a script says (issues #113, #115) |
| `arena::script::faces`, `games::ef1::faces` | `src/arena/script/faces.rs`, `src/games/ef1/faces.rs` | Faces that blink and frown, by themselves or as a script says (issue #113) |
| `arena::script::fx::tubes` | `src/arena/script/fx/tubes.rs` | An open tube of light that widens (issue #113) |
| `games::ef1::whereabouts` | `src/games/ef1/whereabouts.rs` | The map's named places, and targets picked by chance (issue #98) |
| `arena::teleports` | `src/arena/teleports.rs` | Which of the map's teleporters takes the player, where, and facing which way (issue #98) |
| `arena::script::yielding` | `src/arena/script/yielding.rs` | Companions step out of the player's way (issue #98) |
| `arena::script::stage` | `src/arena/script/stage.rs` | What a game's own script machine may ask of the shared level |
| `games::ef1::start` | `src/games/ef1/start.rs` | Where a map opened from the list begins (`Rules::starts`): where its compiled opening scripts put the player after a cut scene begins, else the map's own starts; `games::with_room` passes over a start with no room |
| `games::ef1::placed` | `src/games/ef1/placed.rs` | The MD3 and MDR models that stand in its maps, and items lying on the floor, from `ext_data/items.dat` (since issue #8) |
| `games::ef1::fixtures` | `src/games/ef1/fixtures.rs` | Which of its maps' models are fixtures, from their flags; the names of their used and broken versions; the models of turrets and cargo barrels, which name none (issues #50, #51) |
| `games::ef1::turrets` | `src/games/ef1/turrets.rs` | What its turrets are: the two makes' models, sides, reach, shots, sounds and health, from flags and keys, and the images of their shots (issues #66, #87, #91) |
| `games::ef1::breakable` | `src/games/ef1/breakable.rs` | `func_breakable`: what breaks it, what it sets off and harms, and the pieces it throws (issue #90) |
| `games::ef1::wreck` | `src/games/ef1/wreck.rs` | The chunks, explosion, sparks and smoke its breaking models, stations, barrels and turrets and breaking brushes give off, from the `material` key (issues #67, #90) |
| `games::ef2::adapt` | `src/games/ef2/adapt.rs` | Adaptive armour, from the game DLL ([adaptive armour](features/adaptive-armour.md)) |
| `games::ef2::names` | `src/games/ef2/names.rs` | EF2's data file, screen, entity class and animation names |
| `games::ef2::menus` | `src/games/ef2/menus.rs` | EF2's menu fonts and click, and ArenaVM's widgets on its screens |
| `arena::script::adaption` | `src/arena/script/adaption.rs` | Learnt adaptive armour and the shield effect, as data a game's rules fill |
| `games::ef2::controls` | `src/games/ef2/controls.rs` | EF2's commands and the keys they start with (keys assumed) |
| `games::alice` | `src/games/alice/mod.rs` | Alice's profile and modules (listed below) |

## Shared engine modules

Looking Glass code used by both paths. "Game-aware" means it tests `games::active()`.

| Module | File | What it does | Game-aware |
|---|---|---|---|
| `main` | `src/main.rs` | Start-up order (a drive file's `@` path made absolute first, since `af83148`); Looking Glass's options and Alice modes, including `--validate-all` | — |
| `background` | `src/background.rs` | `ARENAVM_BACKGROUND`: test runs in a window never put on screen (macOS); the one place that holds, hides or shows the pointer | — |
| `assets` | `src/assets.rs` | Read-only `.pk3` mount; disc-layout discovery; a declared language folder's aliases | — |
| `bsp` | `src/bsp.rs` | `FAKK` v42, `EF2!` v20 and `IBSP` v46 maps through one `Layout` table; an `IBSP` or `EF2!` model with an origin brush placed at its entity's `origin` as the map is read (#48); the skill a map is loaded for and which entities it leaves out (`Difficulty`) | by format |
| `materials` | `src/materials.rs` | Shader scripts: stages, blends, waves, deforms (and how far they move a vertex), conditional blocks | by syntax |
| `texture` | `src/texture.rs` | Material specs, image resolution and decoding, Alice's `.ftx` | — |
| `dds` | `src/dds.rs` | DXT1/3/5 DirectDraw Surface textures, top mip only | — |
| `render` (+ `render/`) | `src/render.rs` | What a game declares for drawing (`render/drawing.rs`), camera portals (`render/camera_portal.rs`), sky boxes (`render/sky_box.rs`), loading (`render/load.rs`, `surfaces.rs`), drawing (`render/frame.rs`, `batch_draw.rs`, `effects.rs`, `live.rs`), pipelines and render checks (`render/pipelines.rs`, `checks.rs`); World batches, animated material layers, inline and placed models, models made in play (since `09d4e3d`), live characters, entity fades, sky pass with the script's sky camera and the sky room's entities, transporter beams, weapon effects, draw counts | yes |
| `render_fx` | `src/render_fx.rs` | One transparent queue for world, skin, pickup and effect geometry | — |
| `lighting` | `src/lighting.rs` | Lights from declarations, occluded flares, contact shadows | — |
| `environment` | `src/environment.rs` | Distance atmosphere and fog volumes | yes |
| `decorations` | `src/decorations.rs` | Placed models: from entities, or the game's own `placements`; models with no skeleton made in play (`Placement::spawned`, since `09d4e3d`) | yes |
| `visibility` | `src/visibility.rs` | Leaf and PVS data; unknown viewpoints fail open | — |
| `collision` (+ `collision/`) | `src/collision.rs` | Cached shapes for moving brushes (`collision/model_shape.rs`); Continuous box sweeps against brush and patch hulls and dynamic colliders; `shot_sweep`, which passes clip brushes that aren't solid (since `3b6cc31`); `Collider::placed`, a movable shape turned (since `9b80be6`); player and monster clips (`blocks`, `passes`, `for_characters`) and the rounding fix on tilted faces (since `5e4bff7`); a character the player is inside passed when moving away (since `cb55b46`, `31d1730`); `Collider::player_clip_only` (since `9c18211`); a round body measured from a curve piece's corners (issue #37); boxes that stop only shots (`Target`, `set_weapon_obstacles`) | yes (body height) |
| `movement` (+ `movement/ladder_tests.rs`) | `src/movement.rs` | Fixed-step player body: walking, jumping, stepping, swimming, ladders; a level's gravity (`Player::gravity`, since `ee84af6`) | yes (speeds, crouch jump) |
| `skeletal` | `src/skeletal.rs` | SKL versions 2–4, SKAN 2–3 and 4 (named bones) | by version |
| `parts` (+ `parts/`) | `src/parts.rs` | MD3 and MDR models, skins, clip lists, parts joined at tags ([models](architecture/models.md), since issue #8) | by format |
| `light_grid` | `src/light_grid.rs` | The map's light for what isn't part of it (since issue #8) | by format |
| `render::parts` | `src/render/parts.rs` | Draws assemblies of parts, placed or moved in play (since issue #8) | — |
| `tan` | `src/tan.rs` | TAN version 2 vertex animation | yes (detail) |
| `audio` (+ `audio/`) | `src/audio.rs` | Mixer: music cues, effects, speech, movement sounds; obstruction and early reflections (`audio/acoustics.rs`) | yes |
| `input` | `src/input.rs` | Keyboard, mouse and XInput-layout controller state | — |
| `look` | `src/look.rs` | Relative mouse look in counts | — |
| `preferences` | `src/preferences.rs` | Runtime preferences, separate from saves | — |
| `platform` | `src/platform/mod.rs`, `src/platform/macos.rs` | macOS layer: working folder, app bundles, controllers, window, pacing, Caps Lock | — |
| `frame_profile` | `src/frame_profile.rs` | Optional CPU profiling spans | — |
| `animation_events` | `src/animation_events.rs` | Declarative TIKI animation events. | by format |
| `entity` | `src/entity.rs` | Stable identities within one BSP/visit. | — |
| `ledge` | `src/ledge.rs` | Geometry-driven airborne catches. | yes (profile) |
| `model_detail` | `src/model_detail.rs` | Source collapse maps, constrained by a conservative all-frame displacement bound. | — |
| `movie` | `src/movie.rs` | Bounded RoQ video reader for the user's original movies. | — |
| `bink` (+ `bink/`) | `src/bink/mod.rs` | Bounded Bink reader, pictures and sound ([films](features/films.md)). | — |
| `cinema` | `src/cinema.rs` | A film of either format, shown in step with its sound. | — |
| `setup` | `src/setup.rs` | The configured data folder, the writing of private settings files, each game's set-up listing and the folder check behind the set-up window. | — |
| `particles` (+ `particles/`) | `src/particles.rs` | Bounded declarative emitters from local TIKI definitions; light colours from images (`particles/light_style.rs`). | yes (rules) |
| `rope` | `src/rope.rs` | Flexible presentation for the shared and controller-owned climbing ropes. | — |
| `sky` | `src/sky.rs` | Portal viewpoints are data references, not executable map scripts. | — |
| `traversal` (+ `traversal/`) | `src/traversal.rs` | Reviewed BSP movement volumes and ropes; gravity paths (`traversal/current.rs`). | — |
| `water` | `src/water.rs` | Liquid membership and provisional swimming support, independent of original game code. | — |

## Inherited Alice and Looking Glass modules

All in `src/games/alice/` since `bb6d158`, and used only on the Alice path. The one-line descriptions
are from each module's own header comment.

| Module | What it does |
|---|---|
| `acting` | Alice's original idle performances and conversation gestures, layered over gameplay. |
| `ambient_animation` | Reviewed ambient clip bindings from the original map scripts. |
| `drawing` | What the shared renderer is told about her maps. |
| `map_props` | Placed models from her level scripts. |
| `ant` | Shared soldier/Corporal combat. |
| `beyond` (+ `beyond/`) | Beyond the Wall's authored machinery, with shared rendering/collision poses. |
| `beyond_check` | Staged state/collision fixtures; traversal proof lives in beyond_route. |
| `beyond_render` | Explicitly staged visual checks, separate from the continuous gameplay route. |
| `beyond_route` | Uses production movement, contacts and combat; no direct player warps. |
| `boojum` | Independently authored flying enemy and swept scream projectiles. |
| `burrow` (+ `burrow/`) | Antlions and Centipede larvae. |
| `camera` (+ `camera/`) | Responsive orbit with collision-safe retraction and a damped return from obstacles. |
| `campaign` | Entry loadouts for exploration, authored from the supplied campaign sequence. |
| `campaign_chain` (+ `campaign_chain/`) | The campaign chain (F3b, `docs/games/alice/CAMPAIGN.md`): `--campaign-route-check`, headless. |
| `campaign_playtest` | Continuous native campaign replay: earned resources, live cast and real exits. |
| `campaign_route` | The campaign chain's legs: one driver per visit of the opening segment. |
| `cards` (+ `cards/`) | Heart and Spade guards: authored clips/contacts with bounded local steering. |
| `chapters` | Chapter chooser: stable mouse rows, bounded wheel scrolling and keyboard selection. |
| `character` | Alice's intact skin, locomotion animation and a collision-aware following camera. |
| `cheshire` (+ `cheshire/`) | Summoned hints use local recordings and authored regions, never quest events. |
| `chess` (+ `chess/`) | Red chess combat reconstructed from the supplied model declarations and animation data. |
| `cinematic` | Declarative camera paths from local assets. |
| `clockwork` (+ `clockwork/`) | Bounded Clockwork Automaton combat using supplied animation and projectile facts. |
| `combat` (+ `combat/`) | Bounded card-guard encounters and swept weapon contacts; no original AI executes. |
| `console` (+ `console/`) | Local in-game command console. |
| `data_setup` | Game-data check and import for platform setup front ends (fork: macOS port). |
| `dice` | Independently authored Demon Dice simulation. |
| `dice_tests` | Unit tests for the Demon Dice simulation. |
| `dismember` (+ `dismember/`) | Saved, bounded detached pieces using the Club Guard's authored knife deaths. |
| `duchess` (+ `duchess/`) | Reviewed Duchess encounter. |
| `duchess_check` | The Duchess encounter check (`--duchess-check`). |
| `electric` | Short, pose-following electrical shell using the original shock material. |
| `encounters` | Trigger-owned campaign enemies; logic is also usable without a renderer. |
| `event` | Deterministic, bounded world events. |
| `event_check` | Real-school verification of shared identities, gates, dispatch and legacy migration. |
| `facial` | Original LIP envelopes and mouth/eyelid presentation. |
| `falling_rock` | W9: reviewed timed falling-rock motion. |
| `fire_imp` (+ `fire_imp/`) | Fire Imp combat derived from the user's supplied model and state declarations. |
| `flight` | Bounded deterministic flight routing using swept body clearance. |
| `footing` | Bounded visual leg placement. |
| `fortress` (+ `fortress/`) | Fortress of Doors playable visits. |
| `fortress_route` | Continuous movement and combat through both Fortress of Doors visits. |
| `frozen` | Original iceblock secondary shaders, shared across actors and the water shell. |
| `ground_snap` | Visual ground contact for Alice on slopes and ledge edges (macOS fork QoL fix). |
| `gym` | School-two's one-use gym lever and authored extending bleachers. |
| `hud` | Compact HUD using the user's original meter and weapon artwork. |
| `interaction` (+ `interaction/`) | World entities plus explicit school progression; unhandled scripts stay visible as pending. |
| `inventory` | Player resources and a narrow, data-driven inventory/pickup layer. |
| `jabberwock` (+ `jabberwock/`) | The two Jabberwock encounters share an actor, but never their win conditions. |
| `ladybug` | Pool of Tears acorn bombers. |
| `level` (+ `level/`) | The level-controller contract (`LevelController`). |
| `levels/` | One controller per Alice visit, registered in `levels/mod.rs`. |
| `loot` | Death rewards belong to a visit and an enemy identity, never to an animation frame. |
| `loot_art` | Meta Essence uses three authored passes: reflection, coloured filter, swirl. |
| `magma` (+ `magma/`) | Magma Man combat from supplied clip/cue data. |
| `menu` (+ `menu/`) | Original archive menu art/layouts, with a small, explicit Rust action router. |
| `movies` | Plays her movies and checks them (`--movie-check`); the RoQ reader is the shared `movie`. |
| `npc` (+ `npc/`) | Placed, animated characters with bounded local reactions. Under `npc/`: `placement` (spawns from a map's entities), `loading` (a model's definition and clips), `model` (the posed mesh and its drawing), `puppet` (script-owned actors), `actor` (one placed character), `cast`, `cast_load`, `cast_save`, `cast_draw` (the running cast and its saves), `rigs` (what each kind of enemy asks of a model), `checks`; the other files serve one kind of enemy or its check. |
| `pandemonium` (+ `pandemonium/`) | Reviewed Pandemonium traversal. |
| `pandemonium_render` | Staged visual checks, separate from the normal-start movement proof. |
| `pandemonium_route` | Live normal-start input route; authored cinematic transfers are counted explicitly. |
| `pickup_effects` | Item particles use authored tags and clip events, independently of item grants. |
| `plants` (+ `plants/`) | Stationary plant enemies. |
| `pool` (+ `pool/`) | Reviewed Pool of Tears transports. |
| `pool_check` | Staged transport/save fixtures, not a proof of the entire level route. |
| `power_pose` (+ `power_pose/`) | Original Alice power-up performances and skins, independent of gameplay timers. |
| `powerups` | Reviewed gameplay rules from the locally supplied gameplay DLL and item TIKs. |
| `progression_check` | Real-data progression gates, weapon switches and secret reward regressions. |
| `progression_render` | Staged visual fixtures; continuous movement proof lives in the route checks. |
| `recovery` (+ `recovery/`) | Checked local exploration recovery, also retained by the Rust save system. |
| `registry_check` | Headless `--registry-check` (F1). |
| `route` (+ `route/`) | Shared live input replay for village/school progression and combat. |
| `save` (+ `save/`) | Versioned local saves. |
| `save_check` | Staged persistence fixtures, intentionally separate from normal traversal proof. |
| `save_legacy_check` | Window-free counterpart of the retained-fixture half of `save_check` (`--save-legacy-check`). |
| `save_preview` | A clean game frame stays on the GPU until a save needs a small JPEG preview. |
| `school` (+ `school/`) | Explicit first-visit school progression, based on the locally supplied map scripts. |
| `school2` (+ `school2/`) | Explicit school-two movers and quest state. |
| `school2_quest` | Ordered, idempotent school-two quest rules shared by play and diagnostics. |
| `school2_route` | Continuous school-two input route, including its ordinary authored teleports. |
| `school_return` | The observatory return quest. |
| `school_return_route` | Input route through the school return visit, with and without skipping scenes. |
| `school_route` | Normal first-school input route, with live combat and progression. |
| `sound` | What the mixer is told about her sounds, and what her levels ask of it each frame. |
| `sounds` | Sound aliases from Alice's global and model sound files. |
| `sky_performance_check` | Original-data camera pairs and deterministic presentation regressions. |
| `sky_sequence` | Reviewed presentation commands from original map scripts. |
| `skeleton` | Her model definition and the check of her skeletal data. |
| `snark` (+ `snark/`) | Water-bound Snarks using source clips/cues and bounded local swimming. |
| `story` (+ `story/`) | Selected dialogue beats read from the user's archives. |
| `targeting` | Cosmetic world-space aim marker using the supplied target emitter. |
| `ui` | Original archive lettering and artwork shared by menus and gameplay overlays. |
| `viewmodel` | Weapon-only camera presentation. |
| `village` (+ `village/`) | Village brush machinery, with solid transforms shared by drawing and movement. |
| `village_route` | Continuous village traversal using ordinary walking, jumping, combat and triggers. |
| `water_art` | Alice's swimming shell and low-air warning, derived from saved player state. |
| `weapon_rules` | Source-derived action rules, separate from projectile/AI availability. |
| `weapons` (+ `weapons/`) | Weapon presentation with swept contacts for supported Rust combat actors. |
| `wildlife` (+ `wildlife/`) | Remaining shared creatures. |

## Outside `src/`

| Path | What it is |
|---|---|
| `build.rs` | Compiles the macOS Objective-C shim; Windows stack size |
| `macos/shim/lg_platform.m` | Objective-C platform shim |
| `macos/SetupHelper/` | The set-up window for every game (Swift) |
| `macos/icon/make_icon.swift` | Icon generator |
| `scripts/check.sh`, `tools/test_check.py` | The gate, and the test of how it finds its data folders and runs its stages ([testing](testing.md#the-gate)) |
| `tools/ef_level_order.py` | Follows the first Elite Force's campaign from exit to exit in its data, and prints the order of the levels |
| `tools/alice_checks.py`, `tools/alice_hashes.py` | Alice's checks as the gate runs them, and the before-and-after comparison of the registry hashes ([testing](testing.md#alices-checks-and-the-alice-stage)) |
| `tools/check_boundaries.py`, `tools/test_check_boundaries.py` | The gate's check that shared code names no game, and its tests ([testing](testing.md#shared-code-names-no-game)) |
| `tools/check_names.py`, `tools/test_check_names.py` | The gate's check that shared code names no one game's data, and its tests ([testing](testing.md#no-name-of-one-games-data)) |
| `CLAUDE.md` | The project's rules for agents |
| `scripts/drives/ef2/` | Drive routes for `ARENAVM_DRIVE`: training, every Enterprise visit and every level of missions 1 to 11 |
| `scripts/drives/ef/` | The first Elite Force's: `opening-mission.drive` plays the first three levels through, `etherian-mission.drive` the next eight, the others show one thing each |
| `vendor/macroquad/` | macroquad 0.4.14, patched so each flush uploads its geometry once; used through `[patch.crates-io]` in `Cargo.toml` ([DEV-13](deviations/index.md#dev-13-a-modified-vendored-copy-of-macroquad)) |
| `THIRD_PARTY_NOTICES.txt` | Licences of every dependency; notes the modified macroquad copy |
| `tools/build_bundle.py`, `tools/test_build_bundle.py` | ArenaVM app builder, and its test with a stand-in engine, run in the gate ([packaging](build/packaging.md)) |
| `tools/blender/arenavm_tools.py` | Blender add-on for extractor output |
| `tools/package_windows.py`, `tools/package_source.py`, `tools/check_source.py`, `tools/test_*.py`, `tools/windows_setup.ps1` | Looking Glass's build, packaging and source-boundary tools and their tests |
| `tools/alice/` | Alice's inspection tools, checks, `ghidra/` scripts and level `launchers/` (moved by `bb6d158`) |
| `.specitout/sdd.json` | Project manifest (VibeItOut prototype) |
| `ARENAVM.md` | Status, checks, known gaps |
| `docs/games/` | Per-game documents (`ef2/`, `alice/`, `ef/`) |
| `docs/looking-glass/` | Looking Glass's own project documents |
