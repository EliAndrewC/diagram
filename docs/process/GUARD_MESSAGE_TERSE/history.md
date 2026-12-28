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
- **Taken**: the eight of 451 T170's census held at `MANY`, 40, a GUESS (why.md's `worst_case_held`); each message added
  since is weighed in an entry of its own below.
- **Reopens**: a list-growing message met past its budget: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) cutting a list-growing message that no worst case held.

## Set-down's blocks: its open-task blocks at their worst case, or its builder-slot block (2026-11-23, 451 T177)

- **Weighed**: set-down's open-task blocks held at their worst case, as 451 T177's line asked ("set-down's open-task blocks
  once T174 brings them to the check", among "the two list-growing messages T170 left"), against holding its builder-slot
  block there and leaving the open-task blocks to the suite's renderings (`suite_tools/messages/worst.rs`'s header, written
  by 451 T177's commit e07af84ec9).
- **Rejected**: the open-task blocks at their worst case: each names one task, its title cut at 80 characters, so its length
  is bounded with no list in it, and the suite's renderings stand for it (`worst.rs`'s header); T177's line counted them
  list-growing before T174 brought them to the check.
- **Taken**: the builder-slot block at `MANY`, its list the running builders, each a bundle's tasks (`worst.rs`'s header), the
  list `worst_case_held` covers.
- **Reopens**: an open-task block met past its budget: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) cutting a set-down open-task block for its length.

## The pop-ups' batch refusal: its list capped as any list's, or said whole (2026-11-23, 451 T177)

- **Weighed**: the batch refusal's pop-up list capped at `SHOWN` with the command for the rest, as every other list, against
  the whole list said and held at its worst case, `MANY` pop-ups (451 T177's line).
- **Rejected**: the cap: its list is its fix command's argument, `make modal-bundle KIND=` (451 T177's line), so a capped list
  leaves a command that bundles only the pop-ups shown.
- **Taken**: the list said whole, held at `MANY` pop-ups each as long as the longest the transcripts showed (why.md's
  `list_capped`; `worst.rs`'s header: 34 characters, 24 the most named in one refusal, measured 2026-11-23).
- **Reopens**: the whole list past its budget: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) cutting the batch refusal or recording it with an `OVER` reason.

## Discard's worktree-removal refusal: as its suite renders it, or at its worst case (2026-12-01, 467 T05)

- **Weighed**: the refusal 467 T05 added, of a `git worktree remove` of a tree holding uncommitted files, held as discard's
  suite renders it, against held at its worst case beside discard's checkout refusal. 467 T05's line names no worst case; its
  commit ca5f3dd922 made the addition ("Added to the worst-case census (nine to ten)").
- **Rejected**: the suite's renderings alone: the refusal lists one tree's uncommitted files, a list as long as the tree's
  changes, the same capped way as the checkout refusal the census held (`worst.rs`'s header).
- **Taken**: held in `worst.rs` at `MANY` files beside the checkout refusal (commit ca5f3dd922; 470 T09's test names it a
  worst case on 2026-12-01).
- **Reopens**: the worktree-removal refusal past its budget: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) cutting it or recording it with an `OVER` reason.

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

## The reopening thresholds: the data a knob's row names, or a share of the record's changes (2026-12-15, 485 T68)

- **Weighed**: the trigger as written when 481 T15 moved the knobs into this ident, "the data its knob row names moves a knob, or a tool citing it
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

## Ledger-owed's and blocked-fetch's notices: one item, or `SHOWN` (2026-11-23, 451 T170)

