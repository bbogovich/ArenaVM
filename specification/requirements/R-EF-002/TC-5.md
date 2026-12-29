---
id: TC-5
title: A brush with an origin brush stands where it is drawn
verifies: [C1, C2]
---

Unit test in `src/bsp.rs`: an `IBSP` or `EF2!` model whose entity has an `origin` is moved there, its bounds, surfaces and brushes together, and a `FAKK` one stays as stored.
