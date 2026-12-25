---
kind: adopted
title: the wall-time bound on every hook suite
for: no hung hook suite holds a run, a tier or main - tests/hooks/hookrun.sh runs each suite in a session of its own beside a watchdog, and a suite past HOOKS_SUITE_TIMEOUT_S seconds (default 1200) has its whole process tree killed (TERM, then KILL after 2 s) and fails, its log naming the suite and "timed out after N s"; the time a build of the suite waits for a compiler place is left out of the bound (527 T07); make hooks-test gives the user-level self-test the same bound through timeout(1)
measured: 2026-12-01
measurement: the event log's hook-suite Phase lines, 28,508 suite runs from 2026-11-22 to 2026-12-01 (every clone's l7r-events): the slowest green run 432.0 s (house-style-hooks.sh in a loaded land run of 2026-11-28, three other suites 406-432 s in the same run), every suite's 99th percentile under 243 s; the one run past 1200 s, test-sync-with-main.sh's 4,655.9 s hang in check-554 (2026-12-01 17:24Z, a fixture's git push blocked in git-receive-pack), which this bound would have stopped at 1200 s - 1200 s is 2.8x the slowest green (GUESS)
command: bash tests/hooks/test-parts.2.sh (its 469 T09 cases: a fixture that sleeps forever, its TERM-deaf grandchild, stopped at a 1 s bound; its 527 T07 cases: a suite that waits past its bound stays green, one that hangs after a wait is killed); tests/hooks/hookrun.sh --bound prints the value in force
falsifier: a suite that would have gone green killed by the bound (a TIMEOUT line in a kept log, l7r-hooks-failed/, for a suite that passes when rerun alone with a higher bound), or a hang that still holds a tier past the bound
threshold: one green-but-slow suite killed in thirty days raises the bound; a suite's 99th percentile passing half the bound (600 s) is the measurement that would raise it before one is (GUESS)
cost: one watchdog subshell and its sleep a suite, and setsid's exec; at a timeout, two ps calls and up to 2 s of grace
last-audited: 2026-12-01
cadence-days: 30
covers: HOOKS_SUITE_TIMEOUT_S
covers: SUITE_GRACE_S
---

No words of the GM's set the value. The task (469 T09, part 2) asked for a bound "well above the slowest suite's measured time" so a
hang "can never hold a tier again"; the value is ours, a knob, and no setting turns the bound off (a value that is no positive count
keeps 1200). The grace of 2 s is a GUESS too: a suite's EXIT trap removes its scratch in well under it, and the runner removes the
suite's TMPDIR whole after a kill either way.

THE FALSIFIER MET ONCE, THE NUMBER KEPT (2026-12-25, 527 T07): test-source-block-hooks.sh was killed at 1200 s on 2026-12-24 and passed
when run again. Its kept log holds nothing but notices of a build waiting for a compiler token, up to 1140 s: it stood in line behind
other trees' builds and never ran. A higher bound would only have hidden that, and a real hang would then hold a tier for longer. So the
wait is taken off instead: each build of a suite that waits writes when it began and ended (`_build_slot_waits`,
`scripts/hooks/lib/build-slot.sh`), and the watchdog kills once the suite has had 1200 s beside its waits. The compile itself still
counts, and so does the wait of a build that died without writing its end. A wait has no ceiling of its own here; it ends with the builds
that hold the tokens. What the suite compiles is the test binary of the guard crate (`tests/hooks/guard-cases.sh`), its own cases and no
tool, so it is still compiled there.