- **Weighed**: ledger-owed's commit notice and blocked-fetch's attempts notice capped at one item, against `SHOWN`, 2, as
  every other capped list (451 T170's plan section: ledger-owed's notice "the count, the first row and `make ledger-owed` for
  the rest", blocked-fetch's "one attempt and `make attempts URL=`", beside THE LISTS' "first two items").
- **Rejected**: `SHOWN`: no source gives a reason; 451 T170's plan section and its commit a231b80c2c set the one item
  (`listed::capped_n(tried, 1, ...)` in `blocked_fetch_hooks.rs`, `reviews ledger-owed --brief`) and say only the length cut,
  ledger-owed's notices 206,898 to 69,294 characters and one URL's attempts from 6,077 (measured 2026-11-23).
- **Taken**: one item in those two notices, the rest by the command (why.md's `list_capped`).
- **Reopens**: either notice found to need its second item: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) changing either notice's shown item count.

## A message no suite renders: a census of `protocol::keep`'s call sites, or a suite case owed (2026-12-01, 470 T09)

- **Weighed**: where a message built in Rust with no suite rendering is caught, as 470 T09's line asked: "a census of
  protocol::keep call sites against the store, or the brief's rule that a new wording gets a suite case".
- **Rejected**: the census: a new check, and a message's text is built from parts no call site shows whole (470 T09's commit
  f346f12aae, its Decisions list).
- **Taken**: the rule that a guard adding or changing a message gives it a suite case that renders it (then
  `scripts/container/builder-brief.md`, now `scripts/container/builder/common.md`), `make guard-messages SUITE=` saying the
  rule when the suite renders nothing (commit f346f12aae); the fix of the limit `budget_by_kind` and `review_owed` share
  (why.md).
- **Reopens**: a message reaching sessions unheld: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) recording a wording first rendered by a suite case added after its guard's
  message changed.

## The one-line repeat of a standing block placed here (2026-12-25, S89)

- **Weighed**: this ident, `SESSION_SET_DOWN_CHECKED` or `LIVE_RUN_NOT_ABANDONED` for the general form in
  `rust/guard/shared/base/src/once.rs` (451 T171), which no card stated.
- **Taken**: this ident, `repeat_shortened`: it bounds what a message costs the session that reads it, whichever guard sends it. No
  behavior changed.
- **Rejected**: `SESSION_SET_DOWN_CHECKED`: its `said_once` is silent on a repeat since 451 T183, one guard's own choice.
- **Rejected**: `LIVE_RUN_NOT_ABANDONED`: it uses the form and does not decide it.
- **Reopens**: a session that acted wrongly on a one-line repeat because it no longer held the full text.

## A wording changed by a name alone: reviewed as any other, or carrying the old verdict (2026-12-25, S1282)

- **Weighed**: `review_owed` for a message whose only change is a renamed file, guard or path, after 500 T39: one stale name took
  15 wordings of two guards through four message-checks, the second failing all 15 on words that stood before, about 32 of the
  task's first 47 minutes (2026-12-24 01:12Z to 01:45Z).
- **Taken**: no review and no trim: `review_owed`'s verdict carried from the old key, by the two `VERDICT` forms the record takes
  already. A trim is owed where the guard's behavior or the message's sense changes.
