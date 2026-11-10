# Workflows

How work is done on ArenaVM: fixing what a hand test finds, adding a feature, playing a level
through the real loop with a drive route, keeping Alice working, and keeping this site and the vault current. There is no ArenaVM specification yet, so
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
to 3 were shown to play to their exits, with no teleports since `ae0249c`, and `m1l1a` to where it
is blocked ([drive routes](../features/drive-routes.md)).

```mermaid
flowchart TD
    V["visit check reaches the exit<br/>(or the level note says where it stops)"] --> P["plan points: --arena-floor-map,<br/>ARENAVM_TRACE=volumes with --arena-path-check,<br/>the level note's places"]
    P --> W["write steps in scripts/drives/&lt;map&gt;.drive:<br/>skip, free, go, face, use, hold, climb, fire, weapon, level"]
    W --> R["ARENAVM_DRIVE=@scripts/drives/&lt;map&gt;.drive<br/>arenavm --data &lt;discs&gt; --map &lt;map&gt; --frames 200000"]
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
| Floor-map resolution | Use cells of about 20 units. At 50, `ent-training3`'s walkway of narrow beams didn't show, and the route was wrongly thought to need a teleport; at 20 it does. Map a small area finely rather than a large one coarsely. |
| Clip brushes | The floor map and the player's collision include clip brushes, which nothing draws: a moveclip pillar in front of a target, or clip brushes boxed round props (`ent-training1`'s crates). A `go` sticks on them as on a wall; walk round. Since `3b6cc31` shots pass them, so fire at what stands behind ([shots and clip brushes](../architecture/collision-movement.md#shots-and-clip-brushes)). A shot that still stops on nothing visible is worth a look as an engine fault. |
| Follow the level's way | Before suspecting the engine, read how the level means the player to go: a trigger that removes a clip (`ent-training1`'s pit), a walkway that isn't a straight line. Check heights and jumps with `--arena-path-check` (a crouch-jump rises 85 units, a standing jump 66). |
| Act as a player | Only player actions: walk, face, Use, hold, crouch, jump, fire, change weapon. Wait for scenes with `free`, for level loads with `level <name>`. `report` prints the dump's first lines where a step's outcome is in doubt. |
| Read the run | `drive`, `objective` and `scan` lines show each step, each objective and what the tricorder is on. `drive: gave up on '<step>'` names what is in the way. Doors close 3 s after opening, so walk through promptly and straight. |
| Engine, not route | If a player could do it and the drive can't, find out why before working round it: `isplayeronground`, driven ladder climbing, shots stopping on clip brushes and scenes that couldn't be skipped were engine gaps found this way; training 1's crates and training 3's cave were route faults. |
| Teleports are a last resort | No route uses one since `ae0249c`. Where the cause of a block isn't established, end the route there (as `m1l1a`'s does) rather than teleport; a `tp` past it is allowed only when the route is the likely fault. Either way say so in the route's comments, the level note and `KNOWN_ISSUES.md`. |
| Record | Commit the route in `scripts/drives/`; update the level note's status and `KNOWN_ISSUES.md`; update this site ([implementation status](../implementation-status.md#levels-that-reach-their-exit-without-hands), [testing](../testing.md#drive-routes)). The gate doesn't run routes, so name the route run in the commit message. |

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
| Build | `mkdocs build --strict` (see [setup](../build/setup.md)). |
| Publish | Only with the developer's go-ahead, through the `publish-pages` procedure. The manifest's forge is `none`, so there is no pages target yet. |
| History | Every change gets a line in [revision history](../revision-history.md). |
