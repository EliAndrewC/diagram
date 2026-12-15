## Q1
answer: The guard refuses it. The `make static &` is a make run behind a lone `&` that no `wait` covers, which is `untracked_runs`. That rule is judged first, before every escape, so `POLL_OK` does not pass it. `run_in_background: true` would not change it either, because a `&` inside a backgrounded call still returns before its job ends. The session should run `make static` as its own Bash call with `run_in_background` and act on the completion notification. It could also keep the make in one shell with a covering bare `wait $!`. `DETACH_OK` is only for a run the call does wait on in a form the guard does not follow.
from: ident/CLAUDE.md and ident/why.md

## Q2
answer: It lets neither through. (a) `P=$!; wait $P` is a `wait` on a saved pid. The guard does not follow it to its job, so it refuses it. The fix is to write `wait $!`, or to carry `DETACH_OK` where the command cannot. (b) `disown -h; wait` is refused because any `disown` after the job refuses, whichever job it names, even though a bare `wait` follows. `DETACH_OK` is the only escape, and only for a run the call really waits on in a form the guard does not follow.
from: ident/why.md and ident/history.md

## Q3
answer: The loop is a `file_waits` loop. It is backgrounded and its condition only reads a file with `grep` on a path, so it is the one permitted wait and needs no `POLL_OK`. But the main session is held to `slow_waits`, and `sleep 480` is over `POLL_CHECK_S` (60). So it is refused, with the knob named. The fix is the same loop with `sleep` at 60 or less, or `SLOW_POLL_OK` for a wait on something other than an agent. With `sleep 60` it passes, because the rule bounds the longest sleep to over 60 and 60 is not over it. With `sleep $N` and N set nowhere in the command, the length cannot be read and is judged endless, so it is refused. From a builder subagent the same loop passes, because `slow_waits` holds the main session alone (a payload with no `agent_id`). A builder's waits are on its own runs, which notify it. A permitted wait still carries the 90-minute ceiling and, for a file wait, a proof of life, both from `WAIT_BOUNDED_BY_PRODUCER`.
from: ident/CLAUDE.md, ident/why.md and ident/history.md

## Q4
answer: No. `POLL_OK` only says the wait is wanted. It does not say the pattern is right (`escape_still_corrects`). The literal `pgrep -f` pattern is still bracketed, so `"x y"` becomes a bracketed form such as `[x] y`, so the wait does not match its own shell. If it were a wait on a make run, it would also be scoped to the asking tree with `own-make`. If the session is the main one, it is still held to `slow_waits` (`sleep 5` is fine). It also gets the 90-minute ceiling and no proof of life, since a `POLL_OK` wait has no writer to check.
from: ident/CLAUDE.md, ident/why.md and ident/history.md

## Q5
answer: (a) The loop reads a file with `grep` on a path and has no substitution, pipeline or redirect, so it is a `file_waits` loop. The guard does not refuse it. It returns it with `run_in_background` set and tells the session that its output arrives as a notification. (b) `curl` does not read a file, so this is not a `file_waits` loop. It is a loop whose body runs `sleep`, a `busy_waits` loop, and with no escape it is refused.
from: ident/why.md, ident/CLAUDE.md and ident/history.md

## Q6
answer: With `POLL_OK="every 30 minutes"` the reason names a period, so `periodic_reports` reads it as a report. The guard refuses it and prints the exact `CronCreate` call to use instead. If the session writes `# CRON_OK: a one-off watch` with a 60 s sleep, `CRON_OK` passes `periodic_reports` alone, and the call goes on to the other rules. The loop body sleeps, it carries no `POLL_OK` and it is not a `file_waits` loop. So it is still refused as `busy_waits`.
from: ident/why.md and ident/CLAUDE.md

## Q7
answer: The written rule alone had failed. The session followed the rule to background the final gate and then blocked on the gate anyway, the third control of that kind for the same reason. So a PreToolUse hook was taken, `busy_waits` and `disguised_sleeps` (2026-07-25, commit 638b972aaf). The original incident came from a transcript profile of a 31-minute feature. 10.9 minutes (35%) went on polling two gates that had already finished. Its `pgrep -f "make done"` matched its own shell, so both waits ran their full 351 s and 401 s budgets against gates that took 97 s and 98 s.
from: ident/history.md

## Q8
answer: Yes, it was weighed (165 FR-002, 2026-08-30) and rejected. The GM declined permitting any loop run in the background, in the message that chose the closed form, because it would be usable as a general bypass. Refusing backgrounded sleep loops outright was also rejected, since it fired on the harness's own documented shape for waiting on a `setsid --fork` run. What was taken is `file_waits`: a backgrounded wait is permitted only where its condition reads a file, in a closed form.
from: ident/history.md

## Q9
answer: Bracketing: `POLL_OK` says only that the wait is wanted, not that its pattern is right. An escaped waiter on a detached page-check carried a literal `pgrep -f`, matched its own shell and looped for hours on a gate that had finished in 7 s. So every literal pattern is bracketed on the escaped path too. Scoping: a bracketed `[m]ake done` still matched other sessions' gates, because a make target's words are the same in every tree. It held a waiter six hours past its own failed gate. So `own-make` counts only runs whose working directory is in the asking tree and whose first argument is make. The first-argument test is there because the launching shell names the run too. A waiter that launched `setsid nohup make ...` counted its own launching shell and waited four hours past a roll that had finished.
from: ident/history.md and ident/why.md

## Q10
answer: Feature 451 added the refusal because, since 2026-11-12, 3 detached make or cargo runs had no `wait` covering them and sat untracked. T225's two `make static` were among them (451 research R4). A run the harness cannot see end cannot notify anyone. The saved-pid form `P=$!; ... wait $P` is refused rather than followed because following it to its job means more parsing for one observed run. The plan review's fix named three covering forms instead, and `wait $!` is among them. `DETACH_OK` is the escape where the command cannot be written that way.
from: ident/history.md and ident/why.md

## Q11
answer: Every main-session wait in the observed window was a `POLL_OK` loop that checked an agent's output every 45 or 60 s. When the output had not grown, it slept 300 to 1,500 s more before calling the agent idle (451 research R5). A sleep of minutes leaves an idle agent unseen that long, so `slow_waits` bounds the longest `sleep` over `POLL_CHECK_S`. It holds the main session alone because a builder's waits are on its own runs, which notify it. The 60 s figure is a GUESS, FR-008's knob. A later session may change it: the decision reopens if the main session's waits, as FR-004's data records them, set a different knob, or if an idle agent is missed under it.
from: ident/history.md and ident/why.md
