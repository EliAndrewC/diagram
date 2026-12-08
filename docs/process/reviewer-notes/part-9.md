# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 9 of 15

Part 9 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His thirty-seventh message (2026-11-29): THE RECORDS' HOME - the committed run logs and the clone's local state, settled by the reviewer's first work

<!-- item: RN-049 -->
<!-- SOURCE: GM NOTES -->
> I mean, I'm mostly just wondering about whether this would affect the 2 seconds worth of Git actions that we're seeing. And more generally, whether those event logs should be going to like a separate repository or whatever. I suspect that they should be, but I'm not sure how much that matters when it comes to builder efficiency.
<!-- END SOURCE -->

<!-- item: RN-050 -->
<!-- SOURCE: GM NOTES -->
> Okay, yeah, well, why don't you go ahead and add a note for the process reviewer work about this, because updating that does seem like something that our process reviewer feature should probably do as part of its initial work, but I agree that we don't need to do it right now. And this way we will capture it for later and not forget.
<!-- END SOURCE -->

The facts behind it (measured 2026-11-29 in the session clone): 31,652 tracked files, 33 MB checked in; of them 11,218 under
`dev/` are the run records, one JSON file per event by his ruling of 2026-08-24 (a directory, never one file, so sessions writing at
once never conflict) - 5,482 bypass-log entries, 2,628 run-log, 1,024 perf-log, 860 cohort-log, 736 measurement files; every push
writes one more, and tonight left one untracked after each push. The clone's `.git` is 1.8 GB, of which git's history is 315 MB and
about 1.5 GB is the tools' own local state, never committed: the review snapshots (805 MB), the event logs `make task-time` reads
(167 MB), caches and baselines; the cleanup of that is filed in 462. What the records cost a builder: a git command that walks the
working tree (`git diff --name-only`, `git status`) takes about 60 to 155 ms over the 31,652 files with none of git's large-tree
settings on (untracked cache, file-system monitor, the many-files index) - and the hand-in's apply ran four of them (a third of those
files are the records).
For the reviewer's first work: where the records live (this repository, a separate one, one file a month with the merge by row now
that 461 T149 merges appended rows), what each record is FOR and who reads it, and which can go - judged on what the records are
read for (most exist for the reviewer itself), with the costs above beside it.

Added to the thirty-seventh entry (2026-11-29): a separate PRIVATE repository already exists for this -
https://github.com/EliAndrewC/diagram-tooling-state, which the GM created 2026-11-25 (461's predecessor 451 T258,
`scripts/state-sync.sh`), and the clone's event logs and check answers already go there after every landing; the COMMITTED run
records under `dev/` (bypass-log, run-log, perf-log, cohort-log, about 10,000 files) never moved. The move is that repository's
second use: about 40 code files name those four directories (16, 16, 4 and 7 - their writers and their readers, `make audit` and
the measure crate among them), counted 2026-11-29 by grep over rust/ and scripts/.

## His thirty-eighth message (2026-11-29): WHICH TIER A CHECK RUNS AT IS A SETTING TO MEASURE - the dependents' tests the worked case

<!-- item: RN-051 -->
<!-- SOURCE: GM NOTES -->
> This is obviously the kind of decision / setting that the process reviewer should eventually measure and evaluate, but for now doing it at the develop to main level seems sensible to me unless you have data indicating otherwise.
<!-- END SOURCE -->

