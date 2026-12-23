sources:
- /diagram/.git/l7r-decision-quiz/POOL_TREES_KEPT_BUSY/writer/bundle.md
- /diagram/.git/l7r-decision-quiz/POOL_TREES_KEPT_BUSY/writer/refs.json
- Makefile
- rust/gate/crates/lane/src/dispatch/run.rs
- rust/gate/crates/lane/src/watchdog.rs
- rust/gate/crates/lane/src/watchdog/find.rs
- rust/gate/crates/task_brief/src/builder_queue.rs
- rust/guard/shared/queue/src/builder_queue.rs
- rust/guard/shared/queue/src/builder_queue/idle.rs
- rust/guard/shared/queue/src/builder_queue/policy/run.rs
- rust/guard/shared/lane/src/clone_refused.rs
- rust/guard/shared/queue/src/handout.rs
- rust/guard/shared/lane/src/pool_hold.rs
- rust/guard/shared/lane/src/pool_hold/run.rs
- rust/guard/shared/lane/src/tiers.rs
- rust/guard/builders/src/guards/pool_idle_hooks.rs
- rust/guard/builders/src/guards/pool_idle_hooks/briefing.rs
- rust/guard/builders/src/guards/pool_idle_hooks/full.rs
- rust/guard/builders/src/guards/pool_idle_hooks/paused.rs
- scripts/container/builder-brief.md
- specs/451-time-retro-and-efficiency/archive/tasks-done/005-T301-T344.md
- specs/468-landing-lane-pipeline/archive/tasks-done/011-T107-T108.md
- specs/468-landing-lane-pipeline/archive/tasks-done/018-T124-T134.md
- specs/468-landing-lane-pipeline/archive/tasks-done/019-T135-T144.md
- specs/468-landing-lane-pipeline/archive/tasks-done/024-T163-T170.md
- specs/470-builder-throughput/tasks-done.md
- specs/477-lane-builder-followups/archive/tasks-done/001-T02-T18.md
- specs/477-lane-builder-followups/archive/tasks-done/019-T129-T133.md
- specs/477-lane-builder-followups/archive/tasks-done/067-T253-T253.md
- specs/477-lane-builder-followups/archive/tasks-done/163-T344-T344.md
- specs/477-lane-builder-followups/archive/tasks-done/180-T399-T399.md
- specs/477-lane-builder-followups/archive/tasks-done/181-T400-T400.md
- specs/477-lane-builder-followups/archive/tasks-done/204-T416-T416.md
- specs/477-lane-builder-followups/archive/tasks-done/262-T420-T420.md
- specs/477-lane-builder-followups/archive/tasks-done/265-T419-T419.md
- specs/477-lane-builder-followups/archive/tasks-done/274-T446-T446.md
- specs/477-lane-builder-followups/archive/tasks-done/306-T455-T455.md
- specs/477-lane-builder-followups/archive/tasks-done/307-T453-T453.md
- specs/477-lane-builder-followups/archive/tasks-done/311-T520-T520.md
- specs/477-lane-builder-followups/archive/tasks-done/320-T515-T515.md
- specs/477-lane-builder-followups/archive/tasks-done/395-T468-T535.md
- specs/477-lane-builder-followups/archive/tasks-done/400-T459-T459.md
- specs/477-lane-builder-followups/archive/tasks-done/401-T480-T480.md
- specs/477-lane-builder-followups/archive/tasks-done/404-T482-T482.md
- specs/477-lane-builder-followups/archive/tasks-done/405-T486-T486.md
- specs/477-lane-builder-followups/archive/tasks-done/409-T484-T484.md
- specs/477-lane-builder-followups/archive/tasks-done/412-T493-T493.md
- specs/477-lane-builder-followups/archive/tasks-done/414-T450-T450.md
- specs/477-lane-builder-followups/archive/tasks-done/425-T509-T509.md
- specs/477-lane-builder-followups/archive/tasks-done/429-T513-T513.md
- specs/477-lane-builder-followups/archive/tasks-done/438-T546-T546.md
- specs/477-lane-builder-followups/archive/tasks-done/441-T543-T543.md
- specs/477-lane-builder-followups/archive/tasks-done/448-T556-T556.md
- specs/477-lane-builder-followups/tasks/09-t514-to-t569.md
- specs/477-lane-builder-followups/archive/plan-done/124-T385-T385.md
- specs/477-lane-builder-followups/archive/plan-done/133-T399-T399.md
- specs/477-lane-builder-followups/archive/plan-done/135-T398-T398.md
- specs/477-lane-builder-followups/archive/plan-done/159-T416-T416.md
- specs/477-lane-builder-followups/archive/plan-done/209-T420-T433.md
- specs/483-process-ident-format/archive/tasks-done/049-T59-T59.md
- specs/485-task-procedures-by-kind/tasks.md
- specs/485-task-procedures-by-kind/tasks/03-t93-to-t95.md
- specs/485-task-procedures-by-kind/queue.txt
- specs/485-task-procedures-by-kind/archive/tasks-done/011-T17-T17.md
- specs/486-one-writer-one-home/archive/tasks-done/012-T06-T06.md
- specs/486-one-writer-one-home/archive/tasks-done/007-T09-T09.md
- specs/486-one-writer-one-home/archive/tasks-done/013-T12-T12.md
- specs/486-one-writer-one-home/archive/tasks-done/010-T16-T16.md

