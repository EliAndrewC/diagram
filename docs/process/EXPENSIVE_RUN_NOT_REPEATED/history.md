## 2026-08-28: a repeated full measurement is refused (146)

- **Weighed**: the standing instruction to run the full test bed once, at the end, against a guard, after feature 146 ran the full
  suite 20 times at 2.5 to 4 minutes (commit 52298d0980, which records the GM's request; no feature file holds his words).
- **Taken**: the guard, holding the full measurement alone and refusing once; `why.md`'s `streak_refused_once`, `streak_reset`,
  `full_gate_calls` and `reasoned_escape`. It then refused the third run in a row.
- **Rejected**: the batching guard doing it: that guard never holds a long command, by its own design.
- **Reopens**: the measured share under 2026-12-22 below.

## 2026-08-29: the refusal names the command that lists the lines no test reaches

- **Weighed**: naming the cheap loop alone, against naming too the command that answers the question a session is asking (the GM,
  recorded in commit 9179e373fb and in no feature).
- **Taken**: both are named; `why.md`'s `streak_refused_once`.
- **Rejected**: `make quick` alone: it cannot say which lines a test reaches.
- **Reopens**: the command named leaves the Makefile, as `make cov-file` did (2026-11-19 below).

## 2026-08-30: the second run, not the third, and a reminder on the first (162 T07, 162 T08)

- **Weighed**: a budget of 3, 2 or 1 replayed over 715 MB of transcripts: 17, 30 and 56 runs refused. Of 9 real refusals, 5 were
  followed at once by the run anyway.
- **Taken**: a budget of 1 and a reminder on the first run, both the GM's (162's `request.md`): `streak_refused_once`,
  `first_run_reminded`.
- **Rejected**: staying at 2: the GM asked for the tighter one with its cost stated (162's `research.md`, R1).
- **Reopens**: the measured share under 2026-12-22 below.

## 2026-08-30: a mention is neither a run nor an escape (164 T06, 169 T05, 170 T03)

- **Weighed**: matching the command's raw text against matching it with quotes and heredocs taken out.
- **Taken**: the second, for the run (`full_gate_calls`) and for `MEASURE_OK` (`reasoned_escape`), whose reason is asked for as every
  command guard's is.
- **Rejected**: the raw text: writing a spec that named the gate spent a session's one run, and `grep -rn MEASURE_OK scripts/`
  was recorded as an escape and emptied the count.
- **Reopens**: a command that only names the gate or the escape is counted or let through.

## 2026-10-08: no gate within 3 hours of a green one (328)

- **Weighed**: the streak alone, against a rule that edits and commits do not lift: a gate after each small wave passed the streak
  every time, and the streak never counted the plain gate (commit 42daca1948).
- **Taken**: `green_gate_cadence`, on the GM's ruling to batch the long tests (328's `spec.md`, the decision table's row on the full
  gate), with `red_rerun_free`.
- **Rejected**: a gate a wave: its gates found mostly mechanical misses (the same row).
- **Reopens**: a measured cost for a batch's gate that would set the hours, a GUESS now.

## 2026-10-19: a red preflight counts as a red gate (385 T103)

- **Weighed**: a mark in the git directory, against a run record written for a gate that stops at preflight: such a gate wrote none,
  so the guard refused its fix's re-run by the green gate before it.
