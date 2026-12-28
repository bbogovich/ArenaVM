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

## How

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

```mermaid
flowchart TD
    S["script: skipthread &lt;name&gt;<br/>(Null clears)"] --> W["World::skip_thread"]
    K["Esc / Start, no menu open"] --> SS["World::skip_scene"]
    D["drive step skip<br/>→ Controls::skip"] --> SS
    W --> SS
    SS --> Q{"skip thread given,<br/>cinematic or frozen?"}
    Q -->|yes| R["take the name; World::run_thread"]
    Q -->|"no (key)"| M["open ingame_singleplayer"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::skip_thread`, `World::skip_scene`; `skipthread` in `commands/triggers.rs` (no longer in `LATER`) |
| `src/arena/viewer/input.rs`, `src/arena/viewer/player.rs` | `run`: Esc or Start tries `skip_scene` before the menu; `driven.skip` |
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
- **Saves.** `skip_thread` is in the save record since issue #14, but saves can't be made during a scene.

## How to test

| Test | Expect |
|---|---|
| `ARENAVM_DRIVE=@scripts/drives/ef2/m1l1a-borg_sphere.drive arenavm --data <discs> --map m1l1a-borg_sphere --frames 200000` | The first step, `skip`, ends the opening: FindChell shows at about 6 s and the player is free (125 s before `e212c35`) |
| `ARENAVM_DRIVE="skip; free; report" arenavm --data <discs> --map <map> --frames N` on a level whose opening names no skip thread | `drive: no scene to skip in 60 s`, then the route goes on |
| Hand test: `--map m1l1a-borg_sphere`, Esc during the opening | The opening ends and play starts; Esc again opens the game menu |
| `scripts/check.sh` | Passes |

There is no unit test of `skip_scene`. `e212c35` ("Skip scenes that give a skipthread, with Esc or
the drive's skip") was checked with the `m1l1a` drive and the gate; after 0.8.8.
