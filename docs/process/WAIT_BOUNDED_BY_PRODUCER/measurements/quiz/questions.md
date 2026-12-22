sources:
- /diagram/.git/l7r-decision-quiz/WAIT_BOUNDED_BY_PRODUCER/writer/bundle.md
- /diagram/.git/l7r-decision-quiz/WAIT_BOUNDED_BY_PRODUCER/writer/refs.json
- specs/481-guard-process-idents/archive/tasks-done/005-T08-T08.md
- specs/481-guard-process-idents/archive/tasks-done/006-T09-T09.md
- specs/485-task-procedures-by-kind/archive/tasks-done/024-T38-T38.md
- specs/485-task-procedures-by-kind/tasks.md
- specs/485-task-procedures-by-kind/tasks/01-t05-to-t49.md
- specs/485-task-procedures-by-kind/tasks/03-t56-to-t43.md
- specs/485-task-procedures-by-kind/queue.txt
- specs/485-task-procedures-by-kind/archive/plan-done/025-T38-T38.md
- specs/477-lane-builder-followups/archive/plan-done/136-T397-T397.md
- specs/477-lane-builder-followups/archive/plan-done/142-T397-T402.md
- specs/483-process-ident-format/archive/plan-done/021-T33-T33.md
- specs/483-process-ident-format/plan-review.json
- specs/451-time-retro-and-efficiency/archive/tasks-done/001-T01-T88.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/003-T161-T240.md
- specs/451-time-retro-and-efficiency/archive/plan-done/008-T59-T68.md
- specs/451-time-retro-and-efficiency/archive/plan-done/026-T193-T207.md
- specs/464-develop-to-main-tier/archive/tasks-done/003-T44-T125.md
- specs/295-hook-misfires-and-silent-stalls/request.md
- rust/guard/shared/base/src/wait.rs
- rust/guard/shared/queue/src/guards/set_down_hooks/idle.rs
- rust/guard/command_rules/src/guards/no_poll_hooks.rs
- rust/guard/command_rules/src/guards/no_poll_hooks/pace.rs
- rust/guard/command_rules/src/guards/no_poll_hooks/tests.rs
- tests/hooks/test-no-poll-hooks.sh
- rust/guard/run_state/src/guards/finished_run_hooks.rs
- rust/guard/run_state/src/guards/finished_run_hooks/runs.rs
- scripts/hooks/finished-run-hooks.sh
- scripts/hooks/lib/writer-alive.sh

## Q1
kind: scenario
question: A builder backgrounds `for c in a b c; do make $c > $c.log; echo "$c rc=$?" >> sum.txt; done` and waits on it with a backgrounded `until grep -q '^c rc' sum.txt; do sleep 15; done`, which the no-poll guard gave a proof-of-life clause. Between steps nothing holds sum.txt open and it goes unwritten for several minutes while step b runs. Does the proof of life end the wait, and why or why not?
answer: No, the wait goes on. The proof of life (writer-alive.sh) finds no descriptor open for writing and the file is older than its 45 s belt, but before it answers "gone" it asks the run's own process, by pid, through the /proc walk (`l7r-guard --finished-run alive`, `runner_of`): a live process outside the waiter's own ancestry, not under a waiter and not a reader, whose command line (or the script it runs) writes the file with `>`, `>>` or `tee` counts as alive. The for-loop's shell writes sum.txt with `>>`, so it answers alive and the wait continues. The file's growth alone is not the test: that misread a quiet file over a live run as dead (T55's builder's wait ended at 55 s, exit 3, while its run ran).
source: rust/guard/run_state/src/guards/finished_run_hooks/runs.rs line 377 (the `writer_alive` citation on `runner_of`, its `{p} writes it` return); scripts/hooks/lib/writer-alive.sh line 92 (`alive` from the verb exits 0); task 451 T61 (specs/451-time-retro-and-efficiency/archive/tasks-done/001-T01-T88.md, plan in archive/plan-done/008-T59-T68.md)