## Q1
kind: scenario
question: A pool tree stands free, fewer trees than the builder count are held, and the scheduling policy names a READY pick that no queue `waits=`, `make pool-hold` or `SCHED_OK` line has set aside. The coordinator ends its turn with a final-message line `POOL_IDLE_OK: nothing else can be briefed`. What does the pool-idle Stop do, and what should the coordinator do instead?
answer: The Stop is held (blocked), not passed. The guard computes the pick itself, so a POOL_IDLE_OK line never clears a pick that stands. The block says that POOL_IDLE_OK does not clear the named pick and that only a recorded decision does, and the reason is logged as POOL_IDLE_OK-undecided. A POOL_IDLE_OK passes only where the policy names no pick. Instead the coordinator either briefs the pick (its make builder-brief command) or records why not: a `waits=` on its queue line (make queue-add ... WAITS=), make pool-hold TASKS= REASON=, or a final-message line that starts `SCHED_OK: <the pick's name> <why>`.
source: rust/guard/builders/src/guards/pool_idle_hooks.rs line 634 (`Some(why) => Said::Undecided(i, why)` in judge_in), with its block at line 657; 470 T133's task line (with the GM's amendment), specs/470-builder-throughput/tasks-done.md line 380; scripts/container/builder-brief.md lines 119-122

## Q2
kind: scenario
question: The coordinator has started `make builder-brief` for the policy's pick in the background. It is taking minutes because the gate tool is rebuilding, and the tree still reads free and the pick still READY when the coordinator's turn ends. What does the pool-idle Stop do, and should the coordinator answer it with a SCHED_OK line?
answer: The Stop passes (no block). It is recorded as brief-running, because a running brief counts as the handout. A make builder-brief (or the l7r-gate builder-brief it runs) of the clone seen in /proc counts, and so does a Bash call in the session's transcript whose background task has no notice yet. The brief takes the tree when it gets there. No SCHED_OK is needed, and one would be wrong: the incident behind the rule was SCHED_OK answers that set the pick aside 4 hours (477 T240). The check is read last, and only over a pick the Stop would otherwise hold.
source: rust/guard/builders/src/guards/pool_idle_hooks.rs line 615 (`return passed(Said::Briefing(which))`), rust/guard/builders/src/guards/pool_idle_hooks/briefing.rs; 477 T253's task line, specs/477-lane-builder-followups/archive/tasks-done/067-T253-T253.md

