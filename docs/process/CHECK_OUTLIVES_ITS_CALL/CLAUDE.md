A builder's slow check or hand-in outlives the call that asked for it, and the same command follows it to its end

Held by `scripts/gates/last-run.sh`, which `last_run_hooks.rs` puts in place of `make` for a pool builder's call:

- `run_followed_not_restarted`: `builder-checks`, `crate-checks`, `rust-test`, `decide`, `plan-delta`, `process-refs` and
  `guard-messages SUITE=` run in a session of their own, and the call only prints their output. After a cut call, the same command on
  the same code joins that run or is given its end.
  Instead of one long call: `timeout 170 make ...`, repeated until it ends. The lane's and the tiers' runs, `lint-fix` and any other
  target end with their call.
- `unread_edit_stops_no_run`: an edit the check does not build from stops no run and starts none over: `specs/`, `docs/` but
  `.settings/`, the crates' notes, a crate it does not build, a merge base that moved. A followed green is then asked once more,
  but not a `builder-checks` whose kept green is of the files as they now stand; a followed red is given as it ended.
- `ended_on_moved_code_alone`: a run is ended only where no call follows it and its code was read and is different, by the next ask or by
  its own look every 30 s (`WATCH`, a GUESS). A git call that fails ends nothing, nor does the check's own rewrite of the code.
- `hand_in_followed`: `make builder-done` is followed too, and no edit stops it. In other words while one is under way, or beside another
  goal, it is refused. Instead: the same words, or the other goal first.
- `long_make_foreground`: a pool builder's background call of `crate-checks`, `lint-fix`, `builder-checks`, `rust-test` or `builder-done` is
  rewritten to the foreground at 600,000 ms, the longest the harness allows, and told how to wait (`builder_confine_hooks/background.rs`).
  A runner-started builder's, `lint-fix` apart, gets no more than its wait is cut to (`AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed`).
- `resumed_builder_told`: the runner's brief of a builder resumed in its held tree names the last check run there since the task took it.
  After a green `builder-checks` or `crate-checks` on unmoved code it says to run none again, and to hand in, or to finish first what the
  last builder left open; after any other green, that `make builder-checks` is still owed.

No escape. A finished check's kept output, and the word that asks for a new run, are `EXPENSIVE_RUN_NOT_REPEATED`'s.
