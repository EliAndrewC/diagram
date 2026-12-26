# M11 - what the spec-kit task route adds over a direct tweak (measured 2026-11-26, read-only) - part 1 of 2

Part 1 of [m11-results.md](../m11-results.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Selection
"Small" = the landing commit changes one to three source files outside specs/, dev/ and docs (a source file's own tests
file counted with it): 451 T252 (1), T263 (1), T267 (2 + tests), T268 (2 + tests), T269 (2 + tests), T270 (2 + tests),
T271 (1 + tests + one brief line), T272 (1 + tests + a hook suite) - n = 8, landed 2026-11-25 23:43Z to 2026-11-26 14:33Z.
All eight are tooling (guards, gate crates, hook suites); none is engine code or a research claim's code.
Out: T253 (40 files), T254+T255 and T256+T257 (one commit a pair: 26 and 15 files, git cannot split them), T258, T259,
T265, T250, T251 (wide or record work). Shown beside as "wider": T248 (4 files), T249 (8), T262 (7).
Anomalies kept in, flagged: T270's first landing ticked it without its code (the carry-over cherry-pick stood unfinished
on a tasks.md conflict; a second run pushed the code); T272's tick was reverted and redone and its landing re-run for an
owed ledger row; T252 ran no background closing-checks run in its builder (its f is 0.4 min; it is not a solo-run
control) and, with T271, has the route's own commands as its SUBJECT, so some of its code work is booked to f or d.

## Conventions
- Builder's clock: each gap between consecutive transcript lines is booked to the step of the line that ends it (the
  model's turn to the tool it calls, a tool's run to that tool, a stopped wait to the closing checks when they were in
  flight, else to what woke it). It sums to the builder's elapsed time. Booking a wait to f whenever f is in flight is a
  CONVENTION: it is what makes the plan review cost no wall clock here.
- Weighted tokens = fresh input + 0.1 cache read + 1.25 cache write + 5 output (the 2026-11-25 context-cap weights, assumed).
- The coordinator's turns are booked to a task only where a tool call NAMES it (or the turn follows its builder's wake);
  its text-only turns and turns naming more than three tasks are not booked - a lower bound.
- 2026-11-26's seven tasks ran two or three builders at once: the closing checks' minutes are inflated against a solo
  run, so f's share is high and c+d's share of the clock would be higher solo.

## The decomposition, medians over the 8 small tasks (ranges in Table 1)

| step | who | median min (clock) | share of builder clock | median weighted tokens (k) | a direct tweak |
|---|---|---|---|---|---|
| a filing (task-add, task-start, tasks.md line) | builder + coordinator | 0.2 + 0.0 (0.0-4.1) | 3% | 16 + 15 | SKIPS |
| b reading, writing and running code and tests | builder | 9.0 (5.0-15.5) | 24% | 491 | keeps |
| c the plan section | builder | 0.7 (0.5-1.1) | 2% | 52 | SKIPS |
| d make decide + plan review (MODE 4), re-rounds | builder; reviewers beside | 0.9 own (0.1-1.3 clean; 6.3 T271 is subject pollution, 6.9 T272 a wait with no identified waker); reviewers 2.8 machine min (0.9-9.3) | 5% | 55 + 98 reviewers | SKIPS |
| e claims steps | builder | 0.1 (0.0-0.3) | under 1% | 16 | keeps where the code carries claims (none did) |
| f closing checks (1-4 runs a task; a run 0.7-32.3 min, the longest of each task 15-32, T252 none) | builder waits | 28.8 (0.4-32.9) | 63% | 180 | keeps |
| g make land in the coordinator (gate, tick, push) | coordinator | 3.4 summed runs (0.8-6.0); 0.2 of its own turn | not on the builder's clock | 60 | keeps the gate and push; SKIPS the tick, the plan gate, the ledger rows a review owes (the second runs of T272 and T270: 1.3 and 2.1 min) |
| h coordinator: brief and dispatch / woken by the builder / commit, carry-over, worktree | coordinator | 0.1 / 0.2 / 0.2 | not on the builder's clock | 15 / 87 / 59 | keeps while a builder does it (the builder pattern's cost, agenda item 12); spec files are the carry-over's conflict surface (T269, T270: 226k and 102k tokens of conflict turns) |
| r the builder's report | builder | 0.4 | 1% | 89 | keeps while a builder does it |
| whole | | builder 42.9 (10.1-49.9); dispatch to landed 48; task-time 59 machine, 12 blocking | | 1,064 builder+reviewers; 342 coordinator (lower bound) | |

