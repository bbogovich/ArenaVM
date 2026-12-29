---
id: TC-4
title: A usable brush is solid while it is there
verifies: [C1, C2]
---

Unit test in `src/arena/script/usables.rs`: a `func_usable` is solid and drawn while it is there and neither once used away, spawn flag 1 starts one away, flag 8 keeps one as it is through a use, and another game's entity of that name or another class is left alone.
