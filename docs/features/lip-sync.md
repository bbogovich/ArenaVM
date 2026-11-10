# Lip-sync and face morphs

## What

Characters move their faces: mouths follow the words of a spoken line, expressions and single
shapes set by scripts and clip events show, and everyone blinks. The shapes are the game's own
morph targets, read from each character's `.skm` morph files and driven by the `.lip` file that
goes with each line of speech. Until `62df245` no character's morph file loaded, so every mouth
stayed shut; the fix brought lip-sync to every character at once.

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
5. **Shown weights.** Each frame the shown weights move towards what is asked at `MORPH_RATE`
   (14 a second); lids follow faster, and a blink (0.18 s, every 2 to 7 s) closes both whatever
   else the face is doing.
6. **Skinning.** `Actor::skin` sums each morph file's target offsets by weight per morph vertex,
   then adds each mesh vertex's delta to its bone offsets before posing.

```mermaid
flowchart LR
    SKM[".skm files"] --> MP["Morphs::parse<br/>-1 → u32::MAX"] --> RIG["Rig::morphs,<br/>surface_morphs"]
    LIP[".lip file"] --> PL["parse_lip → Lip rows"] --> SP["Actor::speak"]
    SCR["morph / unmorph,<br/>clip events"] --> MO["Actor::morph"]
    SP & MO --> FACE["Actor::face: targets → weights<br/>(LIP_RATE 20, MORPH_RATE 14, blink)"]
    FACE --> SK["Actor::skin: deltas per morph vertex"]
    RIG --> SK
```

## Where

| File | Symbols |
|---|---|
| `src/arena/actors/rig.rs` | `Morphs`, `Morphs::parse`; `Rig::morphs`, `Rig::surface_morphs`, `Rig::expressions` |
| `src/arena/actors/mod.rs` | `Lip`, `parse_lip`, `is_mouth`, `LIP_RATE`, `MORPH_RATE`; `Actor::morph`, `unmorph`, `speak`, `face`, `skin`, `face_report` |
| `src/arena/script/acting.rs` | `say`: the `.lip` beside a spoken line; `ARENAVM_TRACE_FACE` in `tick_all` |

## Why

- **`-1` kept, not refused.** The `.skm` format uses `-1` for vertices outside every target; a
  reader that refuses negatives refuses every real file. Mapping it to a value that indexes
  nothing keeps the skinning loop unchanged.
- **One mouth shape at a time.** The `.lip` rows name visemes in turn; letting them pile up
  would blend every mouth shape of a line. Brows and lids, which are not mouth shapes, do
  stack.
- **Weights eased, not set.** Shapes reached at the lip rate would snap; easing at `MORPH_RATE`
  gives the in-between frames the data doesn't store. The easing rate and the blink timing are
  ArenaVM's own choices (**assumed**), not read from the game.

## How to test

| Test | Expect |
|---|---|
| Unit test `vertices_no_target_moves_are_kept_not_refused` (`src/arena/actors/rig.rs`) | A `-1` entry becomes `u32::MAX`; the morph vertex count ignores it |
| Unit test `a_broken_morph_file_is_refused_not_trusted` (`src/arena/actors/rig.rs`) | A file without `MRPH` is refused |
| `ARENAVM_TRACE_FACE=<targetname> ARENAVM_TRACE=<map> arenavm --data <discs> --arena-script-check` | Per frame: `face <time> <name> at <origin> draw <bool> mesh z <lo>..<hi> lip <row>/<rows> shapes in rig <n> shown <shape=weight …>`. A speaking character has a non-zero `shapes in rig` and changing mouth weights |
| `ARENAVM_LOOK=<targetname> ARENAVM_FOV=12 ARENAVM_CAPTURE_EVERY=400 arenavm --data <discs> --map <map> --frames N --capture out.png` | Zoomed captures of the character's face every 400 frames; the mouth open while they speak |
| Hand test: a training level | Characters' mouths move with their lines |

Introduced in `62df245` ("Read morph files whose untouched vertices are marked -1"). Checked with
the face trace (19 targets on the character checked) and a zoomed capture series, and confirmed
by the developer by hand. After 0.8.6.
