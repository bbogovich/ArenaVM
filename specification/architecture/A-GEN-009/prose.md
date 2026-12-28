The data folders are `ARENAVM_EF2`, `ARENAVM_ALICE` and `ARENAVM_EF1`, with defaults beside the repository. A
default that is not there means the player does not have that game, so its checks are skipped; a named one that is not
there is a mistake. A relative name is taken from the folder the gate is started in. The engine enters its home folder
before it opens the data, so it is given full paths. `tools/test_check.py` checks all of this without game data.

Elite Force's checks are its maps check and its walk check, which fails when fewer than 92 of the 104 maps give the
player footing. The app builder makes an app for `ef2`, `ef`, `alice` or `q3`.

The gate runs `tools/test_check_boundaries.py`, `tools/test_check_names.py`, `tools/test_check.py` and
`tools/test_build_bundle.py`; the other Python tests in `tools/` are not part of it. `tools/build_macos.py`,
`package_windows.py` and the Windows setup are inherited from Looking Glass.

Alice's checks are listed in `tools/alice_checks.py`: a quick headless set in the everyday gate, the slow and windowed
ones in the `alice` stage, and the ones known to fail, which are not run but counted. `tools/alice_hashes.py` records
and compares the `HASH` lines of `--registry-check`; a baseline comes from game data and stays out of the repository.
