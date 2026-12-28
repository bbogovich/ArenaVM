Elite Force II is played by this loop, and Elite Force and other Quake III-family maps are walked in it. The headless
checks (`--arena-check`, `--arena-save-check`, `--arena-visit-check` and the rest) use the script world without this
loop's window: only drive routes and captured frames run `viewer::run` itself. See the implementation site's game loop
and interface pages.
