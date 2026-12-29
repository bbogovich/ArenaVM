# Elite Force's characters

## What

The people and creatures of the first Elite Force's maps stand where the maps put them, whole and
solid, moved by their own clips. The levels' scripts bring them, turn them, animate them, send them
somewhere and take them away. They don't fight yet (issue #44). Which figures are the game's and
which are assumed is in the engine's `docs/games/ef/README.md`.

Items: R-EF-006 (issue #42).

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

## Where

| File | Symbols |
|---|---|
| `src/arena/script/figures.rs` | `Figure`, `State`, `Body`, `Walk`, `tick`, `hurt`, `blocks`, `taken` |
| `src/arena/viewer/figures.rs` | `Level::show_figures` |
| `src/games/ef1/people.rs` | `Cast`, `kinds`, `census` |
| `src/games/ef1/level/bringing.rs` | `first`, `Scene::bring`, `look_after` |
| `src/games/ef1/characters.rs` | `is`, `act`, `UNTIL_THERE` |

## Why

- **Not the actors of the skeletal games.** Those are held by their models' definitions and state
  machines, which this game doesn't have. What is common is reached at the same places: the tick,
  the boxes that block the player, harm, and the save.
- **Places for the fight** (issue #44): `State::team`, `enemy_team` and `health`, `figures::hurt`, and
  `State::go` with a goal of its own.

## Not done

Weapons in hands, looking at something, crouching, being pushed along by a script, the beam a
character arrives in, waiting to come until unseen, and a character answering the use key.
