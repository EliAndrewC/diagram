# The worktrees and the stop-work procedure: the full spec - part 1 of 5

Part 1 of [worktrees.md](../worktrees.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The layout

(Feature 463, the GM's variant (b) of 2026-11-28, `F461/request.md`, "The GM, 2026-11-28 (evening): do all of it now - the layout with the three branches"; cut over 2026-12-02, 463 T140; `F463`.)

- **`/diagram` is the one checkout**, clean and, under the staged tiers, at `develop`'s last promotion (detached; `docs/process/SYNC_IN_LOCK_BOUNDED/`), on `main` at `hand-in-base` `origin`. It shows promoted work, the GM browses every pool render there, and its git directory `/diagram/.git` is the one store every tree shares: the branches, the builder pool's registry (`builder-pool.json`), the lane's log (`l7r-lane/`), the check answers and the event logs. GitHub `main` is main; `/diagram` is moved by the tools alone and is never a workspace - render-sync is the one thing that runs there (below).
- **Every worktree hangs off it, at `/diagram/.worktrees/<role>`** (gitignored, made by the tools - the pool's command or a tier's own script - never by hand):

  | tree | what works there |
  |---|---|
  | `coordinator` | the coordinating session's workspace, detached |
  | `b<N>` | a builder's tree from the standing pool, on its task branch while a task holds it |
  | `check` | the correctness tier: its checks promote `staging` to `develop` |
  | `land` | the lane: it validates `develop` onto `main` |
  | `review` | the map reviews |
  | `pages`, `pages2` and so on | the page sessions, a tree to each research queue running, as many as the knob `research-trees` (501 T97) |
  | `tooling` | `make land-tooling`'s tree, made and removed by its script |

- **A session needs no particular name.** The guards route a session's edits to the coordinator's tree the pool's registry names (its reserved entry `coordinator`, 463 D3), so any session in this container works in `/diagram/.worktrees/coordinator`, or in the pool tree its brief names; a session may carry any name, the repository's own included (463 T146).
- **The branches a reader meets are `main`, `staging` and `develop`** ("The three branches and the switch", below), and one task branch per held builder tree, `task/<feature>-<tasks>`: the handout makes it at the base the switch sets, `make builder-done` commits on it, and the carry deletes it once the work is in the history it was carried onto (463 D5; the switch's `hand-in-ref` at `branch` since 2026-12-05, 463 T159).
<!-- PROCESS: LARGE_FILE_EDITED_BY_TOOL.moved_under_lock -->
- **Host state shared by every tree** lies beside the trees: the research claims sheet `/diagram/.worktrees/RESEARCH-CLAIMS.md` with its lock (moved only by `make research-claims-move`). So do the sync lock `/diagram/.worktrees/.sync.lock` and the render runner's `.render-sync.running`, `.render-sync.log` and `.render-sync.status` beside it (`scripts/sync-with-main.sh`, which names each; moved from the old shape's `/diagram/.clones/` by 476 T56).
- **The session claim map** is `/diagram/.tooling/session-claims/`: one file a session, named by its id, holding the tree it works in. The clone-sync guard writes it; `rust/guard/shared/text/src/session_claims.rs` holds its path for every reader (moved from `/diagram/.clones/.session-clones/` by 503 T53, read there while a session has no claim at the new place).
- **The old shape** - a clone of `/diagram` named for its session, its builder, check and lane trees beside it - is history ("History: the session clone", at the end); 463 step 12 parks it.

---
