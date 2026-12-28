## An escape is a use of the token, not a mention (169 T02 to T05, 2026-08-30)

- **Weighed**: each guard finding its token anywhere in the command, against one shared reader that knows a use. A search for
  `MEASURE_OK` was logged as an escape and cleared the guard's state, and all six escapes then on record for that guard were mentions
  (169 research R1).
- **Taken**: `used_not_mentioned`. `why.md` has the reasons.
- **Taken**: `prompt_excepted`, for the prompt of a paired review. `why.md` has the reason.
- **Reopens**: a mention that opened a guard or cleared its state, once.

## An escape owes a reason, and its record (170 T02 to T05, 2026-08-30)

- **Weighed**: some escapes passing unrecorded and unexplained, against a reason and a record for every one. The GM asked for the
  second, so that it can be told later whether an escape is abused or used as meant: `specs/170-escapes-with-reasons/request.md`.
- **Taken**: `reason_floor` and `escape_recorded`, for command, edit, environment and `make` tokens alike, and for the prompt that
  `prompt_excepted` covers.
- **Rejected**: a floor of 15 characters, the first draft's. It would refuse `CI is down`, ten characters and a good reason, and it was
  justified by a rule already retired (170 FR-001).
- **Rejected**: checking the record token by token. `GUARD_EDIT_OK` was let through in two places and recorded in one, so such a check
  would have passed (170 FR-002).
- **Reopens**: reasons that meet the floor and say nothing, in more than 5 of the last 50 landed tasks (a GUESS), bounded from above,
  each such escape taken as a task of its own.
- **Measurements**:
  - `measurements/results/2026-12-24T08-36-46Z/`: 27,939 escapes from 2026-11-24 to 2026-12-24, and 1,271 tokens refused for want of a
    reason, 1,195 of them `APPROACH_WHY`, whose rows are a test's. The log holds other tests' rows too, so each count is a bound from
    above.

## The exception reaches other agents' prompts (f572825311, 2026-09-12; 249 FR-004, 2026-09-14; 481 T09, 2026-12-07)

- **Weighed**: `ESCALATION_OK`, and then `REVIEW_ROUND_OK`, looked for in a dispatch prompt by the reader for commands, against finding
  the token anywhere in the prompt, as the paired review's branch did.
- **Taken**: `prompt_excepted` for both, on the paired review's ground. 481 T09 then wrote the exception for an agent's prompt of any
  kind. No ruling is recorded for that wider wording. `why.md` has the reason.
- **Taken**: a mention of `ESCALATION_OK` in a prompt is a use, as `prompt_excepted` has it. 516 T47, still open, counts such a mention
  as a fault beside the missing reason, and no ruling has changed the rule to match. The missing reason is a fault under `reason_floor`.
- **Reopens**: a review prompt that only mentions `ESCALATION_OK` and switches the filter off, once.

## The escape written before a search (490 T58, 2026-12-18)

- **Weighed**: a refusal printed `PLAN_READ_OK="<reason>"` as its escape, and the same command with it was refused again, since the
  reader dropped everything in a search. Either the reader keeps an assignment that stands before the search, or the refusal prints
  the trailing form.
- **Taken**: the reader keeps the assignment, under `used_not_mentioned`; `why.md` has the reason.
- **Rejected**: changing the refusal to print the trailing form, which would have mended that one refusal, where the shared reader
  mends the form for every guard (490 T58's plan, "Why this and not the trailing form printed", in
  `specs/490-task-procedures-by-kind-2/archive/plan-done/004-T58-T58.md`).
- **Reopens**: an escape typed as a refusal prints it and refused again, once.

## The bypasses read at a feature's close (the GM, 2026-08-24; 496 T09, 2026-12-19)

