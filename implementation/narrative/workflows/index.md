# Workflows

How work is done on ArenaVM: fixing what a hand test finds, adding a feature, playing a level
through the real loop with a drive route, finding where a player can shoot a target from, keeping Alice working, and keeping this site and the vault current. There is no ArenaVM specification yet, so
the SpecItOut specification workflows (revise, apply, reconcile) don't apply until one exists;
issues and the queue are reached through `sio` once filed.

## Fixing a bug

Most work in Phases 5 to 7 is hand-test driven: the developer plays a level, notes what is wrong,
and each finding becomes one fix.

```mermaid
flowchart TD
    H["hand test finds a problem"] --> V["query the vault first<br/>vg context &quot;terms&quot;"]
    V --> R["reproduce without hands"]
    R --> R1["a check: --arena-visit-check, --arena-path-check,<br/>--arena-fight-check, --arena-script-check"]
    R --> R2["hooks: ARENAVM_DRIVE, ARENAVM_TELEPORT,<br/>ARENAVM_USE, ARENAVM_TRACE_FEET,<br/>ARENAVM_GIVE, ARENAVM_FIRE, ARENAVM_MENU"]
    R --> R3["state: F8 dump, Caps Lock overlay,<br/>ARENAVM_TRACE=&lt;map&gt;"]
    R1 & R2 & R3 --> C["find the cause in the code<br/>(never in EF2.exe or code/)"]
    C --> F["fix in the engine, not per level"]
    F --> T["unit test where it can be pinned down"]
    T --> G["scripts/check.sh passes"]
    G --> K["commit: one fix per commit,<br/>message says symptom, cause, fix, how verified"]
    K --> D["update ARENAVM.md, docs/games/, this site"]
    D --> Q["vault: vg trouble / vg memory; vg log"]
```

| Step | Rule |
|---|---|
| Query first | `vg context "<terms>"` before debugging: earlier sessions may already have root-caused it. |
| Reproduce | A check or a hook run that shows the problem, so the fix can be shown to work. `ARENAVM_USE` and `ARENAVM_TRACE_FEET` were added exactly for this (lift fix, 0.8.6). |
| Engine, not game | A fix must make the engine do what the data asks, for every level. No map-name special cases on the arena path. |
| Facts from the data | Formats and behaviour are worked out from the data, ArenaVM's checks and hand tests. Never from Ritual's `code/` folder; never by running `EF2.exe`. Values that can't be established are marked assumed or inferred in the code. |
| Test | Add a unit test when the behaviour can be pinned down without game data (most `src/arena` tests use small fixtures). |
| Gate | `scripts/check.sh` must pass, including the Alice check when `ARENAVM_ALICE` is set. |
| Commit | One fix per commit on `arenavm`, message stating the symptom, the cause, the fix and how it was verified, ending with the `Co-Authored-By` line. |
| Record | `ARENAVM.md` (phase results, known gaps), `docs/games/<game>/` (what the player sees), this site (architecture, features). |
| Capture | Root cause → `vg trouble`; a decision → `vg memory`; the outcome → `vg log --tags arenavm`. |

Examples recorded in the vault as trouble notes: inline models never drawn, chairs and tables
flickering, white areas in captures, the tutorial not advancing, Windows-1252 text, menus found by
the name inside the file, the player falling through a rising lift.

## Adding a feature

1. Find what the game's data asks for: the script commands (`--arena-script-check` lists unknown
   ones, most used first), the definition keys, the interface files.
2. Implement it where its data is read (see the [code map](../code-map.md)): a script command in
   `world.rs`, `acting.rs` or `arsenal.rs`; a format in its reader; a profile value in
   `games/mod.rs` only if it is an engine difference between games.
3. Gate shared modules with `games::active()` so Alice keeps its path.
4. Add a check or a hook if hand testing would otherwise be the only way to see it.
5. Write the feature on this site as What / How / Where / Why / How to test, and update the
   architecture page it touches.
6. Raise the version in `Cargo.toml` when a set of fixes is bundled into a new app.

## Playing a level through the real loop with a drive route

The visit check is staged: it teleports to triggers and kills or damages targets directly, so a
level can reach its exit there and still not be playable. A drive route (`ARENAVM_DRIVE`, since
`425d449`) plays the level through the real game loop from player actions, and is how training 1
to 3 and, since `a8a73cd`, the whole of mission 1 (`m1l1a` to `m2l0`, reaching `m2l1-sfa`) were
shown to play to their exits, with no teleports since `ae0249c`
([drive routes](../features/drive-routes.md)).

