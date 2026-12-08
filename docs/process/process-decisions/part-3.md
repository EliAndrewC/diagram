# How we work, and why: the process decisions with their reasoning and numbers - part 3 of 10

Part 3 of [process-decisions.md](../process-decisions.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T32).

## Decided (continued)

### A plan review's later rounds: what a script can see is refused at decide; the verdict stays on the whole section (decided 2026-11-26)

**Question.** Under two tiers nothing runs beside a plan review round, and more than half of the tasks took two or more. What is
each later round owed for, which causes can `make decide` refuse before a review is dispatched, and can a verdict be kept across a
section edit that changes no decision (a digest over the decisions rather than the section)?

**Decided** (feature 451 T308's plan-review part; the builder's, on the measurement, the plan review ruling on it). Built: decide
refuses the GM's words quoted on the task's own line of tasks.md that request.md does not hold, and two figure forms the lint did
not read (a `k`/`M`-suffixed count, "N-odd <unit>"); it says, with the dispatch, which later edits void the verdict - any edit of
a reviewed section not yet committed, a typo-scale one kept only once it is (proved by a test; the tolerance for an uncommitted
section is filed as 451 T337); the T55 order notice names `make builder-checks` to a builder. DECLINED: the digest over decisions, and "N of M" read as a count.

**Reasoning.** Of 56 later rounds (169 minutes), 26 were a real objection (78.6 minutes), the review doing its job; 16 followed an
edit after a CLEAR (31.5); 8 a NOT-REVIEWABLE return (40.6, and 20.6 more in the unreviewable rounds themselves); 4 an unfiled
found-and-left id (11.0; 8 rounds, 23.0 minutes, counting every round with that root, closed since by 451 T289); 2 a section edited while it was reviewed
(7.4). The mechanical share is the NOT-REVIEWABLE one: today's decide refused none of those sections. The digest over decisions
was declined because none of the 132 reviewed sections marks a decision in a form a script can read (no `**D<n> - ` line, no
Decisions block), so a kept verdict could cover a changed decision - the one thing the plan gate promises cannot happen - and
because it would have saved at most 5 rounds, 6.1 minutes (the touch-ups and the filed ids; 9 of the 16 were real changes). "N of
M" was declined on its replay: 47 unlabeled sentences in 26 of 124 reviewed sections, of which the reviews objected to 1. What
would reopen the digest: sections that mark their decisions, so a test can show a changed decision line voids the verdict.

The task-line refusal, replayed as built over the 77 tasks' first-round sections, refuses 11: 6 whose first review said his
words were missing, 3 whose words stood uncommitted in the builder's request.md (the replay's artifact) and 2 false refusals,
each cured by correcting the task line - accepted against a round of minutes for each of the 6.

**How it was measured.** 2026-11-26, from the coordinating session's `spec-fidelity` subagent transcripts for feature 451,
2026-11-24 to 26 (135 rounds over 79 units), each later round classed by hand from the round before it; each candidate rule replayed
over the sections those reviews read. The record, its scripts and every round's row: `docs/records/measurements/2026-11-26/plan-review-rounds/`
(`t308-results.md`).

### The builders' context cap stays at 300k, builders stay, and briefs are sized (decided 2026-11-25)

**Question.** Builders kept hitting the 300k context cap and handing off, each handoff a fresh builder's re-read (the talk's
item 12). Raise the cap, drop builders for the coordinating session's own hands, or change what a builder is given?

**Decided** - the cap stays at 300k, builders stay, and a builder's brief is sized. The GM, 2026-11-25: *"Yes I pre-approve the
items in the table above, so that you can close them out after implementing whatever the measurements say make sense."* (item
12 as pre-approved: the cap stays at 300k; builders stay unless the coordinator doing the work itself costs fewer minutes and
tokens per landed task). Raising the cap to 600k is the declined entry above ("Declined so far").

**Reasoning.** The cap is not what costs: from 300k to 800k the time is a wash and the tokens favor the handoff, so a higher
cap buys nothing. What predicts a handoff is the size of the brief - the jobs in it, the files it will edit, a measurement at
its head - so the lever is the brief. And the coordinator's own hands are cheaper than a builder only for the smallest work: a
one-turn edit, and no further, because everything the coordinator writes is re-read on each of its later turns. So three
rules: one task a builder and at most three jobs a brief; a task past about three files or opening on a measurement split into
builders that hand results along, a measuring agent first; and a one-turn edit done by the coordinating session itself.

