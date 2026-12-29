# Scene skipping

## What

Since `e212c35` a scene can be skipped when its script has named a skip thread for it
(`skipthread <thread>`). Pressing Esc (or a controller's Start) while such a scene holds the
player runs that thread, as the script intends a skip to do, instead of opening the game menu.
Which key the original uses isn't in the data; Esc is **assumed**. A drive route skips with its
`skip` step ([drive routes](drive-routes.md)).

Before, `skipthread` was one of the commands accepted and counted as for later (`LATER`), so every
opening had to be sat through: `m1l1a`'s runs over two minutes, and real-loop drives spent most of
their time waiting for scenes.

Since issue #84 (R-EF-004) Elite Force's scenes can be skipped too, by the same keys and step. Its scripts name no
skip thread: a scene is run fast and unheard until its script gives the camera back, so all that the scene does still
happens.

## How

### A script's own skip


1. **Keeping the skip thread.** `skipthread <name>` in `commands/triggers.rs` stores the name in
   `World::skip_thread`. An empty name or `Null` clears it, which is how the scripts withdraw it
   when a scene ends.
2. **Skipping.** `World::skip_scene` does nothing and answers false unless there is a skip thread
   and a scene holds the player (`World::cinematic` or `World::frozen`). Otherwise it takes the
   name out of `skip_thread`, so the thread runs once, and starts it with `World::run_thread`.
   What ends the scene (cameras given back, the player released, objectives shown) is the
   thread's own work.
3. **The key.** In `run`, Esc or Start with no menu open first tries `World::skip_scene`; only
   when it answers false does the in-game menu open. With a menu open, Esc closes it as before.
   Like the menu, the key is ignored in a `--frames` run.
4. **The drive's step.** `skip` waits until a skip thread is given and a scene holds the player,
   then sets `drive::Controls::skip` for one frame; the loop calls `World::skip_scene`. A `skip`
   with no scene to skip within 60 s prints `drive: no scene to skip in 60 s` and the route goes
   on.

### A scene run fast

1. **Which games.** `LevelScripts::hurries_scenes` in a game's rules says that its scenes are skipped this way. For such a game
   there is a scene to skip whenever a script's camera is on (`World::can_skip`), and no skip thread is looked for.
2. **On and off.** `World::skip_scene` sets `World::hurrying`; a second press unsets it and the scene goes on at its own speed.
   It also ends as the camera is given back, or if the player dies or the mission fails (`World::tick`).
3. **The steps.** `Game::hurry_scene` (`viewer/hurry.rs`) follows each drawn frame's own step with more of 0.05 s: the player,
   weapons, world, events, scripts, doors and triggers, in the frame's order. It takes at most a hundred seconds of the scene for
   each second played and at most 25 ms of a drawn frame, so the picture keeps moving and the keys answer; a level
   change asked for stops it.
4. **Sound.** Sounds and lines asked for meanwhile are dropped with their captions, and what was playing stops
   (`viewer/events.rs`, `Audio::hushed`). A script that waits for a line still waits as long as the line lasts, in the fast time.

```mermaid
flowchart TD
    S["script: skipthread &lt;name&gt;<br/>(Null clears)"] --> W["World::skip_thread"]
    K["Esc / Start, no menu open"] --> SS["World::skip_scene"]
    D["drive step skip<br/>→ Controls::skip"] --> SS
    W --> SS
    SS --> H{"hurries_scenes?"}
    H -->|"yes, camera on"| F["World::hurrying:<br/>Game::hurry_scene until the camera is given back"]
    H -->|no| Q
    Q{"skip thread given,<br/>cinematic or frozen?"}
    Q -->|yes| R["take the name; World::run_thread"]
    Q -->|"no (key)"| M["open ingame_singleplayer"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::skip_thread`, `World::skip_scene`; `skipthread` in `commands/triggers.rs` (no longer in `LATER`) |
| `src/arena/viewer/input.rs`, `src/arena/viewer/player.rs` | `run`: Esc or Start tries `skip_scene` before the menu; `driven.skip` |
| `src/arena/script/world.rs` | `World::can_skip`, `World::hurrying` |
| `src/games/mod.rs`, `src/games/ef1/level.rs` | `LevelScripts::hurries_scenes` |
| `src/arena/viewer/hurry.rs` | `Game::hurry_scene`, `steps` |
| `src/arena/viewer/events.rs`, `src/audio.rs` | What isn't heard: `Game::handle_events`, `Audio::hushed` |
| `src/arena/drive.rs` | `Step::Skip`, `Controls::skip`, `parse` (`skip`) |

## Why

- **The script's own skip.** The scripts already name what a skip runs, and that thread leaves
  the level as the scene's end would (**inferred** from `m1l1a`, where the skip shows FindChell
  and frees the player). Running it keeps the engine out of level logic.
- **Esc, assumed.** The data names no key for skipping. Esc already belongs to the game menu, and a
  menu over a scene that can be skipped is rarely wanted, so the key does both: skip when there is
  something to skip, menu otherwise.
- **Only while a scene holds the player.** A script may leave a skip thread set after its scene;
  requiring `cinematic` or a frozen player keeps Esc from running it in free play.
- **Once.** Taking the name before running it stops a second press from running the thread
  again.
- **Fast, for Elite Force.** Read from the game's library without running it: while a scene's camera is on, a press of one of
  the player's buttons (probably Use, **assumed**) sets the clock to a hundred times its speed, a second press sets it back, and
  the camera's end sets it back too. ArenaVM uses the keys that skip in the other game instead.
- **Lines still waited for.** The original neither plays a skipped scene's voices nor waits for them, so what runs beside them can
  end in another order. Waiting, in fast time, leaves everything where the unskipped scene does.
- **Steps, not one long one.** Walks, movers and triggers work only in small steps; and a scene of minutes done in a
  single frame would freeze the picture.
- **Saves.** `skip_thread` is in the save record since issue #14, but saves can't be made during a scene.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_DRIVE=@scripts/drives/ef2/m1l1a-borg_sphere.drive arenavm --data <discs> --map m1l1a-borg_sphere --frames 200000` | The first step, `skip`, ends the opening: FindChell shows at about 6 s and the player is free (125 s before `e212c35`) |
| `ARENAVM_DRIVE="skip; free; report" arenavm --data <discs> --map <map> --frames N` on a level whose opening names no skip thread | `drive: no scene to skip in 60 s`, then the route goes on |
| Hand test: `--map m1l1a-borg_sphere`, Esc during the opening | The opening ends and play starts; Esc again opens the game menu |
| `scripts/check.sh` | Passes |
| `cargo test skipping`, `cargo test hurry` | R-EF-004's TC-12: a hurried scene ends as the unskipped one does |
| `ARENAVM_SEED=7 ARENAVM_DRIVE="level borg1; wait 2; skip; free 400; wait 4; report 1500" arenavm --data <BaseEF> --map borg1 --frames 30000`, and again without `skip` | The 115 s scene is over in under three seconds, at 60 frames in 2.2 s at the slowest (#84). Both reports have the player, his health, the objectives and the eight characters alike; a patrolling borg is 3 units further on. No sound or line of the skipped part is played |
| The same with `voy5` | The 184 s scene is over in under three seconds, and the reports agree, but for Foster, who walks a round without end and is elsewhere on it: the scene ends half a second later in its own time |

`e212c35` ("Skip scenes that give a skipthread, with Esc or
the drive's skip") was checked with the `m1l1a` drive and the gate; after 0.8.8.
