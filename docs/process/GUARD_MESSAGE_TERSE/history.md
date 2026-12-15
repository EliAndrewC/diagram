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
  pop-ups' batch refusal (why.md's `list_capped`) and set-down's builder-slot block, its open-task blocks, which T177's line
  named, growing with no list (`suite_tools/messages/worst.rs`'s header); discard's worktree-removal refusal of 467 T05 was
  held there beside its checkout refusal (`worst.rs`'s header; 470 T09's test names it a worst case on 2026-12-01).
- **Reopens**: a list-growing message met past its budget: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) cutting a list-growing message that no worst case held.

## The pop-ups' batch refusal: its list capped as any list's, or said whole (2026-11-23, 451 T177)

- **Weighed**: the batch refusal's pop-up list capped at `SHOWN` with the command for the rest, as every other list, against
  the whole list said and held at its worst case, `MANY` pop-ups (451 T177's line).
- **Rejected**: the cap: its list is its fix command's argument, `make modal-bundle KIND=` (451 T177's line), so a capped list
  leaves a command that bundles only the pop-ups shown.
- **Taken**: the list said whole, held at `MANY` pop-ups each as long as the longest the transcripts showed (why.md's
  `list_capped`; `worst.rs`'s header: 34 characters, 24 the most named in one refusal, measured 2026-11-23).
- **Reopens**: the whole list past its budget: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) cutting the batch refusal or recording it with an `OVER` reason.

## A check of one guard's suite: every guard's worst cases, or that guard's alone (2026-12-01, 470 T09)

- **Weighed**: `make guard-messages SUITE=<guard>`, the first tier's check of one guard's renderings (470 T09's line), holding
  every worst case of `worst.rs` as the full check does, against holding that guard's alone (`--only=<guard>`).
- **Rejected**: every worst case: another guard's unreviewed worst case, discard's of 467 T05 on 2026-12-01, would be owed by
  the builder who changed this one (the test `a_check_of_one_guard_holds_that_guard_s_worst_cases_alone`).
- **Taken**: that guard's worst cases alone; the full `make guard-messages` and `make hooks-test` still hold every one (why.md's
  `worst_case_held`).
- **Reopens**: a worst case a guard's check let through: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) recording a worst case's review the full check owed after the guard's own check
  passed.

## The knobs' record: a row of the knob table, or the ident's own files (2026-12-07, 481 T15)

- **Weighed**: `SHOWN` and `NOTICE_BUDGET` as rows of the guards' knob table (`docs/process/guards/13-knob-table.md`, at
  5657917e50, lines 25 and 26), against each moved into this ident, its value an `ident.json` entry and its constant citing
  the ident (481 T15's line; 481 plan D16, D18).
- **Rejected**: a row of the knob table: the table's part went with `docs/guards.md` (481 FR-005, plan D16), its knobs each into
  the ident of the decision it serves (481 FR-011, plan D18).
- **Taken**: the ident's files, label `GUESS`, this being the decision `SHOWN` and `NOTICE_BUDGET` serve (481 T15's line).
- **Reopens**: a knob serving two decisions at once, one value no single ident's `ident.json` holds: none on 2026-12-15.

## The reopening thresholds: the data a knob's row names, or a share of the record's changes (2026-12-15, 485 T68)

- **Weighed**: the trigger as written at the move, "the data its knob row names moves a knob, or a tool citing it
  misfires", against a share of the last 50 commits changing the record, measured on the record itself.
- **Rejected**: the data a row names: it set no line past which a knob moves, where a Reopens threshold is a share of a recent
  window (`docs/process/process-format.md`'s `task_share_thresholds`, 483 T14, spec US7 scenario 1).
- **Taken**: the shares each entry above names in its Reopens bullet.
- **Reopens**: the record no longer readable for a share: `docs/records/guard-messages.tsv` no longer kept, or its rows no
  longer carrying the `OVER` reason the first entry's share counts.
- **Measurements**:
  - `measurements/results/2026-12-15T21-05-33Z/` - of 520 recorded wordings, 83 notices (longest 833, p90 507), 416 refusals (longest 1,777,
    p90 901) and 21 blocks (longest 772, p90 701), none past its budget and none recorded with an `OVER` reason; of the last
    50 commits on `develop` changing the record (since 2026-12-08), 0 added a row past its budget or with an `OVER` reason.

## The review a changed wording owes: a rule of this card, or of another ident (2026-12-15, 485 T113)

- **Weighed**: the review `suite_tools/messages.rs`'s `owes` holds each new or changed wording to, with its two ways out (a
  second review failing on brevity alone, and a BASELINE), cited bare to this ident by 485 T68 since no rule of the card named
  it, named here as a rule of its own, against ruling it another ident's (485 T113's line).
- **Rejected**: another ident's: no other ident's card or decision names `message-check` or the guard-messages record, and the
  review is held by the same check, keyed by the same wording, as `budget_by_kind`'s length, its escape that review's verdict.
- **Taken**: `review_owed`, for the reasons why.md's `review_owed` gives, its break-even 31,680 characters a key from 451 T177's
  plan section (measured 2026-11-23) and its brevity exit the round arbiter's ruling on `ask:guard-wordings-sleep-and-slot`
  (451 T177); `owes`, the second review's and the baseline's code and the builder's first-tier step in
  `scripts/container/builder/common.md` (470 T09) cite it.
- **Reopens**: the review costing more than it finds: of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv`, more than 25 (half, a GUESS) recording a BASELINE, or a PASS on a first review that
  changed no word.
