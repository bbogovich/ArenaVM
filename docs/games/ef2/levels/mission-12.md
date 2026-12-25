# Mission 12: the ending

Two maps with no play in them: the closing scenes, then the credits.

| # | Map | In short | Exit |
|---|---|---|---|
| 1 | [`m12-end`](m12-end.md) | Scenes on the Enterprise and outside it; a closing scene with Kleeya or Telsia, chosen by earlier conversation choices; the Enterprise goes to warp | `map credits` from the script |
| 2 | [`credits`](credits.md) | 29 credits pages shown as menus over a slowly turning sky, about 4.5 minutes | `disconnect` |

`credits` can also be reached from the Credits button on the main menu.

## ArenaVM status

- The `m12-end` scenes play through and the game goes on to `credits` (one play in the game window, 25 December
  2026, not watched). The staged check and the script check don't run long enough to see the whole chain.
- `m12-end`'s viewscreen shows the Romulan general (fixed December 2026).
- Branching dialogue now runs, so the choices that add to the scores that pick the closing scene
  are made; this hasn't been followed through to the end.
- The move from `m12-end` to `credits`, and the credits' `disconnect`, go through console commands
  sent by the scripts. ArenaVM's game window handles both; the visit check doesn't, so neither
  shows as a level end there.
