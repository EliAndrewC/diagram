# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 5 of 15

Part 5 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His seventeenth message (2026-11-27, the afternoon after): A FEATURE'S RECORDS OUTGROWING A SESSION'S CONTEXT - split them, and warn the sessions that come back

<!-- item: RN-018 -->
The GM's words: `specs/451-time-retro-and-efficiency/request.md`, "2026-11-27: the split of the large records (451 T537)", from "Okay, that sounds good. And yeah, it sounds like".

What the session measured (2026-11-27, a script over the 148 builder transcripts from 02:00Z, each tool call whose input named one
of 451's records and the size of its result): plan.md 1,416 calls, 3.68M characters returned (2.6k a call); tasks.md 381 calls,
2.65M (7.0k a call - its task lines are long); plan-done.md 138 calls, 0.66M; the feature's event log 103 calls, 0.22M;
plan-review.json 188 calls, 0.13M; tasks-done.md 0.09M; checks-open.json 0.07M - about 7.5M characters in all, near 50k (some 13k
tokens) a builder. So the records are a real but small share of a builder's 300k context, not its main cause, by that measure;
what a read costs over the turns that follow it (it is re-read from cache every turn after) is not in that figure.

## His eighteenth message (2026-11-27, the afternoon after): IF THE COST WAS THERE DESPITE HIS ASKING, THE MEASURING WAS DEFICIENT

<!-- item: RN-019 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-3.md`, "RN-019: His eighteenth message (2026-11-27, the afternoon after): IF THE COST WAS THERE DESPITE HIS ASKING, THE MEASURING WAS DEFICIENT", from "Okay.  And I mean, I did ask about this".

What the session can say today (2026-11-27): the direct reads are measured (the seventeenth message's table, about 13k tokens a
builder); their carried cost is only estimated - a read stays in context and is re-read from cache every later turn, so 13k
tokens read early in a builder of about 100 turns could carry to roughly a million cache-read tokens, against the 7.08M a landed
task's builders read (461 T01) - an estimate, not a measurement. Nothing measured the records' share of the coordinator's context.
The question the GM asked earlier was answered by the direct read alone; the carried cost, and the slow growth of a feature's
records across a week, were not looked at - the kind of gap he names. The switch to a new feature is a natural before-and-after
for both (461 T01's figures are the before).

## His nineteenth message (2026-11-27, the afternoon after): FROM NOTICING TO REMEDY - the reviewer weighs the possible changes, picks one, and checks it afterwards

<!-- item: RN-020 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-3.md`, "RN-020: His nineteenth message (2026-11-27, the afternoon after): FROM NOTICING TO REMEDY - the reviewer weighs the possible changes, picks one, and checks it afterwards", from "This is also something where I would hope that".

The GM's own example routes for the large-feature case, kept as the reviewer's first worked case (none chosen): close a feature
after a set number of tasks; size limits on a feature's files as on other files; split the mechanically parsed records into subfiles
within directories; a guard against a whole read of a large record.

## His twentieth message (2026-11-28): THE LANE'S EJECTIONS AND STALLS - work thrown back is the reviewer's to watch

<!-- item: RN-021 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-021: His twentieth message (2026-11-28): THE LANE'S EJECTIONS AND STALLS - work thrown back is the reviewer's to watch", from "Okay, and FWIW this should probably also be the".

What "this" was: the session's answer to his question whether 461 had a lot of work left "due to things going dead overnight for so
many hours". The figures it gave, the reviewer's first data on the lane (observed 2026-11-28, method: the `landed` lines of the
clone's `.git/l7r-lane/lane.jsonl`, 02:54Z to 14:19Z): 14 batches landed 15 changes and ejected 20. The session first said more builder
time went to repairs than to new work; MEASURED, that was wrong: of 2,282 builder minutes since 20:00Z on the 27th, 79 (3%) went to
tasks after their first ejection, repairs and rebuilds together (method: the pool log's `brief` to `done` spans, `.git/builder-pool.log`,
against `l7r-lane/repairs.jsonl`'s first ejection of each task). The cost of an ejection is the lane's time and the change's wait, not
builder time: 7 of the 14 batches landed nothing. Three causes, unweighted: real defects (r12, three lines
no test reached); carry conflicts with work landed first (r10, r11, a kind `make builder-brief` cannot brief yet); and reds the
halving inferred without a run of the change alone (r9, its builder told to check first whether anything is broken). Beside them,
two kinds of dead time: a hung test held the lane 4 h 51 min with nothing woken (06:42Z to 11:33Z, 461 T107), and a hand landing
collided with a batch in the lane's own tree (461 T113). For the reviewer: the ejection rate and its causes, the share of builder
tokens spent on repairs against new work, how often an inferred red proves no defect, and time the lane held work with nothing
moving - each weighed with how much was going on (his seventh message), none a target alone (his fourth).

## His twenty-first message (2026-11-28): A LANDING'S TIME CREPT UP AND NOTHING NOTICED - the reviewer watches it

<!-- item: RN-022 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-022: His twenty-first message (2026-11-28): A LANDING'S TIME CREPT UP AND NOTHING NOTICED - the reviewer watches it", from "I don't care whether this is on main so".

What the session measured on being asked (observed 2026-11-28, method: the `make=land` Phase lines of the clone's `.git/l7r-events`,
step `gate`, split by the tree, `diagram-backlog-land` against the rest): gate medians 0.5-1.0 min outside the lane and 1.2-6.3 min
in the lane's tree Nov 20-25; 2.0-2.2 min outside it Nov 26-27; 4.2 min outside and 13.2 min in the lane's tree on the 28th (its
worst 15-27 min, beside a 287 min hang), part of the 28th a cold cache after a container rebuild. In the lane's tree that day the
gate step was 470 of 520 landing minutes; its coverage runs 317 min over 329 runs (about 20 crates re-covered a gate, because a
batch touching `l7r_shared` or `core` moves every dependent crate's kept key), its suites 188 and lint 86. CORRECTED the same
evening by 462 T572's measurement: 273.5 of those coverage minutes were ONE run, the hung lane test of that morning (461 T107);
without it the day's instrumented runs were 48.9 min, and the static step's time is its compiles (lint builds 96.6 min, coverage
builds 76.6 min; method: the same Phase lines, summed by step). The session had named the wrong cause from a sum one outlier
dominated - for the reviewer, a figure is read with its distribution before a fix is proposed from it. Nothing watched the
trend; the session did not notice or raise it. For the reviewer: each landing's gate time by step, against its own history and
with how much was going on (his seventh message), raised when it climbs - and a fix measured afterwards (his nineteenth).

## His twenty-second message (2026-11-28, in two parts): THE REVIEWER FINDS THE CURRENT BOTTLENECK - noticing without being hostage to the metric

<!-- item: RN-023 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-023: His twenty-second message (2026-11-28, in two parts): THE REVIEWER FINDS THE CURRENT BOTTLENECK - noticing without being hostage to the metric", from "Okay, sounds good. I will leave it to you".

(He wrote that the message was cut off, and finished the thought in the next.)

<!-- item: RN-024 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-28/part-1.md`, "RN-024: His twenty-second message (2026-11-28, in two parts): THE REVIEWER FINDS THE CURRENT BOTTLENECK - noticing without being hostage to the metric", from "...query all landings over some period of time in".

What the session can say today (2026-11-28) to his question whether a landing's time is saved in a way that is easy to query: it
is saved, and it is not yet easy. Every landing writes a `Phase` line a step (`carry`, `cheap`, `gate`, `static`, `cover-run`,
`push`, and an `end` line with its tasks and whether it landed) to the clone's `.git/l7r-events/*.jsonl`, each with its start, its
end, its make target and its tree; `make task-time` and `make where-time` read them, by task. What is missing is the one cheap
query he describes - every landing over a period, by step, against its own history: the twenty-first message's table was two
scripts the session wrote on being asked. That query, run on a period, is the reviewer's first tool. The two failures he names,
which its procedure must avoid both of: not noticing (the twenty-first message's case), and a hard gate on a noisy number (his
earlier gates on check time bounced work for changes inside the jitter, and a 20% allowance was wide enough for the time to grow
anyway). The goal he states for the reviewer: find the system's current bottleneck, then say whether it is unavoidable or what
change would relieve it.

## His twenty-third message (2026-11-28): TWO THINGS SENSIBLE ALONE, NONSENSICAL TOGETHER - a category for the reviewer

<!-- item: RN-025 -->
The GM's words: `specs/462-efficiency-backlog/request.md`, "2026-11-28: the 45-second wait of a hook on a guard build it then does not use (462 T573)", from "Okay, so why do we have a 45-second timeout".

What the session found (2026-11-28, `scripts/hooks/l7r-guard.sh`'s own comments): he is missing nothing. The 45 s began as a KILL
limit on the guard's build, under Claude Code's 60 s hook timeout; 451 T452 then left the build to finish detached, because a build
cut mid-write broke the next link 16 of 31 times, and the call runs the last good binary - and the number was not looked at again
when its meaning changed from "cut at" to "stop waiting at". So a call with a good binary waits 45 s for a 67.9 s build (measured
that day) and then runs the old binary, as it could have at once. Filed as a 462 task. For the reviewer, the category: a knob whose
MEANING a later change moved, never re-derived; and, wider, pairs of settings each defensible alone - a limit and the duration of
the thing it bounds, a batch cap and the rule that cuts batches short (the lane's cap of 6 against a mean of 2.4, the twentieth
message) - checked together.
