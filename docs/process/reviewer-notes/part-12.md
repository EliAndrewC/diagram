# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 12 of 15

Part 12 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid

<!-- item: RN-073 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-073: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Okay, so it is presumably worth thinking about how".

The case (2026-12-05): origin/main did not move from lane-168 (~02:00Z) past 04:10Z while 21 to 39 hand-ins waited. Lane-169 (9 changes) spent 45 min in review, fix-up and check, then halted: an edge finding (f228) stood on its own fix-up commit, the one fix-up spent - an arbiter ask, a hand end, a 19-min hold and a rebuild (470 T121). Lane-170 (24 changes) then landed nothing in 9.2 min: a process guard refused 463's ticks because the round arbiter's tooling fix (468 T156) was built but not yet on main, and ejected that chain. Neither stop was a defect in the changes held. The batch is all-or-nothing: one stopping item holds every other change in it.

His three hypotheses, to be answered from the lane's record (a measurement over 7 days was dispatched with this note): arrivals outpacing batches; the gates' own duration; fix-in-place applied past its use. And the tension he named: carrying findings as tasks to land faster raises the filed-to-closed ratio he has worked to keep down.

The reviewer's questions: what share of main's idle time is the gates' run time, what share is halts on review findings or process guards, and what share is arrivals? Of the findings fixed in place, how many were stopping defects and how many edge or minor findings that held a whole batch? Does a batch land the changes a stop does not touch, or hold them all? Is the line between fix-in-place and carry-as-task drawn by the finding's severity, or by default?

His follow-up, the same morning:

<!-- item: RN-074 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-074: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Okay, sounds good. And to be honest, 10 -".

The ideas he meant: a non-stopping review finding (edge or minor) is carried as a task tied to its commit and does not hold the batch; a guard that only orders changes (a tick waiting on a fix not yet on main) holds back the dependent changes alone and lands the rest. A SUCCESSFUL batch's duration (10 to 45 minutes on 2026-12-05) is its own question, after these. The reviewer's question: was the clean-batch duration looked at, and what set its spread?

For the process reviewer, 2026-12-05 - count four kinds of new task apart (the GM, dictated):

<!-- item: RN-075 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-075: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "we've talked a lot about the ratio of tasks".

Four example kinds, not a fixed list (a regression; a landing finding of no defect, such as a lint; a pre-existing defect found nearby; a planned filing a feature asked for), what tells each apart today, and which are unmarked: `docs/process/process-decisions.md`, "For the process reviewer: kinds of new task, counted apart - four examples, the reviewer's own categories".

His correction, minutes later:

<!-- item: RN-076 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-076: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "To be clear, I am NOT saying those are".

For the process reviewer, 2026-12-05 - how promotion finds a failing change (the GM, dictated):

<!-- item: RN-077 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-077: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "it does seem good that we first try to".

The session's correction, read from the code after he asked: the fallback is NOT linear. When the failure record does not place
the red (`rust/gate/crates/lane_tier/src/snapshot/red.rs` step 1), `rust/gate/crates/lane_base/src/bisect.rs` runs a BINARY search over
the prefixes of the first-parent chain develop..S, oldest first - at most ceil(log2 n) prefix runs for n changes, `git bisect`'s
reading (a red is monotone in the prefix; a flaky red breaks it). The session had described it as linear; the code is a
bisection. The reviewer's question stands as he put it: is a bisection by prefix, one red found and ejected and the rest re-run,
the established practice for a merge or promotion queue, or is there an established better one (other queues' strategies -
splitting the batch, testing halves in parallel, or the like) to copy, or is practice unsettled so that we must work it out?

For the process reviewer, 2026-12-05 - one repair builder for several ejected commits, or one each? (the GM, dictated)

<!-- item: RN-078 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-078: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Let's say that we eject two commits. ... if".

<!-- item: RN-079 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-079: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Well, I mean, if the thing that is broken".

