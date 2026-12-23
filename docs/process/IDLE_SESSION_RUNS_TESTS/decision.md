# IDLE_SESSION_RUNS_TESTS: an idle session runs the expensive tests unattended

## The decision

An idle session runs the expensive tests unattended: a Stop arms a timer of 60 to 120 minutes of awake time, staggered by the session's name, a prompt disarms it and aborts a run in progress, one runner runs at a time host-wide, once an idle and never in main.

Label `RULED`: the GM, 2026-08-27, asked for the expensive tests to run while a session is idle, staggered between one and two hours by a hash of the session's name. The record of his words: `specs/136-idle-background-tests/gm-request.md`.

## Its guards

| rule | mechanism |
|---|---|
| an IDLE session runs the expensive tests unattended (GM 2026-08-27): the Stop hook arms a detached timer, a prompt disarms it (and aborts a run in progress - nothing of the session's ever waits on an idle run); the wait is 60 + (hash(session name) mod 61) minutes of AWAKE time, restarted in full when the laptop resumes; one runner at a time host-wide (`~/.claude/idle-tests.lock`, losers defer 5-15 min); the run is `make idle-tests` (= the whole `done` gate, never FULL - the GM's ruling; the scope lock is RELAXED for it, and only for a process descending from the timer: `switches.idle_context`, unforgeable by a session; its record is `idle-done`, never a `done` a push could reuse); one run per idle, none on a clone unchanged since the last green idle run; the verdict is one line at the next prompt and a record in the run records store's `idle-log/` (`rust/guard/shared/records/src/records.rs`); never in main, never self re-arming | [`rust/guard/upkeep/src/guards/idle_tests_hooks.rs`](../../../rust/guard/upkeep/src/guards/idle_tests_hooks.rs); `tests/hooks/test-idle-tests-hooks.sh` (26 cases with injected clocks); decisions D1-D9 in `specs/136-idle-background-tests/` |
