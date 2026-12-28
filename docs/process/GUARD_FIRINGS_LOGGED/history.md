## A guard's firings: replayed from the transcripts, or recorded as they happen (2026-08-30, 162 FR-006)

- **Weighed**: the transcripts replayed at each question, against a log the guards write. The GM asked whether a refusal should
  come sooner (162's `request.md`), and the answer took a replay of 715 MB. For the log's place, a directory in each tree against
  one for the host; for its form, a shared file against a file an entry.
- **Rejected**: the transcripts: a search for a guard's name in them found 277 mentions, 13 of them firings (162 research R6).
  The directory in each tree: the hook would have to guess the tree (162's `plan.md`, Phase 4). The shared file: a shared,
  append-only log conflicts on every concurrent push, the run log's reason (162 research R6).
- **Taken**: `one_file_each`, `log_on_host`, `census_rates` and `failure_swallowed` (162 T02, T03), for the two guards that feature
  touched. Answers RN-085 with `census_rates`. Answers RN-198 with `census_rates`.
- **Reopens**: a guard whose escape rate has to be worked out from the transcripts again.

## A cost in a guard's message: typed, or asked of the run log (2026-08-30, 162 FR-005; 2026-09-06, 191 FR-005)

- **Weighed**: the typed figure corrected, against one asked of the run log when the message is printed. The GM had said that the
  figures looked wrong (162's `request.md`).
- **Rejected**: the correction: the figure had gone wrong because it was typed, and nothing would tell of the next time (162
  research R5).
- **Taken**: `no_typed_duration`; 191 FR-005 kept it for the messages printed by Python as well as by `scripts/`.
- **Reopens**: a message found with a figure its target's median contradicts.

## Which guards record: two, a list, or every branch that acts (2026-08-30, 168)

- **Weighed**: the log kept to two guards, against all of them; and for all, a list of the guards to cover against a criterion. The
  GM asked that the log record more, to serve later improvements (168's `request.md`).
- **Rejected**: the list: the first one written named as unrecorded five guards that already recorded (168 FR-002). The two guards
  alone: `batching`, outside them, had fired 119 times (162 research R6).
- **Taken**: `act_logged`, with the escape as a branch and a guard's own permits recorded; `rule_named` (168 FR-003);
  `suites_log_apart` (168 FR-005), after 24 entries of a suite's run had been found in the log; `runner_exempt` (168 FR-002).
  Answers RN-070 with `act_logged`.
- **Reopens**: a guard that acts and has no entries in the log, or `idle-tests` given a branch that refuses or corrects a command.
- **Measurements**:
  - `measurements/results/2026-12-24T08-49-44Z/` - the log of 2026-11-24 to 2026-12-24: 194,746 entries of 68 guards, 32,992
    blocked and 28,005 escaped; 1,044 entries whose rule is their event's name. `checks` has 440 escapes and no refusal, though it
    refuses: a fault 522 T60 found. The builder-stop tests' rows in the live log are 502 T78's.

## What an entry holds: a cut command, or all an audit needs (2026-09-07, 204 FR-008, D1)

- **Weighed**: the entry as it was, against one with the whole command, the session's name, the directory and what the guard decided
  on; and a new store, or the transcripts, against the same log. The GM asked for these fields, so that refusals could be judged
  for rewriting afterward, and left the place open (204's `request.md`).
- **Rejected**: the entry as it was: it lacked the fields the GM asked for. A log in source control: concurrent writers
  conflict, and 2,371 files a week are no history anyone wants. The transcripts: complete, but deleted in time and slow to read,
  and they do not say why a guard decided (204 research R2).
- **Taken**: `audit_fields`, with `make guard-log` to list the entries (204 FR-009); `log_on_host` stands.
- **Reopens**: an audit of refusals that needs a field no entry holds.

## Who writes an entry where no guard binary exists (2026-11-16, 449 T143)

- **Weighed**: one writer in Rust for every entry, against a second in shell for the tree where nothing has been built.
- **Rejected**: the Rust writer alone: it needs a binary, and a tree with nothing built has none (449 T143's plan section, "The
  no-binary entry").
- **Taken**: `act_logged` holds there as well: the shell writes the `failed-open` entry, and that one alone.
- **Reopens**: a second kind of entry that has to be written with no binary.

## Tests' rows already in the log: moved out, or left out by the reader (2026-11-27, 451 T444, T468)

- **Weighed**: the rows moved out of the live log, against a rule in `make audit` that leaves them out; and for `sync-with-main`'s
  rows, which no content tells apart, all counted, or the times of the test runs as the sign.
- **Rejected**: the move: it changes the live log, where a rule in the reader changes no live file and is undone by reverting
  the code (451 T444's plan section, Approach). All counted: the rate would rest on a split nobody knows.
- **Taken**: `fixtures_left_out`; the rows older than any record of a test run stay counted, and that guard's rate reads `unknown`
  (`told_rate`).
- **Reopens**: a real refusal found among the rows left out.

## An unknown rate: left so, or with a rate over the rows that can be told (2026-11-27, 451 T480)

- **Weighed**: `unknown` alone for as long as the old rows stay, against a rate over the later rows beside it.
- **Rejected**: `unknown` alone: 656 old rows would hide the rate of every later one.
- **Taken**: `told_rate`, with `TOLD_ENOUGH` at 20, a GUESS.
- **Reopens**: the old rows gone from the log, when no rate is `unknown` and the rule has nothing to do.

## The days the host packs away: lost to the readers, or read (2026-12-21, 483 T62, T66)

- **Weighed**: the readers left on the live directory, against readers of the archives too. The host's nightly job had begun to pack
  each past day, and `make guard-log` saw one day only.
- **Rejected**: the live directory alone: a count over the last 50 landed tasks could not be made.
- **Taken**: `census_rates` over the archives and today's entries together, by `make audit` and `make guard-log` alike.
- **Reopens**: a question that needs more than the 30 days the job keeps.

## Where the code and the text disagreed at the close-out (522 T60, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for the fault of `write_entry` in `log.rs` that `why.md`
  states under `rule_named` (523 T46).
- **Taken**: `rule_named` stands as decided before the conversion, for its reason in `why.md`; the code is to follow, filed as 523 T46.
- **Rejected**: the text brought to the code: it would accept what the faults do: the census cannot say which rule of such a guard carries the cost, and nothing tells the guard's author that the rule is missing.
- **Reopens**: a tuning of a guard whose entries carry only the event's name finds the rule that acted from those entries alone, because each of its events has a single rule behind it (523 T46).

## The check that refuses a typed run time: the old one ported, or a new pattern (2026-12-24, 523 T38)

- **Weighed**: the deleted Python test's rule, any duration on a line that names a command, against a pattern of the ways a run's
  cost is said; and the guards' rendered messages with the Makefile alone, against the scripts' and the Rust tools' own too.
- **Rejected**: the old rule: on the messages the suites render it refused correct ones, as a finished run's logged seconds (523
  T38's plan section). The narrower reach: the tools' own messages held typed figures as well, four of the eight then standing (the
  same section).
- **Taken**: `no_typed_duration` enforced again, by `l7r-guard messages check` and by the scan `typed-costs` of `l7r-gate check
  tree-scans`, and stated for the tools' messages too, which 191 FR-005 had covered when they were in Python. The figures then
  standing were cut. No ruling narrowed the rule, so the card keeps it whole; the check falls short of it by the builder's choice,
  since a message does not show whether its figure was typed (the same section, "The bound").
- **Reopens**: a message found with a typed run time that both checks pass, or a correct message that either refuses.

## A Rust test's own log: asked for by each test, or given to every test process (2026-12-26, S142)

- **Weighed**: a call in each test that reaches a guard, against the log's directory chosen by the log itself wherever the process is a
  test's.
- **Rejected**: the call in each test. The tests of the lane reach the plan gate, the audit register and the filing through other
  crates, and nobody writing them knew that a guard would log: 1,275 rows of their fixtures stood in the live log of 2026-12-26 by
  16:57Z. Six test helpers had each been written after such a find.
- **Taken**: `suites_log_apart`, met by `l7r_os::log::dir`.
- **Reopens**: a fixture's row in the live log from a test program run where cargo built it (one run elsewhere: S1123).

## A test program copied and run elsewhere: known by its path, or by what no `main` said (2026-12-26, S1123)

- **Weighed**: a test known by the file it runs, in any directory, against one known because no program's `main` has spoken.
- **Rejected**: the file: a copy bears any name. One run out of cargo's `deps/` wrote 348 rows of fixtures to the live log at 12:13Z.
  S1867 had refused the other way for the programs that would each have to say it; all but two that link the shared crates did.
- **Taken**: `suites_log_apart`; `RUST_BUILD_SETTINGS.one_feature_set` holds how the two are told apart.
- **Reopens**: a fixture's row in the live log from a test program built after this landed.

## An entry given no rule: its event's name, a refusal, or a rule that says so (2026-12-26, S1363)

- **Weighed**: a further attempt after 168, not enough because nothing enforced the rule: its test went with the Python tests (449 T78).
  The branches known to give no rule mended alone, against a writer that lets none pass; and for the writer, an entry left out, one kept
  under a name of its own, or a test that fails.
- **Rejected**: the branches alone: 523 T46 knew of three, and the archive of the log showed two more, `make owed-done` and `make
  promise-ruled` given no note. The entry left out: the log would no longer show that the guard acted.
- **Taken**: `rule_named`, by `l7r_os::log::write_entry`: a test that writes such an entry fails, and a program keeps it as `no-rule`. The
  five branches give their rules.
- **Reopens**: an entry in the live log whose rule is `no-rule`.

## The case of a session with no tree: a world with no registry, or a session with no id (2026-12-27, S2156)

- **Weighed**: `act_logged` as it stands, its suite red since S1413: `tests/hooks/test-guard-log.sh` took the scratch mirror's registry
  away to leave a session with no tree, and a repository whose registry names no coordinator is no longer judged as a project. A session
  with no id in a registered mirror, against the guard judging an unregistered repository again.
- **Rejected**: the guard changed: it would refuse a scratch repository's own writes again, which S1413 mended.
- **Taken**: `act_logged`, its wording unchanged: the case is a session with no id, as in the guard's own suite.
- **Reopens**: a kept failed log of the suite in which `main-tree-hooks` wrote no entry.

## A guard that refuses all day: read when someone asks, or held to a budget (2026-12-28, S2168, S2180)

- **Weighed**: a further attempt after 495 T43, not enough because the rule was too loose: question 5 of `hooks.md` sends only whoever is
  already looking at a guard to read more of its firings. 162's census showed the counts and set no bound. What happens past the bound: the guard switched off, its author told, or a
  task. The bound a day, against one a landed task or a share of the calls. For the owner, also `STOP_HOOKS_TIME_BUDGET`,
  `GUARD_MESSAGE_TERSE` and `QUESTIONS_ANSWERED_IN_PROPORTION`.
- **Rejected**: switched off by the count: what it protects would be lost with nobody having weighed it. A line in `make audit` alone: the
  counts stood there while the refusals of whole reads went from 58 on 2026-12-21 to 1,547 on 12-25. A share of the calls: a guard could
  stop sessions hundreds of times a day and pass. The other owners: the first bounds seconds, the second a message's words, the
  third how a list is answered; none would be weighed again if this bound moved.
- **Taken**: `refusals_budgeted`, here because it is read off the same log for the same end, what a guard costs. Question 5 keeps its own
  10, since it sends a reader further into a guard already being looked at, where this rule says which guard is looked at. The count and
  the filing by a tool are S2248, the first look is S2246. Answers RN-091 with `refusals_budgeted`.
- **Reopens**: a guard found over the budget only because more builders were at work; or three standing looks in a row ending in a budget
  of the guard's own, which would show the 10 too low.
- **Measurements**:
  - `measurements/results/2026-12-28T03-52-27Z/` - the refusals and escapes of each guard, 2026-12-20 to 12-26: 19 of 49 guards over 10 a
    day, `builder-confine` first with 914, 4,867 of its 6,396 for whole reads.

## Two refusals logged under one name: each given its own (2026-12-28, S1175)

- **Weighed**: `rule_named` as it stands, against four refusals of a kill in `builder_pool_hooks` logged under two names: a pattern reaching
  the lane's gate as a kill of its runner, and a kill of the container's keep-alive as a target of 1 or -1. S1363 mended entries with no
  rule; these had one, the wrong one, which its check of the writer cannot see. A name for each, or the refusal's text kept in the entry.
- **Taken**: `rule_named`, its wording unchanged: `lane-gate-pattern` and `keep-alive-killed` beside the two old names.
- **Rejected**: the text in the entry: a count goes by rule, and the text holds a pid and a command line that differ each time.
- **Reopens**: a guard found logging two refusals under one rule. The other guards were not read for it.

## A rule with a budget of its own, and its guard's count (2026-12-28, S2246)

- **Weighed**: a further attempt after S2168, not enough because the rule was too loose: it let one rule of a guard take a budget of its
  own and did not say whether those refusals still count against the guard's 10. Counted still, or left out.
- **Taken**: left out, in `refusals_budgeted`. Counted still, the guard would stay over 10 by the budgeted rule alone and be filed again.
  The guard's other rules stay held to 10. The first case is `builder-confine`'s whole reads (`BUILDER_CONTEXT_CAP.call_reads_barred`).
- **Rejected**: the whole guard taken out of the count, which would hide its other rules: `outside-tree` refused 46 calls on 2026-12-28.
- **Reopens**: a guard whose budgeted rules hold most of its refusals and whose sessions still complain of it.
- **Measurements**: `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2246-read-bar-refusals/results.md`.

## A second rule with a budget of its own (2026-12-28, S2621)

- **Weighed**: a further attempt after S2246, not enough because it looked at one rule of `builder-confine` and left the next,
  `outside-tree`, over 10 a day: 46 refusals on 2026-12-28.
- **Taken**: under `refusals_budgeted`, what sent builders into it is taken away, and `WHO_MAY_WRITE_WHERE` states a budget for the rest, 0.1 a
  builder (a GUESS). What was weighed and measured stands in that decision's `history.md`, "what sent builders into the outside-tree refusal".
- **Reopens**: the rule over its budget.