## Findings
1. On the clock the route's own steps (a + c + d) are about 2 minutes of the builder's 43 (5%), and the reviewer's 1-9
   machine minutes ran beside the closing checks: every wait a review ended was inside a closing-checks run. The
   counter-case is T268: its block arrived 2.4 min into the checks, the fix restarted them, and the checks ran four times
   (9.8, 15.1, 3.2, 0.7 min) - but that block was the one that changed the code.
2. In tokens the route is larger: filing 31k + plan section 52k + decide and review 153k = about 235k weighted a task,
   17% of the task's 1.4M (builder, reviewers, coordinator).
3. make task-time's own tables agree (Table 3): median 59 machine and 12 blocking minutes a small task; compile, tests,
   hook suites and gate 50% of machine minutes; plan review 6% (3.5 min) and 2% of blocking; the spec-kit step 1%.
4. Landing friction that only the task route has, 2 of 8: T272's landing re-run for an owed review ledger row and its
   tick reverted and redone; T270 ticked without its code over a tasks.md conflict (451 T292 was filed from it).

## What the plan review caught (11 rounds on the 8 small tasks; 4 more on the wider three)

| task | rounds | round 1 | class | changed the landed code? |
|---|---|---|---|---|
| T268 | BLOCKED, CLEAR | a script that ran, failed and printed nothing still got the empty "FAILED:" notice the task exists to fix | a real defect in the approach | YES - two source edits 10 s after the verdict, a test pinning it |
| T263 | BLOCKED, CLEAR | the census for sibling instances searched three patterns and could not see plain writes or other modes | a missing measurement | no - a wider search, the plan text restated, nothing found |
| T252 T267 T269 T270 T271 | CLEAR | - (T271: one non-blocking note on a grep's scope) | - | no |
| T272 | CLEAR, CLEAR | the second round was owed because the section moved after a closing-check fix | form (a re-round) | no |
| T248 (wider) | CLEAR, CLEAR | same: a re-round after test edits | form | no |
| T249 (wider) | CLEAR | - | - | no |
| T262 (wider) | no review agent booked to it | | | |

First round BLOCKED 2 of 8 (25%; 24.6% over the 301 tasks of dev/measurements/2026-11-25/reversals). Blocks that changed
the code that landed: 1 of 8 tasks. No block was on wording or on a found-and-left item's id. By timing (an inference:
an edit within a minute of a closing-checks notification), the closing checks forced a code or test edit in 4 of 8
(T268, T269, T271, T272).

## The direct route as it exists (Tables 4 and 5)
Since 2026-11-19: 1,608 commits on main, 218 of them ticks; 772 name no task, 630 of those are records only, and 27 touch
code-class files - 12 of them page sessions' glossary data. That leaves 15 commits = 10 taskless tooling changes: three
arbiter-ruled fixes, one make land-tooling landing (8 files; the one successful run in this clone's steps log: 344 s -
guard suites 154, checks 174, push 13), six plain fixes. Sizes: median 2 source files, 6-233 lines.
Minutes: first Edit to last commit 4, 5, 7 and 8 min for the four with a clean span (one more spans 181 min of other
work; five show no Edit event - shell edits). That is a LOWER BOUND and not like-for-like with the small tasks' 41 min
from first code edit to code commit: it leaves out the diagnosis (an arbiter's ruling had named the fix in three) and
the gate after the commit. The gate was not skipped: in each of the three windows with phase lines a make land ran its
gate phases (3-6 min), so these rode a landing. Two of the five timed changes needed follow-up commits for format, lint
or coverage (3 and 1). Comparability: weak - chosen because small and already diagnosed, mostly ruled on by the arbiter,
so not unreviewed.

## The estimated saving if a small task went direct
- Variant A, still built by a builder (skips a, c, d, the tick): about 2 min of the builder's clock (1-3), 3 reviewer
  machine minutes (1-9), about 235k weighted tokens (150-400k; 17%); wall clock 0-2 min where the review runs beside the
  checks, up to about 10 where a block or an owed ledger row re-runs checks or the landing (T268, T272), and the
  occasional landing accident (T270). Assumes the tweak runs the same closing checks and gate, as engine-code pushes do.
- Variant B, the coordinator makes the edit itself: also drops the brief, the wakes, the carry-over and the report (about
  250k more) - but that is the builder pattern's cost (agenda item 12), its turns are in a far larger context, and b and
  f would block the session. Not measured here.

## The risk given up
One small task in eight would have landed its own target defect in a path no test covered (T268) - the closing checks
were green on it. Across 449 and 451 the reversals measure classed 45 of 301 reviewed tasks' first blocks as a real
defect in the approach (15%).

## Not measurable from these records
The coordinator's text-only turns for a task (reports, reading a builder's reply); the GM's reading time; when a task
was filed (batch filings carry no per-task commit); the direct changes' diagnosis time and whether any regressed later;
a solo-run baseline for the closing checks; the value of the plan section as a record; the token weights are assumed.

