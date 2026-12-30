# Things scripts switch and step through

## What

Four small things of Elite Force's maps that a script or a trigger sets going: the glow of a stasis teleporter, a crew
member's beam with nobody in it, the hidden guns of the stasis ship, and the frames of a placed model, such as an arm that lets go
of a crystal. Since #113 they do what the game's library does with them, read there without running it.

Items: R-EF-004.

## What they do

| Class or key | What it does |
|---|---|
| `fx_teleporter` | A tube of light that widens upwards, about a line of light, with the sound of the teleporter. Bright motes rise from it when the player is within 256 units, unless flag 2 is set. A use turns it off or on; flag 1 starts it off |
| `fx_crew_beam_in` | A use shows the coming of a crew member at the `target`, or at its own place without one: the Federation's by default, the Borg's with `type` 2, the stasis creatures' with 3. With flag 1 it is the going. Nobody is brought or taken away: the script does that |
| `misc_stasis_shooter` | A gun in a thing that breaks, the one whose `target` it is. A use turns it on or off. It looks about each half second, 512 units each way, and fires at the player or the nearest it sees who isn't of the `stasis` side; then it rests 2 to 4 s. Its shot flies 550 units a second and does 3, and 2 more for each skill. It is silent once the thing is broken, and without one |
| `SET_STARTFRAME`, `SET_ENDFRAME`, `SET_LOOP_ANIM` | A placed model goes a frame at a time to its end frame, either way, and stops there, or begins again when it is to loop. The script that set the end waits until it is first reached |

Those keys do nothing to a character, whose clips are its own; `borg3/fostermoan` sets them on one all the same.

## How

1. `level/devices.rs` reads the three classes from the map into `Kept::devices`, which a saved game holds, and `use_device` switches one.
   `work_devices` runs each tick. What is drawn is shared and names no game: `script/fx/tubes.rs` for the tube, and
   `script/fx/beaming.rs` for the beams, which are those of [characters who come and go](elite-force-characters.md).
2. `level/frames.rs` holds where each model is in its frames, and tells the drawing with `Event::Frame`. `prepare` keeps apart from the
   level's own mesh the models scripts may step through (`placed::scripted`).

## Where

| File | Symbols |
|---|---|
| `src/games/ef1/level/devices.rs` | `CLASSES`, `Scene::use_device`, `work_devices` |
| `src/games/ef1/level/frames.rs` | `prepare`, `Scene::set_frames`, `step_frames` |
| `src/arena/script/fx/tubes.rs` | The tube of light |
| `src/arena/render/effects.rs` | `hold_frame` |

## Assumed

- Which of the tube's figures are its ends and which their growth, and its colours.
- The gun shoots from its own place, and what its shot looks like.
- A frame is there for a twentieth of a second. One told to end on the frame it rests on is done at once.

## How to test

| Test | Expect |
|---|---|
| `src/games/ef1/level/devices_tests.rs`, `frames_tests.rs`, `src/arena/script/fx/tubes.rs` | Pass |
| `--map stasis1`, look at 152 -1296 116 | The tube, its line and its motes |
| The same, walk from 150 100 to 150 236 and face 0 700 220 | The guns of the wall ahead fire within 4 s |
