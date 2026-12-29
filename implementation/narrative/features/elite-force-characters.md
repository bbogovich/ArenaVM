# Elite Force's characters

## What

The people and creatures of the first Elite Force's maps stand where the maps put them, whole and
solid, moved by their own clips. The levels' scripts bring them, turn them, animate them, send them
somewhere and take them away. How they fight is in [Elite Force's fights](elite-force-fights.md). Which figures are the game's and
which are assumed is in the engine's `docs/games/ef/README.md`.

Items: R-EF-006 (issues #42, #68).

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

## Where

| File | Symbols |
|---|---|
| `src/arena/script/figures.rs` | `Figure`, `State`, `Body`, `Walk`, `tick`, `hurt`, `blocks`, `taken` |
| `src/arena/viewer/figures.rs` | `Level::show_figures` |
| `src/games/ef1/people.rs` | `Cast`, `kinds`, `census` |
| `src/games/ef1/level/bringing.rs` | `first`, `Scene::bring`, `look_after` |
| `src/arena/script/following.rs` | `tick` |
| `src/arena/script/yielding.rs` | `tick` |
| `src/games/ef1/characters.rs` | `is`, `act`, `UNTIL_THERE` |

## Why

- **Not the actors of the skeletal games.** Those are held by their models' definitions and state
  machines, which this game doesn't have. What is common is reached at the same places: the tick,
  the boxes that block the player, harm, and the save.

## Not done

Looking at something, crouching, being pushed along by a script, the beam a
character arrives in, waiting to come until unseen, and a character answering the use key.
