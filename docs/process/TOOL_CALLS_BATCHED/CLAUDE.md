Lookups a session knows it needs go in one message; a run of single bare reads is refused, after a free notice.

- `lookups_together`: reads, greps and fetches already known to be needed go in one message as parallel tool calls. A lookup that
  depends on another's result waits for it.
- `regions_together`: the regions of a drawn map to be looked at are cropped in one Bash call, then read together in the next turn.
- `run_refused`: a bare read alone in its turn is refused when at least 3 (the bar) of the last 6 turns were each one bare read
  (`bare_read_counted`). A message of several lookups that opens at the bar has its first call refused. No escape: send
  the lookups together; one that truly stands alone is sent again and passes, the window having been cleared.
- `bare_read_counted`: a bare read is a turn's only call, back in under 2 s, not in the background: a Grep, a Glob, a Read of
  anything but an image, or a Bash command that is no fold (`&&`, `;` or a line break in the command), heredoc, test, lint, make
  or commit run. Every other turn counts as none and ages the window. Calls under 3 s apart are one turn.
- `notice_first`: from one turn below the bar, every single-call turn that is not refused carries a notice, whatever its
  shape, folded and background ones included. It refuses nothing.
- `bar_rearmed`: a refusal clears the window and doubles the bar, to 6 at most; each call that is not a quick bare read lowers
  it by 1, so a batch lowers it once for each of its calls, to 3 at least.
- `window_per_session`: each session has a window of its own, kept under its session id.
- `wake_turns_noticed`: a wake's tool-calling turns are counted for the coordinating session alone, in a tree whose builder pool holds
  a builder's tree. A wake is a task notification, a message from the GM, a Stop hook's re-prompt or a compaction. Past 4 turns
  (`WAKE_CALLS_BAR`) one notice a wake, on a turn's first call, gives the count and asks for the reads, brief and dispatch already known
  to be needed as parallel calls in one message. It refuses nothing, so it has no escape: a wake that needs its turns goes on.
- `wake_count_logged`: at each Stop of that session the wake's kind, its tool-calling turns and its model calls go to the event log as
  one line, which `make task-time` reads.
