# Lip-sync and face morphs

## What

Characters move their faces: mouths follow the words of a spoken line, expressions and single
shapes set by scripts and clip events show, and everyone blinks. The shapes are the game's own
morph targets, read from each character's `.skm` morph files and driven by the `.lip` file that
goes with each line of speech. Until `62df245` no character's morph file loaded, so every mouth
stayed shut; the fix brought lip-sync to every character at once.

Since `c07ec7f` (merged as `8f639c3`) the expressions a line's `.lip` rows name (`exp_Laugh`,
`exp_Fear` and the like) last only as long as they should. A whole expression replaces the
line's previous one; one that moves only lids or brows goes on top of it. `MORPH_Base`,
`exp_Base`, `exp_morph_base` and the end of the line put the face back to rest. Before, every
expression a line named was set as a lasting target and the base words were ignored, so
expressions piled up through a line and stayed after it, and every later mouth shape was added
to them: Chell in `m1l1a` was left with her brows both up and down, sneering and with her mouth
half open at rest, gaping on every vowel.

The same work checked the mouth shapes themselves and found them right: offsets in each
weighted bone's frame, their sign and axes, the vertex indexing and the row timing all match the
data, and the rigs have no jaw bone, so a mouth opens only by its shapes. The common `c-t` shape
lifts the lips; that is the original's own animation, not a fault. Two hooks came with the
checks: `ARENAVM_MORPH` pins faces to chosen shapes, and `ARENAVM_TRACE_SHAPES` reports where each
shape moves the face.

## How

1. **Morph files.** `Rig::load` reads the base mesh's `morphfile` and, for each replaced head
   mesh (`replacesurface`), the replacement's own morph file. `Morphs::parse` reads an `.skm`:
   the `MRPH` header, a table giving each mesh vertex its morph vertex, and each named target's
   rows of (morph vertex, offset).
2. **Untouched vertices.** The vertex table marks a vertex that no target moves with `-1`. It is
   kept as `u32::MAX` ("no morph vertex"), which finds no delta when skinning, and does not count
   towards the number of morph vertices. Before `62df245` any negative value refused the whole
   file, so the rig had no targets and every weight drove nothing.
3. **What the face is asked for.** `Actor::morph` and `unmorph` set or clear a named shape
   (`morph_…`) or an expression from the definition, which names a set of shapes with weights.
   Script commands (`morph`, `unmorph`) and clip events use them.
4. **Speech.** When a character speaks (`playdialog`, `simpleplaydialog` and clip events, through
   `acting::say`), the line's `.lip` file is read next to the sound and handed to `Actor::speak`. `parse_lip` keeps one row
   of shape names per step; `Actor::face` reaches rows at 20 a second (`LIP_RATE`). A mouth shape
   (`morph_a-i`, `morph_m-b-p`, `morph_o` and the rest, `is_mouth`) replaces the previous one;
   `morph_mouth_base` closes the mouth; `morph_eyes_base` clears brows and lids; any other word
   is a shape or expression. At the last row the mouth closes.
5. **Expressions in a line** (since `c07ec7f`). Any other word in a row is looked up among the
   rig's expressions (or, if it starts `morph_`, taken as one shape); a name no model defines
   (`exp_o_85`) does nothing. `Actor::lip_shapes` records each shape the word sets, and whether a
   **whole** expression set it: one with any shape that isn't a lid or a brow. A whole expression
   first clears the line's earlier whole-expression shapes (`clear_lip_shapes(true)`), so it
   replaces them, while lid- and brow-only shapes stay and the new one goes on top. `MORPH_Base`,
   `exp_Base` and `exp_morph_base` clear the mouth and every recorded shape, as do the line's last
   row and the start of the next line (`Actor::speak`). Shapes set by scripts (`morph`) or clip
   events aren't recorded, so a line's end doesn't clear them.
6. **Shown weights.** Each frame the shown weights move towards what is asked at `MORPH_RATE`
   (14 a second); lids follow faster, and a blink (0.18 s, every 2 to 7 s) closes both whatever
   else the face is doing.
   With `ARENAVM_MORPH="<shape> <weight> …"` set, the shown weights are replaced every frame by
   those shapes alone (a missing weight is 1), on every character.
7. **Skinning.** `Actor::skin` sums each morph file's target offsets by weight per morph vertex,
   then adds each mesh vertex's delta to its bone offsets before posing. The offsets are in the
   frame of the bone each vertex is weighted to, as the mesh's own offsets are.
8. **Shape report.** With `ARENAVM_TRACE_SHAPES` and `ARENAVM_TRACE_FACE`, `Actor::shape_report`
   gives, for each of the rig's shapes at full weight under the current pose, the vertices it
   moves, its mean and largest move, where they sit, the mean stored offset, the mean move above
   and below their middle, and the bones they ride; `ARENAVM_TRACE_SHAPES=vertices` adds a line
   per vertex.

