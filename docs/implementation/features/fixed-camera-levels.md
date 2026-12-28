# Fixed-camera levels

## What

A level can be played through the script's own fixed cameras rather than the player's eyes:
the script cues a camera but leaves the player in control. The player is then drawn in the model
the script gave them, running or standing; the camera keeps turned towards what it `watch`es; the
level's triggers switch from camera to camera; and the player fights and has the HUD as in first
person. Secret map 3 (`ef2_minigame2`) is played this way. Since `bde9ede`; before, ArenaVM drew
no player body, ignored `watch` and never switched cameras, so nothing on screen answered
movement or look.

## How

1. **When a level is played through a camera.** `World::played_through_camera()` is true when a
   camera is cued (`World::active_camera`) and none of these holds: a `.cin` cinematic running
   (`cin_run`), the `cinematic` flag, the player frozen (`freezeplayer`), letterbox bars in
   place. That is the difference between a scene, where the player only watches
   ([script cameras](script-cameras.md)), and a level played from fixed cameras.
2. **The player's body.** Each frame the game loop calls `acting::tick_player_body(world, assets,
   show, yaw, moving)`, with `show` true while played through a camera (and not flying). The
   first time, it makes a `playerbody` entity, not solid, with an actor (AI off) from the model
   the script gave the player (`$player.model`, `World::player_model`), and keeps it in
   `World::player_body` with that model. It stands the body at the player's feet facing the
   player's yaw, playing `run` while the player moves faster than 20 units a second, else
   `idle`. A change of model replaces the body; otherwise the body is hidden. The body is left
   out of saves (`savestate::capture` drops `playerbody` entities and their actors).
3. **Watching.** `watch <entity>` on a camera sets `Ent::watch`. While it is set,
   `World::view()` turns the camera from its own place towards the watched entity: the middle of
   its body (half the profile's `body` height above its origin) for the player or a character,
   or its origin for anything else. Without it, the camera's path or `angles` give the
   direction as before.
4. **Switching cameras.** A trigger remembers who set it off (`Ent::activator`, the player,
   whenever it fires from touch or Use), and `getLastActivatingEntity` answers it (`NULL` if none).
   `getTargetName` now answers `$name`, as the scripts compare it (`== "$player"`), and
   `getRawTargetname` the bare name. So the triggers' thread, which tests that the player set it
   off, cues the next camera.
5. **Fighting and the HUD.** While played through a camera, firing works (`fighting` in `run`)
   and the interface is drawn in full (`in_scene` is false). Movement is relative to the player's
   own facing, not the camera's.

```mermaid
flowchart TD
    C["cuecamera, no cinematic / freeze /<br/>letterbox / .cin"] --> P{"World::played_through_camera()"}
    P -->|yes| B["tick_player_body: playerbody<br/>at the feet, run / idle"]
    P -->|yes| F["fighting; HUD drawn"]
    P -->|no, a scene| S["view only; HUD hidden"]
    W["watch $player"] --> V["World::view(): yaw and pitch<br/>towards the body's middle"]
    T["trigger fires"] --> A["Ent::activator = player"]
    A --> G["getLastActivatingEntity().getTargetName()<br/>== '$player'"]
    G --> CC["script cues the next camera"]
```

## Where

| File | Symbols |
|---|---|
| `src/arena/script/world.rs` | `World::played_through_camera`, `World::view` (watch), `World::player_body`, `Ent::watch`, `Ent::activator`; `watch` in `commands/camera.rs`; `getlastactivatingentity`, `gettargetname`, `getrawtargetname` in `commands/entities.rs` |
| `src/arena/script/acting/spawning.rs` | `tick_player_body` |
| `src/arena/script/savestate.rs` | `capture` leaves out `playerbody` |
| `src/arena/viewer/step.rs`, `src/arena/viewer/hud.rs`, `src/arena/viewer/player.rs` | `played`, `moving`, the `tick_player_body` call, `fighting` and `in_scene`; the `ARENAVM_WALK` hook |

## Why

- **Any level, from the scripts' own state.** No level is named in the code: a cued camera that
  doesn't hold the player is enough. Scenes that should hold the player say so with
  `freezeplayer`, `cinematic` or a letterbox, which keeps them as they were.
- **`$name` from `getTargetName`.** Every script that compares a target name writes it with its
  `$` (`m8l2b`'s secret runes too), so the answer must carry it; `getRawTargetname` is the bare
  form. Taken from how the scripts use them (**inferred**).
- **Watching the middle of the body.** A camera aimed at the feet would frame the floor; half the
  body height is ArenaVM's choice, not from the data.
- **Facing-relative movement.** The script sets a movement mode (`forceMoveType secret`) whose
  meaning isn't known, so movement stays as in first person; whether the original moves relative
  to the camera is open.

## How to test

| Test | Expect |
|---|---|
| Unit test `a_loop_lasts_until_stopped_and_target_names_carry_their_dollar` (`src/arena/script/commands/sound.rs`) | `gettargetname` answers `$sparks` |
| `ARENAVM_WALK="2 30" arenavm --data <discs> --map ef2_minigame2 --frames N --capture out.png` with `ARENAVM_CAPTURE_EVERY` | The player runs forward from 2 s turning 30° a second; captures show the body running, the camera turning to follow, and the view switching to the second camera at 5 s (how `bde9ede` was checked) |
| `ARENAVM_TRACE_VIEW=1` on the same run | The view's yaw follows the player |
| Hand test: `ef2_minigame2` from the Secrets screen (with `g_secretcount` at least 35) | The player is seen running and fighting; cameras switch at the triggers |
| `scripts/check.sh` | Passes; ordinary scenes are unchanged |

Known gaps (`ARENAVM.md`, `KNOWN_ISSUES.md`): movement is relative to the player's facing. The
`ef2_minigame2` pickups didn't appear at all until `425d449`: `spawnnow` refused a model with no
skeleton, and the pickups are such models. Since `09d4e3d` they beam in, are drawn in their own
skin and can be picked up (checked with a capture); in the real loop they had also failed to
spawn because the spawners name them from inside `models/`
([death threads and spawning](death-threads.md)). `bde9ede` ("Play
levels seen through fixed cameras: draw the player, watch, switch cameras"), after 0.8.7; in
0.8.8.