## Q3
kind: scenario
question: The coordinator made a commit in its own clone that `staging` lacks and has not run `make file-staged` (hand-in base `staged`). A pool tree is free and the policy ranks several picks, so `make builder-tree` refuses every take for this reason: a `make builder-brief` was just refused for it, and `staging`'s and `origin/main`'s tips have not moved since. What does the pool-idle Stop do at the coordinator's turn end, and what clears it?
answer: The Stop passes without naming a pick. make builder-tree recorded its refusal for the clone's own commits in pool-clone-refused.json, keyed on staging's and origin/main's tips (not the clone's HEAD). While those tips are unchanged, the guard reads the standing refusal first. It passes as clone-refused and prints the cause and its route once a session, instead of naming one pick after another for SCHED_OK answers. It applies to a lane repair's take too. Filing onto staging (make file-staged), or pushing to origin/main at hand-in base origin, moves a tip so the record holds nothing. A take that passes the check also clears it. Further commits to the clone's HEAD end nothing.
source: rust/guard/builders/src/guards/pool_idle_hooks.rs line 581 (`return passed(Said::Unfiled(r, common))`), rust/guard/shared/lane/src/clone_refused.rs; 477 T133's task line, specs/477-lane-builder-followups/archive/tasks-done/019-T129-T133.md

## Q4
kind: scenario
question: The GM has stopped the run, and the coordinator runs `make pool-pause REASON="GM stopped run"`. Over the next hour builders and the session file new tasks, a tree is free, and the lane still has an open batch and owed lines. What does the coordinator's Stop do, what happens to the filings, and how does the pause end?
answer: The pool rule and the hold rule are silenced (the Stop's pass is recorded as pool-paused). Each task make task-add files is held as it is filed, with the reason "filed under the pool's pause", so no filing blocks a Stop. The pause does not silence the lane rule or the wake layers (477 T400): they are judged as ever. make pool-resume ends the pause (and any run list). The tasks filed under it stay held for the GM's go, listed with the make pool-hold CLEAR=1 command that lifts them. Only a SOFT_CAP=1 pause lifts itself, once its account's cap is raised above the recorded figure; the GM's own pause never lifts itself.
source: rust/guard/builders/src/guards/pool_idle_hooks.rs line 357 (`let ruled = clone.filter(|_| paused.is_none())`), rust/guard/builders/src/guards/pool_idle_hooks/paused.rs, Makefile pool-pause and pool-resume targets; 468 T140's task line, specs/468-landing-lane-pipeline/archive/tasks-done/019-T135-T144.md line 18; 477 T400's task line, specs/477-lane-builder-followups/archive/tasks-done/181-T400-T400.md, its outcome in rust/guard/builders/src/guards/pool_idle_hooks.rs's module doc (line 37) and the comment above line 357

## Q5
kind: scenario
question: A run list set by `make pool-run TASKS="..."` has every listed task ticked or handed in. Trees are free, other features' queues hold READY entries, and the lane owes no repair. What do `make builder-next` and the pool-idle Stop do, and how does the session get work handed out again?
answer: The run is done. Nothing else is handed out: work off the list stays passed over. The Stop passes (no block), recorded as run-done, and says the run-list-done line once, counting any follow-ups that joined. make builder-next says the same line. Handing out resumes only when a new list is set with make pool-run TASKS=..., or the pool returns to the scheduling policy through make pool-run CLEAR=1 or make pool-resume.
source: rust/guard/builders/src/guards/pool_idle_hooks.rs line 609 (`passed(run_done.map_or(Said::Quiet, |l| Said::RunDone(l, common)))`), rust/guard/shared/queue/src/builder_queue/policy/run.rs (State::done), rust/guard/shared/lane/src/pool_hold/run.rs; 477 T344's task line, specs/477-lane-builder-followups/archive/tasks-done/163-T344-T344.md

## Q6
kind: scenario
question: Every pool tree is idle and no lane runner is alive, because the last hand-in was over an hour ago. The coordinator runs `make pool-run TASKS="477 T600 477 T601"` and it succeeds. Does anything start building those tasks without the coordinator briefing them by hand, and under what conditions?
answer: Yes, under certain conditions. A successful pool-run that leaves a run list standing starts the lane's runner, as a hand-in does, and prints the start's line after pool-run's own. The conditions are that the make tiers knob run-dispatch is runner and that the lane serves hand-ins (hand-in base origin or staged). The runner then briefs and dispatches the run list's tasks as trees free. The knob's default is session: there, or at hand-in base clone (the coordinator lands by hand), nothing starts and the session briefs each task itself. If the runner's start fails (a hold, a build), the failure is reported but the verb's exit is unchanged. The reason for the rule: the runner otherwise starts only at a hand-in and ends after LANE_IDLE_S (3600 s), so a list set over idle trees started nothing.
source: rust/gate/crates/lane/src/dispatch/run.rs after_verb, the exits at lines 807, 810 and 817 (`return done;`) and the start at line 820; rust/guard/shared/lane/src/tiers.rs RUN_DISPATCH and run_dispatches; 477 T420's task line, specs/477-lane-builder-followups/archive/tasks-done/262-T420-T420.md (with 477 T416's, 204-T416-T416.md)

