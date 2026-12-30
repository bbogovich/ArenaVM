# Star Trek: Voyager – Elite Force

Raven Software, 2000, with an Expansion Pack in 2001. Built on id Tech 3 (Quake III Arena) with
Raven's additions.

## Status

It has its own profile and app, which opens on a list of its maps. The maps load and can be walked or
flown through with the game's weapons in hand. Their level scripts run and their characters fight;
of the campaign, `borg1` to `stasis3` play
from New Game to the arrival in `voy6`; the rest is Phase 9 (1.0.0) in the implementation plan (`ArenaVM/docs/IMPLEMENTATION_PLAN.md`, outside this repository).

| Part | State | How it was checked |
|---|---|---|
| Maps (`IBSP` v46) | All 104 load and draw, `tour/` decks included | `--arena-check` (in the gate) and `--arena-sweep`, 2026-12-23; about 30 of the pictures looked at |
| Footing | The player stands where the map begins and walks on all 104 | `--arena-walk-check` (in the gate, which fails below 104), 2026-12-28 |
| Materials | Every one a surface uses has its script or image. Only the side its `cull` asks for is drawn, the front unless it says otherwise: `stasis3`'s last scene films an Etherian from behind a curved trim | Data. About 800 names that no image resolves for are unused, or tool and sky surfaces |
| Skies | `skyparms` boxes and cloud layers draw | Captured frames |
| Models | Every MD3 (716) and MDR (201) is read; objects and items the single player maps name are drawn with their skins, in the map's light. | `--arena-check` over the data (2026-12-28); captures of scav5, `tour/deck08`, voy1, voy17 and stasis1 |
| Things that stop, break or are used | Placed models with a box stop the player and shots; those that can break or be used do, and show the version the data has ([below](#placed-models)) | Unit tests; `breakables.drive` in `scripts/drives/ef/`; captures |
| Weapons, items, stations | The nine weapons fire both ways; items are picked up and stations restock the player ([below](#weapons-items-and-stations)) | Unit tests; a census of the real tables; `firing-range.drive` and `armoury.drive` in `scripts/drives/ef/` |
| Display | Health, armour, ammunition and the weapon carried, in the game's own pictures | Captured frames |
| Characters | The maps' people and creatures stand, idle, walk and are solid; scripts bring and direct them ([below](#characters)) | Unit tests, a census of every kind the maps place (in the gate), captures of six levels, 2026-12-29 |
| Fights | Enemies see and hear, come by the waypoints, shoot or strike, feel pain and die; the player dies too, and goes back to the last save ([below](#fights)) | Unit tests; plays of borg2, scav3b and the holodeck's temple with captures looked at, `fight-*.drive` in `scripts/drives/ef/`, 2026-12-29 |
| Level scripts | All 1,918 read and run, with objectives, mission text and music; what they ask that isn't done is counted and passed over ([below](#level-scripts)) | `--arena-level-script-check` (in the gate), unit tests, and the tutorial's opening played unseen, 2026-12-28 |
| Game rules, menus | Not started | |

## Where a map begins

A map opened from the list puts the player where play begins, as far as the data says it
(`src/games/ef1/start.rs`). The level scripts then run from there, and may move the player themselves.

1. **Where the opening moves the player.** The compiled scripts that the map runs as it opens (the
   world's, the start's and what the start's target fires) are read ahead, not run. A move of `munro` to a
   tag after a cut scene has begun is where play begins: the last one in the order written, waits
   and conditions aside. A move with no cut scene before it is one in the middle of play, such as the
   tutorial's out of the holodeck, and is left alone.
2. **The map's own start.** A campaign map's `info_player_start`, the unnamed one first where there
   are several. A map for several players has none: a Holomatch start, those marked initial first,
   then a team's. The original picks among these by where others are; that order is **assumed**.
3. A start someone stands in is tried last, and one with no room for the body passes to the next.

The player faces the way the start or the tag says. At a start they are put down from 9 units above
it, as Quake 3 does (**assumed**); at a tag, at the tag.

The maps that begin somewhere other than their own start are `borg1` (its start is in the room that
holds the opening's title), `scavboss`, `voy1` and `voy5`.

Where it can't be told:

- `voy20` is the closing film and nothing else; its start faces a wall.
- `_brig` and `voy17` start facing a wall close by, at their own start. Whether the original shows
  anything else there is not known.
- `scav1` and `voy3` start well above any floor, with nothing between, and the player falls to it,
  as the data has it.

Brush models with an origin brush (lifts, doors, trains, rotating things and many static brushes)
are stored about their entity's `origin` and are placed there when the map is read, for drawing and
for collision. A `func_usable` is solid and drawn while it is there: spawn flag 1 starts one away,
each use turns it over, and flag 8 keeps one as it is (read from the maps; flag 8's meaning is
assumed). Using one by hand is not run yet.

## Its profile

Its code is in `src/games/ef1/`; its saves, settings and app are named `ef`. It is told from other
games with `IBSP` maps by the compiled level scripts in its data, `real_scripts/*.ibi`. It declares its
keys, where its maps begin, what stands in them, its weapons, items and display, its level scripts and that a `func_usable` is there or not, and nothing else: none of Elite Force II's names, rules, or collision and drawing differences run
in it.

The player's figures are the single-player game's own. They were read from its program,
`efgamex86.dll` in `BaseEF`'s folder, without running it (GOG 1.2 build; addresses as the DLL
loads, base `0x20000000`). The walking speed also needs the client program, `stvoy.exe`, which decides
how hard a walking player pushes. Lengths are map units, speeds units a second.

| Figure | Value | Where it comes from |
|---|---|---|
| Running speed | 250 | `g_speed`'s default, `"250"`, registered at `0x20068d96` |
| Walking speed | 126 | `stvoy.exe` `0x405440`: a walking player pushes 64 of the 127 a runner does, so 250 x 64 / 127; the DLL scales the speed by it (`0x20011b90`) |
| Crouched speed | 125 | Half the speed, walking or running (`0x20012234`; the 0.5 at `0x200be1a4`) |
| Jump speed | 225 | Set outright by the jump (`0x2001244c`); a crouch adds nothing |
| Gravity | 800 | `g_gravity`'s default, `"800"` |
| Body | 24 wide, 56 high | Box from -12 to 12 across and -24 to 32 high (`0x200cdeb8`, `0x200126a7`) |
| Crouched body | 40 high | Top lowered from 32 to 16 (`0x20013360`) |
| Eye | 52 above the feet | View height 28, four under the top (`0x20013549`) |
| Crouched eye | 36 above the feet | View height 12 (`0x20013526`) |
| Step height | 18 | `0x200be298`, used by the step and slide move |
| Falling damage | as Quake 3 | **Assumed.** The game has its own rule around `0x20013570`, not worked out |

ArenaVM keeps its own ground and air acceleration for every game. The game's are 12 and 4, with a stop
speed of 100 (`0x200be1a0` to `0x200be1b0`); they are not used. Characters other than the player have
their own sizes and speeds in the game, which nothing here reads yet. Nothing has been compared with the
original game running.

The maps' ladders are brushes with the shader `common/ladder`, whose contents are 0x80 and stop nothing. The player
climbs against one as in ArenaVM's other games, at 150 units a second (**assumed**).

Flying (V) goes at one and a half times the running speed, 375, and at five times with Shift.

Bindings, saves and the like that earlier builds wrote for this game are in the general folder, `q3`.
They are left there and not carried over.

## Keys

From the game's own `default.cfg` (`pak2`'s, which overrides `pak0`'s), for what ArenaVM can act on. That the
single-player game starts with this file is assumed.

| Key | Action |
|---|---|
| W, S or Up, Down | Move forward, back |
| A, D or comma, full stop | Strafe |
| Left, Right | Turn |
| Shift | Walk instead of run (hold) |
| X or / | Jump |
| C | Crouch (hold) |
| Space | Use |
| Ctrl or left mouse button | Fire |
| Alt | Fire the second way |
| 1 to 9, -, =, H | The weapons, in the order below |
| Mouse wheel | Next and previous weapon with something to fire |
| Page Down, Delete, End | Look up, look down, centre the view |
| F5, F9, F8 | Quick save, quick load, debug dump (ArenaVM's choice) |
| Controller | A jump, B crouch, X use, left stick click walk, triggers fire, shoulders change weapon (ArenaVM's choice) |

Zoom (the file's `+zoom`) is on Z, the middle mouse button and, on a controller, the right stick's click.
The file's other commands (mission information, chat and votes) have no key here, since nothing
acts on them yet; nor has its third key for moving forward, the right mouse button. Its `[` and `]` for the
weapons are left out as well: ArenaVM keeps those keys for itself.

## Placed models

What an entity's keys mean was read from the game's `efgamex86.dll` without running it (addresses are
the library's own, from 0x20000000); how many use each is from the maps. The code is
`src/games/ef1/fixtures.rs`; the general part, for any game, is `src/arena/script/fixtures.rs`.

**`misc_model_breakable`** (0x2005a870, 1,916 in all maps) stands in its box: `mins` and `maxs`, or 16
units each way. The box doesn't turn with the model. Spawn flags:

| Flag | Meaning |
|---|---|
| 1 | It stops the player. One without it that has health is met by shots alone |
| 2 | It goes round its frames |
| 4 | Broken, it still stops the player |
| 8 | It has no broken version, and goes |
| 32 | It has a used version, which each use changes to and back. No map has one, nor do the packs hold a `_u1` model |
| 64 | Using it doesn't break it |
| 128 | The player can use it by hand, within 64 units |
| 2048 | It breaks without its blast and its sound |

One with `health` (487) can be harmed. Harm sets off `paintarget` and runs `painscript`. When the health is
gone, or something uses it without flag 64, it breaks: `target` goes off, `splashDamage` is done within
`splashRadius`, the sound is heard, and it shows the model whose name ends in `_d1` (40 in the packs) or
goes. `deathscript` runs only if it stays. A use of a `func_usable` runs `usescript`; a broken one answers nothing. A character answers the use key as said under Characters.

**Stations** (`misc_model_*`, 0x2006bf30) all stop the player, and still do when broken. Harm ends two:
the Borg distribution node (40 health, with a broken version) and the plasma tank (1 health, which goes).

**Cargo barrels** (`object_cargo_barrel1`, 0x2006a6d0, 45) name no model. Flag 8 is the wooden one, flag 2 the
scavengers', and the rest are one of three; flag 1 makes the box small. They have 20 health, and break
with 100 harm within 200 units, unless the map says otherwise.

**Turrets** (`misc_turret`, 0x20080fa0, 45, in six campaign maps) stand in three parts: the base 8 units back from
the entity's place, the arm on it and the head on that; the Forge's with flag 2, else the Dreadnought's, each on its
own side against the player's. Flag 1 starts one off, and use switches it. One looks `radius` units about (512
without), turns toward an enemy at `speed`×10 degrees every 100 ms (30 a second without), its arm within 60 degrees
and its head within 90, and first fires a second after noticing. The Dreadnought's fires two barrels in turn every
0.55 s (speed 1100, harm `dmg` or 5); the Forge's one shot every 0.5 s (speed 500, a splash of 4 within 64). It
loses an enemy it can't see, and five seconds on turns back. It has `health` or 100, and broken it leaves its base
(the Forge's its `_d1`), bursts as `splashDamage` and `splashRadius` say (10 within 25) and sets off its targets.

It is heard starting and stopping turning (`turret/move.wav`, `stop.wav`) and, holding an enemy it has no shot
at, once a second (`ping.wav`). The Dreadnought's head model has two cannons that draw back in turn over its 11
frames, played once for each round; the Forge's head has one frame. Characters against a turret's side take it
for an enemy while it is on. Each make's shot is drawn from what the game's program names for it: the
Dreadnought's a `yellowtrail` tail 64 units long, an `orangeparticle` glow and a `yellowparticle` core; the
Forge's `sunny_flare`, `dkorangeparticle` and `whitering` sprites and an `orangetrail` tail.

**Assumed**: a barrel that breaks or is used goes; which of the three barrels stands where; a turret aims only
at the player and characters, harm to its base counts, its Forge shot harms 3 and leaves 24 units ahead of the
head; one whose `_d1` model the packs lack shows nothing once broken. A used-up station is under
*Weapons, items and stations*.

**What breaking shows** (`src/games/ef1/wreck.rs`; the general part, for any game, is
`src/arena/script/fx/wreck.rs`). A breakable, a distribution node, a plasma tank, a barrel or a turret that
breaks throws pieces and explodes. The pieces rise and spread, fall, bounce off the world and are gone after
two seconds; they stop neither the player nor shots, and no more than 3,000 particles are live at once.
Where the thing's own model has a piece (its name ending in `_c1`) that is thrown, else chunks from
`models/chunks/`, chosen by the `material` key: 1 glass, 2 none (sparks only), 3 generic without a sound,
4 Borg, 5 stasis without a sound, 6 glass and generic, anything else generic. The explosion is the game's
ball (`models/weaphits/explosion.md3`, wearing `surfaceexplosion`), sparks and smoke; flag 2048 leaves it
out, and the chunks are thrown all the same. A turret throws eight faster chunks besides. A distribution node
or plasma tank is heard as it goes (`cargoexplode`).

`target3` is not built: the game fires it only when something uses a breakable already broken, and no map
sets it.

**Breakable brushes** (`func_breakable`, `src/games/ef1/breakable.rs`) break when their health is spent or
something sets them off, set off their targets, do the harm `splashDamage` says within `splashRadius`, and throw
chunks of their `material` away from whoever broke them, more and larger the longer the brushes are from corner
to corner; material 2 gives only sparks. Flag 1: only being set off breaks it. Flag 64: being set off doesn't.

**Assumed** of what breaking shows: the number, size, speed and life of pieces, sparks and smoke; that a
barrel only explodes; how a turret's extra chunks fly; what a breakable brush's flags mean, that one whose
map gives no health takes 10, and that a switched-off turret is let be by characters.

## Weapons, items and stations

`ext_data/weapons.dat` gives each weapon's model, icon, ammunition, and for both ways of firing the
time between shots, the cost and the sounds. `ext_data/items.dat` gives each item's model, sound,
size and amount. Both are read when a map opens. What a shot does isn't in the data: the figures below
were read from the game's program, `efgamex86.dll`, without running it. Lengths are map
units, speeds units a second. The tables name four files the data lacks: the models of two kinds of
crystal ammunition no map places, and two leftovers.

| Key | Weapon | First way | Second way |
|---|---|---|---|
| 1 | Phaser | 4 each tick; 1, half the time, when out of power | 10 each tick |
| 2 | Compression rifle | 25 at once | 150 at once |
| 3 | I-MOD | 19.2 to 28.8 at once | 48 to 72 at once |
| 4 | Scavenger rifle | a bolt of 10 at 1500 | a lobbed grenade, 60 within 80 |
| 5 | Stasis weapon | three bolts, 48 and two of 24 | 40 at once |
| 6 | Grenade launcher | 100, and 90 within 128; goes off after 6 s | the same, faster, after 3 s |
| 7 | Tetryon disruptor | three rays of 4, spread | a bouncing bolt of 40 |
| 8 | Arc welder | 13 each tick | a bolt of 60 at 1280, for half a second |
| 9 | Photon burst | 100, and 64 within 128 | 125, and 100 within 128, at 500 |

The proton gun (20 a hit) and the two holodeck blades (25) fire as well; their damage was not found
and is **assumed**. The keys -, = and H choose the file's next three weapons, which the player is
never given.

**Ammunition.** There are three pools, Starfleet's, the aliens' crystals and the phaser's, each with
the most the file gives. The phaser's comes back at 5 a second up to 50 (**assumed**).

**Items** are taken by touch, in the box `items.dat` gives, unless their place on the map says
otherwise. They lie where they are drawn, on the floor. A weapon already carried adds its ammunition;
the scavenger rifle always comes with 40, 30 or 20 by skill. One set off by the map (`target_give`) is
given wherever the player is.

**Stations** are the map's `misc_model_*` consoles. Use starts and stops them, within 96 units:

| Station | Holds, by skill | Gives |
|---|---|---|
| Health | 100, 75, 50 | up to 3 a beat, and 1 armour; armour alone once health is full |
| Energy | 150, 100, 100 | 2 Starfleet ammunition a beat |
| Large ammunition | once | the most of both kinds goes up to 999, and 5 of each a beat until full |
| Crystals | 75 | by touch, what the player has room for |

A count on the map replaces what a station holds.

**Assumed**, because neither the data nor the program's figures settle it:

- What a map opened from the list gives: the phaser with 50, the compression rifle in hand with 100,
  health 100 and no armour, the same on every map.
- A beat is 1/20 s, and a station stops when the player is 128 units away.
- Changing weapons takes 0.45 s; a weapon just found comes out; an empty one gives way to the best
  that can fire; the wheel passes empty ones.
- The hand's movements run at 20 frames a second, and a shot's flash shows for 0.05 s.
- Which mark each weapon leaves on a wall, and the place and time (1.4 s) of the row of weapons
  carried.
- Armour takes its share of a hit as in Elite Force II.

**A used-up station** shows the model the program gives it when its class is made: for the Borg and
stasis health and ammunition stations the one ending in `_in`, for the crystal stations
`alien_ammo2_b`, and for the Forge's large ammunition station `power_up_bossoff`. The Forge's,
Dreadnought's and scavengers' health and energy stations have no second model and look as before.
The first frame of the model is drawn (**assumed**). A crystal
station is solid, so a player a unit from it counts as touching it.

**The photon burst's second shot seeks** (0x20086e80). It first looks a tenth of a second after it is
fired, then five times a second: along its way 1024 units ahead, and 102.4 to either side of that
point. The first living character it would meet becomes what it is after. It turns at once to one it
has just found; after that straight to them when they are within about 45 degrees of its way, half
the way when wider, and an eighth of a turn to their side when they are behind it. When they die it
goes on for a second and looks again. That the sideways step is level is **assumed**.

**Zoom**, as read from `efgamex86.dll`, is every weapon's. Holding it closes in from 80 degrees to 5, about a
third of the way at once; letting go keeps the view as it is; pressing it again leaves. The scope's
rim, gauges, marks and figure are drawn over the view, and the mouse turns as much slower as the view
is narrower (**assumed**). Not as in the game: its scan lines and scrolling bars stand still or are
left out, and leaving takes our own 0.2 s, not 0.1.

A level script's `SET_WEAPON` gives a weapon with its ammunition and takes it out, `drop` empties the
hands, and `SET_ARMOR` sets the armour.

## Level scripts

The game's level scripts were written in ICARUS and shipped compiled, as `real_scripts/**/*.ibi`. The format below was
worked out from the files.

A file is `IBI\0`, 4 bytes of version, then blocks to its end. A block is a command number, a member count and a
byte of flags; a member is a kind, a size and that many bytes.

| Number | Command | Number | Command |
|---|---|---|---|
| 19 | `affect` an entity, until its `end` | 34 | `remove` |
| 20 | `sound` | 35 | `camera` |
| 21 | `move` | 38, 39 | `if`, `else` |
| 22 | `rotate` | 41, 42 | `task`, `do` |
| 23 | `wait`, for a time or a task | 43 | `declare` a variable |
| 25 | `end` of a block | 44 | `free` a variable |
| 26 | `set` | 46, 47 | `signal`, `waitsignal` |
| 27 | `loop` | 48 | `play` |
| 29 | `print` | 31, 33 | `flush`, `kill` |
| 30, 32 | `use`, `run` | | |

What an entity in the map does when set off, as far as it is known (`src/games/ef1/level.rs`; read from the game's program
without running it, and from its maps):

- `spawnscript` runs as the level begins, or for a character with a name when it is first used; `usescript` whenever it is used. `script_targetname`
  and `npc_targetname` are the names scripts call entities by, before `targetname`.
- `set` knows many keys with and without `SET_`, and some by a shorter name: `navgoal` is `SET_NAVGOAL`, `bState` is
  `SET_BEHAVIOR_STATE`, `desiredYaw` is `SET_DYAW` (`icarus::full_name`).
- `target_scriptrunner` runs its `usescript` as many times as `count` says (once unless told, -1 for ever), no sooner than `wait`
  seconds after the last, `delay` seconds late; on whoever set it off with spawn flag 1.
- `trigger_multiple` and `trigger_once`: flag 4 needs the use key; flag 128 is off until a `target_activate` (**assumed**).
- `func_usable` comes and goes when used, unless flag 8 keeps it; flag 1 starts it gone.
- `func_breakable` (`src/games/ef1/breakable.rs`) breaks by hits that use up its `health` (10 where the map gives none), or
  when it is used, and is gone. Its targets go off, and `splashdamage` is done within `splashradius`. Flag 1: hits don't
  harm it; flag 64: a use doesn't. The flags are worked out from how the maps use them; they, the 10 and the sounds are **assumed**.
- `func_stasis_door`, `func_plat`, `func_train`, `func_timer`, `func_bobbing`, `func_rotating` and `func_pendulum` go by their keys
  (`src/games/ef1/level/going.rs`), until a script moves one: then it is the script's.
- `target_level_change` goes to `mapname`, at the start named `target`.
- Spawn flags 256, 512 and 1024 leave an entity out on easy, medium and hard. Medium is **assumed** throughout.

What scripts ask of [characters](#characters) that isn't done counts as over at once, so a script never hangs on it; the first of each
kind is printed. Characters' lines are heard, and scripts wait for them as long as they last. `ARENAVM_TRACE_SCRIPTS=1` prints each
command as it runs.

Scripts also set what the player is told (`src/games/ef1/level/mission.rs`):

- **Objectives and tactical notes.** Their words are in `ext_data/objectives.dat` and `tactical.dat`. Holding Tab (the game's
  `+info`) lists those shown, done and failed. They go with the player from level to level and into a saved game.
- **Texts.** A text given as `@key` is the level's own, from `real_scripts/<map>/extra.pre`; the failures a mission ends with are in
  `ext_data/sp_ingametext.dat`. A short one shows in the middle of the screen; a long one rolls up a few lines at a time while its
  scene lasts. The speed, how long a text stays and which words go with which failure are **assumed**.
- **Music.** The map's own `music`, a `target_play_music` or a script names a file, or an opening and what loops after it.
- **Time.** `SET_DELAYEDSCRIPT` runs a script after `SET_DELAYSCRIPTTIME`, one for the whole level (**assumed**), and
  `SET_TIMESCALE` slows time.

**Skipping a scene.** While a scene's camera is on (`0x2014b670` in `efgamex86.dll`), a fresh press of bit 4 of the player's buttons
(probably Use, **assumed**) sets `skippingCinematic` to 1 and `timescale` to 100 (`0x200562cd`); a second press sets both back
(`0x200562a5`), and so does the camera's end (`0x200562fb`). A voice a script asks for meanwhile is neither played nor waited for
(`0x200a35e4`). ArenaVM runs the scene fast in the same way, on Esc or a controller's Start, but still waits for the voices, in the
fast time, so that everyone ends where the unskipped scene leaves them; and it plays no other sound of the skipped part either.

**Films.** `SET_VIDEO_PLAY` shows `video/<name>.bik` while the game stands still (`0x200a526e` in `efgamex86.dll`; the player
is `0x403cd0` in `stvoy.exe`), and ends any skipping of the scene. `SET_VIDEO_FADE_IN` and `SET_VIDEO_FADE_OUT` say whether it
comes from black, a second long on its first picture and unheard (`0x4037b5`), and goes to it, a second on its last (`0x403801`).
They count as they stand when the frame's commands are done, so one set just after the film is asked for counts too (`forge5`).
A key skips a film once 1.2 s have passed (`0x4035c0`); in ArenaVM it is Esc or a controller's Start. A film that can't be read
is passed over. The 42 films are Bink (`BIKi`), 512 by 384 at 15 pictures a second, with half-size copies (`_lo`) that ArenaVM
doesn't use. `st_04` has two sound tracks; the first is played (**assumed**). The fades hold until a script asks otherwise, over a
level change and in a save (the original keeps them in `cl_VidFadeUp` and `cl_VidFadeDown`; that its saves hold them is
**assumed**). `video/eflogo` is shown as a player starts the game, before the list of maps, as the original adds `cinematic eflogo`
when started with no command (`0x412d71`); `ARENAVM_FILMS=1` shows it in a checked run. New Game plays no film (it loads the first
map, `0x40015e0d` in `efuix86.dll`); `video/intro` is asked for by the script `voy1/intro2`.

Not done, each printed once when a script asks for it: console commands,
loading a game, the closing credits, the colours of texts, and doors turned by a script.

### The order of the levels

Followed from the exits (`target_level_change`, and scripts that load a map) in the data, from the game's first map
`borg1`: 45 levels, ending at `voy20`. The opening mission is `borg1`, `borg2` and `holodeck`, whose last scene
loads `voy1`. `tools/ef_level_order.py <BaseEF>` prints the order; `voy4` has an exit to a map `brig` that isn't in the data,
beside one to `_brig` that is.

`scripts/drives/ef/opening-mission.drive` plays that mission in one go, from `borg1`'s start to `voy1` (2026-12-29), with
what the player carries kept from level to level. `etherian-mission.drive` plays the next one the same way: `voy1` to `voy5`, `stasis1` to `stasis3`, up to the
arrival in `voy6`. The levels from there on have no route yet.

Two things about `borg2` that a player can trip over: the last hall's lower bridge has a gap no one can cross, so the way is
the lift up to the upper bridge and the bridge's own lift down; and the trigger that runs `common/endlevel` only shows a
text, the exit is the next one, at 1728 -1676.

## Characters

`ext_data/NPCs.cfg` and the `*.npc` files beside it list the kinds: models and skins of legs, torso and head, what hangs on
them (`boltons.cfg`), size, speeds and sides. The clips are in the `animation.cfg` of the legs' folder. Read from the game's program
without running it (`src/games/ef1/people.rs`, `level/bringing.rs`):

- An entity's class names a kind, or several to pick from; `npc_type` names another, except for those who are always
  themselves (Kim, the Doctor and so on).
- No list gives health. It is the entity's `health`, or by class: a borg 30 to 45, a parasite or head robot 25, a stasis creature 40
  (60 for the shooting kind), species 8472 50, a harvester 60, a war robot 300 (the boss 1,500), the hirogen alpha 8, the
  Vohrsoth 10,000, anyone else 100.
- What the lists leave out: scale 100, Munro's head, a hazard suit, walking 150 and running 300 units a second.
- One without a name is there from the start. One with a name brings another like it each time it is set off, called by its
  `npc_targetname`: `count` times (once unless told, -1 for ever), `delay` seconds later. If someone stands there it tries again
  every `wait` seconds (0.5); a negative `wait` fires `target3` and gives up.
- `SET_SQUADNAME` puts one in the player's squad: they go with the player, stop when near, run when left behind and stay to fight
  an enemy in sight, until a script gives them another behaviour. Who counts as in the squad and all distances are **assumed**.
- Spawn flag 64 makes one not solid, 128 leaves it where it is in the air.

**Assumed**: turning speeds are twenty times the figure listed, in degrees a second; a walk ends within 6 units; one held up for three seconds is
put where it was going.

### What scripts ask of them

Read from the game's program without running it (`efgamex86.dll`), except where marked assumed:

- **Looking** (`SET_LOOK_TARGET`, `arena/script/looking.rs`): the head turns to the thing named, no further than
  `headyawrange*` and `headpitchrange*` (80 and 45 degrees), until told `NULL` or `none`. `SET_VIEWTARGET`
  turns the whole character once. How fast a head turns (240 degrees a second) and the eye height are
  **assumed**.
- **Crouching and being moved** (`SET_CROUCHED`, `SET_FORWARDMOVE`): the crouched clips of its legs, where
  they have them; forward or back at walking or running speed until told 0. Models without crouched clips
  stay as they are. A crouch height set by a script is not done.
- **The beam** (`ef1/arriving.rs`): one a spawner brings, without spawn flag 32, arrives with the sound and
  motes of the side it plays for. The original also lays a glow over the model and fades some sides in,
  which is not done; the motes' number and size are **assumed**, as is that those there from the start show
  none.
- **Waiting until unseen** (spawn flag 2048, `arena/script/unseen.rs`): it comes only when the player is not
  within 128 units and the spot is not in view (80 degrees to a side, 64 up or down, with a clear line).
- **The use key** (`ef1/asked.rs`): a character a script has made usable (`SET_PLAYER_USABLE`) runs its
  `usescript` when used from 64 units. A friendly one may say a line first in the original; that is not done.

## Fights

The fighting itself is shared code (`src/arena/script/fighters.rs`); what each character brings to it is the game's
(`src/games/ef1/fighting.rs`), from `NPCs.cfg` and from the game's program, read without running it. The figures below are those of the
middle skill; what the skill changes is under "By skill".

**Sides.** A character has a `playerteam` and an `enemyteam`. Two of different sides fight if either is against the other's
(**assumed**); one of no side is left alone. The player is of `starfleet`, so the crew never attack the player. The crew
begin quiet, and look for a fight only when a script tells them to (**assumed**); attacked, they defend themselves.

**Senses.** `visrange` and `earshot` (1,024 unless listed), `hfov` and `vfov` (75 and 45 degrees to each side), `reactions`
(3; each is 0.05 s before the first attack), and `vigilance` (0.1), which is how much noise it takes to be sure. An enemy nobody
has seen for 18 seconds is given up (**assumed**).

**Coming.** They come by the map's waypoints; those joined by `target` to `target4` are joined both ways (**assumed**). One
held up by a friend squeezes past it, but near the player waits for those who are nearer (**assumed**). A trigger rouses
those who are there from the start by their `npc_targetname`, as it does those a spawner brings.

**Aim.** Four times a second to once in two seconds the aim strays anew, by up to (6 - `aim`) degrees each way, half of the
time. `aggression` (3) of 4 is how often one attacks when it could. No one fires through its own side.

**What they hold** is drawn at the torso's `tag_weapon`. It follows from side, kind and spawn flags, until a `SET_WEAPON`:

| Side | Weapon |
|---|---|
| Crew | Flag 2 compression rifle, 4 phaser, 8 tricorder, else nothing |
| Borg | Flag 4 the Borg weapon, 8 the taser, 16 the drill, else the assimilator |
| Scavengers, Malon | Scavenger rifle, three shots at a time; with flag 2 one |
| Klingons, Hirogen | Scavenger rifle, with flag 1 a blade; the Hirogen alpha a tetrion disruptor |
| Chaotica's | Desperados, paladins and guards their own; others a scavenger rifle, with flag 1 a blade |
| Dreadnought | Warrior robots blows, hunter-seekers rockets, scout robots a welder's bolts |
| Forge | Harvesters and biohulks blows, reavers and the avatar shots |
| Parasites, stasis, species 8472 | A leap of acid; blows, with flag 2 shots; blows |

| In a character's hands | Harm | Seconds between | Reach |
|---|---|---|---|
| Scavenger rifle, guard's gun | 7 a shot, speed 1,500 | 1 (single 1.5) | 1,024 |
| Borg weapon | 10, speed 500 | 2 | 1,024 |
| Taser | 5 | 2, after 1 to 7 | 256 |
| Assimilator, drill | 1 | 5 | 72 |
| Phaser | 1, half of the time | 2, after 5 to 20 | 1,024 |
| Compression rifle | 12 (**assumed**) | 1 | 1,024 |
| Desperado's, paladin's | 6; 8 at speed 700 | 2 | 1,024 |
| Blows and blades | 3; species 8472 10, a warrior robot 30 | 1 | 64 |
| Robot's rocket | 10, and 8 within 64; speed 325 | 1 | 1,024 |
| Robot's welder | 8, speed 650 | 1.5 | 1,024 |
| Parasite | 6 and 4 round about | 1 | 512 |
| Reaver, avatar | 10 and 8; 12 and 5 | 1 | 1,024; 512 |

What the crew's heavier weapons do in their hands is **assumed**, and so is which clip goes with which weapon.

**By skill** (`src/games/ef1/by_skill.rs`). A character is armed for the skill the player chose when it comes in, so a
skill changed in the middle of a level counts for those who come later (**assumed**). Easy, medium, and hard, read from
efgamex86.dll at the functions named:

| What | Easy | Medium | Hard | Read at |
|---|---|---|---|---|
| Scavenger rifle, guard's gun: harm | 3 | 7 | 9 | `0x20084530` |
| the pause after three shots | 1.5 s | 1 s | 0.5 s | `0x20091990` |
| Robot's welder: harm | 4 | 8 | 10 | `0x20087a80` |
| its speed; the pause after a bolt | 500; 2 s | 650; 1.5 s | 800; 1 s | `0x20087a80`, `0x20092410` |
| Robot's rocket: speed | 250 | 325 | 400 | `0x20087d40` |
| Paladin's gun: harm | 4 | 8 | 12 | `0x200891e0` |
| Desperado's gun: harm | 3 | 6 | 9 | `0x20089320` |
| Klingon and Chaotica's blades | 1 | 3 | 5 | `0x200890c0` |
| Borg assimilator, drill | 1 | 1 | 5 | `0x200877b0` |
| Blow of species 8472 | 7 | 10 | 14 | `0x20053900` |
| Blow of a warrior robot | 10 | 30 | 50 | `0x20054dd0` |
| Other blows (read for one kind, taken for the harvester; **assumed** for the rest) | 1 | 3 | 5 | `0x2004fb60` |
| A bolt of the Forge's turret | 2 | 5 | 8 | `0x2007ff70` |
| How often a hit of up to 50 stops one for a moment | 75% | 35% | 5% | `0x20099960` |
| How often one fighting another turns on the player who hurts it | 10% | 50% | 100% | `0x20099d70` |
| Added to the run of Borg and species 8472 | 0 | 25 | 50 | `0x20056b20` |
| Added to the run of stasis creatures and warrior robots | 0 | 20 | 40 | `0x20056b20` |

A hit of more than 50 always stops one. Exceptions, alike at every skill: the crew are stopped by a quarter of the smaller
hits, the Hirogen (but not the alpha) by every one, and the Forge (but not Vohrsoth) by none; robots other than the warrior are
stopped only by hits of more than 50, half as often as the table has it for smaller ones.

Aim, reactions, sight, hearing and aggression are the same at every skill: none of the functions found that use them asks
for it. Neither do the Borg weapon, the taser, the Forge's own shots, the parasites', the crew's weapons and the
dreadnought's turrets. The rocket goes after its shooter's enemy, looking anew every tenth of a second; how sharply it
turns is **assumed**, and its straying and aiming ahead are left out. How long a hit stops one (0.5 s, and not again for
1.5 s) is **assumed**.

**The Borg adapt.** After ten hits by one of the player's weapons, on all Borg of the level together, that weapon does
nothing to them any more. The infinity modulator is the exception: every other weapon's shot is counted by one function
(efgamex86.dll `0x20083ba0`, called with the weapon's number), and the modulator's never calls it.
Many Borg are told by a script to ignore everyone until one of them is attacked.

**Scripts** of a character run when it is first angered (`angerscript`), attacks (`attackscript`), wakes (`awakescript`), is
hurt (`painscript`, and `paintarget` goes off) or dies (`deathscript`; `ffdeathscript` if the player killed one of their
own side).

**The player's death.** Two seconds after it, the use key goes back to the last saved game, or begins the level again
where there is none (**assumed**).

**Places for a fight.** Klingons, Hirogen (not the alpha), Malon, scavengers and Chaotica's people (not Satan's robot) use the
maps' 544 `point_combat` entities, unless they hold a blade or are to stand where they are. Every 4 to 6 seconds one that sees its enemy
goes to the nearest free one within 512 units from where it can shoot; one time in six, if no more than one friend is hiding,
to one the enemy can't see, for 3 to 4.5 seconds. One that is hurt hides too if it is the foremost of its friends, else one time in
17. A place nearer the enemy than 128 units, or in their direction, isn't gone to, nor one with flag 8, which is kept for an
ambush (only `borg5` has some). No two have the same place. When the enemy is out of sight, one waits 2 to 4 seconds and then one at
a time goes after them. That one badly hurt (under 35 % of its health) gets away once is **assumed**.

**Kneeling.** One that comes to such a place kneels there for 2 to 4 seconds, and shoots from there if it can. The foremost
of those within 512 units of each other, who sees its enemy, stops and kneels for 3 to 5 seconds, one of them at a time;
that it must still see its enemy from down there is **assumed**.

**Spreading.** Those who go after the same enemy come from different sides, where there is room (**assumed** altogether).

**Leaders.** `SET_LEADER` names one; under `BS_FORMATION` and `BS_FOLLOW_LEADER` a character goes where its leader goes,
`SET_FOLLOWDIST` away (96 for the second unless told). It walks nearer from there on, and runs from a third beyond it. A
leader who dies is followed no longer (**assumed**). `BS_REMOVE` takes a character out of the level once the player can't see
the part of the map it is in, and sets off its `target3`; that a scene's camera counts as the player's eye is **assumed**.
No script uses `BS_POINT_COMBAT`.

**Making room.** One in formation whose leader stands within 42 units of it steps back to 128 units, or a little less than it
lets them get if that is nearer. Which way it goes, and that it waits half a second between tries, is **assumed**. Those
under `BS_FOLLOW_LEADER` stay where they are.

**Medics.** `BS_MEDIC`, `BS_MEDIC_COMBAT` and `BS_MEDIC_HIDE` make one. It treats the player only, and itself: the program
knows no other patient. Ten times a second it gives 12, 8 or 4 health by the skill, from 96 units off or nearer, until the
player is one short of the most. The last two behaviours treat only a player who is worse off than the medic, and a medic with 25
health or less looks after itself alone. It comes up to one farther off while it has no enemy; that it runs is **assumed**.

## Its app

    python3 tools/build_bundle.py --game ef --data ../games/EliteForce/gog/BaseEF

`--data` names `BaseEF` itself or a folder that holds it. The app is for your own computer only.

## Data

From the GOG installer (1.2), unpacked without running it:

    innoextract --exclude-temp --language en-US -d gog setup_star_trek_voyagertm_elite_force_*.exe

ArenaVM's data folder is then `gog/BaseEF`; the gate looks in `../games/EliteForce/gog/BaseEF`, or
wherever `ARENAVM_EF1` says. It holds `pak0` to `pak3` and `playermaps`, later ones overriding
earlier ones. `pak3` has the Expansion Pack's maps (the tour of Voyager's decks, more holodeck
programs, more Holomatch arenas).

What the packs hold, for later work: 1,918 compiled ICARUS scripts (`.ibi`), 700 MD3 and 200
MDR models, 70 `.nav` files, 42 Bink films, 8,100 MP3s, and Holomatch's three QVM modules. The
single-player game code is `efgamex86.dll`.

What its maps needed beyond the published format:

- A bevel among a brush's later sides can turn it inside out (`voy4`, `hm_borgattack`). The first
  six sides give its bounds, as in Quake 3.
- A leaf with no surfaces can keep the compiler's cleared, inverted bounds (`tour/deck01`).

## How it differs from Elite Force II

Elite Force II, the game ArenaVM supports first, uses Ritual's Übertools branch. Elite Force is
much closer to stock Quake III Arena. The map format is confirmed; the other points come from the
feasibility study:

| Area | Elite Force | Elite Force II |
|---|---|---|
| Maps | `IBSP` v46 | `EF2!` v20 |
| Models | MD3 for things and heads, MDR for bodies (head, upper and lower parts joined at tags) | TIKI with skeletal SKL/SKAN v4 |
| Level scripting | ICARUS, compiled to `.ibi` | `.scr` scripts and `.st` state machines |
| Single-player game code | Closed native DLL | Inside `EF2.exe` |
| Multiplayer (Holomatch) | QVM bytecode modules | Native code |

The study is `ArenaVM/games/EliteForce/FEASIBILITY.md`, outside this repository.

## Planned documents

The same set as [Elite Force II](../ef2/README.md): campaign, story, one note per level,
characters, enemies, weapons, items, controls, menus, saves and known gaps. They will be written
as each part starts to work.
