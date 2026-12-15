## How a message's length is held: a comment beside it, or a budget the rendered text is checked against (2026-11-23, 451 T170)

- **Weighed**: a comment in each hook saying how many words its message uses and naming the review that passed it, as the GM
  sketched (451 `request.md`, "The GM, 2026-11-23, on hook output length"), against a test that renders each message from
  the guard suites and holds it to a budget for its kind, a changed wording reviewed once by a check whose verdict the test
  reads by content key (451 T170's line).
- **Rejected**: the comment: it drifts from the text it describes (451 T170's plan section, its Approach).
- **Rejected**: the budgets at the 90th percentiles of the rendered wordings, 675 characters a notice and 967 a refusal:
  priced and not taken, since a baselined message was not yet known to be needed (451 T170's plan section, its item 10).
- **Taken**: the rendered text held to a budget for its kind, `NOTICE_BUDGET` 900 and `REFUSE_BUDGET` 1,800, GUESSES sized
  from the longest rendered after the cuts (why.md's `budget_by_kind`); a wording past it passing only on a review that
  ruled every word needed.
- **Reopens**: a budget found too tight: of the last 50 commits on `develop` changing `docs/records/guard-messages.tsv`,
  more than 5 (10%, a GUESS) adding a wording past its budget with an `OVER` reason.

## A list inside a message: said whole, or its first few and the command for the rest (2026-11-23, 451 T170)

- **Weighed**: every item said, as the messages did, against the first few items and `and N more:` with the command for
  the rest, or a file holding them where no command lists them (451 T170's plan section, "THE LISTS").
- **Rejected**: every item: static-runs' refusal reached a session at 7,909 characters over 25 crates and review-round's
  stale-term refusal at 10,345 over 25 candidates (measured 2026-11-23, 451 T170's plan section).
- **Taken**: the cap at `SHOWN`, 2, a GUESS, each item whole, and the whole list where the cap would not shorten it, the fix
  of the first cut's defect (three short prerequisites said as two and a `cat`), for the reasons why.md's `list_capped`
  gives.
- **Reopens**: a measurement of what a session does with a capped list's rest, none taken: the rest's command run after more
  than half of the capped messages read in the last 50 landed tasks' sessions (a GUESS; the guard log names no task, so the
  share is bounded from above, each message taken as a task).

## The list-growing messages: checked at the suites' few items, or at their worst case (2026-11-23, 451 T170, T177)

- **Weighed**: the list-growing messages held as their suites render them, at their fixtures' few items, against each one
  rendered again at many items (MODE 4's N3 in 451 T170's plan section).
- **Rejected**: the suites' renderings alone: static-runs' suite rendered its refusal at 738 characters where sessions met
  7,909 (`suite_tools/messages/worst.rs`'s header, from 451 T170's census).
- **Taken**: the eight of 451 T170's census held at `MANY`, 40, a GUESS (why.md's `worst_case_held`); 451 T177 added the
  pop-ups' batch refusal, held whole since its list is its fix command's argument, and set-down's builder-slot block; 467 T05
  added discard's worktree-removal refusal, which lists one tree's files the same capped way.
- **Reopens**: a list-growing message met past its budget: any of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` cutting a list-growing message that no worst case held.

## The knobs' record: a row of the knob table, or the ident's own files (2026-12-07, 481 T15)

- **Weighed**: `SHOWN` and `NOTICE_BUDGET` as rows of the guards' knob table (`docs/process/guards/13-knob-table.md`, at
  5657917e50, lines 25 and 26), against each moved into this ident, its value an `ident.json` entry and its constant citing
  the ident (481 T15's line; 481 plan D16, D18).
- **Taken**: the ident's files, label `GUESS`.
- **Reopens**: none measured: a knob of the guard's that no ident's `ident.json` names would be a decision of its own.

## The reopening thresholds: the data a knob's row names, or a share of the record's changes (2026-12-15, 485 T68)

- **Weighed**: the trigger as written at the move, "the data its knob row names moves a knob, or a tool citing it
  misfires", against a share of the last 50 commits changing the record, measured on the record itself.
- **Rejected**: the data a row names: it set no line past which a knob moves.
- **Taken**: the shares each entry above names in its Reopens bullet; `REFUSE_BUDGET` and `MANY`, constants no knob row
  named, written beside `NOTICE_BUDGET` and `SHOWN` in `ident.json`.
- **Measurements**:
  - `measurements/results/2026-12-15T21-05-33Z/` - of 520 recorded wordings, 83 notices (longest 833, p90 507), 416 refusals (longest 1,777,
    p90 901) and 21 blocks (longest 772, p90 701), none past its budget and none recorded with an `OVER` reason; of the last
    50 commits on `develop` changing the record (since 2026-12-08), 0 added a row past its budget or with an `OVER` reason.
