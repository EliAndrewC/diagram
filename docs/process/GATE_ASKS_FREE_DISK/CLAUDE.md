A gate asks for free disk before it starts, and does not start where the build cache's disk is short.

- `asked_first`: `make done`, `make land` and `make closing-checks` read the free space of the build cache's disk before anything else
  and are refused below 15 GB (`L7R_DISK_FLOOR_GB`, a GUESS). No other target asks.
- `dead_builds_first`: below the floor, the builds no tree can use are removed and the space read again before a refusal.
- `refusal_says_what_to_clear`: the refusal names the space free, the largest build directories, what `make cache-clean` would free
  now and the scratch worktrees, each with the command that removes it.
- `unread_disk_passes`: where the free space cannot be read, the gate says so and goes on.
- `floor_waits_for_guard`: in a tree whose guard was never built, the asking waits up to 600 s (`L7R_GUARD_COLD_SECS`, a GUESS) for its build.
- `runner_frees_or_stops`: a lane runner of either tier whose gate is refused drops the free builder trees past the pool's cap (the
  builder count plus `tree-spare`) and gates again; with none to drop it stops, its batch left open.

**Refused**: free space with `make cache-clean` or the commands the refusal prints, then run the same command again; for a stopped
runner, `make lane-start` resumes the batch.

**Escape**: `DISK_OK="<reason>"` on the same `make` command skips the asking, for a run known to fit in what is free. It is recorded,
and a reason under two words or eight characters is refused (`GUARD_ESCAPE_STATES_REASON.reason_floor`). A runner's gate has no escape:
free space, then `make lane-start`.