## Q7
kind: history
question: The coordinator's repeated `SCHED_OK` over the same pick has been settled more than once. What did 468 T163 do, what did 470 T151 change and why, and why did 470 T158 reverse part of that? Where does a SCHED_OK's pass live now?
answer: 468 T163 came from the GM's complaint of 2026-12-05 ("I keep seeing this stop hook error over and over again ... costing us a lot of extra turns and tokens"). The Stop had re-fired on a pick that could not be worked (r224, alternating with 470 T115), so it remembered a SCHED_OK until its pick changed. That memory was written into pool-hold.json. At 2026-12-05T23:33:41Z it wrote 468 T228 and 470 T136 there as held for the GM's go, and they sat held until the session lifted them by hand. 470 T151 therefore removed the remembered SCHED_OK entirely: a hold is only make pool-hold's. The tier review's finding 470 T158 said a coordinator-filed line could not override the GM's words. It brought back the alternation the GM had complained of, and the GM's amendment to 470 T133 counts a SCHED_OK naming why as a recorded decision. T151's three fixes stayed: no write to pool-hold.json, no "held for the GM's go" wording, and a hold lifted once its task is ticked. The pass was restored in a record of its own, sched-pass.json, kept until its pick changes and never described as held.
source: 468 T163's task line, specs/468-landing-lane-pipeline/archive/tasks-done/024-T163-T170.md; 470 T151 and T158's task lines, specs/470-builder-throughput/tasks-done.md lines 431 and 452; rust/guard/shared/lane/src/pool_hold.rs module doc (A SCHED_OK WRITES NO HOLD)

## Q8
kind: history
question: Why does the pool-idle Stop no longer take the coordinator's `POOL_IDLE_OK` reason at its word? What incident led to the change, what did the GM's amendment make the test, and which earlier escape was retired with it?
answer: On 2026-12-05 from about 18:40Z the coordinator ended turns with "POOL_IDLE_OK: ... nothing else can be briefed" while make builder-next offered tasks that builders had filed since (468 T209, T211, 470 T132). Those tasks sat unbriefed until the GM asked. 470 T133 first had the guard compute the pick itself. The GM's amendment that evening made the test a decision, not a word: a pick that is briefed, or held by a recorded decision (waits= of a task, a GM question, a lane batch or alone; withdrawn; make pool-hold; a SCHED_OK naming why), passes. A pick with no such decision is held, and the coordinator's free-text POOL_IDLE_OK alone never clears it. 468 T107's standing escape was retired with it. That escape had let one POOL_IDLE_OK pass every later Stop over the same pick, part of 468 T107's "block only when a decision is new".
source: 470 T133's task line, specs/470-builder-throughput/tasks-done.md line 380; 468 T107's task line, specs/468-landing-lane-pipeline/archive/tasks-done/011-T107-T108.md; rust/guard/builders/src/guards/pool_idle_hooks.rs module doc (THE GUARD PASSES A DECISION, NOT A WORD)

