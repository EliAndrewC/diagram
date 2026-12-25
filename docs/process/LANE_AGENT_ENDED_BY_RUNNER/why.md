A headless agent does not always leave when it is done. A Stop hook on the host waits, where a turn ends with background work in flight,
and holds the process open for minutes or hours; and one that cannot reach its API retries in silence and never ends. The runner learns
of an agent by its process ending, so either kind keeps a builder's place, and its tree, with nobody at work. The hook is the user's own
and is not changed from here, so the runner that started the agent ends it.

- `final_message_is_its_end`: nothing of a builder's work comes after its final message, and the transcript is the one record of it while
  the process lives, since `claude -p` writes its output only as it exits.
  - `FINAL_S`, 30 s (`LANE_FINAL_REAP_S`), is a GUESS set beside a measurement: the longest a Stop hook took to send a builder back to
    work was 10.1 s. A builder sent back has a newer line after its message, so the message no longer reads as its last.
  - A builder that stops at its context cap may say no `STATE:`, so its handoff stands in for it. One that closes its turn with neither is
    not known to be finished, and `silent_ended` takes it.
  - A hand-in is left because one cut half way leaves its tree half handed in. A hung one is `silent_ended`'s, whose bound is finite.
  - It covers the builders alone. Why a reviewer's final message is not read so is unexplained, no source giving a reason.
- `done_work_ends_it`: the work is read from its record, the reply, the hand-in or the batch's end that the runner reads already.
  - `REAP_S`, 900 s (`LANE_AGENT_REAP_S`), is a GUESS: a builder writes its report and final message after its hand-in, and any agent its
    message after its reply, so an end at once would cut them. It is inside the hour a runner idles, so the runner that saw the work end is
    still there.
  - A report counts only where it says the builder stops, with its checks and its commit not left open, because
    builders put a draft on file while their checks still run.
  - A fix-up builder outlives its batch until its hand-in is answered, since a late one is still taken.
  - A withdrawal frees the tree at once, so its builder has no grace: it would live on in a tree handed out again.
    The code waits for the builder's own report all the same, which falls short of the end at once that was
    asked for; no source gives a reason. Until then the tree is safe, since a handout passes over one whose builder lives.
- `own_make_holds_end`: a check waiting for a build slot is work, however long the machine is busy, and a hung one would hold the tree for
  good. `CHECKING_S`, 5,400 s, is a GUESS set beside a measurement: of 1,638 checks one ran longer (the runs of
  2026-12-12 to 12-19, in this decision's `measurements.jsonl`). The check is ended with its builder,
  because the next builder's same command would wait on the same hung run.
  - It covers run-list builders alone, because theirs is the end read from a report. A fix-up builder's is read from its commit or its
    answered hand-in, so its report brings no end to hold.
- `silent_ended`: a builder at work writes its transcript at every call, so its longest quiet is one foreground call.
  - `SILENT_S`, 600 s (`LANE_RUN_SILENT_S`), is a GUESS: the 600 s of the agent-stall report, taken over. It clears the 180 s at which the
    harness moves a call to the background. `MAKING_S`, 600 s more, is a GUESS from the longest a guard lets a builder's foreground `make` run. `HANDING_IN_S`, 1,800 s more, is a GUESS of three
    times that, a hand-in's steps writing no transcript.
  - The quiet is counted from the launch where that is later, so an older builder's files in the same tree never read as this one's.
  - It ends the finished too: a builder that closed its turn and lives on is as quiet as a hung one, and nothing in the quiet tells them
    apart. So these bounds and `final_message_is_its_end`'s are weighed together: were that one longer, a finished builder would be ended
    here, and its work briefed again.
  - A live `make` lengthens this bound and does not lift it. A builder waiting on a check asks for it again every few minutes, and each
    ask writes its transcript, so only one that has stopped asking meets the 1,200 s, however long its `make` has still to run.
  - The builder the correctness tier starts for a red merge's repair is not covered, nor is a reviewer, though either can hang on its API.
    No source says why: the outage that brought the rule hung builders alone.
- `silent_work_briefed_again`: the edits in the tree are good, so the work goes on where it stood. `RESTARTS`, 2, is a GUESS: an outage
  longer than three bounds, half an hour, is the session's to see.
- `term_then_kill`: `claude -p` ends at once on TERM, so `KILL_S`, 60 s, a GUESS, bounds the one that does not. Every process under the
  agent is sent the signal because the hook's waiter is one of them. Why an agent that outlives the KILL is let be is unexplained.