```mermaid
flowchart LR
    SKM[".skm files"] --> MP["Morphs::parse<br/>-1 → u32::MAX"] --> RIG["Rig::morphs,<br/>surface_morphs"]
    LIP[".lip file"] --> PL["parse_lip → Lip rows"] --> SP["Actor::speak"]
    SCR["morph / unmorph,<br/>clip events"] --> MO["Actor::morph"]
    SP --> EX["lip rows: mouth shape replaces mouth;<br/>whole expression replaces whole;<br/>lid/brow-only on top (lip_shapes)"]
    BASE["MORPH_Base, exp_Base,<br/>end of line, next line"] -->|clear| EX
    EX & MO --> FACE["Actor::face: targets → weights<br/>(LIP_RATE 20, MORPH_RATE 14, blink)"]
    PIN["ARENAVM_MORPH"] -.->|replaces weights| FACE
    FACE --> SK["Actor::skin: deltas per morph vertex,<br/>in each bone's frame"]
    RIG --> SK
```

## Where

| File | Symbols |
|---|---|
| `src/arena/actors/rig.rs` | `Morphs`, `Morphs::parse`; `Rig::morphs`, `Rig::surface_morphs`, `Rig::expressions` |
| `src/arena/actors/mod.rs` | `Lip`, `parse_lip`, `is_mouth`, `LIP_RATE`, `MORPH_RATE`; `Actor::morph`, `unmorph`, `speak`, `face`, `skin`, `face_report`; since `c07ec7f` `Actor::lip_shapes`, `clear_lip_shapes`, `shape_report`, `pinned_morph` (`ARENAVM_MORPH`); test `a_spoken_expression_ends_with_its_line_or_its_morph_base` |
| `src/arena/script/acting/speaking.rs`, `acting.rs` | `say`: the `.lip` beside a spoken line; `ARENAVM_TRACE_FACE` and `ARENAVM_TRACE_SHAPES` in `tick_all` |

## Why

- **`-1` kept, not refused.** The `.skm` format uses `-1` for vertices outside every target; a
  reader that refuses negatives refuses every real file. Mapping it to a value that indexes
  nothing keeps the skinning loop unchanged.
- **One mouth shape at a time.** The `.lip` rows name visemes in turn; letting them pile up
  would blend every mouth shape of a line. Brows and lids, which are not mouth shapes, do
  stack.
- **Expressions last until the next one or the base.** The `.lip` files name `MORPH_Base` and
  `exp_Base` to end an expression, and name a new expression when the face changes; an
  expression that lasts beyond its line would leave a character snarling at rest. That a whole
  expression replaces the last while lid- and brow-only ones go on top is ArenaVM's reading
  (**assumed**): the data doesn't say how the original combines them, and lids and brows are what
  `morph_eyes_base` treats as their own channel.
- **The shapes were checked, not changed.** The fault looked like bad geometry (a sneer, a gape),
  so each shape was pinned and captured close up on Tuvok and Telsia and traced with
  `ARENAVM_TRACE_SHAPES`; the geometry was right, and the fault was in which shapes stayed on.
- **Weights eased, not set.** Shapes reached at the lip rate would snap; easing at `MORPH_RATE`
  gives the in-between frames the data doesn't store. The easing rate and the blink timing are
  ArenaVM's own choices (**assumed**), not read from the game.

## How to test

| Test | Expect |
|---|---|
| Unit test `vertices_no_target_moves_are_kept_not_refused` (`src/arena/actors/rig.rs`) | A `-1` entry becomes `u32::MAX`; the morph vertex count ignores it |
| Unit test `a_broken_morph_file_is_refused_not_trusted` (`src/arena/actors/rig.rs`) | A file without `MRPH` is refused |
| Unit test `a_spoken_expression_ends_with_its_line_or_its_morph_base` (`src/arena/actors/mod.rs`) | A whole expression replaces the last, a lid expression stays on top, `MORPH_Base` and the line's end leave no targets |
| `ARENAVM_TRACE_FACE=<targetname> ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` | Per frame: `face <time> <name> at <origin> draw <bool> mesh z <lo>..<hi> lip <row>/<rows> shapes in rig <n> shown <shape=weight …>`. A speaking character has a non-zero `shapes in rig` and changing mouth weights |
| `ARENAVM_LOOK=<targetname> ARENAVM_FOV=12 ARENAVM_CAPTURE_EVERY=400 arenavm --data <discs> --map <map> --frames N --capture out.png` | Zoomed captures of the character's face every 400 frames; the mouth open while they speak |
| The face trace on a speaking character, read after the line ends | No shape left above 0 but blinks and what scripts set (before `c07ec7f`, brows, sneers and `morph_o` stayed) |
| `ARENAVM_MORPH="morph_a-i 1 morph_brows-up 0.5" ARENAVM_LOOK=<targetname> ARENAVM_FOV=5 arenavm --data <discs> --map <map> --frames N --capture out.png` | The face shows those shapes only, close up |
| `ARENAVM_TRACE_SHAPES=1 ARENAVM_TRACE_FACE=<targetname> ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` | After each face line, `shape <name>: <n> vertices, mean move …, largest …, around …` and a line with the raw mean offset, the moves above and below the middle and the bones; `=vertices` adds a line per vertex |
| Hand test: a training level | Characters' mouths move with their lines |

Introduced in `62df245` ("Read morph files whose untouched vertices are marked -1"). Checked with
the face trace (19 targets on the character checked) and a zoomed capture series, and confirmed
by the developer by hand. After 0.8.6.

`c07ec7f` was checked with the unit test, a face trace of Chell in the `m1l1a` visit check
(weights stuck after her lines before, none after), close-up captures of each shape pinned with
`ARENAVM_MORPH`, and the gate; it was merged into `arenavm` as `8f639c3`.