- **Weighed**: when Spec Kit was retired, whether this rule of the GM's was still wanted. It stood in the constitution and in one
  unused template, both being deleted, and nothing asked for it (row VI-19 of 496's inventory).
- **Taken**: `record_read_at_close`, kept and moved to this decision; `why.md` has the reason.
- **Reopens**: a diagram feature closed with an unjustified escape in its span that nobody remarked on, once.

## The code short of the decision (522 T58, 2026-12-24)

- **Weighed**: at the conversion, whether to write down what the code does or what was decided, where `why.md` found them to differ;
  and at the close-out (drift run 1), the code brought to the text, against the text to the code. What the code does is under those
  rules in `why.md`.
- **Taken**: the text stands under `reason_floor`, `escape_recorded`, `used_not_mentioned` and `prompt_excepted`, and the code is to
  follow (523 T51 to T54): no ruling changed the decision, so a difference in the code or in the guards' guide is a fault there.
- **Rejected**: the text brought to the code: it would accept what the faults do: a guard's author is told that only pair may read a
  token in a prompt as prose; a bare or merely mentioned `ESCALATION_OK` lets a review's findings reach the GM unfiltered, and the
  audit cannot say why; a bare or merely mentioned `PAIR_OK` lets a review run with no green gate, and the audit cannot say why; a
  wrong write passes: a bare token is honored on the words of a quoted mention before it, and those words are logged as the reason;
  a wrong write passes: a token with no reason opens the guard whenever two more words follow it on the line, and shell text is
  logged as the reason; a wrong write passes: a longer token meant for one guard also opens the guard whose token's letters it
  contains.
- **Reopens**: a ruling that one of these escapes needs less than the others; or an escape typed in good faith with a true reason, and
  refused because the token was read only where it is used, by its whole name, or with its reason ending at a shell operator, once.
- **Reopens**: a guard other than pair is found where reading a token anywhere in an agent's prompt lets a mere mention through and
  the GM limits the exclusion to pair's dispatches (523 T51); review dispatches carrying `ESCALATION_OK` with a sound reason in free
  prose are refused because no reader can find where that reason begins and ends (523 T52); one-sided reviews that `PAIR_OK` rightly
  opened are shown to be explained in full by the dispatch itself, so that asking a separate reason only turned sound reviews away
  (523 T53); commands are found whose true reason stands only at an earlier quoted or heredoc mention of the same token, and reading
  the used occurrence alone refuses them (523 T54); escapes typed as a token, a space and the reason are found whose honest wording
  holds shell operators, and stopping the reason at an operator refuses them (523 T54); a longer token is found that was named to
  open the shorter token's guard as well, so that matching whole names blocks a session that gave the escape its refusal printed
  (523 T54).

## Where the code and the text disagreed at the close-out (522 T58, drift run 3)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `used` in `escape.rs` (523
  T63): beside the filed substring fault, a new one: `drop_search_segments` knows a search only by the segment's first word, so a grep
  after `do`, `if`, `then`, `!` or `xargs` keeps its pattern, and the token searched for counts as used.
- **Taken**: the text stands, decided before the conversion ("never where it is mentioned (a grep, a commit message, a heredoc)"), and the code is to follow, filed as 523 T63.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: a token only searched for inside a loop, a condition or an xargs opens its guard, with shell text logged as the reason.
- **Reopens**: sessions are found writing a real escape as an unquoted word among the arguments of a grep run under `do`, `if` or `xargs`, and dropping that grep's words refuses them (523 T63).

## The reason read where the token is used (523 T54, 2026-12-24)

- **Weighed**: the reason searched for in the whole command, against the reason read at the use itself. The first let a mention or the
  command after a bare token stand as the reason, and a longer token open a shorter one's guard.
- **Taken**: the reason read at the use itself, under `used_not_mentioned` and `reason_floor`, the code brought to the text; `why.md`
  has how it is read and the reasons.