- **Taken**: the mark; `red_rerun_free` (385's D120).
- **Rejected**: the run record: neither the task's line nor D120 records why.
- **Reopens**: a gate that stops at preflight writes a run record of its own.

## 2026-11-08: a commit is read as the shell version read it (449 T008)

- **Weighed**: at the port to Rust, looking for `git commit` in the command alone, or from the command to the end of the input.
- **Taken**: the wider reading; `why.md`'s `streak_reset`.
- **Rejected**: the command alone: it makes the guard stricter, and the port kept every verdict (449's FR-002) save where a guard
  refused correct work (constitution XIV's exception). The review of T008's plan on 2026-11-08 ruled so: decision (b) of T008's
  Approach in `specs/449-rust-codebase/archive/plan-done/001-T001-T033.md`, and commit 8c91d048ac.
- **Reopens**: a description naming a commit restarts a streak that should have been refused.

## 2026-11-19: only commands that exist are held or named (449 T213, 449 T218, 449 T225)

- **Weighed**: keeping the rules on `make test-full` and `make perf` and the advice to run `make cov-file`, against dropping them once
  those targets had gone.
- **Taken**: dropped; `full_gate_calls` is `make done` alone, and `streak_refused_once` names `make static` for uncovered lines.
- **Rejected**: keeping them: a message that names a command that does not run is a defect.
- **Reopens**: another long measurement gets a target of its own.

## 2026-11-28: every tree's gates are read from one store (462 T595)

- **Weighed**: run records committed in each tree, against one store under the common git directory. The task weighs where records
  are kept; what that does to this guard is in none of its words.
- **Taken**: the one store, for the records' sake. It widened what the guard reads from this tree's last gate to any tree's, a fault
  against `green_gate_cadence`. 463 T020 kept the widened reading and reads the `red_rerun_free` mark from the tree's own git directory.
- **Rejected**: committed records, about 10,000 of the 31,652 tracked files.
- **Reopens**: a record that no longer names its tree, by which 500 T68 is to tell this tree's gate.

## 2026-12-01: the gate is what the command runs (467 T03)

- **Weighed**: the words `make done` against the shared reader of what a command runs, over 79,075 distinct commands (commit
  4e28bce07c): the words were wrong on 6.
- **Taken**: the reader, and every form of dry run, for the plain gate; `full_gate_calls`. The streak's own words `done FULL=1` stayed.
- **Rejected**: the words: they held a comment and `make done-precheck`, and missed `make --no-print-directory done`.
- **Reopens**: a real command the streak's words misjudge.

## 2026-12-07: the label of the record (481 T06, 481 T16)

- **Weighed**: the guard table quoted the GM, and no record of his words was found then.
- **Taken**: `CONVENTION`; RULED since 500 T58, his words being in 162's `request.md` and 328's `spec.md`.
- **Rejected**: RULED at the time, for want of that record.
- **Reopens**: a ruling that changes the budget or the batching.

## 2026-12-22: how often it fires now (500 T58)

- **Weighed**: whether the rules still meet anyone: the lane runs the gates now, and `full_gate_calls` does not reach them.
- **Taken**: the rules stand as they are, measured. The faults found in reading them are filed as 500 T68: `streak_reset` knows no
  Rust edit, a dry run counts in the streak, and `green_gate_cadence` reads every tree's gate and a reused verdict.
- **Rejected**: retiring the guard on this count: a session may still run a gate by hand, and a count of none cannot tell a habit
  gone from one prevented.
- **Reopens**: refusals and escapes, each taken as a task of its own, past 2% of the last 500 landed tasks (a GUESS, and a bound from
  above, since a row names no task).
- **Measurements**:
  - `2026-12-22T05-55-11Z`: 4 refusals, all by `green_gate_cadence`, and 13 escapes between 2026-11-21 and 2026-12-22, the last on
    2026-11-28; none over the tasks landed after it.

## Where the code and the text disagreed at the close-out (500 T58, drift run 1; 500 T84)

- **Weighed**: the code brought to the decision, against the decision to the code, for each place they differ. 500 T58 had written the
  guard's reading into two rules, `streak_reset` as an edit of a `.py` file and `green_gate_cadence` as any tree's gate, so
  process-drift faulted the guard's messages and the guard table's row, whose words were the decision's.
- **Taken**: the decision stands and the code is to follow. 500 T84 put both rules back, and a dry run in `full_gate_calls`; 500 T68
  mends the guard to them. Still filed:
  500 T81, a gate stopped by the bypass audit or the run-plausible check leaves no red mark; and 500 T83, a red preflight looked for
  in the session's tree and not the gated one, and a dry run that exempts a real gate beside it.
- **Rejected**: the decision brought to the code: no ruling changed it. A session that edited the Rust engine would be told it had
  changed nothing, and one held by another tree's green gate could take ungated work as gated.
- **Reopens**: a ruling that an edit of the Rust engine leaves the streak standing, or that another tree's green gate counts for
  this one; a gate stopped by the bypass audit or the run-plausible check given again with nothing mended (500 T81).

## Held at the moment, or also counted afterwards (2026-08-24, 503 T43)

- **Weighed**: the refusal alone, against a record of each run that can be read later.
- **Taken**: `every_run_recorded`. The GM asked for it: `specs/503-top-level-tidy/rulings-2026-08-24.md`.
- **Reopens**: a full run found that left no record.

## 2026-12-23: the guard mended to the decision's text (500 T68, with 500 T83)

- **Weighed**: how the guard tells this tree's gate in a store every tree writes: the tree named in each record, against the pointer to
  its last run that each tree keeps in its own git directory.
- **Taken**: the tree named in each record. No rule's words change; the code follows `full_gate_calls`, `streak_reset`,
  `green_gate_cadence` and `red_rerun_free` as they stand: each `make done` of a command is read by its own words and in the tree it
  gates, a Rust edit restarts the streak, and a reused verdict is no gate.
- **Rejected**: the pointer: it names the last run of any target, so a `make quick` after a green gate hides the gate.
- **Reopens**: a gate held for another tree's, or a Rust edit after which a session is told that nothing changed.

## 2026-12-25: the command named for uncovered lines (528 T93)

- **Weighed**: `make static`, named here since 449 T213 as one of the cheap checks, against `make crate-checks`, since
  `STATIC_RUNS_PER_TASK` refuses a task's third `make static` and calls it too slow to iterate with.
- **Taken**: `make crate-checks` in `streak_refused_once`, and `full_gate_calls` points to that decision; the messages are to follow
  (527 T90).
- **Rejected**: `make static` kept: a session doing as this refusal says would be refused by the other.
- **Reopens**: a session that ran `make crate-checks` after this refusal and still could not say which lines no test reaches, once.

## A check asked again prints its last output (2026-12-18, 489 T86)

- **Weighed**: a builder's second run of a slow check on unmoved code let run, or answered from the first one's output. The GM asked for
  the second (489 `request.md`, 2026-12-18, "coverage in builders, the no-edit reruns"), with a guess that the reruns were a second
  `grep`. Read one by one, 2 of 28 were; 13 were the full checks after a filtered run, 6 followed a killed run, 4 an edit, and 3 named
  another crate or filter (`docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2026-12-18/489-t86-no-edit-reruns/results.md`).
- **Rejected**: every slow check: `closing-checks`, `static` and `hooks-test` are the landing tier's to run.
- **Taken**: `last_output_answers`, for `builder-checks`, `crate-checks` and `rust-test`, few as those 2 were: over the week the same
  record counts 50 more reruns after a finished run, 19 read only through a pipe and 31 with the output in a log. The killed runs, the
  larger cause, went to `CHECK_OUTLIVES_ITS_CALL`. Answers RN-210 with `last_output_answers`.
- **Reopens**: one wrong answer, or the escapes, each taken as a task of its own, past 20% of the last 500 landed tasks (a GUESS, and a
  bound from above, since a row names no task).

## Three more commands answered so (2026-12-21 and 2026-12-22, 497 T64, 500 T89)

- **Weighed**: `decide` and `plan-delta`, each killed by its call's time limit while the tree's tool was built, followed past the call
  as the checks are, or builders told how to wait on them; `process-refs`, cut off for the same cause, brought under the limit or
  followed too.
- **Taken**: all three followed, and so answered from their kept output as well (`last_output_answers`). An edit of the plan is a new ask.
- **Rejected**: telling builders how to wait: 497 T64 offers it and records no reason against it.
- **Rejected**: `process-refs` made shorter: its own work is about 2 s, and the rest is the building of the tool.
- **Reopens**: one of the three answered from an output its plan or its files had moved past.

## A refused batch is not run again (2026-12-20, 499 T36)

- **Weighed**: an open batch run again at each start of the runner, or held while nothing has moved.
- **Rejected**: run again: one batch ran 15 attempts over two hours, 11 of them after its first refusal and over the same two sets, the
  whole and its first half (499 T36's plan section, from the lane's log; its task line, written earlier, says 14).
- **Taken**: `refused_batch_not_rerun`. The bar of runs and minutes set beside it is no part of this decision: it holds a batch
  whose content does move.
- **Reopens**: a batch held though something it is judged by had moved.

## Two more repeats under this decision (2026-12-25, 528 T57)

- **Weighed**: for the kept output, this decision, `CHECK_OUTLIVES_ITS_CALL` and `CHECKS_RERUN_ONLY_WHAT_CHANGED`; for the refused batch,
  this one, `EJECTED_COMMITS_ONE_REPAIR`, `FOREIGN_RED_EJECTS_NOTHING` and `DEAD_RUNNER_RESTARTS_ITSELF`.
- **Taken**: this one for both, by the same rule: a long run whose answer is known is not made again. No behavior changed.
- **Rejected**: `CHECK_OUTLIVES_ITS_CALL`: it keeps a first run from being lost, and leaves a finished run's output to this one.
- **Rejected**: `CHECKS_RERUN_ONLY_WHAT_CHANGED`: it chooses what a change calls for; here nothing has changed.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it rules the repair of an ejected change, and here none is ejected.
- **Rejected**: `FOREIGN_RED_EJECTS_NOTHING`: it says whose the red is and when the batch forms again, not whether the same set runs twice.
- **Rejected**: `DEAD_RUNNER_RESTARTS_ITSELF`: it holds the supervisor's half, whether to start a runner.
- **Measurements**: the first run of the new part of its self-assessment.
  - `2026-12-25T07-32-43Z`: 2,052 calls answered from a kept output and 103 escaped since 2026-12-19, 4.8%; 6 batches stopped before a repeat
    since 2026-12-20, of 29 formed.
- **Reopens**: a rule of either that changes for a reason the other does not share.

## A coverage run is not refused for lines left uncovered (2026-12-28, S2165)

- **Weighed**: the GM's proposal of 2026-12-05 (RN-087): a coverage run refused at once, before any build, while a file the last run named
  uncovered has not changed, the message naming those files; against the fix-up brief alone, which has said since that day to write every
  test first. He left it to the count: "if we found that this was enough of a problem to be worth it".
- **Taken**: the brief alone, no refusal. Of 135 coverage runs in builders' and sessions' trees since 2026-12-18, 39 followed one that named
  lines; 1 began with nothing changed and 1 with nothing changed that bore on them, 1.4 minutes together and neither in a pool builder.
- **Rejected**: the refusal, in both its forms. Asked of any file left, it would have met at most 13 runs, 22.4 minutes in ten days. Asked
  of the named file itself, it refuses right work: in 12 of the 39 every gap had its tests written, in test files of their own.
- **Reopens**: runs begun with a named file and its tests both unchanged pass 10% of the coverage minutes over 50 runs that follow one naming
  lines (a GUESS; at most 5.4% of all coverage minutes over 39 such runs here).
- **Measurements**: `docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2026-12-28/s2165-coverage-reruns/results.md`, with `pairs.tsv`
  beside it, a line a pair.

## The tree is read once for a key (2026-12-28, S2361)

- **Weighed**: a first attempt at the time `last-run.sh` takes around make, which S2293 gave steps of its own. A check started 228
  programs, 48 of them git: eight listings of the tree by `git status` and six `git diff`, half of the listings before make and half after,
  the crates' manifests read twice, and a `find` for each run's folder kept there. So: one look a moment; the key kept
  from the start to the end; or a watcher that says what moved.
- **Taken**: one look before make and one after, each a `git status` that gives HEAD's commit, the files that differ and the untracked ones,
  their contents named by one `git hash-object`. The worker takes the crates set apart from its call. `last_output_answers` stands as it was, save
  that `git add` alone now moves no key. A run starts some 27 programs in place of 228, 7 of them git. Both steps' lines hold their processor
  seconds, `cpu`, and each step has its row in `rust/gate/crates/checks/builder-steps.json`.
- **Rejected**: the key of the start used at the end: an edit made while the check ran would be answered as checked.
- **Rejected**: a watcher (git's fsmonitor): a process for each tree, held all day, to spare 0.25 processor seconds a look.
- **Reopens**: `run-start` and `run-keep` of `make builder-checks` together past 2.4 processor seconds at a week's median, or an output given
  for code that had moved.
- **Measurements**: 2026-12-28, five runs of a make that does nothing, old and new by turns, load 55 to 65 on 22 cores: 3.2 and 4.2 processor
  seconds a run before, 0.6 and 0.8 after; 13.4 and 8.4 s of clock before, 2.7 and 1.9 after:
  `docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2026-12-28/s2361-around-make/results.md`, its scripts beside it.

## A red's whole output comes with its call (2026-12-29, S2899)

- **Weighed**: how a builder that piped a red check through `tail`, `head` or `grep` gets the rest. Of 184 answers told to builders on
  2026-12-29 before 18:00Z, 32 were a red asked again on unmoved code (17%), the kept output given each time. The GM, that day: "just by
  giving the whole output and then maybe passing a little bit of context to the session explaining what we did".
- **Taken**: `red_output_given_whole`: the stand-in names each red to its guard, which puts the output in the context after the call. It holds
  for every check the stand-in runs and the hand-in, since each loses its reason to a pipe alike.
- **Rejected**: the pipe taken off the command before it runs: the guard would have to rewrite a shell line it cannot always read, and a
  green would come whole too.
- **Rejected**: refusing a piped check: a turn spent to save one.
- **Reopens**: `red-read-again` above 8 for each 100 answers (a GUESS, half of what it was), or a red that a builder was given cut by the harness.
- **Measurements**: the answers were counted by the guard's own notice in the session transcripts written in the 17 hours before, each run
  once, by the time it says it ran; the sizes from the 189 red outputs kept in the pool trees: the middle one
  1,145 bytes, nine in ten under 3,582, the longest 8,934. 83 of them were of the last 24 hours. By the new
  rule 4 of 4 asked again would have come with their first call, and 31 of 66 not asked again too, some 420 tokens each:
  `docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2026-12-29/s2899-red-outputs/results.md`.
