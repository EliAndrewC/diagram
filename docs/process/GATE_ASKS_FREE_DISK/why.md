A full disk fails every build on the machine at once, and each failure reads as a fault of the code being built. A gate
writes gigabytes, so it is asked before it has spent anything.

- **`asked_first`: before the run, on the cache's own disk.** A gate stopped part way has cost its minutes and left its output on the
  full disk. The 15 GB (`FLOOR_GB`, a GUESS) is three warm landing gates side by side, one having been measured to write 4.56 GB. It
  does not promise room for a cold build of every crate, 31 GB when measured; the refusal's listing says what to clear for one. Why
  these three targets were chosen and a builder's own `make builder-checks` left out is not recorded.
- **`dead_builds_first`: a refusal should not stand on space nobody can use.** Removing those builds costs no one a rebuild. What might
  still be used is left for whoever reads the refusal. Which builds are dead is `DISK_SWEPT_BY_AGE.dead_builds`' to say. Where another
  sweep holds the lock, this one is skipped and the space is judged as it is.
- **`refusal_says_what_to_clear`: whoever meets it can act at once.** The listing walks the whole cache, so it is made on a refusal alone,
  and a gate with room pays only the reading of the disk. It names 6 directories (`NAMED`, a GUESS).
- **`unread_disk_passes`: an unknown is not a shortage.** A `df` that fails says nothing about the space, and freeing some would not
  answer a refusal on it.
- **`floor_waits_for_guard`: the asking is often the first call a new tree makes of its own guard.** A hook waits 45 s at most for that
  build (`KARO_GUARD_BUILD_SECS`, a GUESS, set to end before the hook's own timeout), and a machine under load passed that, so the gate
  died before it was asked anything. The 600 s is a GUESS, ten times the slowest cold build then measured, 60.0 s; past it the command
  fails and is run again.
- **`runner_frees_or_stops`: the space is often held by trees nobody uses.** The runner takes only what the pool would drop anyway
  (`BUILDER_TREES_FROM_POOL.shed_past_count`), and each pass drops a tree or stops, so it ends. The pool's cap is the builder count plus
  the spare trees, both the GM's figures: 8 and 3 on 2026-12-25, so 11 trees. Both tiers' runners do this, the landing's and the
  correctness tier's, at every gate a batch waits on; a refused gate that ran beside a review is only dropped. A gate run by hand drops
  no tree and prints the refusal; why the line is drawn there is not recorded. A runner's gate has no escape, since the runner takes its
  caller's `DISK_OK` off every `make` it starts. The refusal is held against no change in the batch
  (`FOREIGN_RED_EJECTS_NOTHING.unrun_gate_is_no_red`).

The escape's two words and eight characters are `GUARD_ESCAPE_STATES_REASON.reason_floor`'s, a ruling and not measured.