```mermaid
flowchart TD
    V["visit check reaches the exit<br/>(or the level note says where it stops)"] --> P["plan points: --arena-route-check for the way,<br/>--arena-floor-map, --arena-sight-check for targets,<br/>ARENAVM_TRACE=volumes with --arena-path-check,<br/>the level note's places"]
    P --> W["write steps in scripts/drives/ef2/&lt;map&gt;.drive:<br/>skip, free, go, face, aim, use, hold, climb, fire, weapon, level"]
    W --> R["ARENAVM_DRIVE=@scripts/drives/ef2/&lt;map&gt;.drive<br/>arenavm --data &lt;discs&gt; --map &lt;map&gt; --frames 200000"]
    R --> O{"every objective done,<br/>next level reached?"}
    O -->|yes| D["record: level note, KNOWN_ISSUES.md,<br/>commit the route"]
    O -->|"gave up on a step"| Q{"the route or the engine?"}
    Q -->|route| W
    Q -->|engine| F["fix in the engine (Fixing a bug),<br/>then run the route again"]
    Q -->|"can't tell"| T["end the route there (or, last resort, tp past it);<br/>record what is not established"]
    F --> R
    T --> D
```

| Step | Rule |
|---|---|
| Start from the level note | `docs/games/<game>/levels/<map>.md` says what the level asks of the player and what the visit check reached. Begin the route with `free`, so the opening scene finishes first; if the opening names a `skipthread`, begin with `skip` then `free` instead (`m1l1a`'s opening drops from 125 s to 6 s; [scene skipping](../features/scene-skipping.md)). |
| Plan points | `--arena-floor-map "map x0 y0 x1 y1 cell ztop"` prints the floor's depth below `ztop` a cell at a time; `ARENAVM_TRACE=volumes` with `--arena-path-check` lists triggers, ladders and terminals. Use `go x y` for walking, `go x y z` to look up or down while walking, `climb x y z` on ladders. |
| Plan the way over a large map | `--arena-route-check "map x0 y0 z0 x1 y1 z1"` (since `463cf5b`) prints the path-node route a character would walk between two points as `go x y` lines to paste in; check doubtful legs with the floor map. The `m1l2b` and `m1l2c` routes were planned this way. The route is tested against the collision after the script's first 5 s, so a forcefield raised or dropped later isn't reflected. |
| Where to fire from | For a target that must be shot (a coupling, a node, a conduit), `--arena-sight-check "map x y z radius [hx hy hz]"` lists the places with a clear shot, nearest first; `go` there, `aim <targetname>` (since `3d8aa2a`; the trigger or model the script names, such as a coupling's damage trigger), `fire`. See [finding where a player can shoot a target from](#finding-where-a-player-can-shoot-a-target-from). |
| Aim by name | Prefer `aim <targetname>` to `face x y z` for anything shot or scanned: it turns to the middle of what a shot hits on the target (`drive: aim … (damage box)` says what it found), and keeps the view there until a step turns it, so a player still sliding from a walk stays on target (`aa96a4e`). A hand-picked `face` point can count as a hit while looking wrong, as `m1l1a`'s shots through the lattice did. Since `11c70b1` every route's shots and tricorder uses aim by name. |
| Floor-map resolution | Use cells of about 20 units. At 50, `ent-training3`'s walkway of narrow beams didn't show, and the route was wrongly thought to need a teleport; at 20 it does. Map a small area finely rather than a large one coarsely. |
| Clip brushes | The floor map and the player's collision include clip brushes, which nothing draws: a moveclip pillar in front of a target, or clip brushes boxed round props (`ent-training1`'s crates). A `go` sticks on them as on a wall; walk round. Since `3b6cc31` shots pass them, so fire at what stands behind ([shots and clip brushes](../architecture/collision-movement.md#shots-and-clip-brushes)). A shot that still stops on nothing visible is worth a look as an engine fault. |
| Follow the level's way | Before suspecting the engine, read how the level means the player to go: a trigger that removes a clip (`ent-training1`'s pit), a walkway that isn't a straight line. Check heights and jumps with `--arena-path-check` (a crouch-jump rises 85 units, a standing jump 66). |
| Comments and `;` | A `#` comment runs to the end of its line, `;` included (since `af83148`); `;` outside a comment separates steps on one line. Before `af83148` a `;` in a comment started a step, so older notes say to avoid it. |
| `@` paths | `ARENAVM_DRIVE=@scripts/drives/ef2/<map>.drive` is read from the folder the command is given in (since `af83148`), though the program then moves to its home folder. A path that can't be read prints `drive: can't read <path>: <error>` and runs no drive; check for that line first when a run does nothing. |
| Fire with the aiming hook | Under `ARENAVM_AIM`, `fire s` pulls the trigger only while something is in the aim's sights (since `af83148`), so a long `fire` step during a wave saves ammunition; without the hook it fires for the whole step. The hook turns the view to the nearest enemy, so it takes `face` and `aim` shots off their targets: a route that shoots or scans things by aiming must be run without it, and its first comment must say which (`36bdad3`). |
| Play the chain as one game | Write each route from the inventory a player would have arriving, not a fresh `--map` loadout, and run the chain as one game before calling a mission played: mission 1's routes, written level by level, ran the plasma weapons dry in `m1l1c` when played on from `m1l1a`, and now shoot with the phaser from there (`4abea66`). Picking a weapon again after a tricorder panel matters: holding Use on a panel takes the tricorder out, and it stays out. |
| Fights in waves | A spawn wave that seems too strong may be several waves, each waiting for the last to die (`m2l2`'s barracks: four of one to three). `ARENAVM_TRACE_PRINT=1` shows what the level's scripts print; a character holding a cover node out of sight can hold the next wave back, so hunt through the area rather than wait. `ARENAVM_TRACE_WEAPON=1` counts characters' shots (`npc shot`). |
| Fire crouched where only that reaches | `fire s crouch` (since `463cf5b`) holds crouch while firing; `--arena-sight-check` marks such places `, crouched` (`m1l2b`'s generator 1 power cup is hit only crouched). |
| Chain the levels | End a route with `level <next map>`, and run a later level's route chained from the one before rather than with `--map` where the level's state depends on how it was entered: `m1l2c`'s second visit is set up by `m1l2b`, and `m1l2a`'s weapon slots are those carried from `m1l1c`. Say in the route's comments how it is meant to be entered. |
| Start late in a chain from a save | A drive's `save <name>` step saves where the loop makes saves (not during a scene); `ARENAVM_LOAD=<name>` (or `auto`, the save each level change writes) starts the next run there, kept levels and waiting threads included (since `c0ccc52`). `m3l1a` was tried this way from its arrival save rather than replaying `m2l2` and visit 1 each time. |
| Levels you come back to | Since `c0ccc52` a level the scripts leave comes back as it was left, unless the change followed `noIntermission` (assumed rule, `814ec67`); a route that returns to a level must be run chained the way a player would come, not started with `--map` ([levels kept across level changes](../features/kept-levels.md)). `Back to <map> as it was left` in the output says a kept level was restored. |
| Lifts with teammates | A lift whose call volume names teammates (`requiredentity`) waits until they stand in it (since `be65fb2`): stand on it and `wait` (about 20 s for `m1l1c`'s end lift), then let it go. At the top they may stand in the way; they step aside when the player comes close in front (since `bf08712`), or leave by another edge. `report 30` shows each character's position against the player's. |
| Weapon slots | `weapon n` counts the weapons carried, from 1, so the slot of a given weapon depends on how the level was entered: with `--map`, the level's own loadout; arriving from the previous level, what was carried over. Run a route the way it was written (the routes are run with `--map <their map>`, as in [testing](../testing.md#drive-routes)) and say so in its comments; check the hands with `ARENAVM_TRACE_WEAPON=1` when a slot is in doubt. |
| Scenes that start on the way | A scene that starts when the player walks into its trigger holds the player before the `go` reaches its point. End that leg with `go x y scene` (since `9b80be6`), which is done when a scene takes hold, and follow it with `skip` (`m2l1`'s Tuvok scene at the main entrance). |
| A dead player ends the drive | Since `2bf6b77` a drive whose player dies prints `the player died during [<n>] <step>` and ends (before, the game sat paused on the mission-failure screen and the output simply stopped). Where a route keeps dying, heal on the way, as `m4l1a`'s route does at the east health console. Fights are where routes are most likely to stop: since `5940b9d` characters fire at the data's rate, but an open fight against a group is still lost easily. |
| Waypoints for jumps | `go x y jump` jumps whenever the feet touch ground for the whole leg. Walk to an explicit take-off point with a plain `go`, give `jump` only on the leg across the gap, then a plain `go` from the landing, rather than one long jumping leg. |
| Act as a player | Only player actions: walk, face or aim, Use, hold, crouch, jump, fire, change weapon. Wait for scenes with `free`, for level loads with `level <name>`. `report` prints the dump's first lines where a step's outcome is in doubt. |
| Read the run | `drive`, `objective` and `scan` lines show each step, each objective and what the tricorder is on. `drive: gave up on '<step>'` names what is in the way. Doors close after their `wait` (3 s without one), so walk through promptly and straight; since `4fb4bb2` a door with spawnflag 32 stays open until its script closes it ([doors](../features/doors.md)). Steer through a sliding door's middle, not diagonally: an 80-unit door's open leaf edge stops the player (`m3l2`, `ece5ff1`). |
| Engine, not route | If a player could do it and the drive can't, find out why before working round it: `isplayeronground`, driven ladder climbing, shots stopping on clip brushes, scenes that couldn't be skipped, solid effect emitters (`m1l1a`), touch triggers that ignored characters and damage triggers with no health (`m1l1b`), call volumes that didn't wait for their passengers, characters left behind by lifts, a lift going past its stop and teammates who wouldn't step aside (`m1l1c`, `m1l2b`) were engine gaps found this way; training 1's crates, training 3's cave and `m1l1c`'s green9 (the way on, taken for a gate) were route faults. So was `m3l2`'s way to the transporter room (`ece5ff1`): a crouch-height tunnel the route had not crouched into; look for low passages with `go x y crouch` before calling a level blocked. A scene that freezes only after a load (`9060cfa`), a ramp that rolled sideways (`3e10cb3`) and creatures hanging in the air (`38f7dc8`) were engine gaps. So were `m4l1a`'s cubby lurkers (push triggers, breakable brushes and player clips stopping characters, `5e4bff7`), the player stalling on a tilted grate (`5e4bff7`), a cart's body dropping its rider, `suicide` and an origin-brush door (`ad05f01`), and a phaser that never recharged (`cb55b46`); its crate climb, long taken for an engine gap, was a route fault. Use `ARENAVM_TRACE_FEET` (`frozen`, `drive: held up at`) and `ARENAVM_TRACE_ACTORS`/`_STATES` to tell them apart ([trace hooks](../features/trace-hooks.md)). |
| Hooks are not player actions | Where a route needs a hook (such as `ARENAVM_AIM` or `ARENAVM_GOD`), say so in the route's first comment, the level note and the status table, and record why the result may not be the game's. |
| Teleports are a last resort | No route uses one since `ae0249c`. Where the cause of a block isn't established, end the route there (as `m1l1a`'s did until `df6b579`, and `m1l1c`'s until `b55f4df`) rather than teleport (as `m3l2`'s did from `8f0a71b` to `ece5ff1`, and `m4l1a`'s did in the shuttle bay until `35fee47`); a `tp` past it is allowed only when the route is the likely fault. Either way say so in the route's comments, the level note and `KNOWN_ISSUES.md`. |
| Re-run old routes | The gate doesn't run routes, so a route that worked can stop later unseen. Re-run earlier routes after engine changes, with a fresh `ARENAVM_HOME` and **with the hooks their headers give, no others**: the `m1l1a` and `m1l1b` stops recorded at `9da9435` and `a74249e` as a regression were runs with `ARENAVM_AIM` set (`36bdad3`). Before blaming a commit, check whether the stop depends on a few units of where the step before ended (a waypoint grazing a corner, as `m1l1a`'s `go 900 -950` did; read the floor map round it), since that makes a bisect point at an unrelated commit. Record any stop in `KNOWN_ISSUES.md` and here. |
| Record | Commit the route in `scripts/drives/ef2/`; update the level note's status and `KNOWN_ISSUES.md`; update this site ([implementation status](../implementation-status.md#levels-that-reach-their-exit-without-hands), [testing](../testing.md#drive-routes)). The gate doesn't run routes, so name the route run in the commit message. |

## Finding where a player can shoot a target from

Much of mission 1 opens the way by shooting things: distribution nodes, power couplings, plasma
conduits. A route needs a place to fire from, and a target in sight of no place to stand is a sign
that the way to it is something else: a crawlway, a hole a shot opens, or something ArenaVM wrongly
treats as solid. `--arena-sight-check` (since `df6b579`) answers the first question and shows when
the second applies ([collision and movement](../architecture/collision-movement.md#where-a-player-can-shoot-from)).

```mermaid
flowchart TD
    T["target to shoot: its trigger's place and size<br/>(F8 dump, ARENAVM_TRACE=volumes, level note)"] --> S["--arena-sight-check<br/>&quot;map x y z radius hx hy hz&quot;"]
    S --> L{"places listed?"}
    L -->|yes| G["go to the nearest reachable one,<br/>aim at the target by name, fire"]
    L -->|no| W["widen the radius; look at crouched places<br/>and the far side of fields and walls"]
    W --> N{"still none?"}
    N -->|"no: found"| G
    N -->|yes| R["read the level's way: holes a shot opens,<br/>crawlways (floor map at about 20 units)"]
    R --> B{"the way in is blocked?"}
    B -->|"by something not drawn as solid"| F["engine fault: what blocks?<br/>drive's gave up line, ARENAVM_PROPS=1"]
    B -->|no| G
    G --> V["run the route: the target's thread runs<br/>(objective, field down)"]
```

| Step | Rule |
|---|---|
| Find the target | Use the trigger the shot must reach (`powercoupling1_trigger`, not the drawn model): its origin and, for a volume, its half size as `hx hy hz`, so the check aims at the box's corners as well as its centre. |
| Read the list | `<n> of <floors> places to stand have a clear shot at …`, then `x y z  <d> away`; `, crouched` marks places only a crouched body fits, which a route reaches with `go … crouch`. The list is nearest first and 40 long; `ARENAVM_SIGHT_LIST=n` shows more. |
| The script's state | The check runs the level's script for 5 s only. A forcefield or door a later scene opens or shuts is as it is at 5 s; a place behind it may be listed but not yet reachable. |
| None found | Not an engine fault by itself: `m1l1a`'s power coupling 1 is in sight of no standing place outside its shaft, and the player's way in is a crawlway from the hole a shot conduit leaves. Look for that way before suspecting the engine; then, if the way is blocked, find what blocks it (`m1l1a`'s was solid spark emitters, fixed in `df6b579`). |
| Shots that should reach | The check uses `shot_sweep`, as weapons do: clip brushes that aren't solid don't stop it, inline models (forcefields) do. Characters aren't in its collision. |
| Record | The firing place goes in the route, then `aim <targetname>` (the target's script name) and the shot, with a comment saying what is shot; the level note says how the target is reached. |

## Keeping Alice working

- Every shared change is gated on the profile or on the format; Alice's profile is the default.
- `--validate-all` runs in the gate when `ARENAVM_ALICE` is set; each phase also compares one
  rendered Alice capture by eye.
- Alice's documents stay in Looking Glass's `docs/` so upstream merges don't conflict.

## Making an app

`python3 tools/build_bundle.py --game ef2 --data "../games/Elite Force 2"`, at the end of a phase
or a fix release. The app is ad hoc signed and for the developer's own machine only
([packaging](../build/packaging.md)).

## This site

| Rule | Detail |
|---|---|
| Branch | `docs`, an orphan branch, checked out as the `engine-docs` worktree. Never commit it from `engine/`. |
| Facts | Checked against the code at a named commit; inference marked. No game content. |
| Structure | Architecture pages have Architecture Overview, Key Symbols, API Reference, Debugging. Feature pages have What, How, Where, Why, How to test. Headings stay stable for `sio docs page <page> --section <heading>`. |
| Layout | Four tiers kept with VibeItOut: definition, design and specification (still to be written) and this implementation site. Edit the pages under `implementation/narrative/` and the navigation in `site.yml`; `docs/` and `mkdocs.yml` are generated. |
| Build | `vio-docs build`, `vio-docs check`, then `zensical build --strict` (see [setup](../build/setup.md)). |
| Publish | The branch is on GitHub since 27 December 2026. Hosting it as a website needs the developer's go-ahead; there is no pages target yet. |
| History | Every change gets a line in [revision history](../revision-history.md). |
