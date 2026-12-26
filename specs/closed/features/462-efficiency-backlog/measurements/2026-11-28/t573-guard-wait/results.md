# How long a hook's call should wait for a guard build (462 T573)

Measured 2026-11-28 in the pool tree `diagram-backlog-t271`, 22 cores, load average 28 to 37 (other builders and a landing running).
The question: `scripts/hooks/l7r-guard.sh` waited `L7R_GUARD_BUILD_SECS` (45 s) for a stale guard's build and then, the build being
longer, ran the last good binary anyway (the mirror's build of ~15:47Z took 67.9 s; a prompt was held 45 s). What wait, if any, is
worth a hook's call that already has a good binary to run?

## 1. A warm build after ONE line (`warm.sh`, `warm.tsv`)

One comment line appended to one source, then the wrapper called with a long limit, timed to its return (the tool profile,
incremental, the target warm).

| file edited | crate | seconds | load |
|---|---|---|---|
| `rust/guard/src/main.rs` | l7r_guard (the binary) | 0.9 | 27.8 |
| `rust/guard/src/guards/make_only_hooks.rs` | l7r_guard (the library) | 3.1, 3.2 | 28.1, 29.3 |
| `rust/guard/shared/src/checks.rs` | l7r_shared | 7.0, 6.6 | 27.8, 30.1 |
| `rust/guard/shared/src/blocked.rs` | l7r_shared | 7.0 | 30.2 |
| the four files restored at once (`git checkout`) | both | 24.6 | 28.4 |

Six one-line builds: 0.9 to 7.0 s, median 4.9 s. A second series (`after.tsv`, the same `checks.rs` line, load 29 to 37) took 6.2 to
17.3 s over six builds (10.8, 15.4 and 7.0 s the unmarked calls' waits; 17.3, 14.7 and 6.2 s the marked calls' builds): the same
edit, 2.5 times the spread. The twelve one-line builds together: 0.9 to 17.3 s, median 7.0 s. A comment line is the cheapest edit
there is - nothing downstream recompiles for a changed body - so these are a floor.

## 2. Real builds, and the one a hook waited on (`last-builds.sh`, `last-builds.tsv`)

A hook runs the MIRROR's copy of the wrapper (`scripts/hooks/l7r-hook`), so its build follows a fast-forward of main: a landing's
files, not one line. No log keeps a guard build's duration, but each target keeps its last one in two file times - `guard.started`
(the build's start) and `tool/l7r-guard` (the link's end):

| target | started (UTC) | seconds |
|---|---|---|
| `diagram` (the mirror) | 15:47 | 67.7 |
| `diagram-backlog-b1` | 16:57 | 49.7 |
| `diagram-backlog-land-tooling` | 14:06 | 28.3 |
| `diagram-backlog-land` | 16:57 | 22.6 |
| `diagram-backlog` | 15:26 | 21.2 |
| `diagram-backlog-t271` | 16:59 | 19.9 (section 1's four-file restore, read before the later runs) |
| `diagram-backlog-tooling` | 14:10 | 17.5 |

ONLY THE FIRST ROW IS A HOOK'S BUILD: the mirror's, the one the GM's prompt waited on. The five other trees' rows are those trees'
own builds (a handout's, a make step's, a suite's), which no hook waits on - they show what a guard build costs after a sync's worth of
files, 17.5 to 49.7 s - and this tree's row is section 1's four-file restore again. (`diagram-backlog-t270` read -4.1 s - its binary was last linked by another build than the one
stamped - and is left out. Read again ten minutes later, two more builds had been made: `diagram-backlog-land` 12.5 s and
`diagram-backlog-t270` 20.5 s; this tree's later rows are section 1's and the After's probes.)

## 3. What the wait buys

The new guards on the call that STARTED the build, instead of on the next call after it ends. Every other call made while the build
runs never waited (the lock is not waited on) and runs the last good binary. So the wait's whole yield is one call, and only where
the build ends inside it.

## The setting

`L7R_GUARD_STALE_SECS` = 0 for a hook's call beside a good binary - a GUESS knob. The grounds: (a) even a one-line warm build is not
"a few seconds" at this load - 0.9 to 17.3 s, median 7.0, over twelve - so a 3 s wait would have caught 1 of the 12 and an 8 s wait 8
of 12; (b) a hook's build follows a landing, more than one line: the one on record took 67.7 s, and the other trees' real builds 17.5 s
or more, past either wait; (c) section 3 - the wait serves one call a build. Raise it only where most of a hook's builds would end
inside it (a guard crate that builds in a second or two after a landing).

## A build from NOTHING: the call with no good binary (`cold.tsv`)

That call keeps the 45 s wait (`L7R_GUARD_BUILD_SECS`'s default), so the plan review asked what such a build takes. The wrapper called
once with an empty scratch target (`L7R_GUARD_TARGET`), every dependency compiled, a long limit: **36.7 s**, the load average 1.9 at its
start and 9.9 at its end (the build's own). So on a quiet machine - a fresh container's first hook call, before any builder runs - the
45 s covers it and the first call is guarded. Under load it does not (451 T286: a cold build past 45 s at load 56), and the call then
goes through unguarded, said and logged, the build finishing detached. The wait cannot be longer without the hook entries' timeouts:
every entry but PreToolUse allows 60 s.

## After (`after.sh`, `after.tsv`)

One comment line added to `rust/guard/shared/src/checks.rs`, then one call: marked a hook's (`L7R_GUARD_HOOK=1`) or not.

| call | the call returned in | its build ended after | load |
|---|---|---|---|
| a hook's | 0.20 s, 0.09 s, 0.03 s | 17.3 s, 14.7 s, 6.2 s | 29 to 37 |
| unmarked (the wait as it was) | 10.82 s, 15.37 s, 6.97 s | the same | 34 to 36 |

The suite, `tests/hooks/test-l7r-guard.sh`: 126 passed and 5 failed against HEAD's wrapper and launcher (the five new cases of the
hook's wait and its mark); 131 passed, 0 failed, six runs in a row at load 6 to 18, after. On the way the suite's own timing
dependence showed twice and was fixed there: a count read before a detached build reached its cargo (the brief's 'slow: one build
tried: wanted [1], got [0]'), and a fixed elapsed bound ('slow: the call returns at its limit ... got [waited 2.88696]', once in
seven runs, load 17) - now a count awaited and a build that ends on an event, judged from the lock.
