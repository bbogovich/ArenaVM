---
id: TC-M2
title: Building an app, and no game content
verifies: [C6, C7]
---

Manual. `python3 tools/build_bundle.py --game ef2 --data <folder>` builds, signs and verifies the app; its `Resources`
hold `game-id.txt`, `game-data/base` and `LOCAL-USE-ONLY.txt`. `python3 tools/check_source.py` reports no disallowed
path or binary in the repository.
