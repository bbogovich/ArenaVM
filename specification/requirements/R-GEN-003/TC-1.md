---
id: TC-1
title: Gate and routes
verifies: [C1]
---

`sh scripts/check.sh` with all three games' data: the unit tests, the boundary check, the map loads, Elite Force II's
save check and visit checks, and Alice's `--validate-all` with her quick headless checks. `sh scripts/check.sh alice`
runs every Alice check not listed as known to fail, and `tools/alice_hashes.py` compares her level hashes with a
baseline kept outside the repository. The gate does not run the real game loop (`viewer::run`): a
change to the loop, collision, doors or Use is also checked by replaying the recorded routes, and a change to rendering
by comparing captures of three Alice levels.