## Which categories the data would and would not support routing directly (options, not a recommendation)
(i) Test-only flake fixes (T252, T263: the delta is one tests file): two tasks, one CLEAR and one block that changed no
code - the data supports a direct route here on risk, weakly (n=2), for about 2 minutes and 235k tokens each. (ii) Small
behavior changes to a guard or gate (T267-T272): the one code-changing catch sits here (1 of 6), on a path the tests did
not reach, and the review cost no wall clock beside the checks - the data does not support a bypass on risk, and offers
little time for it. (iii) Fixes an arbiter has ruled and tooling landed alone already go direct (10 since 2026-11-19),
still through the gate; 2 of 5 needed a follow-up commit. (iv) Engine code and research-claim code: no small sample
exists, so nothing here supports either way. (v) The route is not where a small task's time is: closing checks are 63%
of the clock and the route's own steps 5%; a route change buys tokens (17%), not minutes.

## Table 1 - the decomposition per task (m11-decomp.py; its g row is the BUILDER only - the coordinator lands, see its own table at the end and the land runs listed in the summary table above)

# m11: the builder's clock by step, per task (minutes; waits folded into the step waited on)

| task | builder elapsed | a | b | c | d | e | f | g | r | i | x | of it waits (b/d/e/f/g) | reviewers: n, machine min, verdicts |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T252 | 10.1 | 2.2 | 5.7 | 0.7 | 0.2 | 0.1 | 0.4 | 0.0 | 0.8 | 0.0 | 0.0 | f 0.3 | 1, 0.9, CLEAR |
| T263 | 42.9 | 4.1 | 15.5 | 1.0 | 0.1 | 0.2 | 21.8 | 0.0 | 0.3 | 0.0 | 0.0 | f 21.5 | 2, 9.3, BLOCKED/CLEAR |
| T267 | 43.8 | 0.0 | 8.4 | 0.6 | 1.3 | 0.1 | 31.6 | 0.0 | 0.4 | 1.3 | 0.0 | f 31.4 i 1.3 | 1, 1.5, CLEAR |
| T268 | 39.7 | 0.0 | 9.3 | 1.1 | 0.5 | 0.0 | 28.4 | 0.0 | 0.3 | 0.0 | 0.1 | f 27.7 | 2, 3.3, BLOCKED/CLEAR |
| T269 | 49.9 | 3.2 | 10.5 | 0.7 | 1.0 | 0.1 | 29.3 | 0.9 | 0.3 | 3.8 | 0.0 | f 28.9 i 3.8 | 1, 3.3, CLEAR |
| T270 | 43.9 | 0.3 | 8.8 | 0.5 | 0.7 | 0.3 | 32.9 | 0.0 | 0.3 | 0.0 | 0.0 | f 31.8 | 1, 2.7, CLEAR |
| T271 | 42.8 | 0.1 | 5.0 | 0.5 | 6.3 | 0.2 | 30.2 | 0.0 | 0.4 | 0.0 | 0.0 | f 30.0 | 1, 2.9, CLEAR |
| T272 | 41.9 | 0.1 | 11.0 | 0.8 | 6.9 | 0.1 | 22.6 | 0.0 | 0.4 | 0.0 | 0.0 | b 1.2 d 6.0 f 22.4 | 2, 1.9, CLEAR/CLEAR |
| T248 (wider) | 40.6 | 0.1 | 24.4 | 0.9 | 1.4 | 0.2 | 13.0 | 0.0 | 0.7 | 0.0 | 0.0 | f 12.5 | 2, 5.7, CLEAR/CLEAR |
| T249 (wider) | 31.6 | 0.1 | 23.1 | 0.3 | 0.9 | 0.3 | 6.6 | 0.0 | 0.3 | 0.0 | 0.0 |  | 1, 1.1, CLEAR |
| T262 (wider) | 28.6 | 2.5 | 18.2 | 1.3 | 0.9 | 0.1 | 5.4 | 0.0 | 0.3 | 0.0 | 0.0 | f 5.2 | 0, 0.0,  |

