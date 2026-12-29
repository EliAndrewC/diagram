Every character of a guard's message is read by the session it reaches, and some messages ride every call: on 2026-11-23 the
coordinator's session read 891,521 characters of guard messages and its builders' 2,057,657. So a message says what was refused
or done, what to do, and no more (`budget_by_kind`), its fix command and escape kept whole, since a session acts on them as
written; the length is held by a check that reads the text the guard suites render.

- **`budget_by_kind`: a budget a kind, sized from the longest messages then needed.** A notice is read on the call it rides,
  often every call, and a refusal or a block once a fix, so a notice's budget is the tighter. `NOTICE_BUDGET` is 900 characters
  and `REFUSE_BUDGET` 1,800, both GUESSES: the longest notice the suites rendered on 2026-11-23, after that day's cuts, was 838
  characters and the longest refusal 1,777, each rounded up. A block shares the refusal's budget; its own longest that day was
  514, and no source says why it was given no budget of its own. A message past its budget passes where `message-check` ruled
  every word of it needed, its reason recorded with the verdict (`OVER=`), and a wording past its budget is never baselined,
  since nothing then says its length is needed.
- **`review_owed`: a changed wording is read once by a reviewer, whatever its length.** A budget holds a message's length alone;
  whether its words lose what its reader needs or carry words it can spare is `message-check`'s to judge, so a wording within
  its budget owes the review too. The review is keyed by the wording, its absolute paths, ids and numbers masked and a line the
  guard quotes from the session's own message, so a fixture's path, a count or a quoted line does not owe it again; a relative
  path stays in the key, masked only in the record's head, so two messages differing by one keep two keys; and a verdict is
  never undone: a changed text is a new key. A second review that faults brevity alone, fidelity passing, ends the loop and the
  text stands: two reviews of one wording had reversed each other on the same words, so brevity past that is a reviewer's taste.
  A BASELINE is taken where the review costs more than the wording costs the sessions that read it: one review is 31,680
  characters, a `message-check` dispatch's 14.4k tokens read at 2.2 characters a token (the median over 703 guard refusals
  builders read), both measured 2026-11-23. The check asks only that a baseline's reason hold a number, never that the number is
  right, and refuses one past its budget.
  It is asked once for all at validation, since an unread wording breaks nobody on `develop`: asked of each builder it took 531 and 122
  minutes on 2026-12-26 and 27, 80 runs red on a wording alone
  (`docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-28/s2256-standing-steps/results.md`). What is lost: another than its author mends it.
  A wording whose only change is a name or a path says what it said, and whether the new name is right is settled by the search
  that found the old one, which a reviewer reading the text alone cannot do; so it carries the old wording's verdict. Sent to
  review, it is judged whole and faulted on words that stood before, and the guard's other messages are trimmed after it. A longer name that
  takes the text past its budget changes none of that, so it is carried too, as a `PASS` whose `OVER` says so, a `BASELINE` past its
  budget being refused; an old `FAIL` holds no verdict to carry. Nothing
  checks that a name was the only change: the record's `BY` names the old key, so a reader can compare the two. The check still
  refuses the new key until that row is written, and its printed fix names the review alone.
  Neither `budget_by_kind` nor `review_owed` holds or reviews a message that no
  guard-suite case renders (`worst_case_held`'s cases apart), and the fix of that shared limit is that a guard which adds or
  changes a message gives it a suite case that renders it (history.md's entry on a message no suite renders).
  `tests/hooks/test-guard-log.sh` counts as no such case: it drives every guard to read the log, under fixture names of its own.
- **`why_by_ident`: why a rule stands is in its decision, one name away.** Told in the message it is paid for at every firing and in
  every turn that carries it after. A length budget asks nothing of a message under it, and the reviewer, told only to spare words, had
  passed or baselined the fifteen costliest, seven of which still explained themselves. A reason's floor is no explanation: without it a
  short reason is refused a second time.
- **`list_capped`: a list says a few items and where the rest are.** A message that grew with a list reached a session at many
  times its budget (history.md's entry on a list inside a message gives the longest two), blocked-fetch's attempts notice at
  6,077 characters over one URL's earlier attempts among them (measured 2026-11-23 over the coordinator's transcript and its
  subagents'). `SHOWN` is 2, a GUESS: three of the longest items measured that day, review-round's candidates at about 385
  characters and a prerequisite's at 511, put those refusals past their budget; what a session does with the rest is unmeasured.
  Ledger-owed's commit notice and blocked-fetch's attempts notice show one item where the rest show two, set so
  with no reason given (history.md's entry on them). The rule covers what reaches a session unasked - a hook's message, and a
  gate command's report a hook quotes, as ledger-owed's and the stale-term list are; a command a session runs by hand (`make
  stale-terms`, `make attempts`, `make ledger-owed`) is the rest the cap names, so it prints every item. The rest is named by a
  command that prints it; where no command lists it, every item is written to `<git common dir>/karo-lists/<key>.txt`, keyed by
  the items' SHA-256 so two sessions writing one list write one file, and the message names its `cat`; where that file cannot be
  written, every item is said, since a `cat` of no file would lose the rest. An item is never cut, since it may end in its own
  fix command. A cap that would not shorten the list says every item, since it would only hide them. The pop-ups' batch refusal
  is said whole: its list is the argument `make modal-bundle KIND=` bundles (history.md's entry on it).
- **`worst_case_held`: a list-growing message is checked at many items.** Such a message's length grows with its list, and a
  suite renders it at the few items its fixtures hold, so a suite's rendering says nothing of the length a session meets. So
  each is rendered again at `MANY` items, 40, a GUESS past `SHOWN` many times over (the longest lists measured on 2026-11-23:
  34 finding ids in one prerequisite, 25 crates, 25 candidates), each item as long as the longest the transcripts showed of its
  kind, and static-runs' at every crate of the tree, its list's real bound. The set is a census of 2026-11-23: every wording of
  the coordinator's transcript and its subagents' whose longest rendering was past 600 characters and 1.5 times its shortest,
  confirmed from its source as joining a collection - eight; the cut's reason is unexplained. The pop-ups' batch refusal,
  set-down's builder-slot block and discard's worktree-removal refusal were added since, each weighed in history.md. A message that comes to grow with a
  list after the census is held only once it is added here. A worst case's kept list is written under the common git
  directory, as a session's is; the worst cases are checked in the tree that holds the record, and a check of one guard's
  suite holds that guard's worst cases alone, the full check every one (history.md's entry on a check of one guard's suite).
- **`repeat_shortened`: a standing block would cost its whole text at every Stop.** The full text returns where the session may no longer
  hold it: a compaction, a clear or a resume may drop it, and after a Stop that passed the first may be hours back. The short form
  saves words and must never cost a refusal, so a session with no id, or a record that cannot be read, hears every block in full.
  The 8 words (`WORDS`, a GUESS) only name the block. A guard that would rather be silent on a repeat asks the same record and says
  so in its own decision, as `SESSION_SET_DOWN_CHECKED.said_once` does.
