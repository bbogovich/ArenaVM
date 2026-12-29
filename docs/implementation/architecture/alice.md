# Inherited Alice code

Alice is Looking Glass: the engine that plays *American McGee's Alice* from its 2011
rerelease data. ArenaVM is built on Looking Glass and keeps Alice working as it was. Since `bb6d158`
Alice's own code is in `src/games/alice/`, her documents in `docs/games/alice/` and her tools and
launchers in `tools/alice/`; code that more than one game uses stays in `src/`. The move changed no
behaviour. This page says how that code is organised
and where the arena path shares it. Plan phase: [0 Fork](../implementation-plan/phase-0-fork.md);
every phase re-checks Alice. Per-game notes: `docs/games/alice/README.md` on the `arenavm` branch,
which indexes her documents. Looking Glass's own project documents are in `docs/looking-glass/`.

**Items.** Realizes A-ALICE-001; implements R-ALICE-001; her saves are M-ALICE-001.

**Known debt.** Her checks are not all in the gate (#20), levels share copied code (#21, #22), and `viewer.rs` is over size (#25).

## Architecture Overview

Looking Glass is a game-specific engine. Its levels are reconstructed by hand-written Rust
controllers that read the original data (maps, models, animations, map scripts as data); it does
not interpret Alice's scripts. That is the opposite of the arena path, which runs a game's own
scripts. The two coexist in one binary:

- `src/main.rs` tries the active game's set-up commands (`Rules::setup_command`, hers), then `arena::command()`. For Alice data the latter
  returns `false` (unless `--extract` was asked for), and `games::alice::run`, Looking Glass's
  option parser and loop, takes over.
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
    subgraph Alice["src/games/alice: Looking Glass's Alice game (Alice only)"]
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

File names in this table are under `src/games/alice/` unless the path says otherwise.

| Piece | Where |
|---|---|
| Option parsing | `run` in `src/games/alice/mod.rs` |
| Checks named on the command line (and `--list`, `--inspect`, `--movie`) | `checks.rs`: one entry each with flag, a line of help and the function, headless or windowed; a visit's own checks are `levels::Check` in `levels/mod.rs`. The table an entry is in says what must hold first: nothing, a complete `--audio-capture`, or also a known `--map` |
| The game loop | `viewer.rs` (and `viewer/`) |
| Level controller contract | `LevelController` in `level.rs`; one line per visit in `levels/mod.rs` |
| Per-visit controllers | `levels/*.rs` and folders (`garden1`, `hedge2`, `qlair`, …), plus older typed controllers beside them (`school.rs`, `pool.rs`, `pandemonium.rs`, `duchess.rs`, `village.rs`, `fortress.rs`, `beyond.rs`, …); `levels/chess_visit.rs` holds what the two chess visits share and `levels/tower_arrival.rs` the arrival scene of the three towers |
| Player | `character.rs`, `camera.rs`; shared: `src/movement.rs`, `src/traversal.rs`, `src/ledge.rs`, `src/rope.rs`, `src/water.rs` |
| Combat and enemies | `combat.rs`, `weapons.rs` and `weapons/`, `npc.rs` and `npc/`, per-enemy modules (`ant.rs`, `cards.rs`, `chess.rs`, `magma.rs`, …) |
| Story and presentation | `story.rs`, `cinematic.rs`, `facial.rs`, `acting.rs` (Alice's, not `src/arena/script/acting.rs`); `movies.rs`; shared: `src/movie.rs` (the RoQ reader), `src/cinema.rs` (a film shown) |
| Saves | `save.rs`, `save_preview.rs`, `recovery.rs` |
| Sound | `sounds.rs` (aliases), `sound.rs` (what the shared mixer is told) |
| Drawing | `drawing.rs` (what the shared renderer is told), `skies.rs` (the sky rules of her maps), `emitters.rs` (her emitter rules), `pickup_burst.rs`, `map_props.rs` (placed models from level scripts) |
| Controls | `controls.rs` (her command list and default keys and pad buttons, read by `src/preferences.rs` and `menu.rs`) |
| Her model | `skeleton.rs`: her definition (`Definition::alice`) and the check of her skeletal data, over the readers in `src/skeletal.rs` |
| Data setup | `data_setup.rs` (setup front ends), `Setup.cmd`, `macos/SetupHelper/`; shared: `src/setup.rs` |
| Checks of Alice's data against shared modules (audio, drawing, skies, particles, walking, swimming, ledges, pushes and ropes), and her tests of shared movement and water | `checks/` |
| Which push volumes her maps start switched off | `initially_disabled` in `interaction.rs` |

The full module list is in the [code map](../code-map.md#inherited-alice-and-looking-glass-modules).

### Changes ArenaVM made to shared code

Each is gated so Alice takes its original path:

| Change | Where | Gate |
|---|---|---|
| Map format table (`EF2!`, `IBSP`) | `bsp.rs` | Map magic |
| EF2 inline models moved to their origin | `Bsp::parse` | `EF2!` magic |
| SKL v4, SKAN v4 with named bones | `skeletal.rs` | File version |
| DDS textures | `dds.rs`, `texture.rs` | File extension |
| Material `if`/`endif` blocks | `materials.rs` | `Rules::drawing` (hers draws every block) |
| Curves solid from the front only, grazing moves let through, nonsolid flag on curves ignored | `collision.rs` | `Rules::collision` (hers says as before, since #31) |
| Culling of surfaces that move, sorting of see-through placed models | `render.rs` | `Rules::drawing` (hers says as before, since #31) |
| Late lightmap stages, all inline models drawn, sky rooms lit, vertex light doubled | `render.rs` | `Rules::drawing` (hers says as before) |
| Placed models from entities | `decorations.rs` | Same |
| More than two fog volumes | `environment.rs` | Same |
| Full model detail | `tan.rs` | Same |
| Body height, speeds, crouch, ladders, jump | `collision.rs`, `movement.rs` | Profile values (Alice's equal its old constants; `ladder` is `None` for Alice) |
| Soundtrack from the level script | `audio.rs` | `Rules::sounds` (hers says no) |

## Key Symbols

| Symbol | File | Role |
|---|---|---|
| `run`, `Options` | `src/games/alice/mod.rs` | Looking Glass's command line |
| `Check`, `find` | `src/games/alice/checks.rs` | The table of Alice's check options |
| `viewer::run` | `src/games/alice/viewer.rs` | Alice's loop |
| `LevelController` | `src/games/alice/level.rs` | Contract for a visit's controller |
| `games::active` | `src/games/mod.rs` | Returns Alice's profile (`PROFILE` in `src/games/alice/mod.rs`) unless another was activated |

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
| Deeper Alice checks | Looking Glass's own: `--registry-check`, `--campaign-route-check`, `--save-check-write`/`--save-check-read`, the `tools/alice/test_*.ps1` scripts. Described in `docs/games/alice/VALIDATION.md` on the code branch. |
| An Alice behaviour changed | Look for a `games::active()` test in the shared module that took the wrong branch. |