- **Rejected**: masking a relative path in the key, so that a rename makes no new key: two messages differing by one path would
  share a verdict (why.md's `review_owed`), and a guard's name in the text is no path.
- **Rejected**: every changed wording reviewed, as before: the reviewer reads the text alone and cannot say whether a name is right.
- **Reopens**: the carried row used for more than a name: more than 0 of the last 50 commits on `develop` changing
  `docs/records/guard-messages.tsv` (a GUESS) recording a `name alone` row whose text differs from its old key's by another word.

## What the firing-log suite renders: reviewed as any suite's, or kept out of the store (2026-12-26, S1462)

- **Weighed**: a further attempt after S1282, not enough because it carries a verdict to a renamed wording by hand, a row a key, and
  here a second suite rendered standing messages under its own fixture's names: `test-guard-log.sh` (523 T47) drives every guard and
  owed a review for 17 of its 72 wordings, red at the develop-to-main promotion (`make guard-messages SUITE=guard-log`, 2026-12-26).
- **Taken**: `review_owed` leaves that suite out: its renderings go to a corpus of its own run, and its last case
  asserts it. The one message it alone rendered, the guard-file refusal of a marker with no reason, has a case in its own suite now. A later
  message that `test-guard-log.sh` alone renders is held by nothing.
- **Rejected**: the payloads of the guards' own suites copied into it: they match only until either side changes.
- **Rejected**: 17 reviews recorded: each new case or changed payload would owe another, of words already ruled on.
- **Reopens**: a message found that `test-guard-log.sh` alone renders (above 0).

## The wordings left red by moved folders: carried, or their key made blind to a path (2026-12-28, S1988)

- **Weighed**: a further attempt after S1282, not enough because a hand applies its form a key at a time and it swept no wording
  already red: 17 were counted over five guards on 2026-12-26 (S109, S1985).
- **Taken**: `review_owed` as it stands. Three coordinator-hooks wordings carry their old `BASELINE`, each proved by recomputing its old key
  with the old path put back; the 17th, static-runs-hooks' refusal, was a rewording and no name alone, so it was cut and reviewed. 68 rows
  no suite rendered were pruned. No behavior of the rule changed.
- **Rejected**: masking a relative path in the key, for S1282's reason: two messages differing by one path would share a verdict.
- **Reopens**: a third sweep of wordings red by a moved path alone, over 10 of them (a GUESS).

## Who has a new wording reviewed: each builder, or validation once for all (2026-12-28, S2277)

- **Weighed**: `review_owed` asked in each builder's tree since 470 T09, or of the batch at validation. No further attempt at a
  trouble tried before: S1282, S1462 and S1988 cut which wordings owe a review, never where it is asked. The step was refused by its reader (S2256).
- **Taken**: validation. `make guard-messages SUITE=<guard>` in a builder names an unread wording and is no red for it, nor for another
  suite with no rendering at the tree's content, which had made builders run a second suite: 104 of 187 reds in three days (`measurements/2026-12-28/s2277-suite-runs/results.md`). The batch's fix-up sends one `message-check`.
- **Rejected**: the whole step out, as its reader asked. That verdict rested on promotion running a changed guard's suite, which it has not since
  2026-12-21 (`check-tier-checks` is `rust-changed`), and validation has been off since 2026-12-22, so the suite would run
  nowhere, and 25 runs of those two days were red on a suite. S1686 puts it back at promotion, and S2462 then takes the builder's run out.
- **Reopens**: a batch of validation that a wording's review alone stops after its one fix-up; or S1686 landed.

## The fifteen costliest messages: cut to their fix and escape, or left within their budget (2026-12-28, S137)

- **Weighed**: `budget_by_kind` bounds a message's length and asks for no less, so fifteen messages well inside it cost 641k weighted
  tokens a day (494 T15, `ranking.txt`). No further attempt at a trouble tried before: 451 T170 set the budget, and no entry cut these.
- **Taken**: each keeps what was refused, its fix command and its escape with the reason's floor, and names its rule's ident where an
  explanation stood. The changed format strings fell from 8,085 characters to 6,093 (25%, 2026-12-28), about 140k weighted tokens a day by T15's
  counts, an estimate. The budget did not move.
- **Rejected**: T15's texts as they stood, estimated at 200k: they dropped the floor, so a short reason is refused a second time, and commands
  the guards have let through since.
- **Rejected**: a lower budget: the 1,800 characters are needed by other messages.
- **Reopens**: the same call sent again unchanged after more than 3% of these refusals (1.0% over 2026-12-15 to 12-24), a GUESS.

## A message's explanation: left to the reviewer's taste, or said by its rule's ident (2026-12-28, S140)

- **Weighed**: a further attempt after S137, not enough because it cut fifteen messages by hand and left the reviewer that had passed them as it was.
- **Taken**: `why_by_ident`, `message-check`'s to hold, and by it every costly message whose words are this repository's and were not cut since: about
  25 in 21 files, their format strings 20% shorter, about 299k weighted tokens a day of 2,122k
  (`measurements/2026-12-28/s140-message-words/results.md`), an estimate. Validation reviews the new wordings.
- **Rejected**: a review of each costly message as it stood, the wave as first filed: 123 now pass its break-even, about 1.8M tokens of reviews that change no word themselves.
- **Rejected**: the ident in every message: some 40 characters, it costs a notice more than the explanation it replaces.
- **Reopens**: a reworded refusal sent again unchanged after more than 3% of its firings (0.1% over 2026-12-24 to 12-27, archive-first's apart), a GUESS.
