---
id: A-GEN-009
title: Packaging and check tools
status: active
version: 0.3.2
rev: 0
page: HOME
slot: architecture
order: 90
hash: 3fc2bd82a449
reverse_engineered: true
---

P1: provides: the project's gate, `scripts/check.sh`: unit tests, the boundary check and, where each game's data is
  found, its game checks
P2: provides: the boundary check and its list of exceptions (`tools/check_boundaries.py`,
  `tools/boundary_offenders.py`)
P3: provides: the macOS app builder (`tools/build_bundle.py`)
P4: provides: the audit of what may be committed and the source packager (`tools/check_source.py`,
  `tools/package_source.py`)
K1: The gate MUST run every check of a game whose data folder is present and say which it skipped.
K2: The gate's game checks MUST each run with a home folder of their own under `target/check/`.
<!-- file: prose.md -->
The data folders are `ARENAVM_EF2`, `ARENAVM_ALICE` and `ARENAVM_EF1`, with defaults beside the repository. The gate runs
`tools/test_check_boundaries.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
`package_windows.py` and the Windows setup are inherited from Looking Glass.
