# Drive routes

## What

Since `425d449`, `ARENAVM_DRIVE` plays a level through the real game loop from a list of player
actions: walk to a point, face something or aim at it by name, press or hold Use, crouch, jump, climb a ladder, fire,
change weapon, wait, skip a scene. The actions go through the same controls a player's keys do, so the level's
triggers, doors, lifts, ladders, puzzles and tricorder scans answer as they would to a player, and
the run prints each step, each objective shown or completed, and what the tricorder scan is on.
Routes are kept in `scripts/drives/ef2/` on the code branch: the first three training levels,
`m1l1a-borg_sphere` (since `ce059f9`, to its exit since `df6b579`), `m1l1b-borg_sphere` (since
`8a7088c`, to its exit), `m1l1c-borg_sphere` (since `2c72701`; to its exit since `b55f4df`),
`m1l2a-borg_sphere` and `m1l2b-borg_sphere` (`b55f4df`), and `m1l2c-borg_sphere`,
`m1l3-borg_boss` and `m2l0-sfa` (`a8a73cd`). Since `ae0249c` none of them teleports. **Since
`a8a73cd` the whole of mission 1 plays through in the real loop**, from `m1l1a` to `m2l1-sfa`,
taking `m1l2b` first and `m1l2c` second; `m1l3`'s boss is fought with the aiming hook
(`ARENAVM_AIM`) and falls far too easily, because its adaptive armour isn't modelled. Since
`4abea66` the mission 1 routes also play **as one game**, each after the last from `m1l1a`, with
the inventory a player would have: from `m1l1c`'s power coupling 3 on they shoot with the phaser,
as the plasma weapons run dry. Since `3d8aa2a` and `11c70b1` their shots and tricorder uses
`aim` at their targets by name instead of at hand-picked points.

!!! note "Correction: the `m1l1a` and `m1l1b` drives did not regress"
    Until this revision this page said the two drives stopped part way at 0.9.4 and 0.9.5
    (`m1l1a` at the lift, `m1l1b` at `forcefield_modulate_3`), cause under investigation. The
    runs that stopped had `ARENAVM_AIM=1` set (`36bdad3`). That hook turns the view to the
    nearest enemy and fires only with one in its sights, so the shots these routes aimed with
    `face` (distribution node 2, the conduits, the tricorder on its panel) never landed; 0.9.2
    stops at the same places with it. Run without it, as their headers now say, both reach their
    exits on 0.9.5. Mission 1 plays through.

