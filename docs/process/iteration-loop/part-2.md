# Iteration-loop efficiency: the measured rationale - part 2 of 2

Part 2 of [iteration-loop.md](../iteration-loop.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The test tree, since 2026-08-26 (feature 133 T29)

`tests/` IS the quick suite. Everything that is not quick lives in a tree of its own and is not
even collected by `make quick`:

| tree | holds | collected by |
|---|---|---|
| `tests/` (with its packages) | the unit forms, relevant to the lane tiers or to every tier | quick and the gate |
| `tests/tier_town/`, `tests/tier_city/` | tests tagged for other tiers only (232 + 451 functions), mirrored package paths | the gate; quick once the scope lock moves to that tier |
| `tests/gate/` | the bad-map corpus and the map-rolling tests that earn MERGE time - one representative spec each, served from the roll cache while nothing they execute changed | the gate only |
| `tests/full/` (feature 135, 2026-08-27) | the pool sweep, the seed sweeps, the determinism tests, the coverage carriers, the real-map cache round trip | `make done FULL=1` and the AWS check only |
| `tests/tooling/` | tests that RUN the make/ci/pipeline tooling (+ the whole ci package) | the gate and FULL, never quick (GM 2026-09-27); skipped at the gate while unchanged (never in FULL) |

Feature 135 (GM 2026-08-27: *"the directory into which we added is the thing that inherently
determines When and under what circumstance that test is run"*) added the third tree and deleted the
Makefile's deselect LIST, which had gone stale within a day of T29 - it still named
`tests/hamletgen/test_driver.py` after the cohort ratchet moved to `tests/gate/`, so the FULL-only
"seeds 41-44 ratchet" ran in every unlocked gate. A tree cannot go stale that way. The audit ledger is
`specs/135-done-test-audit/research.md`.

Moved tests import their helpers from the source module; a fixture they take comes through the
tree's `conftest.py` (a parameter name is a use pytest sees and ruff does not). The tier and
tooling MARKERS stay on the moved tests as the exact filter; the trees are the collection scope.
Measured: the zero-test floor on the quick tree 3.5 -> 3.1 s; `make quick ALL=1` (everything quick
runs) 8.7 -> ~7.0 s wall for 1,971 tests; with testmon, an unchanged tree answers in ~3.5 s and a
one-file edit in ~4-7 s. The type check in quick is one-shot **pyrefly** (feature 142, GM 2026-08-28): the whole engine
cold in ~0.6 s with nothing resident. HISTORY, kept so the daemon is not re-added: mypy needed
12.7 s cold, so from feature 135 it ran through `dmypy` (0.13 s warm) - which held 400-600 MB of
RSS per clone for as long as it lived, could not be shared across clones, and nothing in mypy ever
stopped (five daemons, ~2.3 GB, one for a session that had ended). A `SessionEnd` hook and a
`make quick` sweep (a `dmypy` hook, since removed) managed that for one day; the Rust checker made
both unnecessary. Measurements and the pick (ty was as fast but has no rule for a missing
annotation): `specs/142-rust-type-checker/research.md`.


## DECLINED, by the GM (2026-08-26): a persistent test runner

**What was asked:** whether warm worker processes (a per-clone daemon that has imported the engine
and collected the suite, forking workers per run) would remove the ~3 s pytest/xdist floor.

**What was measured** (a fork-server prototype, eight children, the quick tree): forked from a warm
base 11.9 / 13.9 s; the same eight started cold 14.9 s; `make quick ALL=1` with xdist and
work-stealing 7.0 s. The warmth itself is worth ~1 s of wall (interpreter start + engine import,
paid in parallel); pytest's own startup and the per-process COLLECTION cannot be forked away,
because pytest cannot reuse a collected session across processes; and a runner without xdist's
balancing loses 5-7 s to static slicing.

**What it would cost:** a bespoke runner (warm workers + work-stealing + a pre-collected session)
that must be per clone (each session's warm state is that clone's code), local only (never on
CodeBuild), and must die with the Claude session that spawned it - the failure mode being dozens of
orphaned interpreters accumulating over months of sessions in one container.

**The decision:** not built. ~1 s per run does not buy that lifecycle risk. The GM: *"I agree with
that finding."* Reopen only if the per-run count makes a second matter AND pytest grows a way to
reuse collection across processes.


## A task clock is read, never estimated - second incident (2026-08-27, feature 133 T32)

T11 recorded the first: an "elapsed 17 min" that was an estimate, corrected to 11 from the run-log.
T32 did it again in the other direction - "~45 min" written into the task note at close, when the
transcript clock says 12.5 min (request 02:19:00Z, final report 02:31:31Z). The GM then planned
around the wrong number ("forty five minutes is obviously a lot longer than the six minutes ... I
would like another detailed breakdown"), which is the whole cost: a wrong clock does not just
misstate one task, it misleads the decision about what kind of task is affordable. The rule stands
and gets a mechanism: **at close, the `given` stamp is already in the entry, so `elapsed` is
`date -u` minus it - compute it, never type it.** The transcript breakdown for T32: 9.4 min model
latency (75%), 2.1 min tool execution, 31 tool calls in 17 turns, three regen cycles of ~2.5 min
each (measure, look, fix), the two longest single gaps the 75 s and 90 s it took to compose the two
large code edits.

## The idle hours are free (feature 136, GM 2026-08-27)

The motivating incident: the reference-hamlet period (feature 133) locked the scope to one map for
two days, exactly as designed, and the tripwire seeds went unrolled the whole time. At the unlock
four regressions surfaced at once and cost a 20-minute bisect across eight milestone commits to
attribute - T10, T41 + T32, two new checks - where a look at those seeds on each night would have
named each culprit while it was still the last commit. The GM: *"a test which is relatively
expensive in terms of me having to wait for it time becomes very cheap because it is largely going
to run unattended."* So a session that finishes a turn and hears nothing for its staggered wait
(60-120 min of awake time, restarted on a laptop resume, one runner at a time across sessions) runs
`make idle-tests` - the whole `done` gate, never the AWS-reserved FULL sweep (the GM's ruling) - in
its tree, and the next prompt opens with the verdict (the run records store's `idle-log/`, `docs/records/idle-log.md`). What it never does: run in
`/diagram`, run twice per idle, run again on a tree unchanged since its last green idle run, or make the
GM wait - a prompt aborts a run in progress. The scope lock is relaxed for that run and only for
it: `switches.read` unlocks the scope solely for a process that descends from the idle timer, which
a session's shell never does (the GM's ruling, D1b).

## A hung agent is silent (feature 150, GM 2026-08-28)

The session launched a general-purpose research agent with a ~40-fetch budget at 23:09Z, ended its
turn "waiting on the notification", and waited. The agent made ~50 fetches, stopped answering in
the middle of a WebSearch, and never returned; the harness sends a completion notification only
when a background task COMPLETES, so nothing arrived, and nothing else wakes a session but the user.
The GM came back 8 hours later to a session that had done no work: 13 hours of wall clock, almost
all of it idle. The pass was then redone in-session in ~25 minutes (four turns of parallel
WebFetch/WebSearch) and verified by `source-reader` in 2 minutes.

The transcript says which it is: a finished agent's `subagents/agent-<id>.jsonl` ends on an
`assistant` record with `stop_reason: end_turn`; a hung one ends on a `user` tool_result that never
got its next turn, and its mtime is when it last did anything. `rust/guard/src/guards/agent_stall_hooks.rs`
reads that: the prompt hook lists any agent whose transcript has not moved for 5 minutes, a
`Monitor` on its `watch` mode surfaces the same mid-turn, and `pending` answers the narrower
question feature 151's pairing guard asks (has the review I launched finished?). Measured on the
live session: the dead agent scanned as stale at 46,670 s, every other agent as finished.

**A second watcher was written and then dropped (2026-08-29).** Feature 150 T33 and feature 143
answered the same GM ask - *"can you add something to catch hung agents next time?"* - in two
sessions on the same day, and both landed in different trees: `agent-watch-hooks.sh` (a Stop hook
that REFUSES to end a turn while an agent is pending, plus a watchdog background command whose exit
wakes the session) and `agent-stall-hooks.sh` (feature 143, above). At the merge only one could
stay. Kept: the stall reporter, because it is the one on main, the one the root CLAUDE.md table
documents, and the one whose doctrine the GM ruled on (*nothing of yours ever waits on it*). Dropped:
the watchdog, whose extra capability - blocking the turn until a watchdog is armed - is exactly what
that ruling declines. `pending` carries over the one thing the dropped script had that the kept one
did not.

The other half is the budget: an agent given "25-40 fetches" ran 50 and hung. Give a research agent
10-15 fetches, or do the search pass in the session with parallel fetch calls and dispatch only the
reading to `source-reader`, which is cheap and returns in minutes.

## A wait can outlive the run it waits on (2026-09-12, feature 227, the GM asking "Killed by what?")

The fourth control of the same kind as the one above, and the first to address the OTHER half of a wait: not
"should you be waiting" but "is the thing you are waiting for still there".

**What happened.** `make placement-stages` was detached; the session waited on its log with
`until grep -qE "^wrote |Error|Traceback" $S/out.log; do sleep 15; done`. The run wrote all fourteen plates and the
136 KB page by 15:16:18, produced no further output, and the wait ran until 16:07 - 51 minutes on a command that had
finished its work.

**Killed by what.** The kernel's OOM killer. `/proc/vmstat` reports `oom_kill 36` in this container, and the harness
also reaps background tasks under memory pressure. The page builder held one deep copy of the part-built settlement
per plate until the walk ended, which the gate's own memory sampler had already caught at 1.6 GB (feature 208). So a
`make` run here does get killed, and it was killed between finishing its work and flushing the line the loop watched
for. A waiter that assumes a process either prints its pattern or is still running waits forever on the third case.

**What was done about it, which is the part worth copying.** The GM's ruling: *"simply telling you to set a watch
properly next time is bad engineering practice because that's just another version of making you remember to do
something ... if you are waiting on output to appear somewhere, but not checking to see whether the process that is
supposed to generate that output is still alive, then when possible, the hook should add the second proof of life
check to what is being waited for."* So:

- the no-poll guard (`rust/guard/src/guards/no_poll_hooks.rs`) ADDS the clause to every permitted file-watching wait that lacks one - `writer-alive.sh <the
  file the loop watches>`, `||`-negated for an `until` loop and ANDed for a `while` one - in the same rewrite that
  backgrounds a foreground wait. The helper asks the kernel's open-file table for a descriptor opened for WRITING (`/proc/<pid>/fdinfo`'s mode, 451 T61:
  `fuser` counted a `tail -f` reader as a holder), then `l7r-guard --finished-run alive`, which finds a live process whose text writes
  the file, and the file's mtime - never a process pattern: a literal `pgrep -f` pattern matches the searching shell, which is the 2026-07-25 fault above.
- The same guard stopped REFUSING the correct shape. A liveness clause was not one of the three permitted file forms,
  so a wait that asked both questions was blocked as a busy-wait; so was a wait whose log was named by a bare
  variable (`$G`). Both were measured the day the fix was written, on the session's own commands. A guard that
  refuses what it should be producing is a guard defect, and in this repository that is the thing to fix rather than
  the command.
- And the page builder takes its copy inside the plate worker now, so the peak is the pool's width rather than the
  plate count - 37 plates cost less wall clock than 14 did.

The boundary the GM closed in feature 165 did not move: a liveness part can only end a loop SOONER, a condition must
still read a real file, and the output-file rule is applied per PART, so `until grep -q x /tmp/a.log >/dev/null` is
refused exactly as before.
