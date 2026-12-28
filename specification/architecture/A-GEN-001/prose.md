The boundary between the games. A game is a folder of `src/games/` that declares a `Profile`; shared code asks the active
one and names no game, except for what `tools/boundary_offenders.py` still lists. A world holds its own pointer to the
rules, so tests can run the shared loop with a game that declares nothing. Before anything is activated, `active` gives
Alice's profile. Built description: the implementation site's Architecture and Game profiles pages.
