## Q1
answer: The guard refuses it. `untracked_runs` is judged first, before every escape: `make static &` is a make run behind a lone `&` with no covering `wait`, so POLL_OK on the later loop opens nothing for it. Running the same call with run_in_background: true does not change that, because a `&` inside a backgrounded call still returns before its job ends. Instead: run `make static` as its own Bash call with run_in_background and act on its notification. If it must stay one command, cover the job with `wait $!` (unconditional, bare, same shell and list). Where the command cannot do that, carry `DETACH_OK="<reason of two words or more>"`.
from: ident/why.md (untracked_runs), ident/CLAUDE.md

## Q2
answer: It lets neither through. (a) `wait $P` on a saved pid is not followed, so it is refused. The fix is to write `wait $!`, or to carry DETACH_OK where the command cannot. (b) Any `disown` after the job refuses, whichever job it names, so the later bare `wait` does not rescue it.
from: ident/why.md (untracked_runs)

## Q3
answer: The longest sleep, 480, is over POLL_CHECK_S (60), and this is the main session (no agent_id). The loop is a permitted file wait, but `slow_waits` refuses it, naming the knob. The refusal prints the same loop with every sleep at the knob, so rerun it that way, or use SLOW_POLL_OK if the wait is on something other than an agent. With sleep 60 it is not over the knob, so it passes. With `sleep $N` and N set nowhere, the length cannot be read and is judged endless, so it is refused. From a builder subagent, `slow_waits` does not apply, since it holds the main session alone. A builder's waits are on its own runs, which notify it, so the 480 loop is not refused on pace.
from: ident/why.md (slow_waits), ident/CLAUDE.md

## Q4
answer: No. `escape_still_corrects` says POLL_OK says the wait is wanted, not that its pattern is right. The literal `pgrep -f "x y"` pattern is still bracketed (every literal pattern, with the firing logged as escaped-self-match). A wait on a make run is still scoped to `own-make`, and the wait is still held to `slow_waits`. Its proof of life and its 90-minute ceiling are also added, under WAIT_BOUNDED_BY_PRODUCER (`producer_elsewhere`). History logs these as `rewrote` cases such as escaped-ceiling.
from: ident/CLAUDE.md, ident/why.md, ident/history.md

## Q5
answer: (a) It is a file wait: the condition is a `grep` on a path, with no substitution, pipeline or redirect. It is not refused. It is returned with run_in_background set, and its output arrives as a notification. (b) The condition runs `curl`, which is not a file read, so it is not a file wait. It is a busy wait, a loop whose body runs `sleep`, and it is refused. Instead, run the work as a Bash call with run_in_background and act on the notification. For state the harness cannot see, such as a port or a remote queue, use POLL_OK with a reason of two words or more.
from: ident/why.md (file_waits, busy_waits), ident/CLAUDE.md

## Q6
answer: The loop is backgrounded and its POLL_OK reason names a period ("every 30 minutes"), and it ends never. `periodic_reports` refuses it and prints the exact `CronCreate` call to use instead, because a cron outlives the session's idle time. With `# CRON_OK: a one-off watch` and a 60 s sleep, CRON_OK opens only the periodic_reports refusal. The loop is still a sleeping loop with no POLL_OK, so `busy_waits` still applies. I read this as refused unless it is a pure file wait or carries POLL_OK, but the files do not say outright how the two escapes combine.
from: ident/why.md (periodic_reports, busy_waits), ident/CLAUDE.md (Escapes), ident/history.md

## Q7
answer: The written rule alone was tried and rejected: the session followed it and then blocked on the gate anyway, the third control of that kind for the same reason. The original incident was a transcript profile of a 31-minute feature. 10.9 minutes (35%) went to polling two gates that had already finished. Its `pgrep -f "make done"` matched its own shell, so both waits ran their full 351 and 401 s budgets against gates of 97 and 98 s (2026-07-25, commit 638b972aaf).
from: ident/history.md

## Q8
answer: Yes. It was weighed in 165 FR-002 (2026-08-30) as "permitting any loop run in the background". It was rejected: the GM declined it in the message that chose the closed form, as usable as a general bypass. What was taken instead was `file_waits`, permitting a backgrounded wait only where its condition reads a file, in a closed form. The always-refuse option was also rejected, because it fired on the harness's own documented shape, the only way to wait on a `setsid --fork` run.
from: ident/history.md

## Q9
answer: Bracketing on the escaped path: POLL_OK says the wait is wanted, not that its pattern is right. Before this, the escape skipped the correction. An escaped waiter on a detached page-check carried a literal `pgrep -f`, matched its own shell and looped for hours on a gate that had finished in 7 s (2026-09-08). Scoping a make wait: a make target's words are the same in every tree. A bracketed `[m]ake done` therefore matched other sessions' gates and held a waiter six hours past its own failed gate. `own-make` counts only runs whose working directory is in the asking tree and whose first argument is make. The shell that launched a run also names it, and in one case this made a waiter wait four hours past a roll that had finished.
from: ident/history.md, ident/why.md

## Q10
answer: Feature 451 (T15, 2026-11-20) added it because, since 2026-11-12, 3 detached make runs had no `wait` and sat untracked (T225's two `make static` among them; 451 research R4). A run the harness cannot see end cannot notify anyone. The saved-pid form `P=$!; ... wait $P` is refused rather than followed because following it to its job was rejected as more parsing for one observed run. The plan review's fix named the three covering forms: bare `wait`, `wait $!` and `wait %N`. The refusal says to write `wait $!`, or to carry DETACH_OK where the command cannot.
from: ident/history.md, ident/why.md

## Q11
answer: It exists because a main-session wait is on an agent, and an agent gone idle is found only at the next check, so a sleep of minutes leaves it unseen that long. In 451 research R5, every main-session wait in the window was a POLL_OK loop checking an agent's output every 45 or 60 s and, when it had not grown, sleeping 300 to 1,500 s more before calling the agent idle. It holds only the main session (a payload with no agent_id) because a builder's waits are on its own runs, which notify it. The 60 s figure (POLL_CHECK_S) is a GUESS, FR-008's knob, not measured (ident.json lists its measurement as null). A later session may change it. The history's Reopens says it is reopened if the main session's waits, as FR-004's data records them, set a different knob, or if an idle agent is missed under it.
from: ident/history.md, ident/ident.json, ident/why.md
