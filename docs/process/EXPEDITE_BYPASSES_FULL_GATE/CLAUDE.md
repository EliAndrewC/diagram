A fix of what stops promotion goes onto `develop` at once; a check it skipped is run after, and a red takes it out

Rules:

- `mends_what_stops_it`: promotion is stopped, the cause is known, and the fix would wait behind the very thing it repairs: a test that
  fails by chance, or a plain bug. The session then puts it onto `develop` by `make develop-fix`, asking nobody. The lane's log must show
  the stop: a red run of each batch named, or `develop` not moved for 30 minutes (a GUESS) with a change waiting. Any other change takes
  its turn, a session's own call that it is urgent included.
  It is for a fault that `develop` itself holds, in its code or in its build of the tools, which judges each batch. A red that a change
  still waiting brought has nothing on `develop` to mend: its mend goes in with the next batch.
- `develop_tests_first`: the fix goes in alone, after its own tests, run afresh, and every check promotion runs. Its own
  tests are those of the crates (`CRATE=`) or, for a fix in no crate, of the hook suites (`SUITE=`) that cover it. A
  red moves nothing: mend the fix, hand it in and run the command again.
- `broken_check_alone_skipped`: where one of promotion's own checks is what is broken, `SKIP_CHECK=` leaves out that one, by name, and the
  lane's log keeps it. The log must show it broken: a named batch red in it, or the last batch hung inside it. Nothing else can be left out.
- `skipped_check_run_after`: promotion's runner runs the skipped check on the fix as soon as the tools it runs hold the fix. If it is red,
  the runner takes the fix back out of `develop` and `staging` and files its repair. No session has to remember it.
- `gm_told_each_time`: a line of the lane's tells the session to tell the GM, once when a fix goes in and again if it is taken out.
  Nothing waits for his answer.
- `gate_excused`: a session sends such a fix to `main` only while validation is on, when a fix of the gate itself would wait behind that gate. Its own
  tests green, the session pushes it with `EXPEDITE_OK`, which excuses `green-local-since-edit` and `merged-engine-green` and nothing
  else, tells the GM, then runs the full `make done` on `main` and fixes what it finds.

A `[blocking]` task is another matter: its hand-in is put first in its batch, and once promoted promotion's runner tries it on `main` by
itself (`COVERAGE_FLOOR_FULL.direct_route_unasked`), validation on or off. Use `make develop-fix` where that batch cannot get through.

**Escape**: `EXPEDITE_OK="<reason>"` on the push, the reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks; it opens `gate_excused`
alone. The rules for `develop` have none: a fix the command refuses waits for its promotion.

Kept by hand, by the session that pushes: the part of `gate_excused` that no push can see, which is when it may be used, the tests before
it, the GM told and `make done` after.
