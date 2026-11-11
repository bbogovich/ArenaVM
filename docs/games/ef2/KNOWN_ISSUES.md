# Elite Force II: known issues

Gaps found while writing the level notes (November 2026), grouped by what they block. Most were
found by reading the scripts and ArenaVM's source and by the staged checks, not by playing, so
treat "blocks" as "the scripts suggest it blocks". The engine-wide list is in
[ARENAVM.md](../../../ARENAVM.md#known-gaps).

## Blocks the campaign

| Gap | Effect | Where |
|---|---|---|
| m7l1b's script has a typo in four functions, which don't compile | The team reunion and the gate after the basher pit | m7l1b |

## Gameplay

| Gap | Effect |
|---|---|
| Every surface layer in view is a draw call | Busy views of secret1 (over a thousand calls) run near 40 fps at Retina resolution; training3 runs near 90 |
| Tricorder minigames | Puzzles are solved by holding Use near them or holding the tricorder's fire on them for their time; the modulation, keypad and routing minigames don't run. The scan shows a thing's archetype descriptions; radar and the screen skins do nothing |
| Adaptive armour (`armor "AdaptiveArmor"`) | Not modelled, and its rules aren't in the data: m1l3's boss falls to the i-mod in about 15 s and its nodes are never needed. Checked again (November 2026): the only mentions are the bare `armor "AdaptiveArmor"` line in `models/aidata/Borg/borg_aidata.tik` and `borgboss_aidata.tik`; `global/gameplay.gdb`, the `.st` files and `m1l3-borg_boss.scr` give no resistances, adaptation rate or tie to the nodes, so any rule would be invented |
| Charged weapons | The grenade launcher and disruptor play their charge clips while held and fire when let go, but the charge time doesn't change the shot |
| Weapon effects | Beams, muzzle flashes, impacts, projectile trails, explosions and marks are drawn from the weapon, projectile and explosion definitions. Dynamic lights and swipes aren't; model temporary effects are drawn as sprites; grenades and torpedoes show only their trails |
| Skies | Sky rooms, their models and the script's sky camera are drawn, with `$world.farplane` fog. `skyalpha` and other render effects aren't run; maps that hide the sky behind `textures/common/sky` with no sky camera (m5l1a's opening) show black there |
| Transporter effect | The beam is drawn over the fading character with the game's `transport` shaders; which shader a kind (`Federation`, `Idryll`...) uses is matched by name, and the beam sound and particles aren't played |

## Found driving the real game loop (November 2026)

`ARENAVM_DRIVE` plays a level through the real loop from a list of player actions; the routes
are in `scripts/drives/`. Training 1 to 3, m1l1a and m1l1b play to their exits that way, with no teleports.
What a drive could not do as a player:

- Training 1's crouch-jump crates and training 3's night-vision cave were first teleported over;
  both are now played as a player would (the routes, not the engine, were at fault: see the
  level notes).
- `m1l1a-borg_sphere`: power coupling 1, which drops `forcefield_green3`, sits in a shaft reached
  only by crawling through the hole the plasma conduit by Chell's cell leaves; effect emitters there
  were solid and blocked the hole (fixed). The drive now plays the level to its exit into `m1l1b`.
- `m1l1b-borg_sphere`: played to its exit (`scripts/drives/m1l1b-borg_sphere.drive`) once characters
  could set off triggers flagged for them (Chell's elevator console) and conduits' damage triggers
  with no health answered to shots.
- Mission 1 from `m1l1c` on: `m1l1c`, `m1l2a`, `m1l2b` (first branch), `m1l2c` (second branch),
  `m1l3` and `m2l0` are played to their exits (`scripts/drives/`), reaching `m2l1-sfa`; `forcefield_green9` turned out to be the way on, not a gate
  behind the player (see the level note). Call volumes now wait for everyone their
  `requiredentity` names, and teammates walk to the lift's helper nodes when the player stands in
  one (fixed November 2026). The other branch order (m1l2c first) was not driven.
- Mission 2: `m2l1-sfa` is played to `m2l2-sfa` (`scripts/drives/m2l1-sfa.drive`, with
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
  the large body), Tuvok's 97, with the player's eye at an assumed 88.
- `m2l2-sfa` is driven (`scripts/drives/m2l2-sfa.drive`) to its end and into `ent-deck8`, with no
  god mode (November 2026): the barracks waves, the second lift, the great hall and Picard's
  scene. Characters' fire was
  heavy (one shotgun mercenary in `ent-training_weap1` fired 20 shots a second at a fixed 50%
  accuracy); it now follows the weapon's hold in `gameplay.gdb` and the weapon's own firing clip,
  about 3 shots a second in bursts for that mercenary (fixed November 2026, see ARENAVM.md). A dead
  player in a drive leaves the game paused on the mission-failure screen, which looks like a
  stall in the drive's output.
- Enterprise visit 1 (`scripts/drives/ent-deck8-visit1.drive`) plays the holodeck lesson to its
  end and returns to deck 8 with the holodeck objective done (the lesson part checked from the
  lesson's own start; from `--map ent-deck8` the drive waits in the arrival scene, which needs the
  visit's variables from m2l2's end). Only the nearest mercenary used to
  engage: `groupattack` did nothing and characters took any combat node in range; now the group
  is told of the player and each keeps to its own `setnodeid` nodes, so the shotgun mercenaries
  come and the route finds the three pistol mercenaries at their posts (fixed November 2026).
- Enterprise visit 1 is driven whole (`scripts/drives/ent-deck8-visit1.drive`), chained from
  m2l2's drive: deck 8, the lesson, deck 7a, the bridge and on into `m3l1a-forever`. It needed
  levels kept when left and restored on coming back (deck 8 set its visit up again on every load),
  the `map` command the turbolift uses, and saves keeping threads waiting to start (an automatic
  save on arriving dropped the arrival thread) (fixed November 2026).
- Mission 3: `m3l1a-forever` is driven from visit 1's arrival to its exit
  (`scripts/drives/m3l1a-forever.drive`). It needed the level's low gravity (`physicsvar`, an
  unknown command before), airlock doors that stay open until the script closes them
  (spawnflag 32) and the airlock's clip starting not solid as its map key says (all fixed
  November 2026). Saves made before these fixes keep the old door and clip state.
  `m3l1b-forever` is driven to its exit too (`scripts/drives/m3l1b-forever.drive`), with no
  engine change; its lounge door arms about 30 s after its scare starts (not explained).
  `m3l2-forever` is driven to its end (`scripts/drives/m3l2-forever.drive`): the way to the
  transporter room is a crouch-height tunnel beside the broken hall's force fields. The
  transporter scene froze the player after a load, as cinematic objects lost their file in saves
  (fixed November 2026).
- Enterprise visit 2 is driven whole (`scripts/drives/ent-deck1-visit2.drive`): the bridge, deck
  7b's shuttle repair (holding Use on the console stands in for the minigame) and the departure
  into `m4l1a-attrexian_station`. The shuttle's ramp needed `rotateX` moves to turn the entity
  about its own axes (fixed November 2026).
- Mission 4: `m4l1a` is driven from its start to the weapon dude's scene: the shuttle bay
  (lurkers, the crate stack, the fallen brace, the catwalk and its falling grates), the
  hallways, the cart puzzle and ride, and the barricade. Flying
  lurkers left hanging where their flight ended, `getAngles` returning negative angles, and
  script-turned brushes blocking unturned were fixed on the way, then (November 2026) push
  triggers, breakable brushes fired by a trigger, characters stopped by player clips instead of
  monster clips (the cubby lurkers never came out), and the player stopping dead now and then
  on a slightly tilted floor (a rounding fault in the box sweep). The crates were never the
  problem: the climb is the stack at x -4440 to -4200, y 8780 to 9050, up to the brace's end by
  its hinge at y 8810. Lurkers don't knock the player back (no knockback is modelled). Past
  the bay it needed scripted turns of bound things to keep them carried (the cart's body left
  its rider behind), `suicide`, and doors whose model has an origin brush opening on approach.
- Doors close 3 s after opening (their `wait`, unless flagged to wait for a script), so a scripted route that reaches a door late or
  at an angle sticks on the frame; a player walking straight through does not.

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
