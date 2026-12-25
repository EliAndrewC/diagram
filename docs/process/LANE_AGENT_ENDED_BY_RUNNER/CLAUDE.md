An agent the lane's runner started is ended by it once its work is done, or once it has stood silent at it

- `final_message_is_its_end`: a builder whose final message has stood 30 s in its transcript is ended, its process still alive. The
  message closes its turn, is newer than its launch, and holds a line opening `STATE:`; without one it counts where the session's handoff
  is on file. A hand-in running under the builder is left to end first.
- `done_work_ends_it`: any such agent, a reviewer too, is ended 900 s after the later of its work's end and its output's last write. The
  work has ended when its reply or hand-in is recorded, its report says it stops and why, its batch ended (for a
  fix-up builder, once its hand-in is answered too), or its output is written. A report that says neither is a draft and ends nothing. A
  run-list builder whose task was withdrawn is ended as soon as its own report is written; with none, it is ended as any other builder is.
- `own_make_holds_end`: a live `make` of a run-list builder's own holds the end its report brings for 5,400 s from the `make`'s start.
  Past that both are ended, whatever the report says.
- `silent_ended`: a run-list or fix-up builder whose transcript, its subagents' with it, has stood unwritten 600 s is ended; 1,200 s while
  a `make` runs under it, 2,400 s while a hand-in does. This bound holds with a report on file or without: `own_make_holds_end` holds back
  the report's end alone, so the bound that runs out first ends the builder.
- `silent_work_briefed_again`: that work is briefed again in the tree it held, its edits kept: a run-list task as any builder's that stopped
  short (`POOL_TREES_KEPT_BUSY.runner_dispatches`); a fix-up's repair at most twice a batch, after which the session is woken.
- `term_then_kill`: an end is TERM to the agent, its group and every process under it, KILL 60 s on, then nothing more; each is a `reap`
  move of the lane's log saying why.

No escape. An end that comes too soon loses no edit: the tree is left as it stood.