The case (461 request.md, 2026-11-29): the correctness tier (staging to develop) re-tested the 34 crates built on a changed shared crate, 12.6 minutes for one change; the night's precedent was seven reds, all repository-wide standards tests, none a dependent broken. Settled for now at develop-to-main (461 T188). For the reviewer: each check's tier is a recorded setting (`check-tier-checks`, `land-tier-checks`, `review-tier`, the builder's BUILDER_LINT and its kin), and its measure is what the later tier finds that the earlier would have caught - a dependent red found only at develop-to-main, and what it cost to unwind - against the minutes the earlier tier spent on every promotion.

## His thirty-ninth message (2026-11-29): A FEATURE'S SIZE - whether it has a maximum, and whether the tooling holds its files to a limit while it is open

<!-- item: RN-052 -->
<!-- SOURCE: GM NOTES -->
> Okay, do we already have something in our process reviewer notes about feature size?  If not then we should add it, like whether there sbould be a max size, whether our tooling should be enforcing file size limits while a feature is open, etc.
<!-- END SOURCE -->

What stood when he asked (the session's reading, 2026-11-29): the seventeenth entry covers a feature's records outgrowing a
session's context - split them, warn the sessions that come back - measured on 451 (about 50k characters of its records read a
builder), and `make archive-split F=` (451 T537, run on 451 by 462 T548) cuts a feature's FINISHED records (plan-done.md,
tasks-done.md, the done tasks' review entries) into parts of at most 64 KiB with an index. Nothing holds an OPEN feature: 461 had
grown to plan-review.json 1.29 MB, plan-done.md 787 KB, plan.md 257 KB, tasks-done.md 137 KB, tasks.md 51 KB, spec.md 39 KB, and the
only size bar the tooling enforces is the 1,000-line bar on a Rust file; the move to a new feature (464, the develop-to-main tier)
was his call, prompted by nothing. For the reviewer: whether a feature has a maximum (by tasks, by its records' bytes, by how long it
has been open), whether the archive split runs as the records grow rather than once, whether the push holds a feature's files to a
size while it is open, and when a feature's next stage starts a feature of its own - each measured by what the agents that read
those files whole (spec-fidelity, the spec drafter, the plan review) are charged in tokens, beside what splitting costs a reader
who needs the history.

## His fortieth message (2026-11-29, evening): A PROCESS PATH NOBODY MOVED WHEN ITS GROUND CHANGED - filing on main under the tiers, the worked case

<!-- item: RN-053 -->
<!-- SOURCE: GM NOTES -->
> Okay, so it sounds like you've designed a process where you must push to main to file a task.  Why?  Why not file tasks in develop?
<!-- END SOURCE -->

<!-- item: RN-054 -->
<!-- SOURCE: GM NOTES -->
> Hopefully this is these are the kind of process and tooling changes the process reviewer will eventually be smart enough to notice.
<!-- END SOURCE -->

The case (the session's reading, 2026-11-29): when the three tiers went live (464, 08:46Z), filing a task still committed in the coordinator's clone and pushed to main, the brief and the scheduling policy still read main's tasks.md, and a pool tree was still refused while the clone was ahead of main - an inherited path nobody moved when main stopped being the shared branch. Its costs that day: lane-14 and lane-21 ended unmerged on a tasks.md the coordinator had pushed mid-batch (each an hour and a re-review); about fifteen follow-ups filed inside hand-ins sat unbriefable on develop while trees idled; the coordinator was asked to remember not to push during a batch, and did it again. The round arbiter, asked that morning (ask:lane-16-route), kept filing on main - on facts the session stated from the old path, so the ruling inherited the assumption. The GM found it by asking why. For the reviewer, two general checks: (1) when a switch changes what a branch or a record is for, list every path that writes or reads it and ask whether each still belongs there; (2) a rule that holds only because the session remembers it is a gap - count the times it was broken, and ask for the guard or the redesign that makes it impossible.

## His forty-first message (2026-11-29, evening): A MEASUREMENT LEAVES A TOOL, NOT A TRANSCRIPT

<!-- item: RN-055 -->
<!-- SOURCE: GM NOTES -->
> Okay.  In general when doing measurement tasks, are we usually running a ton of one-off code snippets, or do we end up capturing whatever measurements we took into reusable scripts?
<!-- END SOURCE -->

<!-- item: RN-056 -->
<!-- SOURCE: GM NOTES -->
> This might be a good thing to pass along to the process reviewer, i.e. measurement / review tasks should default to producing reusable metrics-gathering scripts, even if those scripts are rarely used and the metrics are rarely consulted.
<!-- END SOURCE -->

The case (the session's reading, 2026-11-29, on develop): 249 scripts saved in 65 of 87 measurement folders this month, 46 named by path outside their own folder and those only as citations, none called as a tool by a later measurement; the same analyses (analyze.py, replay.py, phases.py) rewritten under new dates; 461 T31's 78 calls were 37 reads and 28 inline snippets re-deriving a before/after comparison that `make task-time` nearly computes. What was reused was what got promoted to an `l7r-gate measure` subcommand (task-time, sampler-report, tier-counts, feature-report, review-yield, gatecost, task-phases), each run dozens of times after. For the reviewer, the default: a measurement or review task's figures come from a script it leaves runnable - a `measure` subcommand where the question recurs, a saved script where it may - even when it is seldom rerun; the check is whether a task's numbers could be regenerated by one command, and whether a new script repeats an earlier one's analysis.

## His forty-second message (2026-11-30, early morning): A DEFECT THAT BLOCKS THE COORDINATOR WAITS IN THE QUEUE - the worked case, 464 T58

<!-- item: RN-057 -->
<!-- SOURCE: GM NOTES -->
> When you say it should be fixed soon, you should be able to escalate those fixes to bypass the normal processes when necessary, right?
<!-- END SOURCE -->

<!-- item: RN-058 -->
<!-- SOURCE: GM NOTES -->
> Also, while the process reviewer should think about this question in general, this is really more of a thing about the orchestrator: why did you need me to remind you about the ecalation/bypass as an option for things you know are crucial and causing issues and need to land on an emergency basis?  Does that reflect a needed hook or subagent check or something which is currently missing?
<!-- END SOURCE -->

The case (the session's reading, 2026-11-30): 464 T58 - `make lane-stop` stopping the correctness tier's runner instead of the lane's, seen three times, and the one command 464 T89's new guard names - was filed an ordinary bugfix and the session wrote "it should be fixed soon", leaving it to the queue, though it broke the session's own means of operating the lane. The GM's standing bypass ("if there are e.g. test failures, future runs will catch them and this is blocking EVERYTHING") had been read as a landing rule, not a picking rule. Missing: a class for a defect that blocks the lane or the tools (ranked first, landed at once), and a check on the session deferring one. For the reviewer, the general check: when the coordinator names a known defect in its own machinery as pending, ask whether the scheduler and the landing path treat it as blocking, or whether it waits behind ordinary work because nothing tells them otherwise.

## His forty-third message (2026-11-30, morning): AN ESTIMATE STATED AS A FIGURE, AND A DECISION BUILT ON IT - the worked case, builder lint

<!-- item: RN-059 -->
<!-- SOURCE: GM NOTES -->
> I can't imagine this is correct: "All of that saved three ejections, worth perhaps 45 to 90 minutes of repair work." Surely 3 ejections due to linting don't actually take 45-90 minutes to repair?!  Fixing 3 lint failures would take that long... why exactly?!?!
<!-- END SOURCE -->

<!-- item: RN-060 -->
<!-- SOURCE: GM NOTES -->
> Okay, this is an extremely instructive example of somehing to capture and pass along to the process reviewer notes, since it's EXACTLY the failure case we need to avoid in the future.
<!-- END SOURCE -->

The case (the session's reading, 2026-11-30): asked why five of six sampled tasks linted, the session measured the lint side (builder trees 302 runs, 164 min since 02:00Z; the tiers 634 runs, 163 min) and then GUESSED the other side - "three ejections, worth perhaps 45 to 90 minutes of repair work", a "repair round" of 15-30 min each - and stated the guess beside the measured figures in the same voice, then wrote it into 464 T145's task line as the case for a process change. Every figure it needed was on disk: the three repair builders' spans (2.3, 2.1 and 9.8 min, in the pool log and the agents' own usage lines), the tier runs that found each red (2.9, 2.4, 5.7 min, in lane.jsonl) and the ejection-to-re-hand wall times (9-14 min). Measured, the three cost ~25 machine minutes, so the trade was ~7:1 against builder lint, not the 2:1 the guess implied; the decision happened to point the same way, but on a number nobody had looked at. (Writing this entry, the session first added an unchecked claim of other such framings the same morning, and cut it: the failure mode recurs even while describing it.) The general rule, for the reviewer: a number in a reply or a task line is MEASURED (with its source) or LABELED a guess in the same breath, and a comparison that a decision rests on measures BOTH sides before it is stated - the side that was cheap to measure is no excuse to guess the other. What would make it impossible rather than remembered: a Stop rule over the final message that flags a quantity ("N minutes", "N%", "worth", "costs") in a sentence with no source (a command, a log, a task id) and no guess label, and a task-add check that a [perf] or process task's line carries its BENEFIT's source; both to be built by the process review, not here.

A second case, the same morning (the session's reading): lane-42's stop printed an audit-register row (`<the measurement that would show it costs more than it saves> | threshold: ...`) beside nine guard-message rows; the session called the first "only an echo of the audit template" without reading what it refused, dispatched the message check, and told the GM the messages were the cause. 464 T142's builder found the real red: 464 T69 had added `TRIES` (lane/src/end/carry.rs) with no `docs/process/audits` entry - so the session asserted a cause it had not checked, the same shape as the lint estimate. A row the session cannot read is a question to answer from the code, never a thing to name and move past.
