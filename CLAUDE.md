# ArenaVM — a VibeItOut prototype

Code is on this branch (`arenavm`). The documents (definition, design, specification, the implementation site) are on `docs`, checked out at
`../engine-docs`. Never edit them here, and never put code there.

- A request to build or change something: the `vibe-change` skill. It defines, designs, specifies and queues;
  the queue builds (`vibe-run`), one issue per clean session.
- A question the documents and the vault cannot answer: comment it on the issue, label it
  `needs-clarification`, move on. Answers: `vibe-answer`.
- Every issue ends with `vio commit <issue> --summary …`: docs first, then code.
- Build: `cargo build --release` · Test: `cargo test`. Policies load on demand (`vio-policy need <topic>`).

## This project's own rules

- Never commit game content, and never read Ritual's source or run EF2's program or DLLs. The repository is public.
- Fix the general mechanism; no special cases for one level. No new dependencies; the engine stays MIT.
- Test windows never appear on screen: `ARENAVM_BACKGROUND=1` with `--no-audio`.
- Before committing engine changes: `sh scripts/check.sh` with the game data in place. After a change to collision, doors or
  Use, replay the recorded routes in `scripts/drives/`.
- Elite Force II's notes are in `docs/games/ef2/`, Alice's in `docs/games/alice/`; both stay on this branch.