# weighted tokens (thousands) by step, builder; reviewers apart

| task | builder total | a | b | c | d | e | f | g | r | i | x | reviewers | builder raw total (k) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T252 | 678 | 54 | 424 | 53 | 28 | 0 | 19 | 0 | 100 | 0 | 0 | 72 | 4215 |
| T263 | 918 | 55 | 506 | 76 | 29 | 17 | 174 | 0 | 62 | 0 | 0 | 189 | 4900 |
| T267 | 782 | 0 | 477 | 29 | 46 | 15 | 138 | 0 | 78 | 0 | 0 | 83 | 4221 |
| T268 | 1098 | 0 | 682 | 52 | 54 | 0 | 185 | 0 | 108 | 0 | 16 | 139 | 5792 |
| T269 | 1409 | 38 | 688 | 59 | 39 | 19 | 433 | 19 | 112 | 0 | 0 | 99 | 6673 |
| T270 | 789 | 16 | 381 | 30 | 30 | 18 | 254 | 0 | 61 | 0 | 0 | 76 | 4107 |
| T271 | 981 | 16 | 397 | 51 | 88 | 165 | 191 | 0 | 72 | 0 | 0 | 98 | 4203 |
| T272 | 930 | 13 | 548 | 45 | 44 | 15 | 30 | 0 | 236 | 0 | 0 | 119 | 4560 |
| T248 | 2066 | 21 | 1582 | 80 | 147 | 22 | 83 | 0 | 130 | 0 | 0 | 226 | 12971 |
| T249 | 1721 | 18 | 1367 | 47 | 82 | 37 | 141 | 0 | 30 | 0 | 0 | 82 | 12962 |
| T262 | 1025 | 47 | 596 | 68 | 239 | 17 | 17 | 0 | 40 | 0 | 0 | 0 | 5413 |

# medians over the 8 small tasks (T252 T263 T267 T268 T269 T270 T271 T272)

| step | median min | range | share of summed builder minutes | median weighted tok (k) | share of summed tokens |
|---|---|---|---|---|---|
| a filing/bookkeeping | 0.2 | 0.0-4.1 | 3% | 16 | 2% |
| b code+tests (read, write, run) | 9.0 | 5.0-15.5 | 24% | 491 | 48% |
| c plan section | 0.7 | 0.5-1.1 | 2% | 52 | 5% |
| d decide + plan review | 0.9 | 0.1-6.9 | 5% | 150 | 15% |
| e claims | 0.1 | 0.0-0.3 | 0% | 16 | 3% |
| f closing checks | 28.8 | 0.4-32.9 | 63% | 180 | 17% |
| g landing+commit | 0.0 | 0.0-0.9 | 0% | 0 | 0% |
| r builder report/handoff | 0.4 | 0.3-0.8 | 1% | 89 | 10% |
| i idle after its report (woken, nothing in flight) | 0.0 | 0.0-3.8 | 2% | 0 | 0% |
| x other/unmapped | 0.0 | 0.0-0.1 | 0% | 0 | 0% |
| builder elapsed | 42.9 | 10.1-49.9 | | 1064 | |

# background runs the builder waited on (step, kind, minutes) and waits by (what woke it, what the wait is booked to)

T252 d Agent 0.9 | waits: d->f 0.3
T263 d Agent 5.0; d Agent 4.4; f Bash 22.5 | waits: d->f 9.3, f->f 12.2
T267 d Agent 1.5; f Bash 30.4; f Bash 3.7 | waits: ?->i 1.3, ?->f 1.4, d->f 0.0, f->f 30.0
T268 d Agent 2.4; f Bash 9.8; d Agent 1.0; f Bash 15.1; f Bash 3.2; b Bash 0.9; f Bash 0.7 | waits: d->f 3.2, f->f 23.7, b->f 0.9
T269 d Agent 3.3; f Bash 28.8; f Bash 2.4 | waits: ?->i 3.8, d->f 3.3, ?->f 14.2, f->f 11.4
T270 f Bash 1.0; d Agent 2.8; f Bash 32.3 | waits: f->f 31.5, d->f 0.4
T271 d Agent 3.8; f Bash 13.9; f Bash 20.3 | waits: d->f 2.9, f->f 27.1
T272 b Bash 0.4; d Agent 1.1; f Bash 21.4; d Agent 1.0; f Bash 2.9 | waits: ?->b 1.0, b->b 0.3, ?->f 1.0, d->f 0.9, f->f 20.6, ?->d 6.0
T248 d Agent 1.2; f Bash 2.5; d Agent 4.6; f Bash 11.3; f Bash 0.8 | waits: d->f 4.7, f->f 7.8
T249  | waits: 
T262 f Bash 8.5 | waits: f->f 5.2

