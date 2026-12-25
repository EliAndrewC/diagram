# NO_POLLING: figures, run 2026-12-25

Measured 2026-12-25 about 21:17 UTC (4:17 PM ET). Read from /diagram/.worktrees/light3 (9ef2403ec2) and the guard log
`~/.claude/guard-log/` (today's entries plus `archive/<day>.tar.gz`, 2026-11-25 to 2026-12-24). Guard log times are UTC; git `%cI` times
are -05:00. Known limits that touch these figures: the guard log keeps 30 days (`guard_log/archive.rs`), so nothing before
2026-11-25 can be read; its entries are every guard firing, and every no-poll record in the 7-day counts carries session_name
`coordinator`. The 7-day window is 2026-12-18T21:17Z to 2026-12-25T21:17Z. Scripts: /tmp/standalone-s1646-measure-an.py.

- The escapes are the exception, not the routine
  figure: 118 escapes over 50 landed tasks = 236% (109 poll-ok, 9 detach-ok); to the newest tick only: 99 over 50 = 198% (91 poll-ok, 8 detach-ok)
  method: branch develop (where the lane lays landed work; main's newest tick is 2026-12-20). 50th newest tick by `git log develop --format='%cI %s' | grep -E '^[^ ]+ [0-9]+ T[0-9]+.* ticked' | sed -n '50p'` = 2026-12-24T19:05:55-05:00 (= 2026-12-25T00:05:55Z; 50 distinct task ids among the 50). Numerator: no-poll records with event `escaped` from then to 21:17Z (second figure: to the newest tick, 16:27:59Z). `rewrote/escaped-ceiling` not counted.
  output: `50th: 2026-12-24T19:05:55-05:00 452 T26 ticked (make tick)`; `newest: 2026-12-25T11:27:59-05:00 498 T13 ticked`; `A feature50 to now (118, {'detach-ok': 9, 'poll-ok': 109})`
  limit: that regex counts feature tasks (`<feature> T<n> ... ticked`) only; standalone tasks (`S<n>`, no tick box) never match it. Including them is a GUESS by subject (`^S<n>:` / `S<n> is`, filed and withdrawn left out, not every such commit being a landing): the 50th newest is 2026-12-25T13:34:52-05:00 (all 50 standalone ids), with 10 escapes since (all poll-ok) = 20%.
  also: on branch main the 50th tick is 2026-12-14T07:14:03-05:00, with 1,991 escapes from then to now (1,766 poll-ok, 177 cron-ok, 48 detach-ok) = 3,982%.

- An escaped wait is on something the harness does not track
  figure: 745 of 1,754 `poll-ok` escapes (42.5%) have `/tasks/` read by the loop itself; 799 of 1,754 (45.6%) hold a `/tasks/` path anywhere in the command
  method: no-poll `escaped/poll-ok` records of the 7 days, whole command from the entry's JSON. "In the loop": `/tasks/` in the text from a while/until/for to its first `done`, or the loop uses a variable assigned a `/tasks/` path. Mechanical rule: a loop whose text holds the word `done` earlier (say `grep -q done <file>`) is cut short, so 745 can undercount; of the 54 others, the ones read mostly wait on a process and then `cat` a task output, some do read it in the loop.
  output: `B poll-ok 7d 1754`; `B holding /tasks/ 799`; `B loop reads /tasks/ (in loop or via var) 745`

- A refused poll is given up, not run again under the escape
  figure: 95 of 566 `busy-wait-loop` refusals (16.8%) followed within 120 s by a `poll-ok` escape in the same cwd; 70 of 566 (12.4%) when the session must match too
  method: no-poll `blocked/busy-wait-loop` records of the 7 days; for each, any `escaped/poll-ok` with the same `cwd` 0 to 120 s later. Not checked whether the escaped command is the refused one. Several sessions' work can share a cwd.
  output: `C bw 566 followed 95 samesession 70`

- What the guard refuses is a poll
  figure: of 20 sampled refusals, all 20 hold a loop with a `sleep` in the command; in 15 of them (numbers 2,3,4,5,6,7,8,10,11,12,13,14,17,18,19) the loop exits on what it waits for or a count (A below); in 5 the loop does other work each pass (B below)
  method: the 566 refusals in time order, indexes round(i*565/19), i = 0..19; each command read (commands over 1,100 bytes read to that length; number 6, 8,123 bytes, searched for its loop). The A/B description is the measurer's reading of each command; the commands are the guard log entries at the times below (`make guard-log GUARD=no-poll SINCE=2026-12-18 FULL=1`).
  output:
      1. 2026-12-18T22:31:46Z /diagram/.worktrees/b1 - B: for n in 1..5: a test harness; sleeps in a background writer it starts
      2. 2026-12-21T14:38:20Z /diagram/.worktrees/coordinator - A: grep rc= in a task output; sleep 10
      3. 2026-12-22T07:51:03Z /diagram/.worktrees/coordinator - A: while pgrep make task-add and no result in task output; sleep 10
      4. 2026-12-22T16:39:51Z /diagram/.worktrees/coordinator - A: until pgrep spec-lint gone; sleep 3
      5. 2026-12-22T20:15:09Z /diagram/.worktrees/pages6 - A: until two log files non-empty; sleep 5
      6. 2026-12-22T23:20:38Z /diagram/.worktrees/pages10 - A: until ALLDONE in reserve.log; sleep 10 (inside an 8,123-byte edit command)
      7. 2026-12-23T02:05:57Z /diagram/.worktrees/pages3 - A: until ^tr in apply.log; sleep 10
      8. 2026-12-23T05:00:29Z /diagram/.worktrees/coordinator - A: until a script file exists; sleep 2
      9. 2026-12-23T08:47:21Z /diagram/.worktrees/pages9 - B: for i in 1 2 3: lists /proc fds and child processes, sleep 0.7 (sampling)
     10. 2026-12-23T12:26:49Z /diagram/.worktrees/coordinator - A: until pgrep of a ruling gone; sleep 10
     11. 2026-12-23T15:13:58Z /diagram/.worktrees/light3 - A: until end_turn in a task output; sleep 2
     12. 2026-12-23T18:46:07Z /diagram/.worktrees/coordinator - A: for i in seq 11: sleep 50 alone, then reads logs (count-bounded)
     13. 2026-12-23T23:01:17Z /diagram/.worktrees/coordinator - A: until 7b-guard in task output; sleep 10
     14. 2026-12-24T04:31:07Z /diagram/.worktrees/pages4 - A: while pgrep reserve; sleep 2
     15. 2026-12-24T10:34:05Z /diagram/.worktrees/pages5 - B: for each search query: run it, sleep 1 (pacing requests)
     16. 2026-12-24T15:28:21Z /diagram/.worktrees/record-mem/rust/gate/crates - B: for i in 1 2 3: reads thread stats, sleep 3 (sampling); also one sleep 45 outside the loop
     17. 2026-12-24T19:04:09Z /diagram/.worktrees/handin-fast/rust/gate/crates/rustc/src/rustc/slot - A: until ^rc in test3.log; sleep 10
     18. 2026-12-25T00:42:40Z /diagram/.worktrees/b2/rust/gate/crates - A: until a test result in a log; sleep 10
     19. 2026-12-25T11:04:24Z /diagram/.worktrees/b3 - A: until a result in a log; sleep 5
     20. 2026-12-25T21:09:02Z /diagram/.worktrees/b6 - B: for i in 1..4: gdb backtrace, sleep 6 (sampling); also one sleep 45 outside the loop

- The pace knob is set from recorded waits
  figure: `POLL_CHECK_S` = 60 s; the source and ident call it a GUESS. The measurement recorded beside it is dated 2026-11-20 (451 research R5). `slow-poll` refusals logged: 0; `slow-poll-ok` escapes: 0; `SLOW_POLL_OK-no-reason`: 0 (window 2026-11-25 to 2026-12-25; 2026-11-20 to 11-24 is past the log's 30 days)
  method: `rust/guard/command_rules/src/guards/no_poll_hooks/pace.rs` line 42; `docs/process/NO_POLLING/history.md`, `why.md`; `specs/closed/features/451-time-retro-and-efficiency/research.md` R5 and `plan.md` D13; every guard log entry whose rule holds `slow-poll`.
  output: R5: "Every wait the main session started in the window was a backgrounded Bash loop escaped with `POLL_OK`, checking an agent's output file every 60 s or 45 s and, when it had not grown, sleeping again for 300, 420, 600, 900, 1200 or 1500 s before declaring the agent idle (observed 2026-11-20, method: the main transcript's Bash inputs holding `sleep`, grouped by their sleeps)". history.md: "`POLL_CHECK_S` (60) a GUESS, FR-008's knob." why.md: "`POLL_CHECK_S`, 60 s, a GUESS to be retuned from the main session's recorded waits". I found no later measurement in these files (docs/records/measurements not searched). Log: `D Counter()`

- A builder no longer sleeps through its plan review
  figure: 0 `review-sleep` refusals, 0 `review-sleep-ok` escapes, 0 `REVIEW_SLEEP_OK-no-reason` since 2026-12-12; the share is 0 of 0 (undefined)
  method: every guard log entry whose rule holds `review-sleep`, all guards, since 2026-12-12; cross-check `make guard-log GUARD=builder-confine SINCE=2026-12-12`. The rule's code: `builder_confine_hooks.rs` `sleep_verdict`, commit 1f554c6cdb of 2026-12-12T22:50:43-05:00; it judges only a pool builder whose plan review is unanswered. Whether it can fire was not exercised.
  output: `E review-sleep 0 Counter()`; builder-confine listing rules: blocked/whole-read, plan-read, outside-tree, light-build, PLAN_READ_OK-no-reason; escaped/whole-read-ok, plan-read-ok, builder-confine-ok; rewrote/background-make; no review-sleep

- The recorded measurement still measures
  figure: all 5 commands of commands.txt ran (exit 0, output below). Newest landed task counted by the git commands (4, 5, branch main): 2026-12-20T20:15:10-05:00, 5 days old; on develop the same pattern's newest is 2026-12-25T11:27:59-05:00, same day. The guard log commands (1 to 3) reach 2026-12-25.
  method: run from /diagram/.worktrees/light3 as written, except that command 1's output went to /tmp/standalone-s1646-measure-cmd.log in place of nopoll.log
  output:
     1: 8,588 lines
     2: 1988 escaped poll-ok; 1940 rewrote self-match; 1447 rewrote escaped-ceiling; 760 blocked detached-amp; 707 blocked busy-wait-loop; 615 blocked self-match-launch; 502 rewrote self-match-scoped; 180 escaped cron-ok; 132 blocked detached-nohup; 122 rewrote backgrounded-file-wait; 74 rewrote proof-of-life; 53 escaped detach-ok; 20 rewrote backgrounded-waiter; 12 blocked periodic-report; 9 rewrote escaped-self-match; 9 blocked leaking-tail; 9 blocked disguised-sleep; 3 blocked detached-disown; 2 rewrote wait-ceiling; 2 rewrote escaped-self-match-scoped; 1 blocked POLL_OK-no-reason
     3: 177 escaped/cron-ok; 49 escaped/detach-ok; 1780 escaped/poll-ok
     4: 2026-12-14T07:14:03-05:00 486 T07 ticked (promoted onto develop, check-2636)
     5: 494

## Second dispatch (the returned item)

- A builder no longer sleeps through its plan review - (1) sleeps between a plan review's launch and its reply
  figure: since the rule's commit (2026-12-13T03:50:43Z): 0 of 1,426 reviews with a reply time had a sleep-only call (1,178 builders); 0 sleeps outlasted a reply, 0 s. Whole window from 2026-12-12T00:00Z: 16 of 1,518 reviews, 17 sleep-only calls (2 of them background), 4 outlasted the reply by 318 s in all (longest 131 s), 14 of 1,252 builders
  method: `python3 -I /tmp/standalone-s1646-measure-t.py`, no sampling, files streamed one at a time. Transcripts: every `.jsonl` under `~/.claude/projects/-diagram*` modified since 2026-12-12 (the `-diagram` project too, not only `-diagram--worktrees-*`), a pool builder being one whose brief has a `BUILDER-BRIEF <feature> T...` line (2,216 transcripts; 1,252 launched a review in the window, last launch 2026-12-25T20:52Z). A plan review = an `Agent` call with `subagent_type` spec-fidelity (the guard's own test, so any mode of that agent), 1,579, plus 2 `SendMessage` rounds to such a reviewer. Reply = the reviewer transcript's first `end_turn` after the launch (1 case: the task notification). Sleep-only = a Python copy of `sleep.rs` `only_sleeps` (splitting simpler than the guard's). Outlasted = the sleep's tool result time minus the reply time, foreground calls only. 63 launches returned no agent id (no window measurable) and are left out. Transcripts already deleted are not counted.
  output: `== since rule commit builders 1178 reviews 1488 ... with reply time 1426` / `reviews with a sleep-only call 0 sleep calls 0 background 0 refused 0 outlasted 0 seconds 0`; `== all since 12-12 builders 1252 reviews 1581 ... with reply time 1518` / `reviews with a sleep-only call 16 sleep calls 17 background 2 refused 0 outlasted 4 seconds 318 max 131`; `sleep-only calls by builders since rule commit, any time 18` (none after a launch that had no reply time). Restricted to `-diagram--worktrees-*`: 1,122 builders, 0 sleeps in either window.

- A builder no longer sleeps through its plan review - (2) builders that waited with `make wait-reply`
  figure: since the rule's commit, 681 of 1,178 builders that launched a review ran `make wait-reply` (676 with `FORM=plan-review`); 497 ran neither it nor a sleep-only call in a review window. Whole window: 708 of 1,252 (696 with `FORM=plan-review`), 532 neither, 2 both
  method: same script; a Bash call matching `make ... wait-reply` at or after the builder's first launch. How the "neither" builders waited was not measured.
  output: `builders with sleep 0 wait-reply 681 plan-review form 676 both 0 neither 497`; `builders with sleep 14 wait-reply 708 plan-review form 696 both 2 neither 532`

- A builder no longer sleeps through its plan review - (3) a test case where the guard refuses such a sleep
  figure: yes, in both suites (read, not run)
  method: read `rust/guard/builders/src/guards/builder_confine_hooks/tests/sleep.rs` and `tests/hooks/test-builder-confine-hooks.sh` in /diagram/.worktrees/light3 (9ef2403ec2)
  output: sleep.rs, `a_sleep_while_the_plan_review_is_unanswered_is_refused_naming_make_wait_reply`: with a launched, unanswered review, the commands "sleep 150", "timeout 170 tail -f /dev/null", "cd {tree} && timeout 170 tail --pid=$$ -f /dev/null", "echo waiting; sleep 60 && sleep 60", "timeout -s KILL 170 tail -F /dev/null" each get `refusal(&said).unwrap_or_else(|| panic!("refused: {cmd}"))` and `assert!(text.contains("make wait-reply FORM=plan-review"), "{text}");`. Hook suite: `expect_block a1 Bash "$(b 'timeout 170 tail -f /dev/null')" "make wait-reply FORM=plan-review OUTPUT=$O"`
