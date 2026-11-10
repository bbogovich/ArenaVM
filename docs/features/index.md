# Features as built

Each feature as it exists in the code, in five parts: **What** it does, **How** it works,
**Where** the code is, **Why** it was built that way, and **How to test** it. Facts are checked
against `arenavm` at `ce446af`; anything inferred or assumed is marked so.

| Feature | Phase | Version | Page |
|---|---|---|---|
| Per-game profiles | 0, 7 | 0.1.0, extended to 0.8.5 | [game-profiles](game-profiles.md) |
| EF2 map loading | 1 | 0.2.0, fixes to 0.8.2 | [map-loading](map-loading.md) |
| Menus and settings | 7 | 0.8.0 to 0.8.5 | [menus-settings](menus-settings.md) |
| Bindings and controls | 7 | 0.8.1, 0.8.4 | [bindings](bindings.md) |
| Developer overlay and debug dump | 7 | 0.8.5 | [developer-overlay](developer-overlay.md) |
| Ladders | 7 | 0.8.2, 0.8.4 | [ladders](ladders.md) |
| Falling damage | 7 | 0.8.4 | [falling-damage](falling-damage.md) |
| Dispensers (health and armour terminals) | 7 | 0.8.4 | [dispensers](dispensers.md) |
| Lifts and riders | 7 | 0.8.5, 0.8.6 | [lifts](lifts.md) |
| Use selection | 7 | 0.8.4, 0.8.5 | [use-selection](use-selection.md) |
| Saves | 7 | 0.8.0, `ce446af` | [saves](saves.md) |
| Extractor | 3 | 0.4.0 | [extractor](extractor.md) |

The architecture behind them is under [architecture](../architecture/index.md). Game content
(what the levels, menus and items are) is described in `docs/games/ef2/` on the `arenavm`
branch.
