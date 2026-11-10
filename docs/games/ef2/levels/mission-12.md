# Mission 12: the ending

Two maps with no play in them: the closing scenes, then the credits.

| # | Map | In short | Exit |
|---|---|---|---|
| 1 | [`m12-end`](m12-end.md) | Scenes on the Enterprise and outside it; a closing scene with Kleeya or Telsia, chosen by earlier conversation choices; the Enterprise goes to warp | `map credits` from the script |
| 2 | [`credits`](credits.md) | 29 credits pages shown as menus over a slowly turning sky, about 4.5 minutes | `disconnect` |

`credits` can also be reached from the Credits button on the main menu.

## ArenaVM status

- The `m12-end` scenes play; neither the staged check nor the script check runs long enough to
  see the whole chain (the first scene alone is 96 s).
- Viewscreens that show another camera stay black, so `m12-end`'s viewscreen won't show its view.
- ArenaVM doesn't run branching dialogue, so the scores that pick the closing scene are probably
  never added to; a tie gives Kleeya's scene.
- The move from `m12-end` to `credits`, and the credits' `disconnect`, go through console commands
  sent by the scripts. ArenaVM's game window handles both; the visit check doesn't, so neither
  shows as a level end there.
