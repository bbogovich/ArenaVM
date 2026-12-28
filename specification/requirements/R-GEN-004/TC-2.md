---
id: TC-2
title: The check names a loss and fails
verifies: [C2]
---

The unit test `what_a_load_loses_is_named` changes a restored level and expects each change named, and none in a good load. By hand: take the line that restores a character's scale out of `apply`; `--arena-save-check` names the characters and exits 1.
