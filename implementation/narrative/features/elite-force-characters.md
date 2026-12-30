# Elite Force's characters

## What

The people and creatures of the first Elite Force's maps stand where the maps put them, whole and
solid, moved by their own clips. The levels' scripts bring them, turn them, animate them, send them
somewhere and take them away. How they fight is in [Elite Force's fights](elite-force-fights.md). Which figures are the game's and
which are assumed is in the engine's `docs/games/ef/README.md`.

Items: R-EF-006 (issues #42, #68, #69, #105), R-EF-004 (issue #113).

## How

```mermaid
flowchart LR
    M["map: npc_* entity"] -->|kinds| L["people::Cast<br/>the game's lists"]
    L -->|state, body| F["Ent.figure"]
    S["level scripts"] -->|characters::act| F
    F -->|figures::tick| F
    F -->|show_figures| V["the viewer"]
```

1. **A figure** (`arena::script::figures`) is a character made of rigid parts, on `Ent::figure`. It is
   shared and names no game. Its `State` is everything a saved game keeps: box, health, side, clips,
   turn and walk. Its `Body` is what it is drawn with, which the game makes again whenever there is
   none, as after a saved game is read.
2. **Each tick** `figures::tick` puts a figure on the floor, lets it fall, turns it, and walks it.
   A walk goes straight if it can, and else by way of the map's waypoints. One held up for three
   seconds is put where it was going (**assumed**), so that no scene waits for ever.
3. **Who it is.** `people::kinds` says which entries of the lists a class of the map stands for;
   where there are several, one is picked at random. `Cast::state` reads its size and speeds,
   `Cast::body` joins legs, torso, head and what hangs on them.
4. **When it comes.** `level/bringing.rs`: a character without a name is there from the start. One with
   a name is where such characters come from: each time it is set off it brings one, called by its
   `npc_targetname`, until its `count` is used up. Where someone stands in the way it tries again.
5. **What scripts ask** goes through `characters::act` alone. A walk lasts until the level tells the
   script that it is over (`Machine::arrived`). What isn't done is counted and printed once.
6. **Harm.** A figure's box is among those shots and blasts look for, and `World::hurt_at` reaches
   `figures::hurt`: it loses health, and at none plays its dying clip and is solid no more.

7. **What it holds** is a model at the torso's `tag_weapon`, named by `State::holds`. A script that
   gives another weapon drops the body, which is made again with the new one.

8. **Who goes with the player.** `SET_SQUADNAME` puts a character in the squad (R-EF-009.C8). Then
   `script/following.rs`, shared and naming no game, keeps it near the one in `State::follows`: it
   sets out from 160 units, stops at 96 and runs from 260. For an enemy in sight it stays and
   fights, unless it is 640 behind. A walk a script asks for comes first, and a behaviour a
   script sets (`BS_*`) ends the following. All of these figures are **assumed**.
9. **Getting out of the way.** `script/yielding.rs`: one in the squad whom the player walks into steps
   aside at the player's speed, to the side they are on, else round, so that nobody shuts the player in
   (R-EF-009.C4). One a script has sent somewhere stays put. How they do it is **assumed**.
10. **Coming and going** (`arriving.rs`, figures read in `efgamex86.dll`). One brought in during play without
   spawn flag 32 arrives in the way of its side, and a script's `SET_EVENT` shows the same on a character
   or, where the game allows it, on a thing:

    | Who, or which event | What shows |
    |---|---|
    | the Federation; `EV_BEAM_UP`, `EV_BEAM_DOWN` | the transporter's sound, four flares that part, and a glow over the body for 4 s. The body is seen for the last 2 s arriving, the first 2 s leaving. After `EV_BEAM_DOWN` anybody but the player is taken away |
    | the Borg; `EV_BORG_TELEPORT_FX` | flares rushing up and down for a second, round a fading shaft |
    | scavengers and those who come like them; `EV_SCAV_TELEPORT` | a glow of 1 s; the body is seen all through it (**assumed**) |
    | stasis creatures; `EV_STASIS_BEAM_IN`, `_OUT` | lights about the body (their look is **assumed**; its wobble isn't done) |
    | species 8472, the Forge; `EV_8472_BEAM_OUT` | it fades in or out in half a second (the original tints it instead) |
    | `EV_DISINTEGRATE` | a layer of 2 s (its shader is **presumed**) |

    Each event also has the short name the original's table gives it (`beamdown`, `borgteleport`, …).
    What draws them is shared and names no game: `script/fx/beaming.rs` (`puff`, `shaft`, `glow`, `appear`).
    A glow is a `TransportBeam` that is steady, and `World::beams` gives those of figures too.
11. **The Borg's eye** (`SET_BEAM`). `beaming::eyes` draws, each frame, a flickering red line from the head's
    `tag_ear`, which every Borg's head has at its eye, up to 1024 units to the first solid thing, with a flare
    at both ends. `Rules::eye_beam` says how it looks and that only the Borg's side has it.
    Its flicker takes nothing from the level's random numbers.
12. **The use key** (`asked.rs`, `level/greeting.rs`). It reaches a living character that a script has made
    usable. To one of his own side the player first says a line that suits who it is, and the use script runs
    half a second later, or once he has done talking; a further press within a second is not heeded. One of
    another side, or one who is talking, answers at once, as does whomever a script uses.
13. **Looking, crouching, being driven, waiting to be unseen** are in `characters::act`, `figures.rs` and
    `level/bringing.rs` (issue #69); a script can say how high one is while crouched (`SET_CROUCHHEIGHT`).
14. **Faces** (`script/faces.rs`, `games/ef1/faces.rs`; issue #113). A head may have further skins, `head_<skin>-1` to `-4`: eyes shut,
    frowning, both, and a third look that hides the others. `faces::fit` gives the body a part for each, with only what differs from the
    plain head, and one shows at a time. By itself a face blinks for 0.2 s each 3 to 5 s, and now and then frowns or has its third look for
    3 s. `SET_FACEBLINK`, `SET_FACEFROWN`, `SET_FACEBLINKFROWN` hold a look for so many seconds, `SET_FACENORMAL` ends them, as
    nothing or less does. The dead have eyes shut and a frown. The skins of a mouth that speaks (5 to 8) aren't used yet.
15. **Bearing** (`characters::act`; issue #113). `SET_DPITCH` tilts the head, all of it (**assumed**), and `SET_DYAW` is refused while one has an enemy.
    `SET_LEAN` plays the leaning clip until told otherwise; the game's shift to the side isn't made. `SET_NO_RESPONSE` keeps the player's
    line and any answer from one who is used without a script for it.
16. **Width** (`level/widening.rs`; issue #113). `SET_WIDTH` and `SET_PLAYER_WIDTH` are one: a character gets so wide each way once there is
    room, and the script waits until then. The player's own width stays (**assumed**).

## Where

| File | Symbols |
|---|---|
| `src/arena/script/figures.rs` | `Figure`, `State`, `Body`, `Walk`, `tick`, `hurt`, `blocks`, `taken` |
| `src/arena/viewer/figures.rs` | `Level::show_figures` |
| `src/games/ef1/people.rs` | `Cast`, `kinds`, `census` |
| `src/games/ef1/level/bringing.rs` | `first`, `Scene::bring`, `look_after` |
| `src/arena/script/following.rs` | `tick` |
| `src/arena/script/yielding.rs` | `tick` |
| `src/arena/script/fx/beaming.rs` | `puff`, `shaft`, `glow`, `appear`, `EyeBeam`, `eyes` |
| `src/games/ef1/arriving.rs` | `arrive`, `event`, `EYE` |
| `src/games/ef1/level/greeting.rs` | `line`, `Scene::hail`, `Scene::answer` |
| `src/games/ef1/asked.rs` | `by_hand` |
| `src/games/ef1/characters.rs` | `is`, `act`, `UNTIL_THERE` |
| `src/arena/script/faces.rs`, `src/games/ef1/faces.rs` | `Face`, `LOOKS`, `tick`; `takes`, `told`, `fit` |
| `src/games/ef1/level/widening.rs` | `Scene::widen` |

## Why

- **Not the actors of the skeletal games.** Those are held by their models' definitions and state
  machines, which this game doesn't have. What is common is reached at the same places: the tick,
  the boxes that block the player, harm, and the save.

## Not done

The original centres `EV_SCAV_TELEPORT` and `EV_DISINTEGRATE` on the middle of a thing whose origin is the
map's; here they are at its origin. The stasis creatures' change of size while they arrive.