## Q9
kind: history
question: Why is the builders' queue `specs/<feature>/queue.txt`, a file with one entry per line and named fields, rather than the prose `queue.md` that came before it? Why not tab-separated columns or a fenced block inside the prose?
answer: The GM, 2026-11-26: "what you are doing sounds like something that we want our tooling to actually enforce. Because otherwise you just have to remember to keep our tasks in flight." Measured 2026-11-27, the three warm pool trees stood idle 336 of 1,440 tree-minutes (23%) with the queue never short, because a prose queue let no code name the next task (451 T313). Tabs were rejected as a hand-edit hazard: they cannot be seen, an editor may write spaces for them, and a row one cell short reads as another row. So only the two words every entry has (task and kind) are placed by position, and every other field is named, so a missing or misspelled field is refused by name and line. A fenced block was rejected because an edit of the surrounding prose can break it, and the prose queue had already gone stale beside its own entries (2026-11-26, 20:10 UTC). Each entry's state is computed, never typed.
source: 451 T313's task line, specs/451-time-retro-and-efficiency/archive/tasks-done/005-T301-T344.md line 35; rust/guard/shared/queue/src/builder_queue.rs module doc (WHY THIS FORM AND NOT TAB-SEPARATED COLUMNS OR A FENCED BLOCK)

## Q10
kind: history
question: The rule that the coordinator's Stop is held while the lane owes it something and nothing will wake it (477 T385's unwoken rule) was first written into this decision. Where does it live now, and why was it moved rather than kept as a rule here?
answer: 477 T399 (the GM, 2026-12-12, RN-188: "this should be its own process decision, or rules within an existing process decision whatever makes more sense") moved it to a new decision, COORDINATOR_KEPT_AWAKE, as its unwoken_stop rule. The other wake layers went there too: lane_wait_running, wait_for_conditions and watchdog_idle_wake. The reason for one decision of its own rather than rules of POOL_TREES_KEPT_BUSY: that decision rules on a free tree and a READY task, while the wake layers hold where no tree or queue figures. No decision had recorded the lane rule.
source: 477 T399's task line, specs/477-lane-builder-followups/archive/tasks-done/180-T399-T399.md; its plan section's Decision lines, specs/477-lane-builder-followups/archive/plan-done/133-T399-T399.md lines 9 and 22-23; 477 T385's plan, specs/477-lane-builder-followups/archive/plan-done/124-T385-T385.md lines 32-35

## Q11
kind: history
question: Why was dispatching the run list's next task handed to the lane's runner (the `run-dispatch` knob, 477 T416)? What did the GM ask for, what was measured, and what did the session have to keep working?
answer: The GM, 2026-12-12 (RN-191), on the coordinator's routine wakes, asked whether builders should not report to the session unless it is specifically waiting, and wanted to be notified once the work has all landed on develop or on main. On 2026-12-12 the coordinator had 151 wakes over 15.23 h (9.9 per hour, 40 of them builder-report wakes). So at run-dispatch=runner the runner, which already dispatched its own fix-up builders, briefs the run list's next task as a tree frees. It is held to the same tree, memory and count checks as the session's brief, the pick being make builder-next's. A builder's finish wakes the coordinator only when its report owes the session something, plus once when the list is wholly on develop and once when it is on main. The knob defaults to session and the hand dispatch keeps working. Follow-ups kept the session off the runner's picks (477 T419) and started the runner where none lived (477 T420).
source: 477 T416's task line, specs/477-lane-builder-followups/archive/tasks-done/204-T416-T416.md; its plan section, specs/477-lane-builder-followups/archive/plan-done/159-T416-T416.md lines 6 and 16-18; 477 T459's task line, specs/477-lane-builder-followups/archive/tasks-done/400-T459-T459.md; 477 T419 and T420's task lines, specs/477-lane-builder-followups/archive/tasks-done/265-T419-T419.md and 262-T420-T420.md
