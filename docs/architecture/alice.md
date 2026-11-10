# Inherited Alice code

Most of `src/` is Looking Glass: the engine that plays *American McGee's Alice* from its 2011
rerelease data. ArenaVM keeps it working as it was. This page says how that code is organised
and where the arena path shares it. Plan phase: [0 Fork](../implementation-plan/phase-0-fork.md);
every phase re-checks Alice. Per-game notes: `docs/games/alice/README.md` on the `arenavm` branch,
which indexes Looking Glass's own documents in `docs/`.

## Architecture Overview

Looking Glass is a game-specific engine. Its levels are reconstructed by hand-written Rust
controllers that read the original data (maps, models, animations, map scripts as data); it does
not interpret Alice's scripts. That is the opposite of the arena path, which runs a game's own
scripts. The two coexist in one binary:

- `main.rs` tries `arena::command()` first. For Alice data it returns `false` (unless
  `--extract` was asked for), and Looking Glass's option parser and `viewer::run` take over.
- `games::active()` returns the Alice profile whenever nothing activated another, so the shared
  modules take their Alice branches without the Alice code knowing about profiles.

### What is shared, and what is Alice's alone

```mermaid
flowchart TB
    subgraph Shared["Shared by both paths"]
        AS["assets.rs"]
        BSP["bsp.rs"]
        MAT["materials.rs, texture.rs, dds.rs"]
        REN["render.rs, render_fx.rs, lighting.rs,<br/>environment.rs, decorations.rs, visibility.rs"]
        COL["collision.rs, movement.rs"]
        SKL["skeletal.rs, tan.rs"]
        AUD["audio.rs"]
        INP["input.rs, look.rs, preferences.rs"]
        PLT["platform/"]
    end
    subgraph Alice["Looking Glass's Alice game (Alice only)"]
        VW["viewer.rs (loop)"]
        LV["level.rs + levels/ (controllers)"]
        GM["character, npc, combat, weapons,<br/>inventory, interaction, event, story, ..."]
        SV["save.rs, menu.rs, ui.rs, hud.rs"]
        CK["checks: *_check.rs, *_route.rs,<br/>campaign_*.rs"]
    end
    subgraph Arena["Arena path (EF2 and others)"]
        AR["src/arena/"]
        GP["src/games/"]
    end
    Alice --> Shared
    Arena --> Shared
```

### Alice's loop and levels

| Piece | Where |
|---|---|
| Option parsing and modes (`view`, `validate`, dozens of checks) | `run` in `src/main.rs` |
| The game loop | `run` in `src/viewer.rs` (and `src/viewer/`) |
| Level controller contract | `LevelController` in `src/level.rs`; one line per visit in `src/levels/mod.rs` |
| Per-visit controllers | `src/levels/*.rs` and folders (`garden1`, `hedge2`, `qlair`, …), plus older typed controllers at the top level (`school.rs`, `pool.rs`, `pandemonium.rs`, `duchess.rs`, `village.rs`, `fortress.rs`, `beyond.rs`, …) |
| Player | `character.rs`, `movement.rs`, `camera.rs`, `traversal.rs`, `ledge.rs`, `rope.rs`, `water.rs` |
| Combat and enemies | `combat.rs`, `weapons.rs` and `weapons/`, `npc.rs` and `npc/`, per-enemy modules (`ant.rs`, `cards.rs`, `chess.rs`, `magma.rs`, …) |
| Story and presentation | `story.rs`, `cinematic.rs`, `facial.rs`, `acting.rs` (Alice's, not `arena/script/acting.rs`), `movie.rs` |
| Saves | `save.rs`, `save_preview.rs`, `recovery.rs` |
| Data setup | `data_setup.rs` (setup front ends), `Setup.cmd`, `macos/SetupHelper/` |

The full module list is in the [code map](../code-map.md#inherited-alice-and-looking-glass-modules).

### Changes ArenaVM made to shared code

Each is gated so Alice takes its original path:

| Change | Where | Gate |
|---|---|---|
| Map format table (`EF2!`, `IBSP`) | `bsp.rs` | Map magic |
| EF2 inline models moved to their origin | `Bsp::parse` | `EF2!` magic |
| SKL v4, SKAN v4 with named bones | `skeletal.rs` | File version |
| DDS textures | `dds.rs`, `texture.rs` | File extension |
| Material `if`/`endif` blocks | `materials.rs` | Only inside a material body |
| Late lightmap stages, all inline models drawn, sky rooms lit, vertex light doubled | `render.rs` | `games::active().id != Alice` |
| Placed models from entities | `decorations.rs` | Same |
| More than two fog volumes | `environment.rs` | Same |
| Full model detail | `tan.rs` | Same |
| Body height, speeds, crouch, ladders, jump | `collision.rs`, `movement.rs` | Profile values (Alice's equal its old constants; `ladder` is `None` for Alice) |
| Soundtrack from the level script | `audio.rs` | Same |

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `run`, `Options` | `src/main.rs` | Looking Glass's start-up and options |
| `viewer::run`, `viewer::config` | `src/viewer.rs` | Alice's loop; the window configuration both paths use |
| `LevelController` | `src/level.rs` | Contract for a visit's controller |
| `games::active` | `src/games/mod.rs` | Returns `ALICE` unless another profile was activated |

## API Reference

The Alice path has no API used by the arena path beyond the shared modules above. Its checks are
run from the command line:

```sh
arenavm --data <alice base> --validate-all
arenavm --data <alice base> --map <name>
arenavm --data <alice base> --list
```

## Debugging

| Symptom | Check |
|---|---|
| Did an arena change break Alice? | `--validate-all` (in the gate when `ARENAVM_ALICE` is set), plus one rendered capture compared by eye each phase. |
| Deeper Alice checks | Looking Glass's own: `--registry-check`, `--campaign-route-check`, `--save-check-write`/`--save-check-read`, the `tools/test_*.ps1` scripts. Described in `docs/VALIDATION.md` on the code branch. |
| An Alice behaviour changed | Look for a `games::active()` test in the shared module that took the wrong branch. |
