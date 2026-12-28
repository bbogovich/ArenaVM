---
id: A-GEN-009
title: Packaging and check tools
status: active
version: 0.4.1
rev: 2
page: HOME
slot: architecture
order: 90
hash: d88134ac3d4e
reverse_engineered: true
---

P1: provides: the project's gate, `scripts/check.sh`: unit tests, the boundary check and, where each game's data is
  found, its game checks; `scripts/check.sh alice`: every Alice check not listed as known to fail
P2: provides: the boundary check and its list of exceptions (`tools/check_boundaries.py`,
  `tools/boundary_offenders.py`)
P3: provides: the macOS app builder (`tools/build_bundle.py`)
P4: provides: the audit of what may be committed and the source packager (`tools/check_source.py`,
  `tools/package_source.py`)
K1: The gate MUST run, for every game whose data folder is present, that game's everyday checks, say which games it
  skipped and, where it leaves checks of a game to a named stage or does not run them, say how many and the stage.
K2: The gate's game checks MUST each run with a home folder of their own under `target/check/`.
K3: The gate MUST fail before it builds or checks anything when a variable names a data folder that is not there, and
  name the variable and the folder.
K4: The gate MUST give the engine each data folder as a full path.
