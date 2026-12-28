## The tool events' slow guards asked why (2026-12-25, S1476)

- **Weighed**: for the check state's write under its lock, the disk space allocated before the rename, an exchange of the two files, or the
  state cut into a file a page.
- **Rejected**: the space allocated first: as quick as the exchange, and one more step.
- **Rejected**: the state cut up here: it is the larger work, and the wait was the disk's. Filed as S1736.
- **Rejected**: the exchange for `arbiter-owed.json`: a question asked of the arbiter stands there alone, and the file is small.
- **Taken**: what each was slow on and what was cut, under `other_hook_asked_why`, and `ROLL_BYTES` at 12 MiB, in `guard_seconds_kept`.
  `check-bundle-hooks` and `checks-hooks` write a check state of 10.6 MB under one lock for every tree, and a rename over a file makes ext4
  write it to the disk first, so the others waited for that. It is now exchanged (`l7r_os::file_swap`). `batching-hooks` truncated its line of
  60 bytes at each lookup, which ext4 writes at the close, and now writes it in place. `blocked-fetch-hooks` parsed all 49,573 lines of the
  attempts log for one URL, and now those that name it. `conflict-marker-hooks` put each question to git twice, and now once.
  The price: a machine that stops within about half a minute of a write can leave such a file empty, which reads as none: the checks'
  rounds, a plan review's hold, a page's earlier texts or a session's lookups are then counted anew.
- **Measurements**: the replay of the hooks in a scratch clone, old and new by turns.
  - `measurements/results/2026-12-25T22-40-00Z/` - six launches at once ended in a median of 2.64 s against 7.94 and 10.17, one launch in
    0.57 against 1.44 and 1.81, a fetch in 0.79 against 3.19. A commit took 0.90 against 0.96, within the old way's own spread, so no gain is
    shown there. The lookup's window was timed only as a bare write: at the most 7 ms against 2.5 s.
- **Reopens**: the check state found empty after the machine stopped, or one of the five guards past a second in more than 5 of the last 50
  landed tasks (10%, a GUESS).

## The other hook states no longer wait for the disk (2026-12-25, S1737)

- **Weighed**: for a small state replaced at an event, the rename or truncate as it was, the exchange, or a write in place.
- **Rejected**: in place for a state read as a whole: a reader that takes no lock could see a part of it. It is taken for the one-line
  prompt turn of `agent-stall-hooks`.
- **Rejected**: the exchange for a record kept for good: the owed list and the rulings (`l7r-owed.jsonl`, `l7r-promises.jsonl`), the
  pool's holds and the lane's log.
- **Taken**: the exchange (`l7r_os::file_swap`) for the states made again, under `other_hook_asked_why`: the stall scan's types, the
  escalation state and the prompt's readings, the agents' uncommitted edits, the lane's hold and its read mark, the reversal index, the
  pairing state and the review rounds, the marks of what was said and the permits, and the caches kept between runs, of which the
  pool's ranking is 13.6 MB. The notes in `background-runs`, the turn's mark in `gm-shown` and a session's claim on its tree keep the
  truncate, since their readers take every file of the directory. The price is the one of S1476 above: after the machine stops such a file can be found empty. The hold then still reads as a hold, its reason lost. The read mark reads as none, so the
  lane's old lines are said once more.
- **Measurements**: the ways of replacing a file, 1,000 each in a random order, at load 22 to 39.
  - `measurements/results/2026-12-25T23-42-00Z/` - at 200 bytes the exchange took a mean of 0.56 ms and 1.7 ms at the 99th percentile,
    the rename 8.84 and 174.9, the truncate 10.15 and 184.1. No hook was timed whole, so the gain of a whole prompt or Stop is not shown.
    An earlier run with all the ways on one file showed no clear gain, and its figures stand in `commands.txt`.
- **Reopens**: one of these states found empty after the machine stopped, with work lost by it.

## A slow hook is told from a stalled machine (2026-12-26, S1803)

- **Weighed**: a hook named by the seconds of its slow runs, as it was, by its share of slow runs, or by whether others were slow beside it.
- **Rejected**: the seconds together (`WORTH_S`, 30): the three wakes they gave each named a hook in a stall of the disk.
- **Rejected**: others slow beside it, as the sign of a stall: `check-bundle-hooks` and `checks-hooks` wait on one lock, and 60% of their slow
  runs had another beside them. It is kept only for where the sampler took no sample.
- **Rejected**: a row for every hook call, to count the quick runs: some 5,000 an hour, where the event logs hold each call already.
- **Taken**: the share, under `slow_hook_said`; `stall_recorded`; and the tool in a slow row, under `guard_seconds_kept`.
- **Measurements**: every guard's run past 3 s in 33.6 hours, joined to the event logs and to the sampler's pressure.
  - `measurements/results/2026-12-26T01-41-00Z/` - 624 of 2,024 lay in a stall. Outside one, `escalation-hooks` was slow in 11.7% of Stops and
    `check-bundle-hooks` in 4.1% of Agent calls, while the three hooks of the wakes stood at 0.03% to 0.4%.
- **Reopens**: a wake for a hook with nothing to mend, or the GM saying himself that a hook is slow where no wake had said it.

## The Stop reads no log for what is owed (2026-12-26, S1818)

- **Weighed**: the conditions read faster at the Stop, read by the detached reading the prompt already goes by, or not asked at the Stop.
- **Rejected**: read faster: the answer stands in two logs that change every minute, so nothing kept of them would serve the next Stop.
- **Rejected**: not asked: a held condition the session was told of at no Stop would stand until it went idle.
- **Taken**: `stop_reads_kept`. Beside it, under `stop_under_a_second`, the unfiled rule asks git of the paths it can name alone, and looks
  for a running filing before it asks git anything. The rules leave a row each and the row `escalation-hooks/promise`, their sum, is gone.
- **Measurements**: the coordinating session's 691 Stops in the day to 2026-12-26T02:40Z: the seven rules took 1.57 s on the median, a tenth
  past 3.66. The first run in a new process, at a load near 30 to 40: the conditions 1.73 s before, 0.007 with the owed list after; the
  unfiled rule's changed files 1.40 s before, 0.12 after (S1818's plan section says how each was read).
- **Reopens**: `docs/process/audits/stop-rules-quick.md`'s figure, or an owed item whose condition held and that no Stop and no wake named.

## A slow hook is filed by the runner, by its share or its seconds (2026-12-26, S1828)

- **Weighed**: a hook filed from 1 slow run in 100, in 20, or by the seconds it loses in a day. The wake at 03:17Z was for a hook slow in 33
  of 2,884 runs.
- **Rejected**: 1 in 20 alone: in the record of 2026-12-26T01-41-00Z the hook that lost the most, 3,461 s, was slow in 3.0% of its runs.
- **Taken**: `slow_hook_said`: 1 in 20, or 200 seconds in a day, which files each hook that lost 316 s or more in that record's 33.6 hours and
  not the next, at 210.
- **Reopens**: `make watchdog-report` showing much time lost by causes under both, or tasks filed for hooks with nothing to mend.

## A Stop reads a long log only as far as its answer (2026-12-26, S1475)

- **Weighed**: for the hand-ins waiting under a hold, a count kept beside the session as the owed conditions are, or one made only when a
  line needs it. For who launched a live run, a kept index of the event logs, or a reading from their end.
- **Rejected**: the kept count: nearly every Stop under a hold says no line, so there is nothing to keep it for.
- **Rejected**: the index: a run's launch is written as it begins, so a log's last minutes hold it, and an index is one more file to write.
- **Taken**: under `stop_under_a_second`: the count when it is asked; before the whole question of a dispatch owed, a look at the few lines
  that could owe one, under a hold alone; and each event log read back to 10 minutes (`LATE`, a GUESS) before the run began.
- **Measurements**: from 05:00Z to 10:40Z of 2026-12-26, 12 of 185 Stops passed a second, 3 of them for another reason than these two.
  - `measurements/results/2026-12-26T10-57-00Z/` - old and new by turns. The hold: 0.34 to 0.75 s before, 0.04 to 0.21 after (`make how-sure`:
    BETTER). The launch: 0.14 to 1.65 s before, 0.002 to 0.19 after, over runs begun 2 minutes to 10 hours ago (CANNOT TELL, the ages being
    unlike; 156 to 525 MB were read before). The whole Stop is not yet timed in use.
- **Rejected**: for now, a lighter reading of the lane's log at a Stop with no hold, some 0.3 s, and of the turn's tool results by
  `pair-hooks`, some 0.01 s: both stand under the second.
- **Reopens**: `stop-times.sh` over a day with more than 1 in 50 Stops (a GUESS) past the second outside a stall, or a live run let go because
  its launch line stood more than 10 minutes behind its stamp. The watchdog files a slow hook by `slow_hook_said`.

## The budget's test asks the shipped guard (2026-12-26, S1906)

- **Weighed**: the test asking its own test build, the shipped guard run as a program, or a measurement of its own beside the crate, as commit
  3420751df6 had it (`refs/l7r/keep/guard-profile`, never landed).
- **Rejected**: its own build: the second is a claim of the shipped one, and to be fair to the test eight crates stood optimized in every
  builder's compile, though the test was run by hand alone.
- **Rejected**: a measurement of its own: the same small world written a second time, in shell, for no more than the test says.
- **Taken**: `stop_under_a_second`, the shipped guard asked, or the one `GUARD` names. The test stays out of the ordinary runs.
- **Measurements**: five runs at load 42: 0.127 to 0.269 s, 0.11 to 0.15 of them computing. A guard that slept one second first was red at
  1.210 s, and a program that decided nothing was red for leaving no row.
- **Reopens**: the test under the second while live Stops of the same guard pass it for a reason its small world does not hold.

## A Stop's processor time and memory (2026-12-26, S1909)

- **Weighed**: the patterns made cheaper to build, or built for fewer lines. For the hold, an index of the lines or a kept state.
- **Rejected**: patterns rewritten: what they match would change, and the word check alone takes nearly every build away.
- **Taken**: under `stop_under_a_second`: a word check that asks for the verb; the awaiting batches kept by the log's growth; a `Phase` line
  an hour old (`LATE_PHASE`, a GUESS) ends the search for a run's launch.
- **Measurements**: the Stop's processor time fell from 0.36 to 0.20 s and its memory from 26.3 to 19.2 MB, medians by turns.
  - `measurements/results/2026-12-26T15-10-00Z/` - the whole Stop by turns, and its parts alone, old, S1475's and new.
- **Reopens**: the Stop's processor time past 0.4 s on the same world (a GUESS), or a promise that no word check let through.

## The reading beside a prompt goes by what the logs' growth left kept (2026-12-26, S1968)

- **Weighed**: for the reading that `prompt_reads_after` starts, each of its three whole reads kept, or the reading started less often.
- **Rejected**: less often: a prompt takes the readings of the last turn's end, so one not started is a line said late.
- **Taken**: under `prompt_reads_after`, with no rule changed: the pool's hand-ins and the lane's `landed`, `eject` and `stuck` lines kept by
  their logs' growth, and a standalone task's tick read from its file's folder, where all 1,398 files of the home were read.
  S1818 held that nothing kept of two logs that change every minute would serve the next reading; what is kept is now carried on by the
  lines they grew by, as S1909's is.
- **Measurements**: a reading's processor time fell from 0.95 to 0.43 s and its memory from 41.9 to 26.2 MB, medians of 8 by turns, the new
  one timed unoptimized, so the gain is a floor. `make how-sure` on the two lists: CANNOT TELL, the machine's load having moved both sides
  threefold; in each of the 8 pairs the new one took 41 to 53% of the old one's.
  - `measurements/results/2026-12-26T17-10-00Z/` - old and new by turns, what is left by parts, and how the answers were compared.
- **Rejected**: for now, one git run for the `landed:` items' commits in place of one each: 31 git runs take 0.12 s together.
- **Reopens**: a reading past 0.6 s of processor time on the same world with the shipped guard (a GUESS).

## A feature's archive is read at a revision in two asks (2026-12-26, S1000)

- **Weighed**: a further attempt after 477 T284 and 477 T716, not enough because the first mended the guard's reading of the transcript at
  a commit, the second only kept the hold off the slow walk while the step-back switch is off, and a revision's reading stayed a git process
  a file. Either the walk made shorter, or each of its readings made cheaper.
- **Rejected**: a shorter walk: a reopening further back would be missed.
- **Taken**: under `other_hook_asked_why`, with no rule changed: `spec_dir::record_at` reads the index, the parts and the files beside them by
  `git cat-file --batch`, for the approval guard's reopening check, the glyph hour's walk and three readers of the gate.
- **Measurements**: on six commits that hold feature 477, on a loaded machine, by a temporary test: 415 or 416 `git show` and 2.7 to 9.5 s a
  commit before, 0.6 to 2.4 s for the whole of `at_rev` after. The text was the same but for a last newline the old helper cut.
- **Reopens**: `feature-approval-hooks` past a second in more than 5 rows a day of `stop-timing.tsv` (a GUESS).

## The project says for itself that it has its own wakeup guard (2026-12-26, S1608)

- **Weighed**: a further attempt after 477 T288 and 477 T627, not enough because both cut what our own guard reads of a transcript, and the
  shared `~/.claude/hooks/wakeup-guard.py` reads it whole beside ours. 477 T627 also had that hook stand aside here, by the path of our
  guard's file, and the file moved three days later. Either each new path told to the shared hook, or a sign that does not move.
- **Rejected**: the path alone: it broke twice, the second time unseen for six days.
- **Taken**: under `stop_under_a_second`, with no rule changed: the empty file `.claude/own-wakeup-guard`, which the shared hook reads, and a
  test that it stands exactly while `wakeup-hooks` is one of our guards.
- **Measurements**: past a second in 562 of the shared hook's 1,547 runs of 2026-12-25 and 10 of 962 on 2026-12-26, after it learned the
  marker and the new path. By hand on a 379 MB transcript: 2.30 and 1.64 s without the marker, 0.05 s with it alone.
  - `measurements/results/2026-12-27T01-45-00Z/` - the runs by day, and the runs by hand.
- **Reopens**: the shared hook past a second in more than 5% of a day's runs here (a GUESS).

## What a guard does at an ordinary call (2026-12-28, S2299)

- **Weighed**: a further attempt after S1476, S1737, 451 T392, 451 T387 and 502 T44, not enough because the first two went by the rows of
  guards past a second, where a cost that every call pays leaves none, and the others each mended one guard's reading of one file. Either the transcript's facts kept, as the task asked, or what the calls' processor time was found
  to be: patterns built anew in each process, and the log of task starts read whole.
- **Rejected**: the transcript's facts kept: a call costs the same over an empty transcript and one of 2.4 MB.
- **Rejected**: each pattern made cheaper by the engine's own settings: 114 to 108 million instructions, where not building them saves nearly all.
- **Rejected**: the log of starts parsed only where a line names an undone task: slower than it was, as nearly every line does.
- **Taken**: under `other_hook_asked_why`, with no rule changed: some 20 patterns built only for a text that holds what a match needs
  (`l7r_text::regex::Lazy`); the one that names a started script written without its `\b`; and each tree's own starts kept with the
  offset read to (`l7r-kept-starts` in its git directory). The test `call_cost` holds four ordinary calls to no pattern built.
- **Measurements**: before a call 246 to 252 million instructions fell to 37 to 52, by what else ran, after it 62 to 22; its processor time about 203 to 66 ms and 62 to 36.
  The new guard was unoptimized, so the gain is a floor. 1,000 real commands through both guards: no answer and no logged line differed.
  - `measurements/results/2026-12-28T07-10-00Z/` - the counts, the times by turns, and how the replay was made.
- **Reopens**: `measurements/call-instructions.sh` past 60 million before a Bash call with the shipped guard (a GUESS).

## The share of kept starts goes by the one tree the calls read by (2026-12-28, S2376)

- **Weighed**: a plain bug in S2299's `kept-share.sh`, which took the newest `l7r-kept-starts` of all trees. Either each call counted by the
  tree its session runs in, as the task asked, or by the tree whose file the hook reads.
- **Rejected**: the session's own tree: a hook call never reads that tree's file. The file of `b15` was first written 2 min 41 s and 41
  logged calls after its session's first call, by a step of `make rust-test`.
- **Taken**: under `other_hook_asked_why`, with no rule changed: the file of the tree that the pool's registry names the coordinator's, by which
  `tree_of` (`event_log_hooks.rs`) files every session's calls. It was last written 2 s after the guard that keeps it was installed.
- **Measurements**: over 09:24Z to 11:24Z, which holds the first write of `b15`, 1.00 (6,650 of 6,650 calls). At 11:39Z the old way gave
  0.71 and the new 1.00. In a scratch repository of five calls: 0 for a file missing, short or written at each call, 0.80 for one written after the first.
- **Reopens**: `KEPT` under 0.9 in a window that holds no write of the coordinator's file.