Mission 2 followed: `m2l1-sfa` (`9b80be6`, with `ARENAVM_CHOICE=1` for the career question) plays
to `m2l2-sfa` in the real loop, and `m2l2-sfa` (`15e583d`, to its end since `af83148`, with
`ARENAVM_AIM` and no god mode) plays to `ent-deck8`, so **mission 2 plays through in the real
loop**. `ent-deck8-visit1` (`ca64ba5`, with `ARENAVM_AIM`) plays the first Enterprise visit from
its arrival to the holodeck lesson in `ent-training_weap1`, and since `574e002` through the lesson
and back to deck 8. Since `c0ccc52`, run chained from `m2l2`'s route, it plays the whole visit:
back on deck 8 as it was left ([levels kept across level changes](kept-levels.md)), the lift to
deck 7a for Jurot and Chell, the lift to the bridge, and Picard's scene into `m3l1a-forever`.
Mission 3 followed. `m3l1a-forever` (`23839b1`) plays from that arrival to its exit into
`m3l1b-forever`, once the level's low gravity ([level gravity](gravity.md)), airlock doors that
wait for the script and the airlock clip's `notsolid` key ([doors](doors.md)) were in;
`m3l1b-forever` (`006d78a`, with `ARENAVM_AIM`) plays to its turbolift into `m3l2-forever` with no
engine change; and `m3l2-forever` (`8f0a71b`, with `ARENAVM_AIM`) plays from its turbolift, whose
two door leaves now open together, to the bridge, whose scene completes `RetrieveLogs`, and since
`ece5ff1` on to its end: crouching through the low tunnels to the force fields' button, the
transporter room, and the timed run back to the bridge into `ent-deck1_bridge`. So **mission 3
plays through in the real loop.** `ent-deck1-visit2` (`3e10cb3`, with `ARENAVM_AIM`) plays
Enterprise visit 2 from there: the debrief, deck 7b's shuttle bay, Chell, the shuttle repair
(holding Use on the console stands in for the minigame) and the departure into
`m4l1a-attrexian_station`. Since `35fee47`, `m4l1a-attrexian_station.drive` (with `ARENAVM_AIM`)
plays `m4l1a` from the start of the shuttle-bay fight (where the visit 2 drive ends) to the lift into `m4l1b-attrexian_station` with no teleports: the
shuttle bay (lurkers, the crate stack, the fallen brace, the catwalk and its falling grates), the
hallways, the cart puzzle and ride, the barricade, the escort, the decompression, the weapons
locker and the lift. It needed push triggers and breakable brushes, clip rules for characters, a
fix to the box sweep on tilted floors, bound things carried through their own turns, `suicide`,
`hurt` and `kill`, origin-brush doors, the phaser's `regenammo` and the player walking out of a
character (see [Why](#why)). **Mission 4 is not played through:** `m4l1b`, `m4l2b` and Enterprise
visit 3 have no routes.

`--arena-floor-map` prints the floor's height over an area of a map, one character a cell, to plan
a route's points; `--arena-sight-check` (since `df6b579`) lists where a player can stand or crouch
with a clear shot at a target; `--arena-route-check` (since `463cf5b`) prints the way a character
would walk between two points over the map's path nodes, as `go` steps.

Before, the real loop could only be driven by the single-purpose hooks (`ARENAVM_TELEPORT`,
`ARENAVM_USE`, `ARENAVM_WALK`, `ARENAVM_FIRE`); a level could be played to its exit without hands
only by the staged visit check, which teleports to triggers and kills targets directly.

## How

1. **Reading the route.** `Drive::from_env` reads `ARENAVM_DRIVE`; a value starting with `@` is a
   file to read instead. Since `af83148` a relative path is found from the folder the command was
   given in: `run` (`src/main.rs`) makes it absolute before `platform::init_working_dir` moves the
   working folder (an app's binary moves to its per-game folder,
   `~/Library/Application Support/ArenaVM/<game>`; [packaging](../build/packaging.md#how-the-app-finds-its-data)).
   A file that can't be read prints `drive: can't read <path>: <error>` and runs no drive. The text
   is cut line by line: `#` ends each line's step text (a comment runs to the end of its line, `;`
   included), then `;` splits what is left into steps. A step that can't be read is printed
   (`drive: can't read step '…'`) and left out. Before `af83148` a relative path was read from the
   moved working folder and silently ran no drive, and `;` split the text before comments were
   cut, so a `;` in a comment started a step.
2. **The steps.**

    | Step | Does |
    |---|---|
    | `go x y [z] [jump\|crouch] [scene]` | Walk to the point (within 20 units), facing it, and up or down to height z if given; with `jump` it jumps whenever on the ground, with `crouch` it stays crouched. With `scene` (since `9b80be6`) the step is also done when a scene takes hold of the player on the way, so a `skip` can follow. Gives up after 30 s of free play |
    | `face x y z` | Turn to look at the point |
    | `aim name` | Turn to the middle of the entity with that targetname (since `3d8aa2a`): a model's drawn box (a character, or a posed prop such as a power coupling; a character's chest before it is drawn), else the box a shot can hit (`damage box`), a placed model's solid box, a brush model or a volume. Prints `drive: aim <name> at x y z (<what>)`, or `drive: nothing named '<name>' to aim at`. Since `aa96a4e` the view stays on the target through the steps after, until one turns the view (`face`, `go`, `climb`) |
    | `climb x y z` | Push towards x y looking up (or down) until the feet are within 12 units of height z: ladders |
    | `tp x y z` | Put the player's feet there, at rest |
    | `use` | Press Use once |
    | `hold s` | Hold Use for s seconds |
    | `crouch s` | Hold crouch for s seconds |
    | `jump` | Press jump once |
    | `fire s [2] [crouch]` | Hold fire (or, with `2`, the alternate fire) for s seconds; with `crouch`, crouched (since `463cf5b`). With `ARENAVM_AIM`, the trigger is pulled only while something is in the aim's sights (since `af83148`) |
    | `weapon n` | Change to the nth weapon carried, counting from 1 |
    | `wait s` | Do nothing for s seconds |
    | `skip` | Skip the scene, as Esc does, once its script has given a `skipthread` and a scene holds the player; after 60 s with nothing to skip, prints so and goes on (since `e212c35`; [scene skipping](scene-skipping.md)) |
    | `free [s]` | Wait until no scene holds the player (at most s seconds, 240 by default) |
    | `level name` | Wait until that level has loaded (at most 300 s) |
    | `report [n]` | Print the first n lines of the debug dump (12 if not given; the count since `3947729`) |
    | `save name` | Save the game under that name where the loop makes saves (refused during a scene, like any save), so a later run can start there with `ARENAVM_LOAD=name` (since `c0ccc52`; [saves](saves.md)) |

    `aim` takes the name a script uses, with or without its `$`; when several entities share it,
    the first one shown is taken. Under `ARENAVM_AIM` the aiming hook turns the view to the
    nearest enemy instead, so routes that aim by name are run without it.

    `weapon n` counts what is carried, so a weapon's slot depends on how the level was entered
    (its own loadout with `--map`, or what was carried in from the level before). A `go … jump`
    jumps at every touch of the ground for its whole leg, so a route reaches the take-off point
    with a plain `go` first. Each mission 1 route ends with `level <next map>`, so routes can be
    run one after another in one run, carrying the inventory as a player would; `m1l2a`'s weapon
    slots assume it was entered from `m1l1c`. A drive reads one file, so routes run chained are
    joined into one drive. Since `9b80be6` the words after the point may come
    in any order (`go x y crouch scene`). The route-writing rules are in
    [workflows](../workflows/index.md#playing-a-level-through-the-real-loop-with-a-drive-route).

3. **Each frame.** While the game isn't paused, `run` hands `Drive::tick` what it can see
   (`Seen`: the map, the eye, the feet, whether the player is on the ground, whether a freeze, an
   immobile flag or a scene camera holds them, and the script world) and gets back `Controls`:
   a direction to walk, a yaw and pitch to look along, a teleport, jump, crouch, Use pressed and
   held, fire, a weapon slot, since `e212c35` a skip (`World::skip_scene`) and since `c0ccc52` a
   save name (`drive_save`, taken where saves are made). The loop adds them to the keys' own: the walk direction to the
   wished movement and to the ladder push, crouch and jump to the bindings' `+movedown` and
   `+moveup`, Use to `+use`, and fire to `+attackleft` or `+attackright`. Since `af83148`, when
   `ARENAVM_AIM` is set the drive's fire is dropped in any frame where `World::aim_point` finds
   nothing in sight (`driven_fire` in `run`), so a long `fire` step doesn't empty the weapon at
   walls.
4. **Getting past what holds the player up.** In a plain `go`, every half second the drive checks
   how far the feet moved. Under 12 units, it tries, for 1.5 s each and in turn, what a player
   would: crouch under it, jump onto it, then jump and pull the legs up (a crouch jump). When a
   `go` gives up, it prints how far short it stopped and the solid entities just ahead
   (`World::solid_at`). Since `5e4bff7`, with `ARENAVM_TRACE_FEET`, it also prints `drive: held
   up at <where>: <names>` when it starts trying to get unstuck ([trace hooks](trace-hooks.md)).
5. **What it prints.** `drive <time> <map> [<n>] <step>  (feet x y z)` as each step starts;
   `objective <time> <map> shown|done <name>` as objectives change; `scan <time> <map> on <class>
   <name> [<description keys>]` when the [tricorder scan](puzzles-scanning.md) moves to something;
   `drive <time> <map> finished` after the last step.
6. **Ending.** With `--frames`, a run whose drive has finished ends 4 s later with the usual last
   line, so a large frame count can be given and the drive decides when the run is over. Since
   `2bf6b77`, when the player dies with steps left the drive prints `drive <time> <map> the player
   died during [<n>] <step>` and finishes, so the run ends instead of waiting on the
   mission-failure screen.
7. **Sight check.** `--arena-sight-check "map x y z radius [hx hy hz] [cell]"` lists, nearest
   first, the places within `radius` where the player's standing or crouched eye has a clear shot
   (`shot_sweep`) at the point or at a box round it, after 5 s of the level's script, as
   `x y z  <distance> away[, crouched]` ([collision and
   movement](../architecture/collision-movement.md#where-a-player-can-shoot-from)). It is how a
   route finds where to fire from, and shows when a target is in sight of nowhere a player can stand.
8. **The floor map.** `--arena-floor-map "map x0 y0 x1 y1 cell ztop"` loads the map with no
   window, runs its script for its first 5 s (scripts often add or remove clips), builds the
   collision with the doors and solid script entities, then sweeps a small box down from `ztop`
   at each cell. Each cell prints the floor's depth below `ztop` in steps of 32 units (`0`–`9`,
   then `a`–`z`), `#` where `ztop` is inside something, and `.` where there is nothing within
   1200 units. Rows run from y1 down to y0, columns from x0 to x1; a cell is at least 8 units.
   The collision includes clip brushes, so a clip shows as floor or `#` though nothing is drawn
   there. Cells of about 20 units show narrow beams and walkways that 50-unit cells step over.
9. **Route check.** `--arena-route-check "map x0 y0 z0 x1 y1 z1"` (since `463cf5b`) loads the
   map with no window, runs its script for 5 s, builds the collision with the doors and solid
   script entities, and asks the map's path-node graph (`Nav::route`) for the way from the first
   point to the second. It prints `route from … to …, <n> steps:` and one `go x y  (z …)` line per
   node, or `no route from … to … over the path nodes`. It is how the `m1l2b` and `m1l2c` routes
   were planned across their large decks.

```mermaid
flowchart LR
    E["ARENAVM_DRIVE<br/>(steps, or @file)"] --> M["main::run: @ path made absolute<br/>(af83148)"] --> D["Drive::from_env"]
    D --> T["Drive::tick(dt, Seen)"]
    S["Seen: map, eye, feet, grounded,<br/>frozen, World"] --> T
    T --> C["drive::Controls: wish, face,<br/>teleport, jump, crouch, use, fire, weapon, skip"]
    C --> L["run: added to keys and sticks;<br/>fire only with aim_point in sight (ARENAVM_AIM)"]
    L --> P["Player, ladders, tick_puzzle,<br/>scan_target, pull_trigger"]
    P --> W["World: triggers, doors, objectives, scan"]
    W --> O["prints: drive, objective, scan lines"]
    W --> S
```

## Where

| File | Symbols |
|---|---|
| `src/arena/drive.rs` | `Drive` (`from_env`: comments cut per line before `;`, unreadable files reported, since `af83148`; `tick` (the end on the player's death since `2bf6b77`, the held-up line since `5e4bff7`, the view kept on an `aim` target since `aa96a4e`), `finished`, `unstick`, `watch_objectives`; `tracking`, since `aa96a4e`), `Step` (`Save` since `c0ccc52`, `Aim` since `3d8aa2a`), `Gait`, `Controls` (`save` since `c0ccc52`), `Seen`, `parse` |
| `src/main.rs` | `run`: an `@` drive path made absolute before the working folder moves (since `af83148`) |
| `src/arena/viewer.rs` | `run`: the drive's controls merged with the keys; `drive_save` and `ARENAVM_LOAD` (since `c0ccc52`); levels kept across level changes (`kept`, `return_to`, since `c0ccc52`); `in_sights` and `driven_fire` (fire only with something in sight under `ARENAVM_AIM`, since `af83148`); `driven.skip` to `World::skip_scene`; `drive_done_at` and the 4 s end |
| `src/arena/script/vm.rs` | `print`, `printint`, `printfloat`, `printvector` printed under `ARENAVM_TRACE_PRINT` (since `af83148`) |
| `src/arena/script/world.rs` | `World::solid_at` (what is in the way); `World::report` (the `report` step); `World::skip_thread`, `skip_scene` (the `skip` step) |
| `src/arena/script/acting.rs` | `World::aim_centre` (the `aim` step's point, since `3d8aa2a`) |
| `src/arena/actors/mod.rs` | `Actor::drawn_bounds` (the box round what a model draws now, since `3d8aa2a`) |
| `src/arena/models.rs` | `vertex_bounds`: a prop's box includes its definition's `origin` offset, as drawn (since `aa96a4e`) |
| `src/arena/script/mod.rs` | `floor_map`; `sight_check` (since `df6b579`); `route_check` (since `463cf5b`) |
| `src/arena/mod.rs` | `Args::floor_map`, `--arena-floor-map`; `Args::sight_check`, `--arena-sight-check` (since `df6b579`); `Args::route_check`, `--arena-route-check` (since `463cf5b`) |
| `src/arena/actors/nav.rs` | `Nav::route`, which the route check prints |
| `src/arena/script/acting.rs` | `place_cast`, `ghost_model`: effect emitters no longer block (since `df6b579`); damage triggers with no health (since `8a7088c`) |
| `src/arena/script/world.rs` | `World::tick`: touch triggers characters set off (since `8f87d91`); `triggerondamage` (since `8a7088c`) |
| `scripts/drives/ef2/` | `ent-training1.drive`, `ent-training2.drive`, `ent-training3.drive`; `m1l1a-borg_sphere.drive` (since `ce059f9`), `m1l1b-borg_sphere.drive` (since `8a7088c`), `m1l1c-borg_sphere.drive` (since `2c72701`), `m1l2a-borg_sphere.drive`, `m1l2b-borg_sphere.drive` (since `b55f4df`), `m1l2c-borg_sphere.drive`, `m1l3-borg_boss.drive`, `m2l0-sfa.drive` (since `a8a73cd`); `m2l1-sfa.drive` (since `9b80be6`), `ent-deck8-visit1.drive` (since `ca64ba5`; the lesson and return since `574e002`; deck 7a, the bridge and on to `m3l1a-forever` since `c0ccc52`), `m2l2-sfa.drive` (since `15e583d`; to `ent-deck8` since `af83148`); `m3l1a-forever.drive` (since `23839b1`), `m3l1b-forever.drive` (since `006d78a`), `m3l2-forever.drive` (since `8f0a71b`; to its end since `ece5ff1`), `ent-deck1-visit2.drive` (since `3e10cb3`); `m4l1a-attrexian_station.drive` (since `35fee47`) |

## Why

- **Real loop, player actions.** The visit check teleports to triggers and kills or damages
  targets directly, so it can reach an exit a player couldn't. A route of player actions shows
  whether the level can be played: `isplayeronground` was missing (every `ent-training3` lesson
  after the console waits on it) and a driven forward push didn't climb ladders, neither of which
  the visit check could see.
- **Through the controls, not around them.** The drive only adds to what the keys and sticks give,
  so movement, crouch, ladders, Use selection, puzzles and firing run the same code as for a
  player.
- **No teleports.** `425d449`'s routes teleported twice where no route was found. Both were the
  route's fault, not the engine's, and are now played as a player would:
    - `ent-training1`'s crouch-jump crates (`f8f4d3a`): the route had gone straight from the near
      stack at the far one, a wall about 220 units high from the pit floor. The level's way is to
      drop into the pit, whose floor trigger removes a player clip, and climb the crates on the
      far side. Collision and movement were checked rather than assumed: the crates' boxes match
      the clip brushes round them, standing heights on them are right, and a crouch-jump
      (`sv_jumpvelocity` 325 from `game.cfg`, plus `sv_crouchjumpvelocity` 45) rises 85 units,
      enough for the 72-unit step a standing jump (66) can't make.
    - `ent-training3`'s night-vision cave (`ae0249c`): the way over the chasm is ordinary world
      brushes, a walkway of narrow beams, a platform and strips with one gap to jump. A straight
      line stuck on a pillar and fell, and the floor map at 50 units a cell was too coarse to show
      the beams (20 shows them).
- **Stop rather than teleport where the cause isn't known.** The `m1l1a` route (`ce059f9`) first
  ended after Chell's release: power coupling 1, which drops the next forcefield, wasn't found in
  sight of anywhere a player can stand, and the cause wasn't established, so the route stopped there
  rather than teleport. `df6b579` settled it. The sight check confirmed that no standing place
  outside the coupling's shaft has a shot at it; the player's way in is the hole a shot plasma
  conduit leaves, through a tunnel and a crawlway into the shaft. ArenaVM had blocked that hole
  with the spark emitters round it, solid boxes though their definitions spawn them `ghost`
  ([placed models' solidity](../architecture/collision-movement.md#placed-models-solidity)). The
  route now crawls in, shoots the coupling, crawls back and walks to the exit. Getting there
  needed three engine fixes, each in its own commit: shots stopping on clip brushes (`3b6cc31`;
  [shots and clip brushes](../architecture/collision-movement.md#shots-and-clip-brushes)), scenes
  that couldn't be skipped (`e212c35`) and the ghost emitters (`df6b579`).
- **Mission 1 onward, one engine gap at a time.** `m1l1b` needed two more: its elevator descends
  only when Chell reaches a console trigger that answers to characters (spawnflag 8, `8f87d91`),
  and its plasma conduits' damage triggers have no health, only `destructible` or a script's
  `triggerondamage`, so shots did nothing (`8a7088c`; [triggers](../architecture/level-scripts.md#triggers)).
  `m1l1c`'s route first ended (`2c72701`) at the top of the end-of-hallway lift, with the way
  round `forcefield_green9` and `_10` not found. Green9 turned out to be the way on, not a gate
  behind the player: power coupling 3 and distribution node 2 sit in a room the top of the lift
  leads to, and with green9 down the way runs north to an upper deck where node 3 and coupling 4
  drop green10 (`b55f4df`). The rest of mission 1 needed four engine changes, each in its own
  commit: characters carried by lifts and a repeated `moveto` stopping at its goal (`3947729`),
  characters finding their footing on a moving lift (`c8c725d`), call volumes waiting for their
  `requiredentity` with teammates walking to the lift's nodes (`be65fb2`) and teammates stepping
  out of the player's way (`bf08712`); see [characters on lifts](characters-on-lifts.md). Two
  drive additions came with them: `fire … crouch`, as `m1l2b`'s generator 1 power cup can only
  be hit crouched, and the route check (`463cf5b`).
- **Mission 2 and the first Enterprise visit, the same way.** Each stop was an engine gap, fixed
  in its own commit:
    - `m2l1`'s turbolifts (`75ee751`, `9b80be6`): the doors' directions and the cab panels'
      destinations are map `uservar` keys that `getfloatvar`/`getstringvar` didn't read; the cab
      panel's trigger volume stayed where the map put it when the cab moved; the script reads
      vector components as `vec_x`; and the lecture hall lift turns its cab 180 degrees on a
      `script_origin` whose map angles were ignored, with bound cabs neither turning nor colliding
      turned ([level scripts](../architecture/level-scripts.md#bound-entities-and-turning-lift-cabs)).
      The route's `go … scene` ends a walk when the Tuvok scene takes the player, so `skip`
      follows.
    - `m2l2`'s first lift (`83d2152`): its doors are bound to the cab and slid open by a script
      move, which the bind put back every frame, shutting the player in.
    - Deck 8's visit 1 (`4b6d8cc`, `ca64ba5`): `waitforplayer` returned at once, so the visit
      loaded no objectives; and the holodeck lesson starts when the player touches the rifle on its
      stand, a scripted model with a touch thread and no trigger volume.
    - The lesson in `ent-training_weap1` (`2d3e1ae`): `level_ai(0)` was ignored, so the six
      mercenaries fired from the first frame and killed a player standing at the start in about
      4 s ([actors](../architecture/actors.md#state-machines)).

    - The lesson's mercenaries (`574e002`): only the nearest engaged, because `groupattack` did
      nothing and characters took any combat node in range. With the group told and each
      mercenary kept to its own `setnodeid` nodes, the shotgun mercenaries come to the player and
      the route walks to the three pistol mercenaries' posts; the last death returns the player
      to deck 8 ([enemy combat](enemy-combat.md)).
    - The rest of visit 1 (`c0ccc52`): chained from `m2l2`, the return from the lesson replayed
      deck 8's arrival, because `setupMission1Deck8` runs from `main` on every load and resets
      the step counter, and only the player start's `justLoadedDeckThread` handles a return. A
      level the scripts leave is now kept and comes back as it was left (the rule for setting it
      up afresh is **assumed**; [levels kept across level changes](kept-levels.md)), so the return
      runs `holoMissionIGM1Over`: Korban's line, the rifle taken back, the door unlocked, counter
      3. Then the turbolift went nowhere: the script command `map`, which points a deck's
      `trigger_changelevel` at the next deck, was ignored. And an automatic save made on arriving
      dropped the arrival thread; saves now keep threads waiting to start. On deck 8 the holodeck
      door opens from its inside panel at (-12554, -624), and the lift button answers within 84
      units, so the route stands at (-12240, -2272); on deck 7a Jurot by the lockers and Chell in
      the briefing room bring the counter to 5; on the bridge, walking out of the lift starts
      Picard's scene (`igm1-picard`), whose end changes level to `m3l1a-forever`.
    - `m3l1a-forever` (`23839b1`, after `ee84af6` and `4fb4bb2`): at `0af9468` the route stopped
      at the cargo bay's door panel (`CargoBayDoor1Button`), in a pocket walled in by crates. The
      way in is over the diagonal crate stack, climbed from the west at (740, 1150) and walked
      along its top (about z 130); from the south a crate wall about 250 high stands. The
      Jefferies tube doors are manual (the cover, then the lever pulled three times). The
      turbolift shaft is crossed in one jump from the south room's floor to the north ledge at
      z 192, which needed `physicsvar gravity`: it was an unknown command, so gravity stayed 800
      ([level gravity](gravity.md)). The gravity chamber is reached by its ladder (wall switch, then
      the unit's puzzle); on the way back the call trigger by the north door drops the broken
      turbolift, whose roof leads to the shaft's ladder, climbed at its west end (x -2755; at
      x -2724 pipes stop the climb at z 190). The catwalk tubes lead to the airlock, whose panel is
      used from inside. The team came in only once the airlock doors stayed open (spawnflag 32)
      and the airlock clip started not solid (its `notsolid` key) ([doors](doors.md)). About 5
      minutes of play, no teleports; the run used the visit chain's arrival save with
      `ARENAVM_LOAD`, with the airlock clip and door state as the map keys now give them, since that
      save predates those fixes.
    - `m3l1b-forever` (`006d78a`, no engine change, with `ARENAVM_AIM`, no god mode): the script
      forces the route. The hall north of the start blows up behind the player and broken doors
      close both side corridors, so it goes west through the observation lounge and out by its far
      door (shot open), along the north corridor to the Jefferies tube entrance where the team
      waits, down the tube and under the deck to the observation room by engineering, round the
      east side to engineering's east door (two aliens), the console, the two attackers at the
      west door, the Picard scene (skipped), the turbolift's power unit below deck and the
      turbolift. About 4 minutes of play. The lounge's scare arms its far door about 30 s after
      the player crosses its trigger, so the drive waits; why it takes that long was not found.
    - `m3l2-forever` (`8f0a71b`, with `ARENAVM_AIM`): the turbolift's two door leaves share a
      name and the script fires one; only the first opened, so the player couldn't leave the car
      until `7eb72a5` opened leaves of one name together ([doors](doors.md)). The route then
      passes Franklin's scene, goes round the middle of the deck (north through the doors at
      (-1104, 2396)) to the Jefferies tube entrance by (-168, 3356), through the tubes (button
      doors at (-256, 3502) and (-252, 4290)) and up the floor hatch into the bridge's east wing;
      the bridge scene (skipped) completes `RetrieveLogs` and shows `RescueCrew`. From
      `8f0a71b` the route stopped there, no way to the transporter room (-1296, 691) having been
      found; since `ece5ff1` it goes on. Back down the west side of the deck to the broken hall at
      y 2064, force fields close it west of x -1482; a low tunnel on its north side at x -1384
      (about 70 units high: crouch) leads into crew quarters, and a second tunnel at x -1768 back
      down into the hall between the fields, beside their button (-1695, 1937), which drops them.
      The earlier block was not crouching, not an engine fault. Teammates don't follow through
      the tunnels. The hall goes on west and round the west corridor to the transporter room,
      whose console plays `m3l2-trans` (its end thread completes `RescueCrew`, shows
      `RescueChell` and starts the 180 s timer). The run back goes up the west corridor and into
      the hall as far as x -1924, which runs the collapse that blows the side door at
      (-2156, 2188) open, then through it, the quarters and the now unlocked hidden room's door,
      the north corridor and round to the bridge, where the closing scene changes level to
      `ent-deck1_bridge` with about 107 s of the timer left. The fallen wall and the hidden room's
      door are the rescue phase's way back, not the way out. Two things had to change: steering
      diagonally through a sliding door caught the open leaf's edge (the doors at (-1664, 752)
      and (-2392, 948) open only 80 units), so the drive goes through door middles; and a
      cinematic object restored from a save had lost its `.cin`, so the transporter scene froze
      the player behind a black fade after a load until `9060cfa` ([saves](saves.md)).
    - `ent-deck1-visit2` (`3e10cb3`, with `ARENAVM_AIM`): the bridge's debrief (skipped), Chell's
      call showing `IGM2GoToShuttleBay`, the east turbolift to deck 7b, the corridors to the bay
      3 gallery, bay lift 3 down, three talks with Chell (the third starts the shuttle's fault
      and its 80 s countdown), up the shuttle's rear ramp, round the cabin's side aisle to the
      left console, `hold` on it with the tricorder (the modulation minigame's stand-in)
      completes `IGM2RepairShuttle` about 21 s into the countdown, back down the ramp to
      `triggerBehindShuttle`, whose departure scene (skipped) launches
      `m4l1a-attrexian_station`. The ramp couldn't be climbed until `3e10cb3` turned
      `rotateXdown` about the ramp's own pitch axis; before, it rolled the ramp sideways
      ([scripted turns](scripted-turns.md)).
    - `m4l1a-attrexian_station` (`35fee47`, with `ARENAVM_AIM`), reached from the visit 2 drive:
      the Enterprise and landing scenes play (the second can't be skipped in the drive; about
      60 s) and the bay wave starts. The flying lurkers hung in the air where their flight ended
      and the fallen brace barely moved, both fixed in `38f7dc8` ([characters left in the
      air](falling-characters.md), [scripted turns](scripted-turns.md)). Two lurkers in cubbies
      behind grates never came out: the cubby floors are push triggers, the grates
      `func_explodeobject`s broken by a thin trigger, the openings player clip, and none of the
      three worked (`5e4bff7`, [push triggers and breakable brushes](push-triggers.md),
      [character clips and bodies](character-clips.md)). The crates were never the problem: the
      climb is the stack at x -4440 to -4200, y 8780 to 9050, jumped up from the floor north of
      it, then onto the fallen brace by its hinge (-4160, 8820), down it onto the bent catwalk
      and along it at y 8912; each falling grate is crossed with one running jump over its hole.
      The player now and then stopped dead on the tilted grate, a rounding fault in the box
      sweep (`5e4bff7`; 8 of 8 runs past the first grate after, about 1 in 3 stalled before).
      Past the bay: the cart's body, bound to the cart, stopped when the script tipped it and
      dropped its rider (`ad05f01`, [scripted turns](scripted-turns.md)); the barricade
      Attrexian's `suicide` did nothing, and the `jimmyjuicer` door, whose model has an origin
      brush, never opened (`ad05f01`, [death threads](death-threads.md), [doors](doors.md)); the
      phaser never recharged (`regenammo`, `cb55b46`); the weapon dude ran into the player's body
      in the decompression hallway and held them fast (`cb55b46`, `31d1730`); and the air supply
      running out did nothing, as `hurt` and `kill` weren't commands (`e99c0bd`). The drive heals
      at the east health console after the weapons locker's waves, since at 30 health the player
      died on the way back; a death there now ends the drive (`2bf6b77`). The level's whole route
      was pieced together from runs between saves and checked as two runs: from the bay save to
      the weapon dude's scene, and from there into `m4l1b`. The fights are not the same twice,
      and the player arrives in `m4l1b` with 10 to 60 health so far. `GetBackAttrexian` is never
      listed (not looked into).
    - `m2l2`'s barracks and great hall (`5940b9d`, `af83148`): characters fired far too often (a
      mercenary about 20 shots a second, the barracks Romulans about 9 between them) at a fixed
      50% hit chance, so the barracks wave killed the player at the panel.
      With fire at the data's rate the wave can be fought, and it turned out not to be eleven at
      once but four waves of one to three, each beaming in when the last is dead; a Romulan
      holding a cover node out of sight held the rest back, which `ARENAVM_TRACE_PRINT` and the
      deaths showed. The way to the upper floor is the stairs on the barracks' west side, found
      with `--arena-floor-map`: the path nodes lead up a 100-unit wall. And the drive's `fire`
      held the trigger with nothing in sight, so the level's 150 plasma ran out early; under
      `ARENAVM_AIM` it now fires only with a target in its sights.

  A dead player leaves the game paused on the mission-failure screen; until `2bf6b77` that looked
  like a stall in the drive's output, and since then the drive says where the player died and
  ends.
- **Re-run a route as it was written.** The `m1l1a` and `m1l1b` drives, re-run in November 2026,
  stopped at the lift and at `forcefield_modulate_3`, and were recorded (`35fee47`) as a
  regression from `9da9435` on. `36bdad3` found the cause in the runs, not the engine: they set
  `ARENAVM_AIM`, which these routes can't use. A bisect had blamed an unrelated commit because
  `m1l1a` also stood 30 s at `go 900 -950`, a waypoint that grazed a wall's corner (x up to 900,
  y -1028 to -956, seen with `--arena-floor-map`), so whether the player slid past depended on a
  few units of where the step before ended; it wasn't Chang, 400 units away. The route now passes
  at x 940, and the drive headers say whether to run with the hook.
- **Aim by name, not by point.** Watching the drives showed `m1l1a`'s first shot hitting the wall
  lattice in front of distribution node 2 and the shot at power coupling 2 going low and left: they
  counted because they reached the node's damage trigger and the coupling's box, but didn't look
  aimed. `aim <targetname>` turns to the middle of what a shot hits on the target, wherever it is
  (`3d8aa2a`); the node is now shot from in front, where the lattice doesn't hide it. The coupling
  shot was still left of centre because the player slid 6 units on from the walk while firing, so
  the view now stays on the target until a step turns it (`aa96a4e`). `11c70b1` changed 30 more
  hand-picked points in eight routes (couplings', nodes' and conduits' damage boxes, the
  tricorder's panels and cracks, `m3l1b`'s lounge door) to `aim`, and dropped `m1l1c`'s shot at
  power coupling 4, which the level script destroys with node 3.
- **Played as one game.** Each mission 1 drive was written from a fresh loadout. Run one after
  another from `m1l1a`, as a player would play them, the plasma weapons ran dry in `m1l1c` (no
  ammunition lies on the way, and a game played from the start gets none from the loadouts), so
  power coupling 3 never broke and `forcefield_green9` stayed up. From coupling 3 on the routes
  shoot with the phaser, and pick it again after a tricorder panel (holding Use on a panel takes
  the tricorder out, and it stays out); generator 2's cup in `m1l2b` is shot twice (`4abea66`).
- **One stop not explained.** In one of four runs played on from `m1l1a` into `m1l1c`, the
  end-of-hallway lift didn't rise within the drive's 35 s wait (its call volume waits for Chell
  and Telsia), and the drive went on from below. It hasn't recurred alone or played on, in three
  runs traced with `ARENAVM_TRACE_ACTORS`; where the two stood that time wasn't traced
  (`b3e5bbc`).
- **The boss with the aiming hook.** `m1l3`'s route takes the i-mod and fires while
  `ARENAVM_AIM` keeps the boss in view; the boss dies in about 15 s and the arena's nodes and
  panels are never needed. Its definition gives it adaptive armour, which isn't modelled and whose
  rules aren't in the data, so this is not yet the game's fight (`KNOWN_ISSUES.md`).
- **A floor map, not a viewer.** Planning points for a route needs the floor's heights over an
  area; printing them as text lets a route be planned from a terminal.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_DRIVE=@scripts/drives/ef2/ent-training1.drive arenavm --data <discs> --map ent-training1 --frames 200000` | No teleports and no step given up; every lesson's objective shown and done, `crouchjumpt1` included; the level changes to `ent-training2` (about 115 s in `425d449`'s run) |
| The same with `ent-training2` | No teleports; every objective done; the level changes to `ent-training3` (at 75 s) |
| The same with `ent-training3` | No teleports; the console, the crystal scan, the modulation console, the conduit and the five cracks complete their objectives; the level changes to `ent-training4` |
| The same with `m1l1a-borg_sphere`, **without** `ARENAVM_AIM` | No teleports and no step given up; the opening skipped (FindChell shown at about 6 to 8 s), FindChell completed at 52 s, and `m1l1b-borg_sphere` loaded at 136 s with FindTelsia shown (at `df6b579`); `drive: aim … (damage box)` lines for its shots since `3d8aa2a`. With `ARENAVM_AIM` it stops at the lift: the hook takes its aimed shots off their targets |
| The same with `m1l1b-borg_sphere`, **without** `ARENAVM_AIM` | No teleports and no step given up; Chell reaches the console and the elevator descends; RescueChang completed at 143 s; `m1l1c-borg_sphere` loaded at 215 s (at `8a7088c`). With `ARENAVM_AIM` it stops at `forcefield_modulate_3` |
| The mission 1 routes from `m1l1a` to `m1l2c` joined into one drive, `--map m1l1a-borg_sphere`, without `ARENAVM_AIM` | Played as one game into `m1l3-borg_boss`, the later levels shooting with the phaser (at `4abea66`, two runs, the second from a save before generator 2's cup; at `11c70b1` with the aimed shots) |
| The same with `m1l1c-borg_sphere` | No teleports and no step given up; Chell rides the start lift down; SaveTelsia completed and MainLift shown at 114 s; Chell and Telsia gather on the end lift; MainLift completed at 231 s and `m1l2a-borg_sphere` loaded |
| The same with `m1l2a-borg_sphere`, chained from `m1l1c` | The yellow field's panel solved by holding Use; FindImod done; `m1l2b-borg_sphere` loaded by the west exit (about 75 s) |
| The same with `m1l2b-borg_sphere`, arriving from `m1l2a` | The main lift carries all three down; generator 1 done at 102 s (its power cup shot with `fire … crouch`), generator 2 at 197 s; `m1l2c-borg_sphere` loaded (about 260 s) |
| The same with `m1l2c-borg_sphere`, chained from `m1l2b` | Generator 3's power cup shot through a window; generator 3 done at 90 s; `m1l3-borg_boss` loaded. Started directly, the second visit isn't set up and the field blocks the corridor |
| `ARENAVM_AIM=1` and the same with `m1l3-borg_boss`, chained into `m2l0-sfa.drive` | The boss dies in about 15 s; `m2l0-sfa` loaded; both its scenes skipped; `m2l1-sfa` loaded |
| `ARENAVM_CHOICE=1 ARENAVM_DRIVE=@scripts/drives/ef2/m2l1-sfa.drive arenavm --data <discs> --map m2l1-sfa --frames 200000` | The conversation, the right-hand lift down, the Tuvok scene skipped, the lecture hall lift (its cab turned) up to the headmaster, Telsia's call and the courtyard scene; choice 1 taken; `m2l2-sfa` loaded |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/m2l2-sfa.drive arenavm --data <discs> --map m2l2-sfa --frames 200000` | The lift's doors open at the bottom; both hallway waves, Korban's vent, the flame-jet shaft (crouched); `RepairDoorBarracks` completes at the junction panel; the barracks waves, the second lift, the great hall's waves; `EscapeFacility` completes, Picard's scene is skipped and `ent-deck8` loads (454 s at `af83148`), with no god mode |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/ent-deck8-visit1.drive arenavm --data <discs> --map ent-deck8 --frames 200000` | The arrival and Korban's scene skipped; `IGM1VisitArmory` completes; the holodeck opened; the rifle touched; `ent-training_weap1` loaded with the visit's objectives; no mercenary fire until about 4.6 s. Needs the visit's variables from `m2l2`'s end: started this way the run can wait in the arrival scene |
| The lesson part of that drive (a file holding the steps from the lesson's start), with `ARENAVM_GIVE=<rifle tiki>` and `--map ent-training_weap1` | All six mercenaries die with no god mode; `ent-deck8` loads (73 s at `574e002`) and `igm1holodeck` completes |
| `ARENAVM_AIM=1`, `m2l2-sfa.drive` and `ent-deck8-visit1.drive` joined into one drive, `--map m2l2-sfa --frames 200000`, no god mode | `ent-deck8` loads; after the lesson `Back to ent-deck8 as it was left`, the holodeck objective completes and the rifle is taken back; `ent-deck7a` loads, `IGM1VisitLockers` and `IGM1VisitBreifing` complete and `IGM1GoToBridge` shows; `ent-deck1_bridge` loads; Picard's scene skipped; `m3l1a-forever` loads (at `c0ccc52`) |
| `ARENAVM_LOAD=auto ARENAVM_DRIVE=@scripts/drives/ef2/m3l1a-forever.drive arenavm --data <discs> --frames 200000` after that run | Starts at `m3l1a-forever`'s arrival; the opening scenes skip; the cargo bay panel, the tube doors, the shaft jump, the gravity unit (`RestoreGravity`), the turbolift roof and the airlock; the team comes in and `m3l1b-forever` loads, no teleports (at `23839b1`) |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/m3l1b-forever.drive`, from `m3l1b`'s arrival | No step given up; the lounge's far door shot open after the wait, engineering's console restores power, the Picard scene skipped, the turbolift's power unit; `m3l2-forever` loads (at `006d78a`) |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/m3l2-forever.drive`, from `m3l2`'s start | Both turbolift leaves open; Franklin's scene; the tubes and the hatch; the bridge scene skipped, `RetrieveLogs`; the crouch tunnels and the fields' button; the transporter scene, `RescueCrew` done and `RescueChell` shown; the run back; `ent-deck1_bridge` loads with about 107 s of the 180 s timer left (at `ece5ff1`; at `8f0a71b` the drive ended on the bridge) |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/ent-deck1-visit2.drive`, from the arrival after `m3l2` | `IGM2GoToShuttleBay` and `IGM2RepairShuttle` complete (about 21 s of the 80 s countdown used); `m4l1a-attrexian_station` loads (at `3e10cb3`) |
| The two drives chained, from `m3l2`'s start save | `m3l2`, visit 2 and into `m4l1a` without a teleport (regression run at `38f7dc8`) |
| `ARENAVM_AIM=1 ARENAVM_DRIVE=@scripts/drives/ef2/m4l1a-attrexian_station.drive`, from the start of the bay fight (where `ent-deck1-visit2.drive` ends) or the bay save | The bay fight, the climb, the catwalk, the cart, the barricade, the escort, the decompression stopped about 8 s into its 35 s, `HelpAttrexian` done at the weapons locker, the return scene and the lift; `m4l1b-attrexian_station` loads, with 10 to 60 health so far (at `35fee47`, checked as two runs split at the weapon dude's scene) |
| A drive whose player dies | `the player died during [<n>] <step>`, then the run ends (since `2bf6b77`) |
| A drive with `save <name>`, then `ARENAVM_LOAD=<name>` | The second run starts where the first saved |
| `ARENAVM_TRACE_PRINT=1` with any drive | `script print <time> <text>` for each script `print` |
| `arenavm --data <discs> --arena-route-check "<map> x0 y0 z0 x1 y1 z1"` | `route from … to …, <n> steps:` and `go` lines, or `no route` |
| `arenavm --data <discs> --arena-sight-check "<map> x y z 512 [hx hy hz]"` | A count of places with a clear shot, then the nearest, `, crouched` where only a crouched body fits |
| `arenavm --data <discs> --arena-floor-map "<map> x0 y0 x1 y1 32 ztop"` | A grid of depths, `#` and `.` |
| `scripts/check.sh` | Passes (the gate doesn't run the drives) |

`425d449` was checked this way: all three training routes reached the next level in one run each.
`f8f4d3a` and `ae0249c` checked training 1 and 3 with no teleport, `ce059f9` the `m1l1a` route to
Chell's release, `df6b579` to its exit, `8f87d91` and `8a7088c` the `m1l1b` route and `2c72701`
the `m1l1c` route; each passed the gate (Alice included for `df6b579` to `8a7088c`; `2c72701`
changed only docs and a route, and relied on the gate run at `8a7088c`). `b55f4df` ran `m1l1c`
into `m1l2a` and on into `m1l2b` in one run, and `m1l2b` from its `m1l2a` arrival into `m1l2c`;
`a8a73cd` ran `m1l2b` into `m1l2c` and `m1l3` into `m2l0` and `m2l1-sfa`; all with no teleports
or god mode. Those two commits changed only routes and docs; the engine changes they needed
(`3947729` to `bf08712`) each passed the gate. `9b80be6` ran the `m2l1` route to
`m2l2-sfa`; `83d2152` and `15e583d` the `m2l2` route to the barracks panel;
`4b6d8cc`, `ca64ba5` and `2d3e1ae` the deck 8 route into the lesson. The engine commits passed the
gate; `15e583d` changed only a route and docs. `574e002` ran the lesson part from
`ent-training_weap1` to `ent-deck8`, and `af83148` the whole `m2l2` route to `ent-deck8`, both
with no god mode; both passed the gate. `c0ccc52` ran `m2l2-sfa.drive` followed by
`ent-deck8-visit1.drive` in one real-loop run, no god mode, into `m3l1a-forever`, and passed the
gate; `0af9468` changed only docs, after three real-loop runs from `m3l1a`'s arrival save.
`23839b1` ran the `m3l1a` route from its arrival save to `m3l1b`'s load, `006d78a` the `m3l1b`
route to `m3l2`'s load and `8f0a71b` the `m3l2` route to the bridge, each in the real loop; those
three changed only routes and level notes, and the engine changes they needed (`ee84af6`,
`4fb4bb2`, `7eb72a5`) each passed the gate. `ece5ff1` ran the whole `m3l2` route from the level
start to `ent-deck1_bridge` and `3e10cb3` the visit 2 route into `m4l1a`, each once in the real
loop, no teleports or god mode; `38f7dc8` ran both chained from `m3l2`'s start save as a
regression. Each passed the gate, as did `9060cfa`, the fix `m3l2` needed. `35fee47` ran the
`m4l1a` route as two runs, from the bay save to the weapon dude's scene and from there into
`m4l1b`, after the engine changes it needed (`5e4bff7`, `ad05f01`, `cb55b46`, `e99c0bd`,
`2bf6b77`, `31d1730`); of those, `5e4bff7`, `ad05f01`, `e99c0bd` and `31d1730` record a gate pass,
and `cb55b46` and `2bf6b77` record unit tests or a real-loop check. The same commit records that the `m1l1a`
and `m1l1b` drives, re-run with a fresh home folder, stop part way on `9da9435` as on the current
commit; `36bdad3` showed those runs had `ARENAVM_AIM` set, and ran both to their exits without it
(alone and four at once, fresh home folder). `4abea66` ran mission 1 as one game into `m1l3` and
`m1l3` and `m2l0` into `m2l1`; `11c70b1` ran mission 1 as one game into `m1l3`, training 3 into
training 4 and `m3l1a` through `m3l1b`'s end with the aimed steps. The `m2l2` routes were planned with
`--arena-floor-map` where the path nodes don't reach (the vents).
There is no unit test of `drive.rs`. Workflow: [playing a level through the real loop with a
drive route](../workflows/index.md#playing-a-level-through-the-real-loop-with-a-drive-route).