- **Taken**: of several uses in one command, the first with a sound reason, so that `GATE_OK=1 make x  # GATE_OK: <why>` passes (523
  T54's plan section, D3). The section names no other option weighed.
- **Rejected**: a blank opening a reason outside a comment too, ended at an operator: `make done GATE_OK -j 4 MODE=fast` would still
  escape on `-j 4 MODE=fast`.
- **Reopens**: an escape typed as a token, a blank and a true reason outside a comment, and refused, once.

## Cards that asked less than the floor (2026-12-25, 528 T93)

- **Weighed**: a floor of each decision's own, against this one for all. Nine cards gave two words as the least of a token's reason:
  `AGENT_WAVE_THROUGH_WORKFLOW`, `AGENT_SHARED_PROMPT_IN_FILE`, `CONFLICT_MARKERS_NEVER_STAGED`, `RESEARCH_WAITS_ON_SWITCH`,
  `BUILDER_BRIEF_FROM_TOOLING`, `ROUND_ARBITER_RULES_AT_TRIPWIRE`, `FEATURE_RUN_UNATTENDED`, `COORDINATOR_KEPT_AWAKE` and
  `COORDINATOR_ONLY_ORCHESTRATES`. The code of the first three asks no more (finding 25.14 of
  `specs/528-undocumented-process-decisions/findings/STANDING_RULES_AT_ODDS.jsonl`, and commit 3acd52559b).
- **Taken**: `reason_floor` for all, each of the nine cards pointing to it; the code that asks two words is to follow (527 T89).
- **Rejected**: a lower floor for some: no source weighs one for any of these tokens.
- **Reopens**: a token whose true reasons are found refused for want of eight characters, once.

## The check of each token's record, lost in a port (2026-12-25, S63)

- **Weighed**: the rule that a check holds each token's record at each place it is let through, kept or dropped. Its test was deleted
  with the Python tests (449 T78) and not ported.
- **Rejected**: dropping it: no ruling did, and 449's plan sections moved it only to a test in each guard as that guard was ported.
- **Taken**: `escape_recorded` keeps it, and the code is to follow (S92).
- **Reopens**: that check, once built, found to name no place that the guards' own tests miss.

## The check built again (2026-12-26, S92)

- **Weighed**: how the check finds a place: a test in each guard, or one scan of every file that reads a token.
- **Rejected**: a test in each guard: a guard with none is silent, which is how six tokens went unrecorded.
- **Taken**: `escape_recorded` is held by one scan, with a table of the places whose record stands elsewhere.
- **Reopens**: a silent place found by hand that the scan passed, once.

## The prompt escapes' reason read by one reader (2026-12-26, S1985)

- **Weighed**: `AGENT_PREFIX_OK`, `WAVE_OK` and `GP_OK` left on patterns of their own, as the withdrawal of 502 T60 left the first two
  (2026-12-23, on the GM's word: never seen to happen, and a hash store outweighs the fault), against the shared reader.
- **Taken**: the shared reader, `sound_reason`. `escape_recorded` asks for the reason in the record, and a token passed on the words of the
  next line has none to record. The log held fixed words for `AGENT_PREFIX_OK` and `GP_OK`, so it could not have shown the fault. No hash
  store is needed for it, and S63 and 528 T93 have since kept the record and the floor for every token.
- **Rejected**: recording the reason beside the old patterns: a pass with an empty reason would be logged.
- **Reopens**: a prompt whose true reason stood on the line below its token, refused, once.

## One floor in every reader, and the reason in the guard log (2026-12-26, S1353)

- **Weighed**: a further attempt after 170 T02 to T05, 526 T16, S29, S92, S96 and S1985, not enough because nothing enforced the rule (170)
  and a plain bug (the rest): each mended the readers it met and left other copies, and the scan of S92 finds that a record stands, not
  that it holds the reason. The copies of the floor that split words on spaces alone, against the shared one: the checks' own escapes,
  `DECIDE_OK` in two guards, `make review-accept`, the arbiter's question and its fix's note, and a page's re-read. `CHECK_ORDER_OK`
  asked two words alone.
- **Taken**: `reason_floor` read by the shared floor in all of them. By `escape_recorded`, the guard log's rows for `GATE_RED_OK`,
  `GLYPH_DUE_OK` and `REVIEW_PREREQ_OK` hold the reason, which stood in the bypass record alone; one function now writes both
  records for every token of a review's dispatch. Answers RN-117 with `escape_recorded`, for the push's `EXPEDITE_OK`. No place was silent, so the case that reopens S92's entry has not come.
- **Taken**: the scan `escape-records` names a file that counts out a floor of its own, so that the next copy fails `make static`.
- **Rejected**: the shared floor brought to the copies: it would refuse `read-only`, which most guards take.
- **Reopens**: a reason of one hyphenated word that says nothing, found in the guard log, once.

## One list of git's options that take a value (2026-12-28, S2025)

- **Weighed**: a further attempt after 522 T58 and 523 T63, not enough because a plain bug: the reader read a search past
  what stands before it, but by a list of git's options written by hand, which lacked `--config-env` and `--attr-source`, so a token in `git --config-env a.b=HOME grep <token>`
  counted as used. Fifteen readers in the guards had a list or a pattern of their own; one was whole.
- **Taken**: `used_not_mentioned` as it stands, and one list, `GIT_VALUED` in `rust/guard/shared/text/src/spelled.rs`, read by all
  fifteen, so that an option is added once.
- **Rejected**: `--config-env` added to the escape reader's list alone: the other fourteen would go on falling behind one by one.
- **Rejected**: the shared list in the readers that let a command pass only where they know each option (the context cap's band, the
  gate-write guard's heredoc reader, the Python argument reader): there an unknown option is refused, which is safe.
- **Reopens**: a guard found with a list of git's options of its own that let a mention or a write through, once.

## A refusal's own form is no reason (2026-12-28, S2072)

- **Weighed**: a further attempt after S1353, not enough because the rule was too loose: it counts words and characters, and
  `<reason: 2+ words, 8+ characters>` has both. Six guard readers refused a reason that opens with `<`, each by a test of its own; the
  rest took it. The log held two such escapes, `FREEZE_OK` of 2026-12-26.
- **Taken**: `reason_floor` refuses it in the one shared floor, and the six tests are gone. The readers of a prompt, a message or an
  edit pass over a form quoted before the true reason, since one refused for the quotation would be refused wrongly.
- **Taken**: `FREEZE_OK` and `ARBITER_OK` in a command are read by `used_not_mentioned`, as every other token is. Their reader matched
  the bare text, and on 2026-12-27 a search for `FREEZE_OK="` was logged as an escape. A further attempt after 169 T02 to T05, 522 T58,
  523 T54 and S2025, not enough because a plain bug: they mended the shared reader, and this one was a copy.
- **Rejected**: only a reason that both opens with `<` and closes with `>`: an unquoted one is read to its first blank, and has lost its `>`.
- **Reopens**: a true reason that opens with `<` refused, once.

## The table of records follows the code again (2026-12-28, S2642)

- **Weighed**: the table's rows mended by hand, or each reason standing as a mark at the line that records the escape. A first attempt:
  no entry above speaks of a row gone stale. The scan `escape-records` named 8 lines, 2 of rows whose words had moved and 6 of
  places with none. Each place did record its reason, so no escape was silent.
- **Taken**: `escape_recorded` as it stands, its rows mended. The marks are S2658's.
- **Rejected**: the scan asked of each builder: a stale row stops no other work, and validation asks it once for all.
- **Reopens**: a row that names a line recording no reason, found while the scan is clean, once.

## The reasons stand as marks at the code (2026-12-28, S2658)

- **Weighed**: a further attempt after S92 and S2642, not enough because: other, S92's table held each place to its record but stood apart from
  the code, so moved code left it stale, and S2642 mended the rows of its day. A mark at the code, against the table asked of each builder. Of the 18 faults the two scans' lists had since 2026-12-24 (527 T65,
  S162, S2642), 8 were moved, reworded or deleted code, and a mark follows 7 of them; 10 were new code that had said nothing, which the scan is there to tell.
- **Taken**: `escape_recorded` read from the marks that `escape_records.rs` lists; the table is gone, and so are the 3 rows of files that
  count two words of other texts. The list of names that are no escape stays: it speaks of no place.
- **Rejected**: the mark at a reading naming the file that records: a path goes stale as the row did.
- **Rejected**: a mark that another file records the token, whichever does, as first built: `SCHED_OK`, `LEDGER_ROWS_OK`, `PLAN_REVIEW_OK`,
  `ARBITER_OK` and `FREEZE_OK` are recorded by several, so one record could go in silence, S92's own trouble. There the reading and its
  record carry one label.
- **Rejected**: a check added to a builder: the task rules it out, and validation asks the scan once for all.
- **Reopens**: a mark found stale by the scan after code moved whole with its comments, or one that says falsely where a record is, once.
