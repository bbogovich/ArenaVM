# Per-game documentation

ArenaVM runs games built on the Quake 3 engine family. Each game gets its own folder here, with
the same kinds of document: an index, the campaign and story, one note per level, characters,
enemies, weapons, items, controls, menus and saves, and that game's known gaps.

| Folder | Game | Engine branch | Data here | Status |
|---|---|---|---|---|
| [alice](alice/README.md) | American McGee's Alice (2000) | Übertools (Ritual), `FAKK` v42 maps | Yes | Supported by the code inherited from Looking Glass |
| [ef](ef/README.md) | Star Trek: Voyager – Elite Force (2000) | id Tech 3 (Raven), `IBSP` v46 maps | Yes | Its own profile and app; all 104 maps load and draw, not playable (Phase 9) |
| [ef2](ef2/README.md) | Star Trek: Elite Force II (2003) | Übertools (Ritual), `EF2!` v20 maps | Yes | First new game; single player in progress (Phase 7) |

More games can be added over time; see [Adding a game](#adding-a-game).

## What belongs to which game

Anything for one game goes in that game's folder: documents in `docs/games/<game>/`, code in `src/games/<game>/`,
test routes in `scripts/drives/<game>/` and tools in `tools/<game>/`. Documents about the Looking Glass project itself
(install, code signing, website, history) are in [docs/looking-glass](../looking-glass/README.md), and the
map-by-map layout of the code is in [ARENAVM.md](../../ARENAVM.md#code-layout).

## What the documents may contain

The engine runs on the player's own copy of each game, and no game content is kept in the
repository. The same applies to these documents:

- Describe levels, story and characters in our own words. Don't copy dialogue, subtitles,
  objective text or script bodies.
- Identifiers are fine: map names, thread and entity names, TIKI and shader paths, coordinates.
- Don't read or quote source code shipped with a game (Elite Force II's `code/` folder), and don't
  run a game's own executables.
- Say how each fact was established: from the data, from an ArenaVM check, from a hand test, or
  inferred.

## Adding a game

1. Create `docs/games/<slug>/README.md`, using the game profile's `slug` from `src/games/mod.rs`
   (`alice`, `ef`, `ef2`) as the folder name. The code folder has a name of its own where that is
   clearer: Elite Force's is `src/games/ef1/`.
2. Add the game to the table above.
3. Write level notes in `docs/games/<id>/levels/<map>.md`, using
   [the Elite Force II template](ef2/levels/ent-training1.md) as the model.
