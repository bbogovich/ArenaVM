---
id: FL-GEN-05
title: Setting up a first game
status: active
version: 0.1.0
rev: 0
maturity: stub
area: GEN
hash: bbfb58be9eff
realizes: [UC-GEN-05]
pins: [definition@0.4.0]
---

N1: start "open an app with no game inside" → N2
N2: action "see the games" [SCR-GEN-04] → N3 "no copy yet" | N4 "has a copy" | N7 "quit"
N3: action "buy it at the shop and install it" → N4
N4: action "choose its folder" [DLG-GEN-01] → N5
N5: decision "a supported game in it?" → N6 "yes" | N2 "no: say why"
N6: end "Play: the game starts"
N7: end "the app ends"
