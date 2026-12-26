# Two pieces out of `shared/base`, by who uses them (519 T34, 2026-12-24)

What moved: `tool/apart.rs` into the guard crate `tree_rules`, its one user; `mem_limit` and `memuse` into a gate crate of their own,
`rust/gate/crates/memory`. Three constants that the lane's settings fall back on (`TOKENS`, `START_ROOM_MIB`, `START_STALL_PCT`) went
to `shared/lane`, beside the settings.

| what | crates above it before | after | crate builds saved | modeled seconds saved |
|---|---|---|---|---|
| `tool/apart.rs` | 82 | 1 | 2 | -47 |
| `mem_limit`, `memuse`, by names made public alone | 82 | 67 | 26 | 336 |
| `mem_limit`, `memuse`, with the three constants to `shared/lane` | 82 | 14 | 79 | 1,372 |
| both pieces, as built | - | - | 81 | 1,325 |

- The seconds are of 392,454 modeled over the 774 commits to `rust/` from 2026-12-20 00:00 to `895d7bd6e9`, so both save 0.34%.
- **`apart.rs` saves nothing on these commits.** It has been a file for one day, and the replay charges its earlier edits to `tool.rs`,
  which stays. The 3,673 s of the reading that filed the task counted edits by item, on four commits. What stands is that its next edit
  recompiles `tree_rules` and the guard, not 82 crates.
- **The lane had come to name `mem_limit` since that reading** (the setting `compiler-places` and a start's memory figures, both of
  2026-12-23), which would have kept 67 crates above the new crate. Hence the constants' move.

## Method

`replay34.py` is 519 T23's `replay.py` (`../../2026-12-23/519-t23-shared-crate-cuts/results.md` holds its method and its fit for the
seconds) with these cuts, its output `replay34.txt`. Its baseline reads the base's users from the names in their code, as the cuts do:
against the manifests' lines every cut of the base seemed to save some 540 builds more. The crates above each piece after the move were
read again from the new manifests and agree. Nothing was timed; whether anyone waited on a build saved was not measured.

Run again: `python3 replay34.py <tree before> <tree after> . "2026-12-20 00:00" 895d7bd6e9`.