Today's behavior (read from the code 2026-12-05): each commit promotion ejects is ONE repair entry with its own builder, which
the promotion runner starts itself (`rust/gate/crates/lane_dispatch/src/dispatch/builder/tier.rs`); validation files each attribution
group as its own repair (`lane_batch/src/run/eject.rs` `file_groups`), but a batch's in-place reds go to ONE fix-up builder, so the two
stages differ; two repairs of the same red collapse into one (468 T141, "one repair a failure"). The session's account of why
two, for the reviewer to weigh against his: (a) promotion finds the second bad commit only after ejecting the first, so the
first repair has usually started; (b) a failing test is not always mechanical to fix - whether the test or the code is wrong
rests on that task's intent, so a repair reads its own task's spec and Decisions, and one builder would load both; (c) one
commit fixing two unrelated tasks couples them - if either fix is still red, both are ejected again; (d) two run in parallel.
For one, his side: the repair's shape is the same ("keep iterating until the correctness checks pass"); one builder's startup
and context instead of two (token cost, which the GM ranks with throughput); and consistency with validation's single fix-up.
Unmeasured: tokens and minutes per repair builder, and how often two ejections of one snapshot share a crate. The session's
own lean: the GM's one builder, handing in one commit per ejected task (`make builder-done T=` takes several tasks, ALSO=),
the second ejection appended to the running repair as the fix-up's late units are (`lane_batch/src/run/fixup/late.rs`) - the
reviewer's to measure and rule.

DECIDED the same evening (the GM: "I actually would like you to make this change now before we move forward. You can let the
process reviewer notes know that that is what we decided."): one repair builder takes all of promotion's ejected commits, a
later ejection joining the running repair, one commit handed in per task - 468 T200; `docs/process/process-decisions.md`, "One repair
builder for promotion's ejected commits". The reviewer's part is to measure it after it lands, not to decide it.

For the process reviewer, 2026-12-05 - validation's fix-up rounds, and A/B trials of the process (the GM, dictated):

<!-- item: RN-080 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-080: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Okay. Well, I feel like the rerun gate should".

What the reviewer owes from it:
- **One fix-up per batch, or several** (`lane_batch/src/run/fixup.rs`, `Fix::spent`): which is better in practice. Kept at one for now.
- **The fix-up's start**: today it starts at the gate's first one-pass red, and a review reply arriving later joins it (468
  T30); against waiting for both the gate and the review. Kept as is for now.
- **A/B trials as a general tool**: a tunable or configurable choice run one way in a random share of executions and the other
  way in the rest, the measurements telling over a large sample which works better - and not only overall: the degenerate
  cases, where one way was far better, read for the CLASS of change or red behind them (static checks, lint, unit tests, the
  research-citation checks), so the process can route by class where classes behave differently.
- Decided the same message and built now, not the reviewer's: validation's re-run after a fix-up is partial - 468 T203;
  `docs/process/process-decisions.md`, "Validation re-runs only what the fix-up touched".

For the process reviewer, 2026-12-05 - how long the GM's messages wait, queued, before the coordinator sees them (the GM, dictated):

<!-- item: RN-081 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, "RN-081: His fifty-fourth message (2026-12-05, early morning): WHY LANDINGS TO MAIN BACK UP - and whether fix-in-place is too rigid", from "Oh, incidentally, one other thing I want the process".

It is measurable. A session's transcript (`~/.claude/projects/<project>/<session id>.jsonl`) writes a `queue-operation` line
for each queued input: `enqueue`, with the message's text and a timestamp, and later `remove` or `dequeue` when it is delivered.
A human message is an enqueue whose text is not a `<task-notification>` or another tagged event. A first reading, by the
coordinating session over its own transcript for 2026-12-05 (method: each human enqueue paired with the next remove or dequeue -
a rough pairing, to be checked by the reviewer): 18 human messages queued, waits median 20.0 s, p90 58.3 s, max 71.1 s; 13 of
18 over his 5 s, 1 over 60 s. By his own bar that is already the process issue he describes: the coordinator was busy with
calls of its own (builder briefs at up to 100 s, `make` runs, waits) when he wrote. The reviewer owes: the metric measured
properly per session and per day, which calls held the session while a message waited, and what to move off the coordinator's
thread (into the background or to an agent) to keep his waits under 5 s.

His follow-up the same evening, on that metric and on every trade-off the reviewer weighs:
