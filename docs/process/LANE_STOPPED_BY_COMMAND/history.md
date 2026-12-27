## 2026-12-26: a held lock with no live holder named is said to be held (S1665)

- **Weighed**: `outcome_said_last`: the closing line already said that the lock was held, but the line promotion's runner's own stop prints
  above it said there was no runner. Either that line takes the wording of validation's stop, or a stop that ends nothing also exits 1.
- **Taken**: one wording for both runners' stops, exit 0 as before.
- **Rejected**: exit 1: a stop has always exited 0 where it found nothing to end, and the line names the command to run again.
- **Reopens**: a session or a tool took the exit 0 of such a stop for a runner ended.

## 2026-12-24: the guard reads a kill's options as the program does (523 T92)

- **Weighed**: how the code is brought to `kill_refused` and `gate_pattern`, whose text
  stands: the guard's own small word reader mended for each form found (523 T67, T80, T92, T97), or that reader dropped for the one
  `CONTAINER_KILL_REFUSED` uses, which reads the options one by one.
- **Taken**: the one reader for both. A kill of a runner's group, a pattern wherever it stands, `killall -r` and `-g`, `pkill -i`, `-t` and
  `-F`, and a `pkill` held to the gate's own parent, group or session are refused; a `pkill` held elsewhere and a signal 0 pass.
- **Rejected**: each form mended in the old reader: four tasks had found its faults one form at a time, all with one cause.
- **Reopens**: a kill form that ended a runner or a gate's process and that the shared reader misread.

## 2026-12-24: the card states what was decided, and the guard's differences are faults (522 T72)

- **Weighed**: the guard refuses a `pkill -P $$`, which cannot reach a runner. Either `kill_refused` is written as the guard behaves,
  or as it was decided, a kill reaching a live runner. The guard also passes every held `pkill` for the gate, by design since 501 T77's
  landing commit (22d9ac645a), where the decision's text passed a kill by pid alone. Either `gate_pattern` takes that pass in, or it
  stays as it was decided.
- **Taken**: both as they were decided. The guard's differences are faults: the refusal is filed as 523 T67, the pass as 523 T80.
- **Rejected**: either rule rewritten to the guard's behavior: no ruling allows it. Also keeping the
  builder-tree half of the old guard table's row here: 490 T81 gave it to `BUILDER_TREES_FROM_POOL`.
- **Reopens**: once 523 T67 has landed, more than 1 in 50 landed tasks (a GUESS) met a refusal of a kill that could not have reached a
  runner or its gate, over the span of the last 50 landed; an upper bound, each refusal taken as a task of its own.
- **Measurements**:
  - `results/2026-12-24T11-50-00Z/` - the guard log's refusals under this decision: 2, both `pkill -P $$`; no escape used.

## 2026-12-22: a pattern reaching the runner's gate is refused too (501 T77)

- **Weighed**: `kill_refused` guarded the runner and not the gate under it. At 05:23:29Z that day a research session's
  `pkill -f 'wages\?|paid|pay|fee|earn'`, meant for its own job, matched the text of lane-648's `make hooks-test` recipe and ended its
  shell, so five red suites were in no list its fix-up read. Either the gate stays unguarded, or a pattern reaching it is refused, or a
  pid as well.
- **Taken**: `gate_pattern`, for a pattern alone; `why.md` says why a pid passes.
- **Rejected**: leaving the gate unguarded; refusing a kill by pid as well.
- **Reopens**: a gate ended by a kill the rule passes.

## 2026-12-21: a runner is known by any of the gate's programs (501 T45)

- **Weighed**: the runner known by the program name `l7r-gate` alone, or by the names of the gate's area programs as well.
- **Taken**: all of them, in `kill_refused`.
- **Rejected**: `l7r-gate` alone: that comparison took a runner started by `l7r-gate-lane` for none (501 T45's landing commit,
  a8498eadd4, and the comment on `is_gate` in `rust/guard/shared/base/src/names.rs`).
- **Reopens**: a runner started by a program of another name.

## 2026-12-20: the command ends the one runner named (497 T86)

- **Weighed**: one command stopped both runners, so ending validation's batch threw away promotion's check-3369 after 23 minutes. The GM
  asked that day why it did (his question stands in 497 T86's line). Either both still end, or the caller names one.
- **Taken**: `stopped_by_command` acts on the runner `TIER=` names, and `tier_named` asks for it under `NOW=1`.
- **Rejected**: asking for the runner without `NOW=1` too: each runner then ends after what it has in flight, and nothing is lost.
- **Reopens**: the two runners made one process.

## 2026-11-30: a hand kill of a runner is refused, and a TERM ends its group (464 T89)

- **Weighed**: the session's `kill 1387051` of the lane's runner at 01:27Z left its `make land` gate running in the lane's tree. Either
  a guard refuses such a kill, naming `make lane-stop NOW=1`, or the runner ends its own group on a TERM.
- **Taken**: both, `kill_refused` and `term_ends_group`, for both runners. The refusal is a rule of the builder-pool guard, since the
  lane's tree is a pool tree (464 T89's landing commit, a908c0bbf2). No ruling of the GM's is behind it: its label is `CONVENTION`.
  Answers RN-163 with `kill_refused`.
- **Rejected**: a guard of its own, which would need a registration of its own (the same commit).
- **Reopens**: a runner whose gate can no longer outlive it.

## The command's last line placed here (2026-12-24, 523 T71)

- **Weighed**: which decision owns what the last line of `make lane-stop` says, by the placement checklist: this one,
  `FINISHED_RUN_REPORTED`, `LANE_HOLD_RELEASED`, or an ident of its own. The line dates from 464 T58; no behavior changed.
- **Taken**: this one, as `outcome_said_last`. The two are weighed together: what the line says follows from which runners the command
  acts on, and naming one by `TIER=` (497 T86) gave the line its "left running".
- **Rejected**: `FINISHED_RUN_REPORTED` (a background run's end told to its session) and `LANE_HOLD_RELEASED` (a hold left standing):
  neither says what a stop reports, and changing the line weighs neither again.
- **Rejected**: an ident of its own: a change to what the command stops would weigh both.
- **Rejected**: (464 T58's landing commit, 20a14a27c1) each runner's outcome on its own lines alone, as it stood: twice a session read
  the stop through `tail -1`, saw promotion's line, and missed that validation's runner had already ended on its own error.
- **Reopens**: a session takes a runner for stopped or running against what the last line said of it.

## Where the code and the text disagreed at the close-out (522 T72, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found.
  The shortfalls `why.md` states under `kill_refused`: a group's `-<pgid>` not past `--`, and the last-word reading, by which
  `pkill -f 'lane --work' -u root` passes (523 T92). And the shortfalls `why.md` states under `gate_pattern` (523 T92); the held
  `pkill` is the 2026-12-24 entry's.
- **Taken**: the text stands, decided before the conversion ("a `kill`, `pkill` or `killall` reaching a live `l7r-gate lane --work` process is refused"; "A `pkill` or `killall` pattern reaching a process of its gate is refused too"), and the code is to follow, filed as 523 T92.
- **Rejected**: the text brought to the code: a hand kill of the runner's group, or by a pattern that is not the command's last word,
  would end the runner with no stop line; a `killall -s` or a `pkill` held to the gate would end a recipe of the running gate, which
  goes red with its failures unread.
- **Reopens**: a wedged runner that make lane-stop NOW=1 could not end had to be ended by `kill -9 -<pgid>`, and refusing that form kept the lane down (523 T92); a hung recipe of a runner's gate could be cleared only by a `killall -s` or a `pkill -P` on its own parent, and refusing it cost the batch (523 T92).

## Where the code and the text disagreed at the close-out (522 T72, drift run 3)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `refusal` in `runner.rs` (523 T97): a fault that neither why.md nor the last verdict names, beside those filed as 523 T92: `reaches` ignores the options that change how a pattern matches. `refusal` in `runner.rs` (523 T97): a fault that neither why.md nor the last verdict names, beside those filed as 523 T92: `matched` through `reaches` ignores `killall -r` and `-i` and `pkill -i`.
- **Taken**: the text stands, decided before the conversion ("a `kill`, `pkill` or `killall` reaching a live `l7r-gate lane --work` process is refused"; "A `pkill` or `killall` pattern reaching a process of its gate is refused too"), and the code is to follow, filed as 523 T97.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, a `killall -r` or a `pkill -i` ends the runner by hand with no stop line; a wrong write passes, the kill ends a recipe of the running gate, which goes red with its failures unread.
- **Reopens**: a `killall -r` or `pkill -i` that matched a runner's name was refused, and the runner it would have ended proved to be one `make lane-stop` could not find (523 T97); a `killall -r` or `pkill -i` pattern ended a process under a runner's gate and the gate still finished with every suite's result read (523 T97).