## Q2
kind: scenario
question: A detached run that wrote build.log was OOM-killed. The session has a Monitor following it (`tail -f build.log | grep DONE`) and also a backgrounded `until grep -q DONE build.log; do sleep 15; done` with the guard's proof-of-life clause. Does the Monitor's open `tail -f` keep the wait alive? What does the wait do, and what should the session do next?
answer: No. Only a descriptor open for WRITING counts (the access mode read from fdinfo's flags), and a process that only names the file - a reader such as the Monitor's `tail -f | grep`, or a file-test wait - is no proof of life; `fuser -s` used to count readers and held dead runs' waits to their 90-minute ceiling. With no writer, the file stale past 45 s and no live process writing it, writer-alive.sh prints that the run that was producing it is gone and exits 1, so the added clause (`writer-alive.sh "<file>" || exit 3`) ends the wait with exit 3. The session should read what the log does have, knowing it is truncated, not finished: the thing waited for may never have been printed.
source: scripts/hooks/lib/writer-alive.sh line 95 (`exit 1` after the "the run that was producing it is gone" line; the writing-only fd test at line 61); rust/guard/shared/base/src/wait.rs line 299 (the clause's `|| exit 3`, under the `proof_of_life` citation at line 285); task 451 T61 (round 2, the reader defect, plan-done/008-T59-T68.md)

## Q3
kind: scenario
question: A session waits on an external port with `POLL_OK="the staging port opening" until nc -z host 8080; do sleep 30; done`. The POLL_OK escape has a reason. Does the escape mean the loop runs unbounded? If the port never opens, what happens and what should the session do?
answer: No. POLL_OK permits the wait but the guard still rewrites the loop with a 90-minute ceiling (WAIT_CEILING_S, 90 * 60 s); the escape does not stand the ceiling aside. Past 90 minutes the loop prints `WAIT TIMED OUT after 90 min (no-poll ceiling): what this waited for never came - look at the producer, and wait again if it is still working` and exits 4. So the session should look at whatever was supposed to open the port, and arm the wait again only if it is still working. (The ceiling is counted from a POSIX elapsed clause, not bash's `$SECONDS`, so it fires under `sh -c` too.)
source: rust/guard/command_rules/src/guards/no_poll_hooks.rs lines 251-254 (the POLL_OK branch's `add_ceiling(&cx.cmd, WAIT_CEILING_S)` rewrite, ESCAPED_CEILING); rust/guard/shared/base/src/wait.rs lines 116-119 (`wait_ceiling` citation, WAIT_CEILING_S) and lines 422-424 (the `exit 4` clause); task: 464 T121 (specs/464-develop-to-main-tier/archive/tasks-done/003-T44-T125.md, the POSIX elapsed clause); no task line carries the ceiling's 2026-09-30 origin (specs/295-hook-misfires-and-silent-stalls/request.md item 4 records it landing: "a 90-minute ceiling on every wait")

## Q4
kind: scenario
question: A session renders in the background and waits on it in one call: `nohup resvg --width 10 a.svg > /tmp/r.log 2>&1 & until ! pgrep -f "[r]esvg --width" >/dev/null; do sleep 5; done  # POLL_OK: a detached render`. The pattern is already bracketed and POLL_OK carries a reason. What does the guard do, and what should the session do instead?
answer: It refuses the call. Bracketing does not save it: the pattern `[r]esvg --width` still matches the command's own text, because the command launches (names) what it waits for, so the waiting shell finds itself and the wait never ends (2026-09-30: four hours past a finished roll). POLL_OK does not get it through either: the escaped path still runs the bracket-and-refuse step (the escape permits a wait, it does not fix a self-matching pattern). Instead: wait on the launched process by its PID (`cmd > log 2>&1 & pid=$!; until ! kill -0 $pid; do sleep 10; done`), or on its log with run_in_background, or, for a make run, with `scripts/gates/l7r-gate.sh own-make <target>`; a make or cargo run itself is launched as the Bash call with run_in_background, never detached.
source: rust/guard/command_rules/src/guards/no_poll_hooks.rs line 775 (`self-match-launch` refusal in `refuse_self_match`, cited `no_self_match` at line 771), reached from the POLL_OK branch at line 248 via `bracket_self_match` (line 792); rust/guard/shared/base/src/wait.rs line 393 (`self_matching`); the case pinned in tests/hooks/test-no-poll-hooks.sh line 354 ("a launch-and-wait whose pattern matches the launch is refused (bracketed or not)"); task: no task line carries the 2026-09-30 no-poll fix (specs/295-hook-misfires-and-silent-stalls/request.md item 4 records it landing: "self-matching waits refused"); kept this ident's by 483 T33 (specs/483-process-ident-format/archive/plan-done/021-T33-T33.md)

## Q5
kind: scenario
question: The session ends its turn. No run of its tree is live, but an old `until grep -q 'ALL DONE' out.log; do sleep 15; done` loop from a page session whose runner died is still spinning. Does the Stop hook refuse the turn's end? What does it say, and what is the session told to do?
answer: It does not refuse: with no live run it reports. It finds the loop (a `sleep` loop watching a file) whose file writer-alive.sh calls dead, and tells the session "A WAITER IS SPINNING ON A DEAD PRODUCER - it will never finish on its own", listing the pid and file, with "Nothing is writing that file any more. Read what it DOES have, then stop the loop by its pid." The check returns no refusal (None). Where the waiter is a listed background task, the idle check names it the same way and counts it as no live work: "task <id> (pid <n>) waits on <file>, which nothing writes any more: read what it holds, then TaskStop <id>."
source: rust/guard/run_state/src/guards/finished_run_hooks.rs line 354 (the report in `hold`, cited `dead_waiter_reported` at line 338, then `return None`); rust/guard/run_state/src/guards/finished_run_hooks/runs.rs line 460 (`stale_waiters`); rust/guard/shared/queue/src/guards/set_down_hooks/idle.rs line 299 (the Waiter line, TaskStop); task 451 T193 (specs/451-time-retro-and-efficiency/archive/tasks-done/003-T161-T240.md, plan in archive/plan-done/026-T193-T207.md)

## Q6
kind: scenario
question: A session backgrounds a run and at once starts a proof-of-life-guarded wait on its log, `until grep -q '^wrote ' out/run.log; ...`, before the run has created out/run.log. Does the proof of life end the wait because the file does not exist?
answer: No. A file that does not exist yet is read as ALIVE: the producer is still starting and nothing can be concluded, so writer-alive.sh exits 0 and the wait goes on. Only the last branch - nothing holds it for writing, it is older than the belt, and no live process writes it - is death.
source: scripts/hooks/lib/writer-alive.sh line 53 (`[ -e "$P" ] || exit 0`, cited `writer_alive` at line 2); task 451 T61 (the helper's answers kept, plan-done/008-T59-T68.md); the helper's origin, feature 227

## Q7
kind: history
question: Why does the proof of life ask about the watched FILE (who holds it, who writes it) rather than matching the producer by a process pattern, and why, since 451 T61, does it no longer treat the file's going quiet as the producer's death?
answer: A process pattern was the 2026-07-25 defect: a literal `pgrep -f "make done"` matches the searching shell itself and can never report "gone". The watched file names exactly one thing, the hook already knows it (the operand in the condition), and the kernel's open-file table answers who holds it. But the file's growth is not life: a run that appends only between its steps holds the file open only for each write, so it ages past the 45 s belt while the run goes on; T55's builder's wait ended at 55 s, exit 3, while its run ran, and 8 of the 11 "gone" firings measured 2026-11-21 were false (the file written afterward). So T61 made the last question the run's own process, asked of the kernel by pid (never by pattern), whether it writes the file.
source: 451 T61 task line (specs/451-time-retro-and-efficiency/archive/tasks-done/001-T01-T88.md) and its plan section (archive/plan-done/008-T59-T68.md: constraint "never a process pattern (the 2026-07-25 `pgrep -f "make done"` defect)", item 4's 11 firings); scripts/hooks/lib/writer-alive.sh header

## Q8
kind: history
question: In 451 T61, what case was weighed and deliberately left reading as "gone", and why was it accepted rather than built?
answer: A run that writes the file through no shell redirection - a Python `open()`, `sort -o f` - still reads as gone once quiet, because the walk recognizes only `>`, `>>`, `>|`, `&>` or `tee` into the file on a command line or in a started script. Parsing each language's writes was priced and not built, accepted by the builder on the measurement: 0 of the 8 measured false firings had that shape. The failure direction also makes this tolerable: a wrong answer ends a wait early and the session reads a truncated log, which it can see, whereas the failure it replaced was a wait that never ended.
source: 451 T61 plan section (specs/451-time-retro-and-efficiency/archive/plan-done/008-T59-T68.md, "Accepted, by the builder on the measurement"); scripts/hooks/lib/writer-alive.sh header ("The failure direction is deliberate")

## Q9
kind: history
question: Why does the hook ADD the proof-of-life check to a file-watching wait, rather than the rule telling sessions to write waits that check their producer?
answer: The GM's ruling of 2026-09-12, after a 51-minute stall on a detached `make placement-stages` that was killed (the container's OOM killer) before it printed what the loop waited for: when a wait watches for output without checking that its producer is alive, the hook should add the second proof-of-life check when possible, and "simply telling you to set a watch properly next time is bad engineering practice because that's just another version of making you remember to do something." So the no-poll guard adds the writer-alive.sh call to every file-watching wait that lacks one.
source: scripts/hooks/lib/writer-alive.sh header (the GM 2026-09-12, feature 227); 451 T61 plan section constraint 2 (the feature 227 ruling, specs/227-homestead-envelope-first/spec.md)

## Q10
kind: history
question: When NO_POLLING was converted (483 T33), why did the proof of life, the ceiling and the self-match refusal stay WAIT_BOUNDED_BY_PRODUCER's instead of moving to NO_POLLING, and what duplication was left standing in WAIT_BOUNDED_BY_PRODUCER that its own conversion must undo?
answer: They stayed here because this ident's summary is exactly that (proof of life, ceiling, self-match refusal) and both idents carried the same guard row; NO_POLLING got a pointer rule, `producer_elsewhere`, and a history entry weighing it. Nothing was dropped, the GM (2026-12-10) asked that a decision's files not duplicate what is held elsewhere, and moving it would have changed another ident's directory, which FR-001 forbade before the roll-out. Since 483 T33 left this ident's directory untouched, its unconverted decision.md still records (485 T35) NO_POLLING's rules a second time (its 'no polling.' row: busy_waits, patterns_bracketed, make_waits_scoped, escape_still_corrects, file_waits); its conversion keeps the proof of life, the ceiling and the self-match refusal and points to docs/process/NO_POLLING/ for the rest. Sites that serve both cite the owner (this ident's rule) first and the pointer rule after (485 T38's ruling (a)).
source: 483 T33 plan section (specs/483-process-ident-format/archive/plan-done/021-T33-T33.md, Choices) and specs/483-process-ident-format/plan-review.json (T33-producer-elsewhere); 485 T35 task line (specs/485-task-procedures-by-kind/tasks/01-t05-to-t49.md); 485 T38 (archive/tasks-done/024-T38-T38.md, plan archive/plan-done/025-T38-T38.md)

## Q11
kind: history
question: `make wait-for` (477 T397) has a 5400 s ceiling while lane-wait has none. Why was a ceiling chosen, where does the number come from, and what is still open about it under this decision?
answer: Without a ceiling a mistyped condition (a task id that never comes) would wait forever, silently; each ceiling costs only one wake, exiting 1 and naming the wait to arm again. 5400 s is the no-poll file wait's 90-minute ceiling (a GUESS knob, `L7R_WAIT_FOR_CEILING_S`, 0 for none), cited to WAIT_BOUNDED_BY_PRODUCER. Still open (485 T88): that ceiling is cited bare, and make verify-wait's 5400 s ceiling and writer-gone exit 5 are uncited with no settled owner, because this card's wait_ceiling covers only the no-poll guard's added clause; a rule must be named for them on this card, or they must be ruled another ident's, and each site cited.
source: 477 T397 plan section (specs/477-lane-builder-followups/archive/plan-done/136-T397-T397.md, Decisions: "A ceiling, exit 1 at it, unlike lane-wait's none"); 485 T88 task line (specs/485-task-procedures-by-kind/tasks.md)