# landing, done and closing-check runs booked to each task in the event log (make, t0, minutes, exit, who)

T248 land 11-25T23:25:11 6.6 min exit 0 c6fd72d1-ab6c-473
T262 land 11-26T04:16:12 2.6 min exit 0 c6fd72d1-ab6c-473

# the coordinating session's own turns whose tool call names the task (minutes of the model turn / weighted tokens k / calls) - a call naming more than three tasks is left out, one naming two or three is split; the tool's own run is not in the minutes

| task | a filing | h brief+dispatch | h woken by its builder | h commit, carry-over, worktree | g landing | h other | sum min | sum tok k | make land background run(s), min |
|---|---|---|---|---|---|---|---|---|---|
| T252 | 0.1 / 36 / 1 | 0.3 / 152 / 2 | 0.2 / 79 / 1 | 0.0 / 0 / 0 | 0.1 / 37 / 1 | 0.0 / 0 / 0 | 0.5 | 303 | 6.5 |
| T263 | 0.1 / 46 / 1 | 0.6 / 125 / 2 | 0.1 / 93 / 1 | 0.2 / 120 / 2 | 0.1 / 20 / 1 | 0.0 / 0 / 0 | 1.1 | 406 | 2.0 2.8 |
| T267 | 0.1 / 30 / 1 | 0.3 / 35 / 1 | 0.2 / 74 / 3 | 0.2 / 59 / 2 | 0.0 / 0 / 0 | 0.0 / 0 / 0 | 0.7 | 197 | 2.9 |
| T268 | 0.0 / 0 / 0 | 0.1 / 15 / 1 | 0.2 / 175 / 5 | 0.7 / 127 / 4 | 0.2 / 63 / 2 | 0.0 / 0 / 0 | 1.1 | 381 | 1.3 6.1 |
| T269 | 0.0 / 0 / 0 | 0.1 / 14 / 1 | 0.3 / 163 / 4 | 0.1 / 56 / 2 | 0.2 / 99 / 2 | 0.4 / 226 / 6 | 1.3 | 610 | 11.1 1.9 |
| T270 | 0.2 / 67 / 2 | 0.1 / 14 / 1 | 0.2 / 82 / 2 | 0.0 / 14 / 1 | 0.6 / 221 / 5 | 0.3 / 102 / 4 | 1.4 | 500 | 2.2 1.2 |
| T271 | 0.0 / 0 / 0 | 0.1 / 14 / 1 | 0.1 / 78 / 2 | 0.2 / 59 / 2 | 0.2 / 64 / 2 | 0.1 / 29 / 2 | 0.6 | 244 | 4.8 |
| T272 | 0.0 / 0 / 0 | 0.1 / 15 / 1 | 0.1 / 138 / 4 | 0.2 / 77 / 3 | 0.2 / 57 / 2 | 0.0 / 0 / 0 | 0.6 | 288 | 3.3 1.3 |
| T248 | 0.0 / 0 / 0 | 0.2 / 41 / 2 | 0.3 / 206 / 3 | 0.7 / 355 / 6 | 0.9 / 381 / 7 | 0.2 / 65 / 1 | 2.2 | 1048 | 10.5 0.9 3.4 3.7 16.7 3.1 6.5 |
| T249 | 0.1 / 36 / 1 | 0.2 / 41 / 2 | 0.0 / 0 / 0 | 0.4 / 212 / 4 | 0.2 / 70 / 2 | 0.3 / 69 / 1 | 1.1 | 427 | 3.7 16.7 |
| T262 | 0.6 / 256 / 4 | 0.4 / 110 / 2 | 0.1 / 88 / 1 | 0.2 / 180 / 2 | 0.2 / 183 / 2 | 0.3 / 211 / 3 | 1.9 | 1081 | 1.2 2.6 2.0 2.2 |
| median of the small | 0.0 / 15 | 0.1 / 15 | 0.2 / 87 | 0.2 / 59 | 0.2 / 60 | 0.0 / 0 | 0.9 | 342 | |
