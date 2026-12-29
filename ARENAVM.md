# ArenaVM status

ArenaVM is a fork of [Looking Glass](https://github.com/looking-glass-project/LookingGlass), the
engine it is built on ([its README](docs/looking-glass/README.md)), extended into an engine for several
games of the Quake 3 family. The player supplies the game;
nothing from any game belongs in this repository.

## Build an app

    python3 tools/build_bundle.py --game ef2 --data "../games/Elite Force 2"
    python3 tools/build_bundle.py --game alice --data ../../LookingGlass-Mac/Alice1
    python3 tools/build_bundle.py --game ef --data ../games/EliteForce/gog/BaseEF
    python3 tools/build_bundle.py --game ef2 --no-data

`ef` is the first Elite Force. The app appears in `ArenaVM/dist/`, or the folder `--out` names, as
`ArenaVM-<game>-<version>.app`. With `--data` it contains
your copy of the game and is for your own computer only. With `--no-data` it holds no game and first
opens a set-up window: every game and where to get it, and the folder of your copy (hold Option while
opening it to see the window again).

## Use the app

Open the app and start from the game's main menu. Elite Force has none yet, so its app opens on a list
of its maps. Passing `--map <name>` goes straight to a map. The keys below are Elite Force II's defaults
([Elite Force's](docs/games/ef/README.md#keys) are its own); change them under Configure (the game's
controls screen). Each command takes a primary and an alternate key and a controller button, saved in
`~/Library/Application Support/ArenaVM/ef2/bindings.cfg`. Backspace clears a key, Esc cancels.

| Key | Action |
|---|---|
| WASD, mouse | Move and look |
| Left, right mouse | Fire, alternate fire |
| Wheel, 1 to 6 | Change weapon |
| R | Reload |
| Space | Jump |
| Shift | Walk instead of run |
| Ctrl or C (hold) | Crouch. Crouching in mid-air lifts the legs for high obstacles. |
| F (hold for puzzles) | Use: buttons, consoles, health terminals, doors and puzzles |
| N | Night vision |
| Q, E (hold) | Lean left, right |
| Mouse 3 or Z (hold) | Aim: the weapon's zoom, if it has one (the sniper rifle's scope) |
| H | Holster the weapon, or bring it out again |
| P | Pause, until pressed again |
| Tab (hold) | Objectives |
| Esc | Game menu; in a scene its script lets be skipped, skips it |
| F5, F9 | Quick save, quick load |
| Controller | Left stick move (click: walk), right stick look (click: aim), RT fire, LT alternate fire, LB and RB change weapon, A jump, B crouch (hold), X use (hold for puzzles), Y reload, d-pad up night vision, left and right first and second weapon, down holster, Back objectives, Start game menu. In menus: stick or d-pad to move, A to choose, B to go back. See [CONTROLS.md](docs/games/ef2/CONTROLS.md). |
| Arrow keys, Page Up/Down, End | Move (up, down), turn (left, right), look up and down, centre the view |
| F1 | Developer mode: position and frame rate, and the keys below |

Every command on the controls screen has a default; the full table, with the commands not acted
on yet (multiplayer chat and votes), is in
[docs/games/ef2/CONTROLS.md](docs/games/ef2/CONTROLS.md). The discs carry no default bindings, so
all are ArenaVM's choice (assumed).

In developer mode: backquote for the map list, `[` and `]` for the previous and next map, and
Return held to hurry a scene along. At any time: V for flying (Q and E go down and up, Shift goes
faster), F2 to toggle lighting, T to print the materials in view, F6 to export the map to
`~/Documents/ArenaVM Exports`.

## Extract assets

From inside an app, or from a build:

    arenavm --data <discs> --extract map <name|all> --out <folder> [--lighting relight]
    arenavm --data <discs> --extract model <path|all> --out <folder> [--anims idle,walk]
    arenavm --data <discs> --extract files --out <folder>

Maps and models arrive as glTF binary (`.glb`), which Blender and Godot import directly.
In Blender, install `tools/blender/arenavm_tools.py` (also in the app's Resources) and run
Object > ArenaVM: Apply Lightmaps to see a map as the game lit it.

## Checks

    cargo test --release
    arenavm --data <discs> --arena-check            # every map and model, no window
    arenavm --data <discs> --arena-sweep <folder>   # every map through the GPU, with captures
    arenavm --data <discs> --arena-walk-check       # a player stands and walks on every map
    arenavm --data <discs> --arena-script-check     # run every level script; lists what's missing
    ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check   # what one level's characters do
    arenavm --data <discs> --arena-save-check       # save and restore every level part way through; fails if any differs
    arenavm --data <discs> --arena-fight-check <map> # fire a real weapon at a level's enemies
    arenavm --data <discs> --arena-visit-check <map> # visit a level's triggers in turn; shows stalls
    ARENAVM_VISIT_LEVELS=5 arenavm --data <discs> --arena-visit-check <map>
                                                    # and follow the next 5 level changes, carrying game variables
    ARENAVM_VISIT_FIGHT=1 arenavm --data <discs> --arena-visit-check <map>
                                                    # and kill the nearest enemy, or shoot the nearest target, once a second
    ARENAVM_AIM=1 ARENAVM_FIRE=1 arenavm --data <discs> --map <map> --frames N
                                                    # real game loop: face the nearest enemy or target in sight, hold fire
    arenavm --data <discs> --arena-path-check "map x y z dx dy walk|crouch|jump [at]" # real player physics
    arenavm --data <alice base> --validate-all      # Alice has not regressed
    arenavm --data <Elite Force BaseEF> --arena-check  # every Elite Force map loads
    arenavm --data <Elite Force BaseEF> --arena-walk-check  # 92 of its 104 maps give the player footing
    arenavm --data <Elite Force BaseEF> --frames 60 --capture list.png
                                                    # a game with no main menu: its list of maps, no level loaded
    ARENAVM_SWEEP_PART=1/4 arenavm --data <data> --arena-sweep <folder>
                                                    # a picture of every map; the part shares them between runs
    ARENAVM_TELEPORT="1 x y z" ARENAVM_USE=2 ARENAVM_TRACE_FEET=1 arenavm --data <discs> --map <map> --frames 1000
                                                    # stand somewhere, press Use at 2 s, print the feet every frame
    ARENAVM_LOOK=tuvok ARENAVM_FOV=12 ARENAVM_CAPTURE_EVERY=400 arenavm --data <discs> --map <map> --frames N --capture out.png
                                                    # keep the view on a named entity, zoomed in; out-<frame>.png every 400 frames
    ARENAVM_CHOICE=2 arenavm --data <discs> --arena-visit-check <map>
                                                    # answer conversation choices with option 2 (default 1),
                                                    # or with 2,1 the first with 2 and the rest with 1;
                                                    # in the real loop it answers them instead of the player
    ARENAVM_TRACE_FACE=<targetname> ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check
                                                    # a character's lip-sync row and face shape weights each frame
    ARENAVM_TRACE_SHAPES=1 ARENAVM_TRACE_FACE=<targetname> ...  # also, for each of its rig's shapes, where it
                                                    # moves the face at full weight (=vertices: every vertex)
    ARENAVM_TRACE_ACTORS=0.1 arenavm --data <discs> --map <map> --frames N
                                                    # every character within 2000 of the player that often (0: every
                                                    # frame): place, clip, state, behaviour; to see who moves
    ARENAVM_TRACE_THINGS=searchlight arenavm --data <discs> --map <map> --frames N
                                                    # where everything whose name starts so is and faces, ten times a second
    ARENAVM_TRACE_STATES=<targetname|all> arenavm --data <discs> --map <map> --frames N
                                                    # each state a character's machine enters, with where it stands
    ARENAVM_MORPH="morph_a-i 1 morph_brows-up 0.5" ARENAVM_LOOK=tuvok ARENAVM_FOV=5 arenavm --data <discs> --map <map> --frames N --capture out.png
                                                    # pin every character's face to these shapes only, to look at them
    ARENAVM_TRACE_VIEW=1 arenavm --data <discs> --map <map> --frames N
                                                    # print the scene camera's position, angles and fov each frame
    ARENAVM_GOD=1 ARENAVM_GIVE=<tiki>,<tiki> ARENAVM_SWITCH=7 ARENAVM_FIRE=1 ARENAVM_TRACE_WEAPON=1 arenavm --data <discs> --map <map> --frames N
                                                    # start with these weapons, hold fire, change to the next at 7 s
                                                    # of play, take no harm; print each clip the hands start
                                                    # and each character's shot (`npc shot <time> <id> <name>`)
                                                    # (ARENAVM_FIRE=2 holds the alternate fire, and
                                                    # ARENAVM_FIRE_AT=<seconds> waits until then)
    ARENAVM_PRESS="1 +aim 3, 5 +holster, 6 pause, 7 +leanleft 2" arenavm --data <discs> --map <map> --frames N --capture out.png
                                                    # press bound commands at so many seconds of the run
                                                    # (not of play, so a pause can be ended), held for the
                                                    # seconds given
    ARENAVM_PRESS="2 Right, 3 Right, 4 PadA, 5 Down, 6 capture, 7 Enter" arenavm --data <discs> --capture out.png
                                                    # menu keys too, in the main menu as well (Up, Down, Left,
                                                    # Right, Enter, Escape, and the controller's PadA and PadB);
                                                    # `capture` there saves a picture as out-menu-<seconds>.png
    ARENAVM_NIGHTVISION=1 arenavm --data <discs> --map <map> --frames N --capture out.png
                                                    # switch night vision on at 1 s of play, as its key would
    ARENAVM_WALK="2 30" arenavm --data <discs> --map <map> --frames N
                                                    # hold forward from 2 s of play, turning 30 degrees a second
    ARENAVM_TRACE_SOUND=1 arenavm --data <discs> --map <map> --frames N
                                                    # print each sound effect played, and each line spoken, with where;
                                                    # each loop as it starts (`loop`) and ends (`loop end`)
    ARENAVM_DRIVE="free; go 1700 1750; go 1960 1100 jump; face 64 -2199 -40; use; climb 3720 -40 440" arenavm --data <discs> --map <map> --frames 200000
                                                    # play the real loop through these steps as a player would:
                                                    # go (walk, crouching or jumping past what holds it up or,
                                                    # with ARENAVM_AIM, shooting an enemy who does,
                                                    # or with `scene` until a scene takes over), face,
                                                    # aim <targetname> (the middle of what a shot hits on it, kept in view until a step turns it),
                                                    # use, hold, crouch, jump, climb, fire [crouch], weapon, wait,
                                                    # until <targetname> x y z [r] (a lift or pod comes there), skip (the scene,
                                                    # once it can be skipped), free (until
                                                    # no scene holds the player), level, tp, report [lines],
                                                    # leap x y [fire] (jump and steer down onto a point),
                                                    # shoot <targetname>… [s] (whichever shows, until all are destroyed),
                                                    # fight <targetname> x y z [r] (fire until a door or such is there),
                                                    # fell <targetname…> [s] (fire until they are dead),
                                                    # loop … again <objective> (repeat until it is done),
                                                    # save <name> (for ARENAVM_LOAD); @file reads them
                                                    # from a file. Prints each step, objective and scan; ends 4 s
                                                    # after the last step, or as soon as the player dies (see src/arena/drive.rs). With
                                                    # ARENAVM_AIM, `fire` pulls the trigger only while something
                                                    # is in its sights, so ammunition isn't wasted; `fire <s> blind`
                                                    # pulls it anyway (at a weak door). `face`, `use` and `hold` keep
                                                    # the view from turning to an enemy. An @file
                                                    # path is read from where the command is given
    ARENAVM_TRACE_HURT=1 arenavm --data <discs> --map <map> --frames N   # each harm to the player, and from whom; each hit on shield armour; `=all`: harm to everyone
    ARENAVM_TRACE_TALK=1 arenavm --data <discs> --map <map> --frames N   # each answer to Use, and each remark characters make on their own
    ARENAVM_TRACE_WALK=1 arenavm --data <discs> --map <map> --frames N   # what holds up a character walking on its own
    ARENAVM_BACKGROUND=1 arenavm …               # macOS: play in a window that is never put on screen, with no Dock icon, and never
                                                    # take the keyboard. For every test run (add --no-audio). `=behind` puts the window
                                                    # behind the others, to be watched, but that shows over a full-screen app
    ARENAVM_SEED=7 arenavm --data <discs> --map <map>   # the same random numbers at every level start and load; otherwise they come from the clock
    ARENAVM_TRACE_PRINT=1 arenavm --data <discs> --map <map> --frames N
                                                    # print what level scripts `print` (their own warnings)
    ARENAVM_LOAD=auto arenavm --data <discs> --frames N
                                                    # start from a saved game (auto, quick, a slot name)
    ARENAVM_CRASH_AT=5 arenavm --data <discs> --map <map> --frames N
                                                    # panic at 5 s of play, to check the crash report: a panic
                                                    # in the real loop writes the panic, a backtrace and the
                                                    # debug dump's text (kept each second) to
                                                    # <home>/<game>/crash-<time>.txt, then ends the program
    arenavm --data <discs> --arena-floor-map "map x0 y0 x1 y1 cell ztop"
                                                    # the floor's height over an area, a character a cell, to plan a drive
    arenavm --data <discs> --arena-route-check "map x0 y0 z0 x1 y1 z1 [cell]"
                                                    # the way a character would walk between two points
                                                    # over the map's path nodes, as drive `go` steps; where
                                                    # the nodes don't join them, the way over the ground
    arenavm --data <discs> --arena-sight-check "map x y z radius [hx hy hz] [cell]"
                                                    # every place a player can stand or crouch with a clear shot
                                                    # at a point (or a box round it), nearest first
    ARENAVM_TRACE_FRAME=1 arenavm --data <discs> --map <map> --view-from "x y z yaw pitch" --frames 200
                                                    # each frame's time (simulation, world, interface), surfaces,
                                                    # triangles, draw calls and the view's BSP cluster
                                                    # (a --view-from picture leaves out a scene's bars and fades;
                                                    # ARENAVM_TRACE_FX=1 lists the effects within 600 units at the end)

A map name may end in `$spot` (`--map m1l2b-borg_sphere$m1l2c-to-m1l2b`, or for the visit check)
to arrive at that named `info_player_start`, as a level change with a spawn spot does. The visit
check also uses the doors and consoles a script hooked a use thread to, counts a script's
`stuffcmd` of `map` or `disconnect` as the level's exit, and waits up to
240 s rather than 45 s while a scene is running; once every trigger is visited it walks into the
level's `trigger_changelevel`. A `--frames` run that disconnects to the menu prints where it ended
and stops.

## Code layout

| Folder | What is in it |
|---|---|
| `src/` (the files directly in it) | What games share: data files, maps, collision, movement, rendering, sound, input |
| `src/games/mod.rs` | The profile of each game: what the engine has to know about it |
| `src/games/alice/` | American McGee's Alice, from Looking Glass: levels, characters, weapons, menus, saves, command line |
| `src/games/ef1/` | Elite Force: its profile, how its data is recognised, its default keys, where its maps begin and what stands in them |
| `src/games/ef2/` | Elite Force II: its profile, default controls, the Borg's adaptive armour and the few file names the data doesn't give |
| `src/arena/` | The game loop for every game but Alice. It runs what the data says: Ritual's level scripts, AI, weapons and menus, which today means Elite Force II |
| `src/platform/`, `macos/` | macOS and Windows differences |
| `scripts/drives/ef2/` | Recorded test routes for Elite Force II |
| `tools/alice/` | Alice's inspection tools, checks and level launchers. What is left in `tools/` builds and packages |
| `docs/games/<game>/` | Each game's documents |
| `docs/looking-glass/` | Documents of the Looking Glass project itself |

Some shared files still contain Alice cases, because Looking Glass was written for one game: mainly `render.rs`,
`render/camera_portal.rs`, `particles.rs`, `audio.rs` and `sky.rs`. Every such place shows up in a search for
`games::alice` outside its folder. The checks in `src/games/alice/checks/` are attached to the shared module they
test (`#[path]`), because they need its private parts.

## Where the differences between games live

| What differs | Where |
|---|---|
| Which game the data is | `src/games/mod.rs`, from the map format; for `IBSP` also `is_data` in `src/games/ef1/mod.rs` |
| Map formats (`FAKK` v42, `EF2!` v20, `IBSP` v46) | The `Layout` table in `src/bsp.rs` |
| Skeleton and animation versions 2 to 4 | `src/skeletal.rs` |
| MD3 and MDR models, their skins and tags | `src/parts.rs`; drawn by `src/render/parts.rs` in the light `src/light_grid.rs` reads |
| Texture formats | `src/texture.rs`, `src/dds.rs` |
| Material dialect (`if`/`endif`, late lightmap stage) | `src/materials.rs`, `load_layers` in `src/render/surfaces.rs` |
| Game loop | Alice keeps Looking Glass's; everything else is `src/arena/` |
| Level scripts | `src/arena/script/` (language, VM, and the world they act on) |

`IBSP` v46 is implemented from the published format. All 104 maps of the first Elite Force (GOG, in
`games/EliteForce/gog`) load and draw since 2026-12-23, sky boxes included; see
[its notes](docs/games/ef/README.md).

## Phase results

| Phase | App | Result |
|---|---|---|
| 0 Fork | `ArenaVM-alice-0.1.0` | Done. Alice validates 36 maps; bundle tool works. |
| 1 Disc and world | `ArenaVM-ef2-0.2.0` | Done. All 85 maps load and draw from raw disc contents. |
| 2 Models | `ArenaVM-ef2-0.3.0` | Done. Props and characters are placed and animate. |
| 3 Extractor | `ArenaVM-ef2-0.4.0` | Done for X1 and X2. Checked in Blender 5.2. Not yet checked in Godot, which isn't installed here. |
| 4 Walk | `ArenaVM-ef2-0.5.0` | Done, with the gaps below. A player stands and walks on 83 of 85 maps; terrain draws and collides; doors the scripts don't own open on approach; music and ambient sound load. |
| 4 fix | `ArenaVM-ef2-0.5.1` | Flicker on chairs and tables fixed: models the map compiler already baked in were being drawn a second time. Baked vertex lighting now gets the same overbright as lightmaps. |
| 4 fix | `ArenaVM-ef2-0.5.2` | Named characters use their own head meshes (`replacesurface`), which fixes distorted faces. |
| 5 Scripts | `ArenaVM-ef2-0.6.0` | Done for the world. All 245 scripts compile (4 functions in one fail and do nothing), and 84 of 85 levels run theirs. Scripts show and hide things, move them, fire triggers, stage camera scenes with letterbox and fades, play dialogue and change level. Actors don't act yet. |
| 6 Actors | `ArenaVM-ef2-0.7.0` | First pass done. Characters run on live skeletons: clips with their events, crossfades, walking at the speed each clip travels, facial morphs, lip-sync, blinking and head turns. `.cin` cinematics play with their cast, cameras, cuts and fades. The game's `.st` state machines run: 1,054 characters across the levels have one, and enemies patrol, notice, approach and fire. Spoken lines show as subtitles. |
| 7 Game | `ArenaVM-ef2-0.8.0` | First pass done. The game opens on its own main menu. Player weapons with viewmodels, clips, ammunition pools, hits and projectiles; pickups; armor; death and retry; HUD and menus drawn from the game's `.urc` files; objectives; saves and quick saves that restore running scripts; inventory carried between levels. |
| 7 update | `ArenaVM-ef2-0.8.1` | Xbox controller for play and menus, using the controller code from Looking Glass. |
| 7 update | `ArenaVM-ef2-0.8.2` | Hand-test fixes. Inline models (doors, triggers, movers) now sit where the map puts them; they were all near the map's centre, so doors were out of place and most triggers unreachable. Transparent surfaces now draw (badges, rank pips, glass, glows), which had been silently dropped since Phase 1. Dialog text shows. Crouch, ladders and script fades added. |
| 7 update | `ArenaVM-ef2-0.8.3` | Hand-test fixes. A command to a name reaches every entity with that name, so scripts stage whole groups. Props are solid. Triggers test the whole body. Speech said twice for face and sound plays once, and scripts can stop it. |
| 7 update | `ArenaVM-ef2-0.8.4` | Ladders hold the player when the keys are released; jump lets go. Falling damage (Quake 3's rule, assumed). Health and armour terminals (TIKI `Dispenser`). Use triggers answer from arm's length. Game text is read as Windows-1252, so apostrophes show. Rebindable keys and controller buttons on the game's own controls screen. Menu sounds play, on the main menu too. |
| 7 update | `ArenaVM-ef2-0.8.5` | Hand-test fixes. Menus: screens found by their own name (Game Options, Exit), the chosen tab lit, text wrapped, checkboxes and sliders that change the game's settings, an Invert Look option, credits pages that run, and a black New Game screen. Lifts carry the player. Pain and landing sounds from the player's model. Use answers only what the player faces. Player height raised to 92 (eye 88, crouched 54), assumed. Leaving to the menu stops the level's music. Developer overlay (Caps Lock) and a debug dump (F8). Per-game docs under `docs/games/`. |
| 7 update | `ArenaVM-ef2-0.8.6` | Lifts carry the player by their real shape, not their box: the training lift is a cage taller than its floor, so the player was left behind part way up. |
| 8 to 9 | | Not started. |

## Known gaps

- **A whole mission has not been played through.** Everything is implemented, but only checked
  piece by piece and with captures; expect scripts that wait for something not implemented.
- **Levels come back as they were left (assumed).** A level a script changes away from is kept
  in memory; changing back to it restores it as it was (characters, threads, doors, objectives),
  puts the player at the arrival spot and runs that spot's thread, with what the player carries
  now. EF2's Enterprise decks need this: each sets its visit up from scratch in `main` (the
  arrival scene, the step counter reset) and handles a return only in its arrival thread, and
  scripts call `dontSaveOrientation` before leaving. When kept levels are dropped is
  ArenaVM's rule: at a change of level after `noIntermission`, which EF2's scripts call at every
  change from the Enterprise to a mission and at none within a visit. Saves
  keep the kept levels; any other change of map (the menu, a developer key) drops them.
- Vertex-animated props stop people as a box around their resting mesh, so awkward shapes block more
  than they appear to; shots and sight meet only the mesh. Skeletal props aren't solid. A prop whose definition makes it `ghost` or
  `notsolid` on spawning (effect emitters) isn't solid, nor is a `script_model` or `script_object` with
  spawn flag 1. Surfaces the definition hides (`+nodraw`) don't count. Its `setsize` isn't used,
  though the original uses it for people where there is one.
- Lip-sync: a `.lip` row's mouth shape is held at full weight until the next one, each shape
  easing in at 14 a second (assumed). Shape offsets are in the frame of the bone each vertex is
  weighted to, as the mesh's own offsets are. An expression a line names (`exp_Laugh`) lasts until
  the next whole expression, `MORPH_Base`/`exp_Base`, or the end of the line; one that only moves
  lids or brows goes on top. `exp_o_85` and other names no model defines do nothing.
- A scene camera's field of view is horizontal across a 4:3 screen, as the games were made; a wider
  window keeps the 4:3 height and shows more at the sides. The letterbox bars (0.14 of the height
  each, assumed) then cover what they did on a 4:3 screen.
- Script fades (`fadein`, `fadeout`, `fade`, `alpha`) blend what an entity draws by its opacity;
  below 0.05 it is gone and stops being solid.
- `displayeffect <what> <kind>` (`TransportIn`, `TransportOut`, `FadeIn`, `FadeOut`) does what the
  gameplay database's object of the two names together says. A fade takes `FadeTime`. A transporter's
  beam gathers over `EffectTime`, drawn as the body again in `ShaderName`, with the sparkle and sound
  of `EffectName`; then the body is there, or gone, and the beam clears over `TransportTime`. The
  transporting clips are plain idles. `Immobilize` and `HideFeatures` aren't done.
- The dead go as the original has them go (`remains.rs`). A killing shot of a `vaporize` kind, or a
  `sniper` one, dissolves the body at once with `FadeOutPhaser`, `FadeOutDisruptor`, `FadeOutPhoton` or
  `FadeOutSniper` (gamex86.dll `0x102f0522`), unless it has the `cannotdisintegrate` flag. Any other
  body lies 5 seconds after its death clip, then goes as its definition says (`0x100dceac`):
  `deathfade`, `deathsink`, or its `deatheffect`, 5 seconds of it. One told none of these stays.
  Assumed: that the 5 seconds count from the clip's end, and how `deathsink` looks.
- `warpto` a path node turns a character the node's way too. A character given another `model` takes
  its new body and leaves nothing of the old one. `removeattachedmodel "tag_rhand"` takes the weapon
  from its hand as well as models attached there.
- A call volume (`trigger_volume_callvolume`, a lift's floor) goes off only when the player and
  everyone its `requiredentity` names (the map key, plus each name a script adds) stand in it.
  While the player stands in one, characters it names go to the helper nodes that target it, by
  their `priority` (`PLAYER_IN_CALL_VOLUME`, `GotoLiftPosition`).
- A character close in front of the player (within 96 units, 60 degrees each side of where the
  player faces, both assumed) is `IN_THE_WAY`; `MoveFromConeOfFire` steps it 96 units aside, or
  on ahead in a corridor.
- Something bound to a mover (`bind`) follows it and turns as it turns; moved or turned by a
  script of its own while bound (doors on a lift's cab, m4l1a's cart tipping as it runs), the
  move is made from where it was on the mover, which goes on carrying it, and it stays bound
  where the move ends. Before November 2026 it stood still in the world for the move and was
  left behind. A script origin starts at its map angles.
- Characters standing on something solid that a script moves (a lift, a train) are carried with
  it, by the same test of its real shape as the player; a `moveto` given again while a move is
  under way goes from where that move ends, so a lift told twice stops where it should.
- The eye is 85 over the feet, 43 crouched (gamex86.dll's `sv_defaultviewheight` default, `0x10539a14`).
  The player's body is 96 tall and 49 crouched, as in the original (gamex86.dll `0x10189600`, and the same in
  cgamex86.dll); it is round, 22 to every side, with rounded ends: the movement's traces ask
  for Quake 3's capsule (`0x10186000` on), and EF2.exe (`0x4bb868`) makes one. A square body that wide doesn't
  fit the slanting doors of the Enterprise's bridge. It is stopped at a curve's edge only where it
  reaches it, as seen from above, though the planes a box needs there stand further out; at a brush's corner those
  planes still hold (m7l2b's broken floor drops a player past its ledges only so). In the original it is also 32 tall
  when dead; ArenaVM doesn't change it. Characters move as boxes, as there: their moves' traces ask for no capsule (`MovementSubsystem::SimpleMove`, `0x10115bf3`, `Actor::TryMove` and the rest). Speeds and jump come from `game.cfg`. Ladder
  climbing speed is a guess.
- The use key presses the use trigger faced. In the original, the player looks along the view for 64 units
  from the eye, goes back half the body's width, and presses what lies within 31 units of there (gamex86.dll,
  `Player::DoUse`, about `0x10287f80`). ArenaVM does that too, and also lets what is within 64 units of the
  player answer whichever way they face, which the original doesn't.
- The use key opens a door only if it has neither spawnflag 64 nor 128; it closes such a door again when
  it stands open and the player faces it. A 128 door is opened by something else (a panel, a script), and
  when faced and used while shut it only sounds locked (gamex86.dll `0x101c19a4`).
- Doors and script objects are solid in their curved parts (patches) as well as their brushes, as the
  world is: m7l1b's sewer gate is bars between two rails. A curve, there or in the world, stops only what
  comes at its front, the side its normals are on, as in Quake 3: m8l2b's end lift stands in a ring of clip
  that lets riders in and holds them.
- Doors: spawnflag 64 opens a door as someone comes near (a door whose model has an origin
  brush is found where its brushes are; such doors never opened before November 2026); a door with spawnflag 32 stays open
  until a script closes it or it is fired again (gamex86.dll `0x101c0a83`, `0x101c2316`; m8l1b's stairs go
  down and up that way; 64 is inferred from how the maps use it); others close after their `wait` (3 s
  without one), which starts over when they are opened again meanwhile (`0x101c11b8`).
  `ARENAVM_TRACE_FIRES=1` prints each trigger and door as it goes off, and what set it off.
- Projectiles that take damage (`takedamage` and `health` in their definition) can be shot down by the
  player's instant shots, unless marked `proj_NotShootable`: they go off where they are, as the shooter's
  doing (gamex86.dll `0x1035aef8`). Characters' shots and projectiles don't hit projectiles.
- How long a shot is charged (up to `maxchargetime`) sets its speed between `minspeed` and `speed`
  (`chargespeed`), or picks one of `chargedModels` projectiles (gamex86.dll `0x10347384`, `0x10352f6e`,
  `0x103408e4`). A projectile starts with its `addvelocity` and the player's own speed forwards as well (the
  original adds any shooter's), and goes off after its `life`, 5 s if it gives none. One with `bouncetouch`
  bounces off what can't be hurt, keeping half of what went into the surface and `bouncefactor` of
  the whole; slower than 10 units a second on level ground it lies still, goes off as its `onground` clip
  says, and goes off on whoever touches it (`0x10210a0d`, `0x10355e0c`). `triggerProjectile` fire sets off the
  player's `triggerdetonate` projectiles. `stickontouch` and `controlProjectile` aren't done.
- A brush entity's `notsolid` and `hide` keys in the map start it that way, as the commands would.
- `$player.useentity($thing)` puts the player in a stationary vehicle (a model whose definition
  has `classname StationaryVehicle`, such as m6-exterior's turret): the player looks out from its
  origin and doesn't walk, the view turns no further than its `restrictrotation` and
  `restrictpitch` allow, and the player works its `setweapon` weapon. `lock` on it keeps the
  player in; unlocked, Use gets out and the weapon held before comes back. Its model turns with
  the view (yaw and pitch, the whole model: a turret with a separate base would turn its base
  too), and with `disableinventory` the weapon keys do nothing while in it. Kept in saves. The
  turning and the weapon lock are unit-tested only, not yet seen in the real loop.
- `rotateXup`/`down`, `rotateYup`/`down` and `rotateZup`/`down` change the entity's own pitch,
  yaw and roll, as its `angles` would: pitch and roll turn it about its own axes, so a shuttle's
  ramp pitched down lowers its far end whichever way the shuttle faces (they turned it about the
  world's axes before November 2026, which rolled deck 7b's ramp sideways). `getAngles` reads
  them back from 0 to 360, as m4l1a's falling brace expects. A brush a script turned this way
  blocks as it is turned (only bound brushes did before).
- A character left in the air with its AI on (a flying creature landing where its flight ended,
  m4l1a's swarm) falls to the floor below at 600 units a second (assumed); one with no floor
  below, bound, walking or moved by a script stays where it is.
- A door's leaves (func_doors that share a name, or whose closed shapes touch) open together
  when one is fired, unless it has spawnflag 4 (inferred: Quake's "don't link", which the maps
  set on touching doors that must move apart).
- A character the player walks into steps off the player's line at the player's speed (straight
  on only when that is blocked), if it is `pushable` (the default) and not an enemy, until the
  two bodies' boxes no longer meet across that line (inferred; how far and how fast is assumed).
- A level's `$world.physicsvar("gravity", n)` sets the player's gravity (the Dallas's low gravity
  in m3l1a, 0 and below in m6-exterior); it is kept in saves. Characters and falling
  things keep their usual fall (projectiles use the level's), and the other physics variables are ignored.
- **Puzzles.** A puzzle (`puzzle_object`) is solved by holding its item to it for
  its `puzzleobject_timetouse`: holding Use within 128 units, or aiming the tricorder and holding
  its fire. While Use is held on it, the item it names (`puzzleobject_itemtouse`, matched by the
  weapon's name or `typeName`, so either tricorder or the datapad) comes out and scans, with its
  scan clips and sounds (inferred, not traced in the data). Its keys come from the map or the script alike; it can't be used until it is told its
  item. The tricorder minigames (`tri_keypad`, `tri_route`, `tri_mod`) are puzzles with no
  such time: Use puts up the game's own screen, played with the mouse while the level goes on. With
  "Play the tricorder's puzzles" off in Game Options (`ARENAVM_PUZZLES=0`; a drive's default) the hold
  solves them. A script's own `puzzleobject_solved`, `_failed` or `_canceled` runs that thread.
- Characters answer Use (`talk.rs`, December 2026). Scripts and models give them lines (`alias`)
  in sets (`dialog`); using one picks the first set whose conditions hold (`depends`,
  `dependsnot`, `dependsint`, `random`) and says its next line, or any of them (`randompick`).
  Lines marked `stop` are said once. The player's own greeting comes first when one is
  registered. The character turns to the player, or only its head, or neither
  (`settalkwatchmode`), and turns back once the player is 100 units off. State machines ask for
  remarks by context (`incontext "incombat"`), at most one in 15 s from each character, as often
  as its `talkiness` says; those are heard from where it stands. What has been said is kept in saves.
- Branching dialogue (`branchdialog`) shows the game's `branchdialog` screen with the question and
  options from `dialog/*.blg`; the chosen option's thread runs. A question still waiting for its answer is kept in saves and
  asked again on load.
- The hands play their weapon's clips: `raise` (ready at its `ready` event), `idle`, the firing
  clips, `reload_normal`, `putaway` before the next weapon comes up, `charge`/`charge_idle` while a
  charged mode is held, and clips that hand on with `anim`. A `loopfire` mode keeps its clip going
  while the trigger is held and pays for each shot its clip lets go; out of ammunition, the phaser
  drops to its `fire_noammo` beam and other weapons reload. `exit` events go off when a clip is
  left, `last` ones when it ends.
- Weapon effects come from the definitions: a clip's `tagspawn`, `originspawn`,
  `tagtraceimpactspawn` and `tagbeamspawn` blocks, and the `tagbeamemitter`, `tagemitter` and
  `originemitter` set up in `init { client { } }` and switched by `emitteron`/`emitteroff`. They
  give the player's beams, muzzle flashes and impacts, characters' muzzle flashes and impacts
  (from the start of their weapon's firing clip), what a projectile trails in flight, its
  explosion's debris and its `impactmarkshader` mark. Sprites are drawn in their `fx` shader at
  their image's size times `scale` (assumed); `scalerate` grows the first size by that fraction
  a second, `dofade t` fades out from t seconds to the end of the life, and marks last 10 s
  (all assumed). A temporary model that is a model definition (`models/fx/*.tik`) is drawn as a
  sprite in its first surface's shader; with `align` ("to the direction they are traveling",
  cgamex86.dll's own help), one whose mesh is long and thin (sparks, drops of blood) is a streak of
  the mesh's size along its path. `originbeamspawn` throws out `count` beams along its `angles`. Not done: dynamic lights (`tagdlight`), swipes, beam
  segments and jitter, `uselasttrace` reusing the exact trace, and the models of projectiles that
  have one (grenades, torpedoes); a projectile whose definition shows nothing in flight is a ball.
- Tricorder view modes: its alternate fire (`changemode`) steps through the modes it `hasmodes`
  that scripts made available (`$world.addAvailableViewMode`), then back to none. A mode tints the
  view with the longest `hud/<name>` shader that starts the mode's name (`hud/structural` for
  `structuralintegrity`; `torpedostrike` and `forcevisible` have none), and entities given a
  `viewmode` show only in it. A mode lasts while the tricorder is out; modes are kept in saves.
- Night vision: the `nightvision` command (N by default) switches the `nightvision` view mode on
  and off, with or without the tricorder and without a script making it available (training 3
  asks for the key before any script gives the mode; nothing in the data gates it). What a mode
  does comes from `global/viewmodes.txt`: `useFullBright` draws the world unlit at full
  brightness (night vision is the only mode with it), `sendWhenNotInMode` shows what is marked
  for the mode outside it too. The mode's `hud/` shader (`hud/nightvision`: green static and a
  round border) covers the screen, as all view modes' shaders now do. Turning it on drops a
  tricorder mode, and changing tricorder mode turns it off. It is kept in saves.
  Its fire scans (a weapon with `hasscanner`): what it is aimed at within 640 units (assumed) is
  scanned, an unsolved puzzle first, and a thing with a gameplay `archetype` (from the map or the
  script) shows its `Description1` to `3` from the string tables. A thing's box is its `setsize`,
  its brush model, or 32 units round a placed model (16 round a puzzle with neither; both
  assumed). Not done: radar and the screen skins (`surface all +skin1`).
- `trigger_EntryAndExit` starts its `entrythread` as the player comes in and its `exitthread` as
  they leave, and does nothing in between.
- A trigger's `spawnflags` turn over whom its class usually answers to: 4 the player, 8
  characters, 32 script objects that were told `touchtriggers` (read from gamex86.dll
  `0x1031422c`). Most classes start with the player alone, so 12 means characters only;
  `trigger_hurt` and the push triggers start with both, so 4 on one spares the player. 1 on a
  `trigger_once` or `trigger_multiple` leaves nothing to touch: scripts and damage set it off.
  16 (projectiles) isn't read, and `touchtriggers 0` doesn't stop a character. A character touches
  triggers only as it moves (gamex86.dll `0x1011ab3c`): one standing in a trigger as a script enables it
  doesn't set it off.
- `trigger_hurt` harms one body in it every `wait` seconds (0.2 without one) by its `damage` (10
  without one; `dmg` means nothing) of its `damagetype` (`crush` without one). The player comes
  first when several stand in it, and armour and the skill level soften it (all assumed).
- A trigger with no health that is
  marked `destructible` or `triggerondamage` (by the map or a script) goes off at the first hit.
  A character sets one off with its whole body (15 units round its origin, as the player).
- Gravity paths (`info_grav_pathnode`) draw the player along or towards them: the torn hull of
  m6-deck8, m7l1b's great fans, m4l1a's decompressing hallway. Scripts turn them on and off and set
  their reach and strength. Someone running can get away from one; someone standing can't.
- Terrain tiles (surface kind 5) draw and collide by the triangles the map lists for them; those it leaves out are holes.
- Push triggers (`trigger_push`, `trigger_pushany`) push whoever their
  spawnflags let them (above). One
  with a `target` and no `speed` throws them in an arc that tops out at the target, as Quake 3's
  jump pads do; with a `speed`, or a target no higher, straight at it. One without a target
  blows them the way its `angles` face at its `speed`, added to how the player walks. Without a
  `speed` it is 1000 (assumed). Thrown characters, and those blown off the ground, fly on under gravity
  until they land (m4l1a's cubby lurkers, m5l2c's second basher): the trigger sets their velocity
  (gamex86.dll `0x10318a39`). A character lower than a person (`setsize` in its
  definition) falls, flies and walks with its own height: m7l1a's first lurker starts under a duct's
  roof with 57 units of room. `suicide` kills the character it is aimed at;
  `hurt <amount>` and `kill` hurt or kill whatever they are aimed at, the player included
  (m4l1a's air supply).
- Breakable brushes (`func_explodeobject`, `func_explodingwall`) break when fired, or when shot
  past their `health`: they go, and their `doexplosion` effect plays at their middle. Their
  debris models and `dmg` aren't done.
- Named groups of lights (`lights.rs`, `bsp::LightGroups`): the map keeps each group's light on lightmap
  pages of its own, and `light_lightstyle group style [stop]`, `light_intensity group level` and
  `light_fade group level seconds` say how much of it is added. A style moves a letter every 0.05 s, `a`
  dark and `z` full (gamex86.dll `0x10360bc8`). Groups start at full (`0x1035d162`).
  Surfaces lit by vertex (terrain, baked models) have each group's light as vertex colours (lumps 22, 23, 26).
  Light adds up, and a sum too bright is scaled down with its hue kept: the maps' own vertex colours are
  the total of the parts (`bsp::add_light`). That the game does the same as it runs is assumed.
- A temporary model with a definition (`model x.tik` in an effect) is drawn as its mesh (`fx::Piece`), turned by
  `angles` and `avelocity`, its own emitters run as it flies, and it leaves up to `bouncedecal` marks where it
  bounces. A long thin one told to
  `align` (a spark, a drop of blood) is drawn as a streak along its way instead, always turned to the view.
- Moving lights (`fx::lights`, drawn by `lighting.rs`): an emitter's `dlight r g b radius`, a muzzle flash's
  `tagdlight tag r g b radius seconds`, and a light a script turns on (`lightOn`, `lightRadius`, `lightRed`...;
  only secret1 does). The eight that matter most to the view are drawn, and none whose centre is out of
  its sight. How the light falls off with distance is Looking Glass's, not read from Elite Force II.
- Earthquakes shake the player's view and hands, not their aim (`quake.rs`, from gamex86.dll `0x101c98d8`,
  `0x101c99e8` and `0x1029537c`): `func_earthquake` when fired, and `earthquake magnitude duration
  [distance]` from scripts and definitions (explosions, large creatures' steps). They grow over the first
  third of their time, die away over the last and weaken over their distance, and all of them add up;
  the same one again in the same spot waits for the last to end (assumed). Scene cameras shake only
  after `$world.canShakeCamera( 1 )`, as far as the player would (assumed). `ARENAVM_TRACE_QUAKE` prints each. The
  earthquake sound isn't done.
- The player's shots kick their view, not their aim (`viewshake`, `advancedViewShake`,
  `maxViewShakeChange`; gamex86.dll `0x10349fa8`, `0x1034a378`): a random turn between the weapon's two
  limits, added to what is left of the last and held to 10° unless it says; a quarter goes every
  0.05 s. That a rifle's kick is upward is assumed.
- Blasts hurt everyone and everything breakable near them, less with distance, down to nothing at the
  explosion's `radius` (its damage and 60 more if it gives none); walls keep them out and whoever set
  them off takes half (gamex86.dll `0x10355000`). An explosion a script puts in a level hurts no one,
  whatever its `radiusdamage`: only weapons' do (`0x1035493c`).
- Things follow a path (`followpath ( path , options )`) at its nodes' speeds, on the game's B-spline (`sample` in
  `world.rs`; n nodes take n + 1 steps for a camera, n for a thing), turned as the nodes are; facing
  the way they go with `normalangles`, not turning with `ignoreangles`, round and round with `loop`.
  A node's `thread` starts as they reach it. Characters walk theirs. Being on a path isn't kept in saves.
- Player clips (`common/clip`) stop the player only and monster clips (`common/monsterclip`)
  stop characters only; `moveclip` and `clipall` stop both. Before November 2026 characters were
  stopped by player clips and walked through monster clips. Alice keeps her own rules.
- Shots, beams, scans and characters' sight pass through player and monster clips that aren't also
  solid, as Quake 3's shot mask does (an inline model's clip brushes, such as a forcefield's, still
  stop them).
- Aim and zoom: holding `+aim` narrows the view to the weapon's `setzoomfov` (horizontal across
  4:3); a weapon without one doesn't zoom. The hands' `setzoomstage a b` event (the sniper rifle's
  alternate fire) steps the zoom through those fields of view and back to none, kept within
  `setstartzoom`/`setendzoom`; `endzoom` (its put-away clip) and changing weapon end it. A zoom
  takes the weapon's `setzoomtime` (0.2 s without one, assumed), shows the game's `zoomhud` scope
  and hides the hands. How the original steps the stages isn't in the data (assumed). Look speed
  isn't slowed while zoomed.
- Lean (`+leanleft`, `+leanright`): the eye moves 24 units to the side, as far as walls allow, and
  the view rolls 12 degrees, over 0.2 s (all assumed: the data names the commands and gives no
  figures). Shots leave from the leaned eye. The player's own state machine
  (`global/munro_torso.st`), which stops the phaser's and tricorder's held fire while leaning,
  isn't run.
- Holster (`+holster`, a script's `$player.holster`): the hands play `putaway` and go; the
  command again, or choosing a weapon, brings them back with `raise`. Nothing fires while
  holstered. Not kept in saves.
- Pause (`pause`): stops the game, with the HUD's `pausehud` sign, until pressed again; not taken
  while a menu is open. A HUD screen marked `fullscreen` (the zoom scope) is drawn over the world,
  not instead of it, and HUD images in a filter blend darken by their brightness.
- A weapon's `regenammo <amount> <seconds>` (the phaser: 3 every 0.05 s) refills its first
  mode's ammunition while it isn't fired; it was ignored before November 2026, so the phaser
  never came back. `regentime` in `gameplay.gdb` isn't read.
- A character standing inside the player's body (one a script walks to where the player is)
  doesn't hold the player: the player can walk away from it, not further into it.
- Weapon details not done: spread patterns on
  multi-shot weapons, knockback, the rare idle clips (`changeidle`). Pool sizes are one provisional figure,
  and the small ammo-type figures on the weapon panel aren't filled in.
- Falling damage uses Quake 3's thresholds (10 above 775 units a second, 5 above 633); Elite Force
  II's own numbers are in the executable, not the data. A terminal's `dispenser_instant` is taken to
  mean one press runs it until the player is full.
- Menus: video and audio pages show but their settings do nothing; the controls page works, with
  movement and look sticks fixed to the left and right stick; models in menus are
  drawn unlit. The save and load screens list saves in their own simple way. Multimatch
  is not supported.
- Moving menu widgets: `mwc_moveto` moves start from the widget's rectangle, or from where a
  `globalwidgetcommand <name> mwc_setposition x y` put it (the prologue's scrolling pages). While a
  screen a level script opened is up, spoken lines aren't captioned over it (assumed: the game's
  menus have no subtitle option, and such screens show their own words).
- A scene whose script names a `skipthread` is skipped with Esc (or the drive's `skip`): that
  thread runs and is cleared. Which key the original uses isn't in the data (Esc assumed).
- Saves can't be made during a scene. A character's AI restarts from the start of its state machine
  on load. Moving platforms and script-driven motion in progress finish at once when loaded,
  and a player saved standing on one is carried to where it ends.
- **AI is a first pass.** Behaviours with no stand-in yet just hold position: strafing, cover,
  dodging, leaps, teleports. Conditions about things that don't exist yet are false: bone
  damage, damage type, incoming fire, being in the way. So pain reactions are mostly missing,
  characters don't take cover, and bosses that depend on those won't behave. Characters' bullets
  are instant shots from about chest height, shown by their weapon's own effects (a line if it has
  none).
- Characters fire as the data says: `torsoAimAndFireWeapon` runs a volley from the gameplay
  database's `Hold<weapon archetype>` (`HoldMercPistol`): the pre-fire clip, the aim clip for
  `AimTimeMin`..`Max` (until the clip ends if neither is set) and until there is a clear shot, the fire clip until `ShotCount` shots or for `FireTimeMin`..`Max`, then the
  post-fire clip. A weapon can't fire again until its own `shoot` clip has run, so a character clip
  that asks on every frame (`every fire`) fires at the weapon's rate. A bullet may stray up to
  `spreadx`/`spready` units across and up by the end of the weapon's `bulletrange`, evenly (the
  hold's spread replaces the weapon's own `bulletspread`; gamex86.dll `0x103543c8`, `0x1034e658`),
  and a projectile flies straight. The player's bullets stray the same way by their `bulletspread`,
  `bulletcount` of them a shot (the field assault rifle's nine). A character's spread narrows from
  `InitialSpreadX` by `SpreadMultiplier` a shot for snipers; a bullet hits if its line meets a box
  32 wide and 92 tall about the target (assumed). Its four on/off arguments are read as in
  gamex86.dll (`0x10054d14`): fire without a clear shot, aim only (backing-away mercenaries),
  repeat, and fail when there is no clear shot once aiming is over (teammates). Without the last,
  a hidden enemy is aimed at until it shows. Skill doesn't change enemies: the data's only skill
  table is `SkillLevel-PlayerDamage`. `ARENAVM_TRACE_WEAPON` prints each character's shot.
- A character's state machine's `groupattack` gives its enemy to everyone in its group
  (`setgroupid`) who has none, and they keep it while it lives, out of sight or not. A character
  with a node id (`setnodeid`, from the map or a script) uses only helper nodes with that `nodeid`
  or none, and one without an id only those with none. Of the combat or cover nodes in range it takes
  the free one with the shortest walk, 96 units or more from the player, and never the one it holds;
  a cover node must be hidden from its enemy (gamex86.dll `0x100f8fac`, `0x100f8ae8`).
- Characters hear shots, cries of pain, deaths and projectile hits up to 1,500 units off, unless a
  closed door between two of the map's areas keeps the noise out (gamex86.dll `0x10218118`). A
  noise by an enemy they can see or reach makes it their enemy; `NOISE_HEARD` and the `Investigate`, `UseAlarm`
  and `Hibernate` behaviours work from it and from helper nodes of those types, whose exit threads
  run (mission 10's guards raise the alarm). `ARENAVM_TRACE_NOISE` prints what is heard.
- Scripts' `attack` sets characters on each other, on the player or on a thing (a turret's trigger),
  and is kept in saves; `setvar` sets what `CHECK_VAR` reads, words as well as numbers.
- Gameplay databases (`global/*.gdb`) are read. A character's `archetype` there gives its health
  and vision distance, over its definition's own figures (Elite Force II's Stalker: 1800 against
  its definition's 40); map keys and scripts still override. The skill level chosen on the New
  Game screen (the setting `skill`) scales the harm the player takes by `SkillLevel-PlayerDamage`
  (Easy 0.5 to Very Hard 6); falls are not scaled (assumed). Scripts read it with
  `getcvarfloat("skill")`; it is Normal in the checks. Not used yet: how much
  enemies prefer the player, pain chances, and the weapon objects,
  whose figures differ a little from the weapon definitions that ArenaVM uses (the burst rifle's
  bullet does 13 in its definition, 15 in the database; which the original uses isn't known).
- Character aiming turns the whole body and head; arms don't aim up or down.
- Effects on clips run for every model on a skeleton, characters and props as well as weapons:
  a clip's spawn and beam blocks, and the emitters its `emitteron` events start (projectiles run
  theirs in flight). Definitions that draw nothing and only give off effects (`fx/*.tik`, whose
  clips are `.tan` files read for their length and tags) run too, whether a map places them (steam,
  sparks, fires, energy beams) or a script or spawner makes them, and go after one play if they are
  an `explosion` or `+sendonce`. Scripts' `hide` and `show` turn them off and on and `anim`
  changes their clip; the definition's own `hide` only means it has no picture of its own
  (assumed). Lasting ones give nothing off while the map's visibility says the view can't see them. Their
  `earthquake`, `explosionattack`, `doradiusdamage` and `traceattack` (m5l2b's armed tripwires) work, and `lensflare`
  draws the kind of that name in `global/lensflare1.txt` (`flare.rs`). Render effects aren't run, and vertex-animated props that are drawn run
  no clip events.
- Skies: a level's sky is the room its script names with `rendereffects +skyorigin` (or a
  `script_skyorigin`), drawn behind `portalsky` surfaces with the models and characters standing in
  it; the script can switch it. `$world.farplane` and `farplane_color` give distance fog and the
  colour beyond it. Elite Force II uses no `skyParms` far boxes (its one such shader names none).
  The sky room isn't fogged.
- Secrets: golden starships (`classname SecretItem`) are picked up and counted once each, by
  level and place, into the setting `g_secretCount` the Secrets screen reads; the list of those
  taken is kept beside it in `settings.cfg` (`arenavm_secretstaken`), so the count spans every
  game, and the ships taken this game travel between levels and into saves. Whether the original
  counts per game or for ever is not in the data (assumed for ever). To open the secret maps for
  testing, put `g_secretcount<TAB>70` in `<home>/ef2/settings.cfg`. Menus test settings with
  `cvarvisibility` and `cvarcheckdisable` (greyed in `disabledfgcolor`); a label linked to a
  setting shows its value. `trigger_secret` areas are counted per level for the objectives screen.
- A camera a script cues without `cinematic`, `freezeplayer` or a letterbox leaves the player in
  control (a level played from fixed cameras): the player is drawn in the model the script gave
  (`run` or `idle`), fights and has the HUD, and moves relative to their own facing. A camera's
  `watch` keeps it turned to the middle of what it watches. `getTargetName` answers `$name`, as
  the scripts compare it; `getRawTargetname` the bare name.
- Viewscreens show what their camera sees, but without sky, sprites or fog.
- A script's `loopsound` keeps its sound going at the entity until `stoploopsound` or `stopsound`
  (kept in saves); its volume and range arguments aren't used, and loops play at one level
  (assumed). `stopsound` can't cut short a one-shot sound already playing. A clip's `loopsound`
  event keeps its sound going at the entity until the clip is left or ends (not saved; the clip
  starts it again); a clip that hands on to itself (`last anim fire_idle`) goes round without
  being left, so its `exit` waits until it really is (the tricorder's scan hum, then its stop).
  A loopsound in a projectile's or explosion's clip plays once. Speech isn't positioned in the room. Clip sounds play once on `entry` and on `first` each time a looping clip
  comes round; an event numbered past a clip's last frame goes off as the clip ends (the
  tricorder's `raise` has ten frames and opens with a sound on frame 13; inferred); an alias with no entry of its own picks among its numbered ones (`snd_wrist` among
  `snd_wrist1`..`3`). A projectile's explosion plays the sound its explosion definition names.
- A model with no skeleton that a script or spawner creates at run time (an item from `spawnnow`,
  say) is drawn as the map's own props are, in its definition's first skin (a surface named again
  in the same `setup` block gives its further skins, such as an item's `weapontaken-01`). It isn't
  solid.
- Only skeletal models and characters switch clips with full events; vertex-animated props switch
  clips with no events.
- Scripts that were counted as doing nothing are listed by `--arena-script-check`.
- A statement the script compiler can't read is left out (from its start to its `;`) and the
  rest of its function compiles and runs; the load prints it, and `--arena-script-check` counts
  them. m7l1b's sewer-sighting threads each have `$klingon.ai_off);` (assumed: the original's
  compiler gets past it, as the level plays there).
- `spawnflags` 64 on doors is taken to mean "opens on approach", inferred from how widely it's used.
- Some doors don't test as blocking when closed (63 of 751 before their curved parts became solid in
  December 2026). They may be non-solid by design; not checked since.
- Walk speed and eye height are provisional values, not measured from the original.
- Exported scenes have no vertex colours yet, so terrain layers don't blend in Blender, and props
  baked into a map show at full brightness there rather than with their baked shading.
- The app with no game inside (`--no-data`) opens a set-up window that has not been used by hand yet.
- The Windows build has not been compiled or run since the fork; no Windows setup is available.
- Multitexture stages (`nextBundle`) use the single-texture path the game's shaders provide for
  older hardware, so a few decorative scrolling layers are missing.
- Placed models are lit at full brightness; the map's light grid is not read yet.
- Each layer of each surface in view is its own draw call, and its vertices are rewritten on the
  CPU every frame. Views with over a thousand draw calls (parts of secret1) run near 40 fps at
  Retina resolution; the overlay (Caps Lock) shows the count.
- Two of Elite Force II's maps have more fog volumes than the renderer's limit of two; the
  largest two are drawn.
- Exported models show every surface a definition names, including variants a game hides at run
  time, such as damage versions.
- The extractor writes no Godot `.tscn` yet, and RoQ video is not exported.
