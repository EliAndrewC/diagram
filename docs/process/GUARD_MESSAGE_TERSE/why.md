Every character of a guard's message is read by the session it reaches, and some messages ride every call: on 2026-11-23 the
coordinator's session read 891,521 characters of guard messages and its builders' 2,057,657. So a message says what was refused
or done, what to do, and its fix command and escape in full, and no more; the length is held by a check that reads the text the
guard suites render, since a comment beside a message saying how long it is drifts from the text it describes.

- **`budget_by_kind`: a budget a kind, sized from the longest messages then needed.** A notice is read on the call it rides,
  often every call, and a refusal or a block once a fix, so a notice's budget is the tighter. `NOTICE_BUDGET` is 900 characters
  and `REFUSE_BUDGET` 1,800, both GUESSES: the longest notice the suites rendered on 2026-11-23, after that day's cuts, was 838
  characters and the longest refusal 1,777, each rounded up. A block shares the refusal's budget; its own longest that day was
  514, and no source says why it was given no budget of its own. The budget is a knob, moved by a measurement, never a target
  to defend: a message past it passes where `message-check` ruled every word of it needed, its reason recorded with the
  verdict (`OVER=`), and a wording past its budget is never baselined, since nothing then says its length is needed. The check
  holds only what a guard suite renders (and `worst_case_held`'s cases): a message no suite case renders is never held, so a
  guard that adds or changes a message gives it a suite case that renders it.
- **`list_capped`: a list says a few items and where the rest are.** A message that grew with a list reached a session at many
  times its budget: static-runs' refusal at 7,909 characters over 25 crates, review-round's stale-term refusal at 10,345 over
  25 candidates, blocked-fetch's attempts notice at 6,077 over one URL's earlier attempts (measured 2026-11-23 over the
  coordinator's transcript and its subagents'). `SHOWN` is 2, a GUESS: three of the longest items measured that day,
  review-round's candidates at about 385 characters and a prerequisite's at 511, put those refusals past their budget; what a
  session does with the rest is unmeasured. The rest is named by a command that prints it; where no command lists it, every
  item is written to `<git common dir>/l7r-lists/<key>.txt`, keyed by the items' SHA-256 so two sessions writing one list
  write one file, and the message names its `cat`. An item is never cut, since it may end in its own fix command. A cap that
  would not shorten the list says every item, since it would only hide them (three short prerequisites were once said as two
  and a `cat`). The pop-ups' batch refusal is never capped: its list is its fix command's argument, so a capped list would
  leave a command that does not run.
- **`worst_case_held`: a list-growing message is checked at many items.** The suites render each such message at the few items
  their fixtures hold, and sessions met it at many: static-runs' refusal rendered at 738 characters by its suite and met at
  7,909. So each is rendered again at `MANY` items, 40, a GUESS past `SHOWN` many times over (the longest lists measured on
  2026-11-23: 34 finding ids in one prerequisite, 25 crates, 25 candidates), each item as long as the longest the transcripts
  showed of its kind, and static-runs' at every crate of the tree, its list's real bound. The set is a census of 2026-11-23:
  every wording of the coordinator's transcript and its subagents' whose longest rendering was past 600 characters and 1.5
  times its shortest, confirmed from its source as joining a collection - eight - with the pop-ups' batch refusal, set-down's
  builder-slot block and discard's worktree-removal refusal added since. A message that comes to grow with a list after the
  census is held only once it is added here. A worst case's kept list is written under the common git directory, as a
  session's is; the worst cases are checked in the tree that holds the record, and a check of one guard's suite holds that
  guard's worst cases alone.
