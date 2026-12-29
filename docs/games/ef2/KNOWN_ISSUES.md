# Elite Force II: known issues

Gaps found while writing the level notes (November 2026), grouped by what they block. Most were
found by reading the scripts and ArenaVM's source and by the staged checks, not by playing, so
treat "blocks" as "the scripts suggest it blocks". The engine-wide list is in
[ARENAVM.md](../../../ARENAVM.md#known-gaps).

## Blocks the campaign

| Gap | Effect | Where |
|---|---|---|
| None known (m7l1b's four sewer-sighting functions compile since November 2026: the shipped script has `$klingon.ai_off);` in each, and the compiler now leaves out a statement it can't read instead of the whole function; not yet played) | | |

## Gameplay

| Gap | Effect |
|---|---|
| Every surface layer in view is a draw call | Busy views of secret1 (over a thousand calls) run near 40 fps at Retina resolution; training3 runs near 90 |
| Tricorder minigames | They run on their own screens (December 2026). One of each kind was solved in the real loop by a drive pressing its buttons: `m1l2b`'s first generator, `m3l1a`'s cargo bay door, Munro's locker in `ent-deck7a`. The others, the time limits and playing them with a controller haven't been tried. Saving waits until the puzzle is over. The scan shows a thing's archetype descriptions; the screen skins do nothing |
| Adaptive armour (`armor "AdaptiveArmor"`) | Since December 2026 the Borg learn up to three of the player's weapons (300 damage each; never the I-Mod), and carry `phaser`, `vaporize`, `comp_rifle` and `vaporize_comp` to the next level. Teammates with a line for it remark on each weapon learnt (`enemyadapted`; unit tested, not heard in play yet). Not modelled: the shield is a flat patch, not its model. The m1l3 boss's `disable`/`cripple` states weren't reached before this and haven't been checked since. See [DLL_TASKS.md](DLL_TASKS.md) |
| Weapon effects | Beams, muzzle flashes, impacts, projectile trails, explosions and marks are drawn from the weapon, projectile and explosion definitions. Dynamic lights and swipes aren't; model temporary effects are drawn as sprites; grenades and torpedoes show only their trails |
| Skies | Sky rooms, their models and the script's sky camera are drawn, with `$world.farplane` fog. `skyalpha` and other render effects aren't run; maps that hide the sky behind `textures/common/sky` with no sky camera (m5l1a's opening) show black there |
| Transporter effect | Times, shader, sparkle and sound come from the gameplay database (December 2026). The character can still move while it beams |

## Found driving the real game loop (November 2026)

`ARENAVM_DRIVE` plays a level through the real loop from a list of player actions; the routes
are in `scripts/drives/ef2/`. Training 1 to 3, m1l1a and m1l1b play to their exits that way, with no teleports.
What a drive could not do as a player:

- Training 1's crouch-jump crates and training 3's night-vision cave were first teleported over;
  both are now played as a player would (the routes, not the engine, were at fault: see the
  level notes).
- `m1l1a-borg_sphere`: power coupling 1, which drops `forcefield_green3`, sits in a shaft reached
  only by crawling through the hole the plasma conduit by Chell's cell leaves; effect emitters there
  were solid and blocked the hole (fixed). The drive now plays the level to its exit into `m1l1b`.
- `m1l1b-borg_sphere`: played to its exit (`scripts/drives/ef2/m1l1b-borg_sphere.drive`) once characters
  could set off triggers flagged for them (Chell's elevator console) and conduits' damage triggers
  with no health answered to shots.
- Mission 1 from `m1l1c` on: `m1l1c`, `m1l2a`, `m1l2b` (first branch), `m1l2c` (second branch),
  `m1l3` and `m2l0` are played to their exits (`scripts/drives/ef2/`), reaching `m2l1-sfa`; `forcefield_green9` turned out to be the way on, not a gate
  behind the player (see the level note). Call volumes now wait for everyone their
  `requiredentity` names, and teammates walk to the lift's helper nodes when the player stands in
  one (fixed November 2026). The other branch order (m1l2c first) was not driven.
- Played on as one game from `m1l1a` (each level's drive after the last, November 2026), the
  plasma weapons ran dry in `m1l1c` (no ammunition is found on the way, and a game played from
  the start gets none from the loadouts), and power coupling 3 was never broken. The drives
  were written level by level, each starting with a fresh loadout. From coupling 3 on they now
  shoot with the phaser, and pick it again after a tricorder panel (holding Use on a panel
  takes the tricorder out, and it stays out). With that, `m1l1a` to `m1l2c` played into
  `m1l3` in one game (two runs, the second from a save before generator 2's cup), and `m1l3`
  and `m2l0` into `m2l1` (with `ARENAVM_AIM`).
  Not yet explained: in one of four runs that played `m1l1a` on into `m1l1c`, the end-of-hallway
  lift did not rise within the drive's 35 s wait (its call volume waits for Chell and Telsia), and
  the drive went on from below. Not reproduced since, alone or played on, with
  `ARENAVM_TRACE_ACTORS` (three runs); where the two stood that time was not traced.
- Mission 2: `m2l1-sfa` is played to `m2l2-sfa` (`scripts/drives/ef2/m2l1-sfa.drive`, with
  `ARENAVM_CHOICE`). Its turbolifts needed map `uservar` keys, trigger volumes that move with a
  bound panel, `vec_x` component reads, and script origins turned by their map angles with bound
  cabs turning and colliding with them (fixed November 2026).
- Characters were not carried by lifts: one standing on a lift stayed in the air when it moved
  and then sank toward its next path node, and a lift whose call volume fired again on the way
  (`m1l1c`'s start lift) went 16 units past its stop. Both fixed (November 2026): characters ride
  what they stand on, and a repeated `moveto` stops where the first was going. Characters walking on a moving lift
  also find their footing on where it is now, not where it was a frame before (m1l2b's main lift
  left Chell and Telsia in mid-air part way down). Checked by height,
  Chell stands within 2 units of the player's floor and her mesh is 91 units tall (scale 0.95 on
  the large body), Tuvok's 97, with the player's eye at 85 (the DLL's default view height; it was an assumed 88 then).
- `m2l2-sfa` is driven (`scripts/drives/ef2/m2l2-sfa.drive`) to its end and into `ent-deck8`, with no
  god mode (November 2026): the barracks waves, the second lift, the great hall and Picard's
  scene. Characters' fire was
  heavy (one shotgun mercenary in `ent-training_weap1` fired 20 shots a second at a fixed 50%
  accuracy); it now follows the weapon's hold in `gameplay.gdb` and the weapon's own firing clip,
  about 3 shots a second in bursts for that mercenary (fixed November 2026, see ARENAVM.md). A dead
  player in a drive leaves the game paused on the mission-failure screen, which looks like a
  stall in the drive's output.
- Enterprise visit 1 (`scripts/drives/ef2/ent-deck8-visit1.drive`) plays the holodeck lesson to its
  end and returns to deck 8 with the holodeck objective done (the lesson part checked from the
  lesson's own start; from `--map ent-deck8` the drive waits in the arrival scene, which needs the
  visit's variables from m2l2's end). Only the nearest mercenary used to
  engage: `groupattack` did nothing and characters took any combat node in range; now the group
  is told of the player and each keeps to its own `setnodeid` nodes, so the shotgun mercenaries
  come and the route finds the three pistol mercenaries at their posts (fixed November 2026).
- Enterprise visit 1 is driven whole (`scripts/drives/ef2/ent-deck8-visit1.drive`), chained from
  m2l2's drive: deck 8, the lesson, deck 7a, the bridge and on into `m3l1a-forever`. It needed
  levels kept when left and restored on coming back (deck 8 set its visit up again on every load),
  the `map` command the turbolift uses, and saves keeping threads waiting to start (an automatic
  save on arriving dropped the arrival thread) (fixed November 2026).
- Mission 3: `m3l1a-forever` is driven from visit 1's arrival to its exit
  (`scripts/drives/ef2/m3l1a-forever.drive`). It needed the level's low gravity (`physicsvar`, an
  unknown command before), airlock doors that stay open until the script closes them
  (spawnflag 32) and the airlock's clip starting not solid as its map key says (all fixed
  November 2026). Saves made before these fixes keep the old door and clip state.
  `m3l1b-forever` is driven to its exit too (`scripts/drives/ef2/m3l1b-forever.drive`), with no
  engine change; its lounge door arms about 30 s after its scare starts (not explained).
  `m3l2-forever` is driven to its end (`scripts/drives/ef2/m3l2-forever.drive`): the way to the
  transporter room is a crouch-height tunnel beside the broken hall's force fields. The
  transporter scene froze the player after a load, as cinematic objects lost their file in saves
  (fixed November 2026).
- Enterprise visit 2 is driven whole (`scripts/drives/ef2/ent-deck1-visit2.drive`): the bridge, deck
  7b's shuttle repair (holding Use on the console stands in for the minigame) and the departure
  into `m4l1a-attrexian_station`. The shuttle's ramp needed `rotateX` moves to turn the entity
  about its own axes (fixed November 2026).
- Enterprise visits 3, 4, 6, 7 and 8 are driven whole, each into its mission (routes in
  [ENTERPRISE.md](ENTERPRISE.md#arenavm-status)). Visit 4 stopped for good after the grenade
  lesson, and started again if the game was saved and loaded between two lift rides: the bridge was
  set up afresh where the scripts expect it as it was left. Levels are now kept until
  `noIntermission` (fixed 25 December 2026).
- The grenade launcher threw every grenade at full speed, whatever the charge; grenades went off on the
  first thing they met, and the second fire did nothing. The charge, bounces, fuses and second
  fire now work as gamex86.dll has them, for every projectile that asks for them (the tetryon gatling
  gun's too); the Romulan disruptor's charge picks its projectile. The recorded routes had also held the
  trigger down without letting go, so a charged weapon hardly ever fired: with taps, a player who can die gets
  through visit 4's grenade lesson, 10 of 10 (fixed 25 December 2026).
- Mission 4: `m4l1a` is driven from its start to its exit into `m4l1b`
  (`scripts/drives/ef2/m4l1a-attrexian_station.drive`): the shuttle bay (lurkers, the crate stack,
  the fallen brace, the catwalk and its falling grates), the hallways, the cart puzzle and ride,
  the barricade, the escort, the decompression, the weapons locker and the lift. Flying
  lurkers left hanging where their flight ended, `getAngles` returning negative angles, and
  script-turned brushes blocking unturned were fixed on the way, then (November 2026) push
  triggers, breakable brushes fired by a trigger, characters stopped by player clips instead of
  monster clips (the cubby lurkers never came out), and the player stopping dead now and then
  on a slightly tilted floor (a rounding fault in the box sweep). The crates were never the
  problem: the climb is the stack at x -4440 to -4200, y 8780 to 9050, up to the brace's end by
  its hinge at y 8810. Lurkers don't knock the player back (no knockback is modelled). Past
  the bay it needed scripted turns of bound things to keep them carried (the cart's body left
  its rider behind), `suicide`, doors whose model has an origin brush opening on approach,
  the phaser's `regenammo`, `hurt`/`kill`, and the player held fast inside a character.
- The m1l1a and m1l1b drives were recorded (November 2026) as stopping at the lift and at the
  yellow forcefield on 9da9435 and later. Those runs had `ARENAVM_AIM=1` set, which turns the view
  to the nearest enemy and fires only with one in its sights, so the shots these routes aim with
  `face` (distribution node 2, the conduits, the tricorder on its panel) never landed; 0.9.2 stops
  at the same places with it. Run as their headers say, without it, both play to their exits on
  0.9.5 (checked with a fresh home folder, alone and with four runs at once). m1l1a also stood 30 s
  at `go 900 -950`: that waypoint grazes the corner of a wall (x up to 900, y -1028 to -956), and
  whether the player slid past it depended on a few units of where the step before ended; it was
  not Chang, who is 400 units away then. The route now passes at x 940.
- Doors close 3 s after opening (their `wait`, unless flagged to wait for a script), so a scripted route that reaches a door late or
  at an angle sticks on the frame; a player walking straight through does not.

## Reported by hand testing on 0.9.4, m1l1a (November 2026), fixed

Found with `ARENAVM_TRACE_ACTORS` and `ARENAVM_TRACE_STATES` while walking the player round
Chang and the drones, not on the drive's route.

- Teammates ran on the spot and could end up in the player. A walk held up (by a wall, a door,
  the 2 s before it gives up) kept its walking clip, and one that gave up, or was left behind by a
  new state with a standing behaviour (`HoldPosition` after `MoveRandomDirection`), kept it for
  good: Chang stood for 7 to 10 s in `walk`. A character's own walk also ignored the player, so a
  helper node or follow goal at the player's feet took it into the player's body, where the
  player was stuck; and a teammate the player walked into was pushed straight on, at walking
  speed, so in a corridor the player drove it ahead (500 units, held to a walk). Now a held-up
  walker stands in its resting clip, a character's walk stops 40 units from the player (arriving,
  if it was going to the player; distance assumed), a body the player is already inside doesn't
  hold the player, and a pushed teammate steps off the player's line first. In the same walk,
  Chang now never comes within 30 units of the player (528 of 1307 frames before).
- Drones walked on the spot. `Work` went to its node and was done at once, so the machine went
  CORE, PATROL, WORK every think (0.1 s), starting `walk` and stopping it each time. A drone at the
  end of a patrol chain (or one whose next node is missing, as `t1919`'s target `t1920`) did the
  same, and a patrolling drone stopped for a think at every node. One patrol (`borg_1_22`) crossed
  `forcefield_blue1`, which is `common/clip` (player clip only), and walked into it for 2 s, gave
  up and tried again: inline models stopped characters with player clips, which the world's
  brushes don't. Now `Work` plays the node's `setnodeanim` clip, faced its `angle`, for its `wait`
  (4 s with none, assumed); a walk to where a character already stands starts no clip; a patrol
  walks on along its chain without stopping; and player-clip-only inline models let characters
  through. Assumed, as nothing in the data says what the original does at a chain's end: the
  drone stands there.
- In the transporter room the team's weapons stayed, faint, after the team beamed out. A held
  weapon was faded with its holder but kept drawing below the opacity at which the holder is
  hidden (0.05). It now takes its holder's opacity, so it goes when the holder goes, and is
  removed with its holder (checked with captures before and after, 37 s into m1l1a).

## Found walking m1l1a as a hand tester would, on 0.9.5 (November 2026), fixed

- Walking back up the first corridor, the player was held up for 5 s by Chang, who stands there
  (`POSITIONAL_COMBAT_GOTO_COMBAT_NODE_FAILED`, at about (128, -780)); the player ended up on his
  head. He was pushed aside 26 units and then no further: a pushed teammate gave way only while
  within 34 units of the player by distance, but the bodies are boxes, so one half aside (26
  across, 27 ahead, 37 apart) still overlapped the player's line. Touching is now measured along
  each axis, so he steps on until the player can pass (2 s for the same 400 units, not 7).

## Found continuing mission 4 (November 2026), fixed

- A game saved during m4l1b's opening lift ride (the elevator rises 1184 units under the player)
  loaded with the player in the air over the empty shaft: the save keeps a moving platform where
  it was going, but kept the player where they stood, so they fell 3000 units to the shaft's
  bottom. The platform and
  its rider are now both saved where they are, and the move goes on after the load (checked: the lift
  passes the same heights as in a run that wasn't saved).

## Reported by hand testing, not yet investigated

- m2l2, once at 99.8 s: a panic, "min > max" in an f32 clamp. Not reproduced by rerunning the
  m2l2 drive. Every clamp in `src/` whose bounds come from a variable was checked; the likely
  cause is the frame time, which macroquad takes from the wall clock, so a clock correction can
  make it negative and every rate built on it (turning, leaning, zoom) clamps with crossed
  bounds. The frame time is now never below 0, and turning takes no negative or broken step
  (November 2026). A panic in the real loop now writes `crash-<time>.txt` (the panic, a
  backtrace and the debug dump's text) to `<home>/ef2/`, for the next one.
- ent-deck11 visit 3, Telsia's scene (from about 9.6 s, her lines from `cam2`): the shot looked down
  past the top of Munro's head. Scene cameras were cropped top and bottom on wide windows (fixed:
  the field of view now keeps the 4:3 height). What remains is the data: `cams/cam_igm3_deck11_2.cam`
  puts the camera at z 93, about Munro's head height (his mesh reaches 95), and he stands almost on
  its line to Telsia, so the shot is still over his head. Not compared with the original game.
- Secret map 3 (`ef2_minigame2`, the third button on the Secrets screen) didn't answer movement
  or look. The player did move: the level is played through fixed cameras that the script cues
  without freezing the player, and ArenaVM drew no player body, didn't turn the camera to `watch`
  the player, and didn't switch cameras because `getLastActivatingEntity` and `getTargetName`
  (which scripts compare with `"$player"`) didn't answer. Fixed (see OTHER_MAPS.md). Its pickups
  now spawn, are drawn and can be picked up (a spawner's `modelname` is read from inside
  `models/`, as the script names it; checked with a capture, November 2026).
- Secret map 4 (`zoo1`) starts the player over empty space: it is the map's own dense fog volume
  over the floor (see OTHER_MAPS.md). The gallery's pictures show their captions (their archetype's
  descriptions) while the tricorder's fire is held on them (checked in the real loop with a
  capture, November 2026).
- Secret map 5 (`secret3`): the tetryon's muzzle flash, beam and impacts draw (package 4 effects,
  checked with captures, November 2026).
- Secret map 6 (`testmorph`): Use speaks only for the faced character; eye level is consistent
  with the characters' size in the data (see OTHER_MAPS.md).

Each level note has its own status section with what its staged check showed.
- Watching the drives (November 2026): m1l1a's first phaser shot hit the wall lattice in front of
  distribution node 2, and the shot at power coupling 2 went low and left of it. The shots counted
  because they reached the node's damage trigger behind the lattice and the coupling's box, but
  they didn't look aimed. Fixed for m1l1a: drives have an `aim <targetname>` step that turns to
  the middle of what a shot hits on the target, and the node is now shot from in front of it.
  The view then stays on the target until a step turns it: the coupling shot was still left of
  centre because the player slid 6 units on from the walk while firing. All the routes' shots and tricorder uses now aim by name (November 2026).
- Fixed (November 2026): "the Borg elevator descended but the characters kept their height", in
  m1l1a's lift scene. Chang and Munro are warped 2 units over the lift floor with their AI off, so
  they don't fall and only stay on by being carried. The rider test probed exactly 2 units under
  the feet, which lands on the floor's top face, and rounding as the lift moved in small steps
  decided whether they counted as standing on it: at a live window's frame rate they were
  sometimes left floating at the top (and not in the slower capture runs, which is why it first
  looked unreproducible). A character now rides when the platform's top is anywhere up to 8 units
  under its feet. The scene's camera `watch`es `$fakeplayer`, which ArenaVM now makes (DLL_TASKS
  T-31), so it follows the riders down.
- Fixed (December 2026): what a script fires at an angle (`projectileattackentity` with a third argument) is
  lobbed so that it lands on its target, and goes off when it's due (gamex86.dll `0x101ddfcc`, `0x10211790`). It
  flew straight and fell short, so m8l1a's mortar never broke the bridge that blocks the way. In m6-exterior
  the enemy ships' photons fell short too, so the Enterprise could not be lost; now it is, in about 80 s, unless
  they are shot down.
- Fixed (December 2026): a door that toggles (`spawnflags` 32), fired a second time, closes. m8l1b lowers the
  pit's stairs as it starts and raises them once the leviathans are dead; they stayed down, so the level could not
  be finished.
- Fixed (December 2026): `func_fulcrum` platforms (m9l1b's floating crates, m11l2a's rocks) tip towards the player
  and right themselves, and `func_sinkobject` platforms (m11l1a) sink faster the longer the player stands on them.
  Both stood still. How they move is read from gamex86.dll (`script/platforms.rs`). Assumed: only the player's weight
  counts, and a sinking platform is pushed 60 times a second, as the original pushes it once per player move.
- Fixed (28 December 2026): the player stopped dead beside a pipe out of their reach, and could stay stuck, as on the way
  out of m1l1c's tunnel (issue #37). The player is round, but a curve's pieces were measured with planes made for a box,
  which stand up to 9 units further out at a corner; between two of them, where a pipe bends, no way was left to go.
  Brushes keep those planes: without them, most drops through m7l2b's broken floor ended on a ledge halfway down.
- Fixed (December 2026): a platform going down no longer takes the player into rock beside it, where they stuck fast.
- Two recorded routes meant for a player who can die don't get through reliably: `m4l1a` (the lurkers that burst
  beside the player, its steam vents, the chewers' explosions and its air running out) and `m1l3` (the boss). Both end
  the same way on builds from before the changes below. m4l1a finishes with `ARENAVM_GOD=1`; a player who can die, and
  stops to fight and dodges (`dodge 80`, `wary`), finished it once in three plays (25 December 2026).
- Fixed (December 2026): m8l2b's end lift now and then wouldn't let the player in. It stands in a ring of one-sided
  clip that is walked into through its back. The correction for tiny overlaps took a step that ended within a unit of
  the ring's face for one and set the player back, on every tick from then on: 412 of 1,025 starting points stuck,
  none since. Any one-sided curve could do it.
- Fixed (26 December 2026): since that fix, whoever rode a thing with a curved top sank into it as it rose: on
  m5l2b's pods, 55 units, too low for the leap at the end (missed in 5 plays of 5). A curve that itself moves face
  first into the player pushes them again; one they are walking out through still doesn't.
- Fixed (December 2026): m11l1a's tower snipers dropped through their towers, whose brushes aren't solid, as the level
  began, and shot the player from the ground. A character that hasn't moved keeps the footing it started with, as in
  the original, which looks for ground only under a character without any (gamex86.dll `0x10211130`).
- Fixed (December 2026): curves stopped people and shots from both sides. m8l2b's end lift stands in a ring of
  curved clip that faces inward, so nobody could step onto it. They now stop only what comes at their front, as
  Quake 3's do; that Elite Force II's own collision does the same is inferred from this map.
- Fixed (December 2026): a character standing still in a trigger as a script enabled it set it off. m8l2b's
  stalker scene is such a trigger, with Krindo in it, so it played as soon as the end room was cleared, with the
  player still outside. Characters touch triggers only as they move (gamex86.dll `0x1011ab3c`).
- Fixed (December 2026): projectiles that take damage can be shot out of the air (gamex86.dll `0x1035aef8`).
- Fixed (December 2026): the player stuck in mid-air at an edge, seen at m3l2's first crawl tube
  door. Jumping there caught Alice's ledge grab, which EF2 doesn't have (its player has no such
  states or clips); only Alice grabs ledges now.
- `m4l1a` is harder since enemies dodge, group up and come out of cover as their scripts say
  (December 2026): two of six replays from the bay save reach `m4l1b`, four of six before. The
  deaths are in several places (the cart ride, the locker hall), each bite as before.
- Fixed (December 2026): creatures never fired their own projectiles, because the clip event that
  does it (`proj`) wasn't handled. Seen since in m4l1a: lurkers spit (3 a hit) and chewers shoot
  (15 a hit, `hitdamage` in `projectile-chewer.tik`). The large bugs, the snake, the stalker and
  the commander use the same event and haven't been watched. The m4l1a route
  was written when chewers couldn't shoot, and three of three replays died; it now shoots the one at
  the cart's derail at once, and six of six from there lived. The Attrexian it escorts (100 health)
  was killed in all six, by the chewers at the pipes, so the weapons locker stayed shut; the script
  allows for that. Played on to the end (six seeds), three reach `m4l1b` and three die.
- Since characters flinch only as often as the game's own rules say (December 2026, see
  [ENEMIES.md](ENEMIES.md)), fights are harder: from `m4l1a`'s cart none of six replays reaches
  `m4l1b`, five dying around the window and the blown door, where the route arrives short of health.
  `m2l2` loses two of six (one of six before); `m3l2` loses none of six, though one run missed a
  crouch-jump at 83 s, before any fight, and got stuck. The m4l1a route now shoots with the burst
  rifle as soon as the decompression panel is pressed and heals at the console inside: from the
  escort on, two of four replays reach `m4l1b`. The other two died at the blown door and on the way
  back from the locker, which is still shut, its Attrexian dead.
- Fixed (December 2026): scripts that change one part of a vector (`point_x = ...`) changed a
  separate variable instead, so the vector stayed as it was (18 scripts: camera paths turned to
  face somebody, fly-ins, tripwires, turrets, m1l3's and m9l2's bosses). `arctandegrees` took only
  the first of its two values, a loaded camera path was one entity where the scripts expect one per
  node, and `scale` was ignored (over 200 uses in 36 scripts: ships and planets that grow or
  shrink in scenes, larger aliens, explosions). Seen working in m1l3 only; the other levels haven't
  been looked at since. That a model definition's own `scale` doesn't size its effects is assumed.
- Fixed (December 2026): level surfaces, props and characters were drawn from behind as well as from
  the front, so a scene camera placed behind a wall or console filmed its back (m8l1a's shuttle
  scene, where Korban speaks). Only the side a material's `cull` asks for is drawn now, as in the
  original; terrain is turned to the side its stored normals point to. Pictures of 14 levels in
  three directions, before and after, lost nothing; the rest haven't been compared. Alice's data
  still draws both sides, untried.
- Fixed (December 2026): the surfaces each BSP leaf lists were read with the first index and the
  count swapped (this game stores the count first), so what was drawn from a place was mostly wrong:
  usually far too much, and other rooms showed inside skies (a dark box and the swamp's rocks in
  m8l1a's opening space shot).
- Fixed (December 2026): `$world.farplane(0)` turns the distance fog off (m2l2, m7l2c, m8l2b); it
  used to stay. `farplane_cull` is still ignored: what it leaves out is all fog-coloured anyway.
- Fixed (December 2026): things on a path (`followpath`) turn. They kept the heading they were placed
  with, so m4l1a's shuttle flew its opening scene backwards. They take the angles of the path's nodes, or
  face the way they go (`normalangles`), or keep their own (`ignoreangles`), go round for good (`loop`) and
  start the `thread` of each node they reach (gamex86.dll 0x102e5c10, 0x102e6394). A character's model
  put up as a prop (m4l2b's flying chewers) goes along its path like any thing, at the path's speed,
  where it used to walk; `waitfor` waits for the end of the path. Seen in m2l0,
  m4l1a and m10l1; the chewers, `loop` and node threads are only unit tested or unwatched. Assumed:
  below 1 unit a second a thing keeps its heading.
- Fixed (December 2026): the models some path nodes name for the map's editor are no longer drawn
  (gamex86.dll 0x1018c546). m2l0's fleet flew along rows of copies of its own ships, and ent-deck7b has seven such nodes.
- Fixed (December 2026): a `script_origin`'s `angle` doesn't turn it, only its `angles` do (gamex86.dll
  0x102dfd48). m2l0's ships, bound to origins with one, flew backwards.
- Fixed (December 2026): characters hear shots, pain and explosions (see `ARENAVM.md`); mission 10's guards
  patrol, search and raise the alarm rather than going straight to combat. Played with and without
  hearing, six of the drive routes were no harder overall; m2l2 was lost once in two tries with it
  while the player stood still in the open. Borg drones going back to their alcoves isn't watched yet.
- Fixed (December 2026): scripts' `attack` was ignored; the level scripts use it over 150 times.
  In m5l2a the team turns on the turrets it is sent against and fires at them.
- Fixed (December 2026): the player's team never fired from a combat node, in any level: its state watches
  the enemy for a time of 0, which means without end (gamex86.dll `0x1005701c`) and was taken as over at
  once. A shot at a thing (a turret in its trigger) is clear if it gets to the thing's box.
- Effects made by scripts and spawners (December 2026): `fx/*.tik` definitions have no skeleton, so they
  never appeared; the campaign's scripts name them 375 times. Explosions, sparks and beams now show.
  Seen in m2l0 (Voyager's phasers, and the Borg scanner blowing up arm by arm); other levels'
  not watched yet. The effects maps place themselves (about 900: steam, sparks, fires, energy beams)
  run too. One picture was taken of each of the 76 kinds (December 2026): those running at the level's
  start and in view look right, and many wait for a script to show them, so those were not seen. Lens
  flares show (`flare.rs`): seen on a Borg's eyepiece in m1l1a and m5l2b's tripwires, not yet on Romulan
  rifles or `fx-sun`. Assumed: they fade out over 2,048 units, their size is a share of the screen's
  height, and one on a character shows only while it points at the view. Not done: the flares of `dlight`
  lines, `fullfade`, and flares inside sky rooms, and effects whose
  particles are effects themselves (`fx-electricitymesh-wide`, three over m5l2b's pit). m5l2b's armed tripwire beams hurt (`traceattack`).
- Fixed (December 2026): triggers' `spawnflags` were guessed wrongly. About 110 touch triggers meant for
  characters answered to the player too (the USS Dallas's small doors opened by themselves, where the player
  should use the panel beside them), 58 push volumes pushed the player that shouldn't, triggers for flying
  script objects never went off (m7l1a's bridge, seen blowing up in a staged run) and `trigger_hurt` did no
  harm. Flames, steam and burning halls now hurt: 10 every 0.2 s unless the map says otherwise. The drives for
  m2l2, m3l1b, m3l2 and m4l1a wait for the jets and use the panels. Not done: projectiles setting off or being
  pushed by triggers, and `touchtriggers 0` (m11l3b's boss).
- Fixed (December 2026): `trigger_EntryAndExit` never ran its `entrythread` or `exitthread` (20 in eight levels:
  m5l2b's and m10l2a's room groups, shuttle doors on deck 7 and in m8l1a, m3l1a's door panels, m11l2a's last
  lift). Seen in m5l2b, whose tripwires now arm and kill in half a second; the others not watched.
- Fixed (December 2026): lights that scripts switch, fade or make flicker (24 or so maps) were missing altogether.
  Terrain and models baked into the map follow them too. Some door lights' red and green are stored alike
  on such surfaces (m10l1 and others), so there both show the same mixed colour.
- Fixed (December 2026): gravity paths (`info_grav_pathnode`) did nothing, so nobody was drawn to
  the breach in m6-deck8. Seen there: standing still kills in 3 s, running past reaches the force
  field. m7l1b's fan draws the player in, and m4l1a's broken
  window takes whoever strays towards it (its escape panel is out of reach of the pull). Assumed: the pull is
  added 20 times a second, and legs push against it with Quake 3's figures. In a save made before
  this, a path stays off until a script next sets it.
- Fixed (December 2026): a creature pressed against a shut door spat through it, because its mouth
  was already on the other side (m4l1a's lurkers, which follow the player from the shuttle bay). A
  shot now starts on its shooter's side of what is between (assumed; the original wasn't checked).
- Fixed (December 2026): muzzle flashes, projectiles and effects lit nothing around them.
- Fixed (December 2026): the Klingon boss rig had twice its armour, and gained more at every load. A character whose
  AI came back on began its machine again at START; the original's machine waits in its AI_OFF state and leaves by
  that state's rules (gamex86.dll `0x100c97dc`). That is START in 85 of the 86 machines, but AUTO in the rig's.
- Fixed (December 2026): m10l1's guards kept ignoring the player after the alarm. The script turns a whole group with
  `groupactortype` (gamex86.dll `0x100bc5d8`), which was ignored; mission 9's and 10's state machines use it too.
- Fixed (December 2026): the player could be killed during m11l1a's closing scenes, by the battle round the place
  they stand. A stand-in (`fakeplayer`) plays their part there, and meanwhile the original makes the real player
  hidden, held still and not solid (gamex86.dll `0x10299db4`), so nothing aimed or thrown finds them.
- Fixed (December 2026): when a stand-in's scene ended the player was left where they had been. The original puts
  them where the stand-in stands, facing as it does (`removefakeplayer`, gamex86.dll `0x1029a1c4`). m11l3b's opening
  moves it past a bridge that then falls; the player went down with the bridge into the lava.
- Fixed (December 2026): a group's death thread (`groupdeaththread`) was kept by each member. It is the group's
  (gamex86.dll `0x100bb4a0`, `0x1023d4ec`): m11l3a's steam vents never went out, as its quadrupeds had changed group.
- Fixed (December 2026): mission 11's Federation ammunition never beamed in. Its spawners have a sparkle for a
  `model`, and an entity with an effect's model was made an effect, so firing them did nothing. A spawner now stays
  one, isn't drawn, and makes its `model` when no `modelname` is given (assumed). Their script also makes the
  ammunition hidden; what beams in is shown (assumed: gamex86.dll's `hide` only stops a thing being drawn, and what
  draws it again wasn't found).
- Fixed (December 2026): a door a script removes (`remove`) or makes `notsolid` went on blocking the way, unseen.
  m11l1a's barricade couldn't be passed once shot open.
- Fixed (December 2026): the player got stuck on stairs with 20-unit steps (m10l2a) and had to jump up them. The step
  height was Quake 3's 18, an assumption. The original tries 33 units, then 16.5, and keeps what gets farther
  (gamex86.dll `0x101879d0`). Not copied: it also steps in mid-air, and takes a step that gets nowhere farther
  than sliding along the wall would.
- Fixed (December 2026): m9l1a failed its mission five seconds in. Characters had one thought as a level loaded,
  before its script's first step had said who is a friend, so the neutral mercenaries turned on another
  character and the mission failed. Any level whose script changes sides or turns AI off at its start had it.
- Fixed (December 2026): the view was solid orange at the start of m8l2a. Shader layers that fade by the angle
  they are seen at (`alphaGen viewDot`, `oneMinusViewDot`) were drawn at full strength: forcefields, academy
  glass, visors, the Borg boss's shield. The angle is taken as `dot`'s, from the surface to the eye (assumed).
- Fixed (December 2026): `putawayweapon`, `deactivateweapon`, `disableuseweapon` and `giveweapon` did nothing. The
  player held a tricorder in Krindo's cell and in m9l1a's bar, and got no bat'leth for the duel there.
- Fixed (December 2026): m1l1b's plasma conduit exploded several times a frame from the first shot on, killing
  a player who came near: its own explosion hurt it, and that set it off again. An explosion a script placed now
  sets each thing off once; shots still do every time (assumed: how the original stops it wasn't found).
  `allowattackfromotherscriptobjects ( 0 )` (m5l2a's turret triggers) keeps such harm off altogether.
- Fixed (December 2026): viewscreens that show another camera (`portal_surface`, `portal_camera`, the script's
  `target` and `locatecamera`) were black. Seen working: the Romulan general in m12-end, Krindo in m6l0-attack,
  Inigor in m8l2a. Their view has no sky, sprites or fog; `roll` is ignored and the picture kept upright (assumed).
  m5l2c's two and the bridge between missions haven't been watched.
- Fixed (December 2026): effects that brighten what is behind them (`GL_DST_COLOR GL_ONE`: plasma balls and their
  bursts) stayed at full strength until they vanished; they now fade as they are told to (by their colour, assumed).
  The m9l2 rig's shots still white out the view for a moment when they burst on the player; not compared with the
  original running.
- Fixed (December 2026): characters now prefer whom a script tells them to (`sethatemodifier`: m4l1a, m4l1b, m4l2b,
  m5l1b), choosing by distance divided by that figure, as the game does. The game's code to add the harm each
  enemy has done throws its sum away (gamex86.dll `0x1010f985`), so harm doesn't count there either. Not done: characters
  flagged `updatehatebasedonattackers` spread out over their enemies instead (`0x10110a94`). Tested on fixtures, not watched in those levels.
- Fixed (December 2026): the Klingon boss in m9l2 never folded up at his dock to scan, nor fired his missiles after
  a charge: scripts tell him to with `setbehaviorpackage`, which did nothing (gamex86.dll `0x100bb838`). Checked
  with the level's own `testScan` and `testBoost`; the whole fight hasn't been played.
- Fixed (December 2026): scene cameras and things on paths (shuttles, ships) ran through every node of their path
  and too fast. The game bends them past the nodes on a B-spline that starts and stops gently: a path of n nodes
  takes n + 1 steps, not n - 1 (gamex86.dll `0x1018b204`). About 400 of the 715 camera files have more than one
  node. `orbit` works too (the ends of m10l2b and m6-exterior's fall); its camera isn't kept out of walls.
- Fixed (December 2026): a script function that declared a name twice got two variables, the second one empty,
  so parameters declared again lost their values: the routing puzzle never saw its signal, and
  `disconnectAllPathNodesInGrid` (m7l1a, m11l3b) and m10l2a's crate beam-in ran with nothing.
- Not a fault: m2l2's holodeck fades in with its floor at the player's feet, so Korban looks sunk in it for two
  seconds if the player ends the last fight on something higher (the script places it so).
- Fixed (December 2026): m10l2a's laser tripwires never raised the alarm (`traceHitsEntity`). In play, the
  alarm sounds within half a second of stepping into one, and Romulans beam in.
- Fixed (December 2026): a `viewmode` written in a map was ignored, so tripwires (m5l2b, m10l2a) and weak-wall
  marks (eight levels) always showed. They show only in their tricorder mode now, and after loading a save.
- Fixed (December 2026): `$player.turn` did nothing and `$player.getangles()` was always zero, so m2l2's
  lifts and holodeck left the player facing the wrong way. Unit tested only.
- Also since December 2026, not looked at in play: `threadname`, `terminate`, `killclass( "Actor" )` (m10l2a's
  briefing), `getvelocity`/`setvelocity` (flyers landing), `rotateTo`/`rotateYUpTo` (the short way: assumed).
- Fixed (December 2026): on Easy, m7l1b's generator could never be worked, so the level couldn't be finished
  (`becomeModBarInSkill`). Holding the tricorder on it for 2 seconds does it there, as in the original.
- Fixed (December 2026): `setTargetType` was ignored. The bug queen, m9's knife Nausicaans and m11's rebel grenadiers
  and snipers now take on the player alone, and m9l1a's Gonzales nobody (gamex86.dll `0x1010f054`).
- Fixed (December 2026): characters fought from the nearest spot in a straight line, even the one they stood on
  or one a teammate held, and took cover where the enemy could see them. In m5l1b Chell could keep choosing
  a spot with no shot at the bug queen. They now choose as the original does (DLL_TASKS.md, "Fighting nodes").
- Fixed (December 2026): since the player got their true width, a teammate in the way stopped them just short of where
  it would begin to step aside. Chang could hold the player up for a second in m1l1a's corridor.
- Left out, as nothing shows in play: `not_allowed_to_kill` (fails the mission when the player kills Krindo, whose
  `killthread` does that already), `scriptSlave_explode` (one point of harm behind m3l1a's secret wall) and
  `setEnemyTargeted` (a targeting look, set on m11l1a's snipers 0.1 s before they die).
- Fixed (December 2026): `key` did nothing, so m7l1a's viewmode door said nothing when used. It now says
  what is needed, and takes the tricorder out if held. A level's `centerprint` messages were kept but never
  drawn; they are now. `newline` only writes to the original's console, and is accepted as such.
- Not done: `max_inactive_time` (DLL_TASKS.md, "Losing an enemy"). Only weapons count as a held `key` item.
- Fixed (December 2026): `spawn` given a model's file in place of a kind of entity made an empty entity.
  Seen in captures since: m11l3b's serpent dying, the lurkers round Chell when m3l2's timer runs out, and
  the sparks and explosions of m8l1a's crash. m5l2c's replacement cannons are made (from the trace only).
  Not seen: the smoke of damaged flyers (`global_flyin`) and secret2's fighter blowing up.
- Fixed (December 2026): `isActorAlive` always answered no, so scripts took living characters for dead
  (m10l1's hound conversation, m11l3a's quads and turrets, m11l3b's taunting leader), and
  `disconnectPathnodes` / `connectPathnodes` did nothing (m2l2's locked door, m6 deck 8's catwalk,
  m7l1a's and m11l3b's broken bridges). Two characters within 1024 units with nothing between them still
  walk straight at each other without using nodes, so a gap can stop one at its edge. Unit tests only;
  not seen in those levels.
- Fixed (December 2026): hidden characters didn't think (in gamex86.dll `hide`, `0x101f1d00`, only stops
  the drawing); `WatchEntity` told to end with its clip didn't; `removeActorsNamed` (missions 3, 4, 7 and
  11) removed nobody; characters that can `fly` fell. Together they kept m11l3b's serpent from fighting.
  Assumed: a hidden character's clip events are dropped, but for those that change the character itself.
- Fixed (December 2026): m11l3b's Romulan leader wasn't drawn, as his TIKI names its clips' folder with a
  leading slash.
- Fixed (December 2026): slow motion (`time_scale`, at the end of m11l3b) ran at full speed; `endpath` left
  things on their paths; `animateonce` and `setframe` did nothing (the dead Borg boss stood up); and flyers
  crashing in m6 hurt nobody (`doradiusdamage` from a script). The cameras that circle something (`orbit`) came after.
- Fixed (December 2026): boss health bars, rescue timers and gauges never showed, and Chang's life in m1l1b never ran
  out (`updatebosshealth`, `maxbosshealth`, `addhud`, `removehud`, `setstat`, `addhealth`, `maxhealth`); scripts that
  ask whether someone is near enough (`iswithindistanceof`: m5l2c, m6, m7l1a) always heard no; and
  `killalldialog` did nothing. Assumed: an enemy's bar shows once it has someone to fight. The tricorder's
  puzzle screens, put up the same way, came after (T-40).
- Fixed (December 2026): a character's kind was the first `name` in its definition, which is the kind it is made
  from, so `notifyothersatdeath` told every Attrexian man rather than those of one kind. It is the last one.
- Fixed (December 2026): holes in terrain were filled in. A tile's own triangle list leaves out what the map cut
  away and alternates its diagonals; every tile was built whole instead, so unseen ground blocked places under
  hills in some 20 maps. m11l1a's quadruped hung in the air inside its corridor and fought from behind its door;
  it now drops, is shoved out as the doors burst, and charges.
- Fixed (December 2026): what an animation tells its own character (`hide`, `remove`, `takedamage`, `gotostage`…)
  was dropped, so a lurker blown apart stayed in the air, still spraying (m4l1b's rescue scene). `radiusattack`,
  `damageenemy` and `spawnactor` did not exist: Idryll elites' special attack now hurts (seen in m8l1a). The
  quadrupeds' and the bug females' uses have not been seen working yet. Not done: the knockback of the first two,
  and `spawnactor`'s ring of places when it is given no offset.
- Fixed (December 2026): a character's model that a map puts up as a prop (`script_model`: the dead official of
  m4l1b's failure scene, m5l2b's lurkers in tubes) was given a mind and could wander off.
- Open: in one m3l1a replay of eight, something lifted the player 150 units off the cargo bay floor near
  (560, 758) and dropped them between crates at (615, 567), where they stayed boxed in. Not reproduced.
- Open: the queen bug (m5l1b) swings the way her mouth points, as the original's code says, and the swing passes
  some 30 units over a standing player at the range she uses it. Her spat goo does hit. Whether the original
  bends her neck towards the player as well is not known.
- Fixed (December 2026): every melee attack reached 128 units, whatever its data said. Swings now have their own
  width, height and length (`meleeParms`, and the `melee` clip event's vector), from 50 units for a Borg's fist to
  512 for the bug queen, and one that lands runs the attacker's `meleehit` thread. Bonesaw in m9l1a, who stands
  128 off, never landed a blow. Assumed: the sizes are half the box's, characters swing the way they face, and
  only at their enemy.
- Fixed (December 2026): weapons in characters' hands had all their parts drawn at the hand: knives floated by the
  head, rifles were turned on their side, Idryll gauntlets sat across the arm, and muzzles were at the wrist. They
  are held as their `idle` clip starts.
- Fixed (December 2026): mercenaries, guards and Idryll who move while they fire (`MoveRandomDirection`'s sixth
  argument) walked where they were going. They keep facing their enemy, and step sideways or back away in
  their weapon's own clips. Seen in the character log in m9l1a, not yet on screen.
- Fixed (December 2026): a player something solid moved into, or turned solid around, could be stuck for good
  (once in m3l1a, at the gravity unit, probably in one long frame). They are pushed out now.
- Fixed (December 2026): bits thrown out by hurt and dying creatures, impacts and explosions were flat squares of
  their model's texture, and gave off no spray of their own. They are drawn as their models now, always at
  full brightness, and leave their splats where they bounce (`bouncedecal`).
- Fixed (December 2026): nothing shook the view. The maps' 46 `func_earthquake`s, scripts and definitions
  now do. So do the player's own shots, as each weapon's
  definition says.
- Fixed (December 2026): blasts went through walls, hurt whoever fired them in full, left breakable things
  alone, and did nothing if the explosion gave no radius.
- Fixed (December 2026): characters stand on scripted `moveclip` brushes, which stop them as well as the
  player. Munro left m4l1a's shuttle along the hangar floor, through its ramp.
- Fixed (December 2026): scene cameras tilt (47 `.cam` paths and a few `.cin` cameras do), and take on
  the `fov` and `watch` of each path node as they reach it, over the node's `fadetime` or 0.2 s
  (gamex86.dll 0x1018e5d4, 0x10190766). Most of m4l1a's and m4l2b's opening shots had been too wide.
  Assumed: the first zoom of a scene starts out right instead of changing from the player's view,
  and a camera turns to what it watches at once. The node targets haven't been seen in play.
- Fixed (December 2026): rain and snow (`$world.weather`) fall in the levels whose scripts ask for
  them. Rain was looked at in m7l1a, m7l2a, m8l1a and secret2; snow only down the open shaft m10l2b
  starts in, not yet out of doors.
- Fixed (December 2026): models fixed to characters (`attachmodel`) show: the Idryll's arm shields
  and bucklers, with their opening and closing, the Hazard Team's eyepieces on mission 1, and what
  scenes put in somebody's hand. Seen in m1l1a and two mission 6 levels; the opening and closing,
  mission 8 and the hand props haven't been looked at. Their fade times aren't acted on.
- Fixed (December 2026): the secret crate creature of m7l1b was missing altogether, as a character
  with nothing of its own to draw wasn't loaded. It now fights and dies, made of the crates on its
  bones (`attach`). Reached by placing the player there; finding its five switches wasn't played.
- Fixed (December 2026): a Predator that chose its second claw attack stood still for good
  (`BEHAVIOR_DONE` is true in a state that starts no behaviour, gamex86.dll 0x100f02cc).
- Fixed (December 2026): hits on whatever has a `bloodmodel` throw out its effect (gamex86.dll
  0x102f29a4, 0x102f2134), which nothing did before. The splashes on walls aren't done.
- Fixed (December 2026): `playerviewangles` turns the player (level starts and after some scenes).
- Not done: `drunk` projectiles fly straight, and an explosion with `radiusdamage` but no `radius`
  (lurker, chewer) harms only what the projectile hit. What the game takes as the radius then isn't
  known.
- Fixed (December 2026): a character whose `model` a scene changed kept its old body as well, still in
  its last pose, inside the new one: Munro's hazard suit came through the back of his Romulan disguise
  in m10l1 and m10l2a. Eight levels' scenes change a model. The gun its old body held stayed too.
- Fixed (December 2026): `displayeffect FadeIn`/`FadeOut` did nothing, so m10l1's informant, made
  invisible for her entrance, was missing from the whole conversation.
- Fixed (December 2026): `warpto` a path node left a character facing the way it had been.
- Fixed (December 2026): the curved parts of doors and script objects weren't solid. Ten doors and some 480
  script objects have such parts: the player walked through the bars of m7l1b's sewer gate.
- Fixed (December 2026): the use key opened any door near the player, including some 200 that only a
  panel or a script should open. It now opens plain doors only, as the original does.
- Fixed (December 2026): bodies lay where they fell for good. They now dissolve, fade or beam away as
  the original's do, and phaser, disruptor, photon and sniper kills vaporize.
- Fixed (December 2026): the use key worked every switch within arm's reach at once. m3l2's bridge door
  has a button on either side, near enough for both. It now works the one faced.
- Fixed (December 2026): exploding crates and barrels (`ExplodeObject`) did nothing when shot, in 12
  campaign levels. They now go up with a blast (120 damage unless `dmg` says otherwise) that sets off
  others near them. Those marked `make_static` (m2l1, one multiplayer map) are part of the map and
  still don't.
- Fixed (December 2026): m5l1b's queen could not be hurt, so mission 5 could not go on. Shots only met a
  box the size of a person at her feet; they now also meet a character's body as it is drawn.
- Open: that box, 32 x 32 x 80, still counts for everyone, so a shot just over a small bug or a lurker hits it.
  Teammates aim at a height that relies on it.
- Fixed (December 2026): about 10 frames a second on m5l1b's roofs, and wherever a character kept after
  something it had no way to. Nodes found to have no way between them are now remembered.
- Fixed (December 2026): push triggers only felt the middle of a body, so bugs dropped onto m5l1b's
  ledges stayed there.
- Fixed (29 December 2026): a push trigger of m11l3a, m11l3b and m7l2b pushed the player a second time from a
  place where nothing is drawn, twice as far from the world's origin as the trigger (issue #64).
- Fixed (25 December 2026): a character blown off the ground by a push trigger stopped in the air where the
  trigger ended, so m5l2c's second basher fell into the trench in about one entrance of three and its
  locked exit stayed shut. Thrown characters also fell too fast, by two rules at once.
- Fixed (December 2026): the gas vents of m5l2a, m5l2b and m7l2b could not be welded, so mission 5 stopped
  there. Shots passed through everything hidden; hiding only stops a thing being drawn, and what is solid and
  waits to be harmed is now hit. Hidden characters are still left out.
- Fixed (December 2026): curves that only stop the player, such as the clips round m5l2b's canisters and many
  of the Enterprise's wall panels, stopped nothing. What a curve stops now goes by its contents, as for brushes.
- Fixed (December 2026): a loaded save stopped everything that followed a path, such as m5l2b's hanging canisters,
  and finished every scripted move at once, half turned if it was turning. Moves and paths now go on from where
  they were. A save made before this still holds them stopped; load an earlier one or start the level again.
- Fixed (December 2026): a loaded save lost some of what play had set. Eight characters and effects in five levels
  came back at the wrong size (`m11l1a`'s commander, `m1l3`'s Borg boss), and collision boxes set by scripts, items
  dropped in play, transporter beams, trigger states, fades and the letterbox were lost. `--arena-save-check` now
  compares these and fails when a level differs.
- Fixed (December 2026): whoever landed on a moving platform hovered a few units over it, unable to walk or jump
  until it stopped, and a platform carried them straight through walls. They now stand on it, and a wall holds
  them while it goes on (m5l2b's pods and canisters need both).
- Fixed (December 2026): shots stopped at the clips of moving things as if they were solid, so the vents of
  m5l2b's gas towers couldn't be welded, and in m6's bridge battle nobody could see or hit anyone across the
  rail (`seperationclip1`), so it never ended. They now pass what the game's own shots pass (gamex86.dll looks for
  solid and `0x80000`): `moveclip` lets them by; `clipall` and force-field glass don't. In the level itself every
  clip that isn't solid still lets shots by, `clipall` too, which that mask says should stop them.
- Fixed with a guess (December 2026): m5l2c waited for ever for Chell to reach the first console, so the second
  wave of turrets never came. The script wants them within 64 units of a point 68 over the floor there, and the
  original too measures from the feet (`isWithinDistanceOf`, gamex86.dll `0x101eb8b4`); what lets it pass there
  isn't known. A character is now also near when the middle of their body is.
- Fixed (December 2026): the game slowed to a crawl wherever a viewscreen or a window onto another place was in
  sight (m5l2c's turret chamber and gallery): macroquad gave every render target a copy step, done after every
  draw call. Our copy of it now does that only for multisampled targets.
- Fixed (December 2026): gauges had no health (actors nobody sees, with a vertex model: `chell-activitity-gauge`,
  `enterprise-e-healthbar`). In m5l2c the mission failed at the first hit on Chell instead of the fourteenth, and
  no bar showed (m6-exterior's script keeps its bar off). That their AI runs from the start is assumed, as m5l2c's script turns it off first.
- Fixed (December 2026): shots and swings hit characters a script had made `notsolid`. m6-exterior's
  saboteurs, which are never quite dead, stopped every shot as they drifted away. They now go through; the
  scripts count on it elsewhere (m11l3b's serpent is solid only while it is up). Blasts still reach
  such characters, as nothing read so far says they shouldn't.
- Fixed (December 2026): shots and sight stopped at the box around a prop, even where nothing is drawn. An
  Idryll of m6-deck8's hallway stands inside a wrecked hall section and couldn't be hit, so Tuvok never opened
  the way on. They now meet the prop's mesh; people still meet its box (m5l2b's pods are ridden on it).
- Fixed (December 2026): `script_model` props with spawn flag 1 were solid, and a prop's box took in surfaces its
  definition hides. Either blocked the first corridor of m6-deck16 with wreckage you should walk under or through.
- Fixed (December 2026): in m6-deck8's hallway, an Idryll of the second pair killed within 0.05 s of beaming in wasn't
  counted, as the script gives it its `killthread` only then, so Tuvok never opened the door. A character who died with
  no death thread now runs the one named afterwards, once. Assumed: how the original treats this isn't known.
- Fixed (December 2026): in m6-deck8's hallway, nobody could pass Tuvok's door if the player stood near the panel
  beside it while he walked there. His walk stopped 40 units off the player, which counted as arriving, and he then
  stood 16 to 24 units short of his node for good, before the doorway; he can't be pushed. A character kept off a node
  by the player now walks the rest of the way once they have moved. Assumed: how the original treats this isn't known.
  The doorway is 72 high, so a player has to crouch through it; the recorded route now does.
- Fixed (December 2026): m7l1a couldn't go on after its first three aliens: one starts under a duct's roof, too low
  for the person-sized box every character moved in, and hung there. Characters now have the height their
  definition gives them, up to a person's. The duct the player then takes was impassable too: the crouched body was
  54 tall (a guess) and is 49 in the original, which just clears its ramp.
- Fixed (December 2026): the player was 15 wide to each side and square. As in the original it is now round and 22 to
  each side (gamex86.dll `0x10189600`), so gaps the original keeps shut are shut here too.
- Fixed (December 2026): m5's small bugs stood still for good. Their state machine has no `START`, and they began at
  its first state, `SCRIPTED`, which has no way out; `statemap`'s machines begin at `IDLE` (`0x100c6b24`). They, the
  explosive ones and the commander also never leapt: `LeapToEnemy` did nothing. It now lobs them at their enemy.
  Assumed: a leap keeps the clip its state names, so small bugs bite on the way.
- Fixed (December 2026): Use did nothing to a thing a script had hidden, so the player's half of m7l1a's two-person
  power switch never worked. Hidden things that are still solid now answer it, as they do shots.
- Fixed (December 2026): a doorway whose second leaf has no name opened by half (m7l2a's junkyard, m10l1, m10l2a,
  m11l3a). Doors that touch now open together, unless one has `spawnflags` 4 (inferred from the maps).
- Fixed (December 2026): aliens launched by `globalFlyin_SpawnLaunch` fell where they were launched, from 23 to
  25 December: their flying likeness had become a live character.
- Fixed (December 2026): spawners set off whatever their `target` names, and `func_spawnoutofsight` made its character
  even in plain sight. m11l3a chains three of these in a row, so up to six turrets came where its script counts two, and
  more with every wave. Now a spawner only spawns, and an out-of-sight one does nothing while the player has a clear
  line to its spot or, with `checkFOV`, has it in view (gamex86.dll `0x1030ae0c`; a field of view of 80 is assumed).
  It also changes m4l1a, m4l1b and m8l1b, the other levels that use them.
