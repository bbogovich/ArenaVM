# Workflows

How work is done on ArenaVM: fixing what a hand test finds, adding a feature, keeping Alice
working, and keeping this site and the vault current. There is no ArenaVM specification yet, so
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
    R --> R2["hooks: ARENAVM_TELEPORT, ARENAVM_USE,<br/>ARENAVM_TRACE_FEET, ARENAVM_GIVE,<br/>ARENAVM_FIRE, ARENAVM_MENU"]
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
