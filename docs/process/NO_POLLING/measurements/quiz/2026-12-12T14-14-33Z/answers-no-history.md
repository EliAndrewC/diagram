## Q1
answer: The guard refuses it under untracked_runs. The make is behind a lone `&` with no covering `wait`, and that rule is judged before every escape, so POLL_OK does not open it. Setting run_in_background: true would not change that either, because a `&` inside a backgrounded call still returns before its job ends. Instead the session should run `make static` itself as a Bash call with run_in_background (no `&`) and act on the completion notification. A file wait like the until loop is the one wait the guard permits.
from: ident/why.md (untracked_runs), ident/CLAUDE.md

## Q2
answer: It lets neither through. (a) `wait $P` on a saved pid is not followed, so it is refused. The fix is `wait $!`, or DETACH_OK where the command cannot be written that way. (b) Any `disown` after the job refuses, whichever job it names, so the `wait` does not save it.
from: ident/why.md (untracked_runs)

## Q3
answer: The loop is a file wait (grep on a path), the one permitted wait. It is held to slow_waits because the main session has no agent_id, and sleep 480 is over POLL_CHECK_S (60). So it is refused, and the refusal prints the same loop with every sleep at the knob. With sleep 60 it passes. With `sleep $N` and N set nowhere, the length cannot be read and is judged endless, so it is refused. From a builder subagent it is not held to slow_waits, so it passes on that rule. The other rules still apply to it. SLOW_POLL_OK is the escape for a main-session wait on something other than an agent.
from: ident/why.md (slow_waits), ident/CLAUDE.md

## Q4
answer: No. A POLL_OK wait is still corrected. Its literal pgrep pattern is bracketed (so `x y` becomes `[x] y`), and a wait on a make run is scoped to own-make. It still gets the 90-minute ceiling and proof of life from WAIT_BOUNDED_BY_PRODUCER, and a pattern that matches its own command is refused. It is also still held to slow_waits. POLL_OK says the wait is wanted, not that its pattern is right.
from: ident/why.md (escape_still_corrects), ident/CLAUDE.md

## Q5
answer: (a) It is a file wait: every condition part reads a file, with no substitution, pipeline or output redirect. It is not refused. It is returned with run_in_background set, so it is backgrounded. (b) The `curl` condition is not a file read, so this is a busy wait (a loop whose body runs sleep) and it is refused. The guard says to run the work as a Bash call with run_in_background instead.
from: ident/why.md (file_waits, busy_waits), ident/CLAUDE.md

## Q6
answer: The loop is backgrounded and never ends, and its POLL_OK reason names a period or a report ("every 30 minutes"). That is a periodic_report, so the guard refuses it and answers with the exact CronCreate call to use instead. For `# CRON_OK: a one-off watch` with a 60 s sleep: CRON_OK opens only the periodic_reports refusal. It is meant for an event wait that the reading takes for a report. A sleeping loop is still a busy wait, so without POLL_OK it would likely still be refused, though the files do not say outright how the two combine.
from: ident/why.md (periodic_reports, busy_waits), ident/CLAUDE.md

## Q7
answer: cannot tell. The files say a polling loop spends a model turn per check, finds out late, and can wait on a pattern that never comes. They do not say why a hook was chosen over a written rule, and they do not name the original incident.
from: ident/why.md

## Q8
answer: cannot tell. The files do not record that this exemption was weighed or decided. They say only that a sleeping loop is refused and that the guard's `run_in_background` reading is part of its refusal messages. They also say file_waits is the one wait that gets backgrounded, and that the loop body running `sleep` is the poll.
from: ident/why.md

## Q9
answer: Bracketing: a literal `pgrep -f` pattern matches the shell that is searching, so its wait never ends. POLL_OK says only that the wait is wanted, not that its pattern is right, so the correction still applies. Scoping: a make target's words are the same in every tree, so a bracketed wait on one still finds another session's run. own-make counts only runs whose working directory is in the asking tree and whose first argument is make, since the shell that launched a run also names it.
from: ident/why.md (patterns_bracketed, make_waits_scoped, escape_still_corrects)

## Q10
answer: cannot tell why feature 451 added the DETACH_OK refusal, because the files do not mention 451's reasons. On the saved-pid form: the guard follows only a bare `wait $!` (with no other `&` between) or `wait %N`. `wait $P` on a saved pid is not followed, so it is refused. The guard cannot tell what the pid names. The fix is `wait $!`, or DETACH_OK for a run the call does wait on in a form the guard does not follow. The untracked_runs rule reads make and cargo alone, which is the set of runs a census found left untracked.
from: ident/why.md (untracked_runs)

## Q11
answer: Why the rule exists: the main session's wait is on an agent, and an agent gone idle is found only at the next check, so a sleep of minutes leaves it unseen that long. Why only the main session: a builder's waits are on its own runs, which notify it (the rule holds payloads with no agent_id). The 60 s figure: cannot tell. refs.json records it as POLL_CHECK_S = 60, dated 2026-12-07, with measurement null, so no measurement is recorded for it. It is a knob in pace.rs. Whether a later session may change it: the files do not say. They name the knob as the place and give a reopen trigger only for escapes above 10% of the last 50 landed tasks.
from: ident/why.md (slow_waits), ident/refs.json, ident/ident.json