**How it was measured.** 2026-11-25. The cap: across 61,271 builder turns since 2026-11-19 (634 general-purpose builder
transcripts since 2026-11-18), time a wash at every context from 300k to 800k (within 2.5 min) and tokens favoring the handoff,
33% fewer at 300k and 62% fewer at 800k (`docs/process/BUILDER_CONTEXT_CAP/measurements/2026-11-25/ctxcap/`). The brief (the M1 method,
`docs/records/measurements/2026-11-25/talk-measures/` `m1.py` and `m1b.py`: the 97 general-purpose builders dispatched since 2026-11-24,
each brief's jobs counted and its transcript read for a handoff - refused at the cap, a handoff written, or context at 290k or
more; 27 of the 97, 28%): a brief of 4 or more jobs handed off 52% of the time (12 of 23) against 16% at 1-2 jobs (4 of 25) and
22% at 3 (11 of 49); 4 to 8 files edited 39% and 9 or more 45%, against 22% at three or fewer; a brief that began with a measurement 46%
(6 of 13) against 25%. The coordinator (the same directory, `m2b.txt`): a one-turn edit costs about half a small builder's tokens, 0.3-0.4M against
0.65M with the brief and the report counted; past 5 minutes or several files it costs about 1.5M. Caveats: the six one-job
briefs handed off half the time (3 of 6), so the job count is a rule of thumb and not a law; the groups are
small; and whether builders beat no builders PER LANDED TASK - the condition in the pre-approval - is still unmeasured as
such (`docs/process/audits/delegating-to-builders.md` stays open, its three-way comparison owed), builders staying on the one-turn
figures alone.

**What followed.** `scripts/container/builder-brief.md` gained its SIZING rule, read before a brief is written, and the root
`CLAUDE.md` one line pointing at it. No guard: the rule is the coordinating session's judgment of a task's size, which a hook
cannot count without firing on correct work. Tightened 2026-11-26 on the GM's word ("go ahead and make whatever
tweaks you think are necessary there to the process of handing things off based on these measurements, findings, and
guesses"): a new guard or a new command is a builder of its own, and a brief of more than one job names the order and where to
stop. The day's figures: one of about fifteen builders reached the cap (the pool task, 307k, three jobs of that size) and one
ended at 296k (two), the rest at 122k to 174k - about 7% against the 28% before sizing; the two additions are a judgment from
those two cases, labeled GUESS, and trial 457 re-measures the rate. The cap's guard and constant are unchanged. The audit entries are
`docs/process/audits/builder-brief-sizing.md` (new) and `docs/process/audits/builders-context-cap.md` (its measurement brought up to these
figures). **Falsifier:** over a week of builders briefed under the rule, measured by the M1 method, the handoff rate not
falling below about one in five (it was 28%) - then sizing the brief is not the lever, and the task's own size or the cap is
looked at again.

**Amended 2026-11-27: a wrap-up band** (451 T417, T352). The GM: *"Does it make sense to enforce such an abrupt cutoff?  Like I
understand wanting to hand off to a new builder, but if our builders are prevented from even finishing their handoff, then is
that really the most efficient thing to do?"* The cap's figures above priced NEW work against a fresh builder; none looked at a
builder with a few mechanical commands left. The night's three cases, of about 35 builders: T315's (308k) could not dispatch its
plan review's second round and T325's (310k) could not run `make plan-delta`, `make claims-triage` or file the task it had found -
in both the coordinating session ran those steps - while T359's closing half (311k) had two code fixes owed, which a fresh builder
rightly took. So from the cap to a ceiling, `WRAP_UP_CEILING_TOKENS` (340k, a GUESS knob), a builder may run only its stop point's
own steps - `make decide`, `plan-delta`, `plan-verdict`, `claims-triage`, `claims-owed`, `task-add`, `task-withdraw`,
`builder-checks`, `git status` and `git diff`, a read, the one plan review's dispatch, and its handoff's Write - each recorded as
the guard's `wrap-up` rule; code and any other dispatch stay refused, the refusal saying what is left; past the ceiling the guard
is as before. The handoff's exit also takes the file the builder's brief names (`<task>-build.md`, `done-pending-<task>.md`), which
it refused before (T352). Still the cap at 300k: the band is for finishing, never for new work. **What would reopen it:** a builder
in the band spending more than a few turns there (the guard log's `wrap-up` passes, counted by agent), or a fresh builder
measured cheaper than the band for the same remaining steps; either is `docs/process/audits/builders-context-cap.md`'s second falsifier.
