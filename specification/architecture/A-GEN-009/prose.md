The data folders are `ARENAVM_EF2`, `ARENAVM_ALICE` and `ARENAVM_EF1`, with defaults beside the repository. A
default that is not there means the player does not have that game, so its checks are skipped; a named one that is not
there is a mistake. A relative name is taken from the folder the gate is started in. The engine enters its home folder
before it opens the data, so it is given full paths. `tools/test_check.py` checks all of this without game data.

The gate runs `tools/test_check_boundaries.py` and `tools/test_check.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
`package_windows.py` and the Windows setup are inherited from Looking Glass.
