# The process ident's format standards

Load this file when: you write, rewrite or change a new-layout ident's directory (`docs/process/<IDENT>/` holding `CLAUDE.md` and
`why.md`), or you are the `process-format` agent reviewing one.

Feature 483 T14 (spec US7 scenario 5, FR-026, FR-027, SC-016; plan D13). Each standard the GM set in his reviews of the pilot ident
(2026-12-09, -10 and -11) is one rule here, named once. A rule marked `checked` is refused by `l7r-gate check process-idents`
(`make quick`), its refusal naming the rule; a rule marked `judged` is the `process-format` agent's (`.claude/agents/process-format.md`),
dispatched on the bundles `make process-format-bundle` writes. The agent reads the checked rules too and reports one the check
missed. An old-layout ident (`decision.md`) is neither checked nor reviewed until the roll-out rewrites it (FR-001); `no_ok_ident`
holds every ident. The format doc, `docs/process/process-idents.md`, is rewritten at the roll-out; this file is not it.

A rule's line is `` - `<name>` (checked|judged): `` its text, then its source in the spec (`F483`).

## The rules

<!-- PROCESS: DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another -->

- `no_title` (checked): no file of the directory opens a line with a `# ` title; the path names the file (US5 scenario 3).
- `no_file_index` (checked): no "Files here" line and no list of the standard files (`CLAUDE.md`, `ident.json`, `why.md`,
  `history.md`, `refs.json`, `measurements/`), two list lines or more each opening with one; the set is the format's (US5 scenario 2).
- `summary_first` (checked): `ident.json` holds a `summary`, and the card, `CLAUDE.md`, opens with it alone, a plain line (US5
  scenario 3).
- `measured_runs` (checked): `self_assessment` names how the decision is measured, never `{"none": ...}`, and
  `measurements/results/` holds a run of it, a directory named for its UTC time (US5 scenarios 7, 10 and 11).
- `refs_generated` (checked): `refs.json` is as `make process-refs IDENT=<IDENT>` writes it (US5 scenario 8).
- `history_bullets` (checked): each `history.md` entry is a `## ` heading and a bulleted list, each bullet opening with its bold
  label, one of `**Weighed**`, `**Taken**`, `**Rejected**`, `**Reopens**` and `**Measurements**`; a nested bullet stands under
  Measurements alone; nothing stands before the first entry, and no "Measurement runs" section (US6 scenarios 1 and 2).
- `runs_under_entries` (checked): each run of `measurements/results/` is named in exactly one entry's Measurements bullet (US6
  scenario 2; a quiz run under `measurements/quiz/` is listed by none, US7 scenario 6).
- `why_no_ids` (checked): `why.md` holds no `Origin:` line and no feature or task id (`461 T148`); `history.md` carries them (US6
  scenario 4).
- `rule_names` (checked): the card's rules are list lines `` - `<name>`: ``, the name lowercase letters, digits and underscores
  opening with a letter, unique within the decision, none lettered; outside the directory a rule is `<IDENT>.<rule>`, inside it
  bare, and each `<IDENT>.<rule>` names a rule of the card (US6 scenarios 5 to 7),
  save in `claims-index.json`, whose rows are recorded verdicts and keep the name they judged.
- `no_clone_words` (checked): no "clone" in the card, in `why.md`, in `measurements/CLAUDE.md`, or in `history.md`'s Taken and
  Reopens bullets; a Weighed or Rejected bullet or a run's line keeps its date's term (US6 scenario 8, US7 scenario 5).
- `escapes_backticked` (checked): an escape token, `[A-Z][A-Z0-9_]*_OK`, is written in backticks as the literal the guard matches
  (US7 scenario 4).
- `no_ok_ident` (checked): no ident's name ends `_OK`, so an escape token is never read as a decision (US7 scenario 4).
- `measurement_recorded` (checked): each `ident.json` value's `measurement` names the line of `measurements.jsonl` (a date and
  a command) holding the measurement it was set or sized from, and is null only where none was taken: refused null while the
  comment above its `at` item, or a `history.md` bullet naming it in backticks, says "measured", and refused naming no such
  line. A measurement cited in other words is the agent's to report. Scenario: `TEXTS_CAP`'s null beside its code's "728 KB
  ... measured 2026-11-27" made the quiz's reader without history.md answer "neither researched nor measured", confidently
  wrong (483 T48, from the third quiz of 2026-12-12, its Q6).
- `terse_card` (judged): the card is the rule, terse, about 1-1.5 KB, and holds no rationale; the why is `why.md`'s (US1 scenario
  1).
- `decisions_weighed` (judged): `history.md` records decisions weighed - the options, the choice and why, what would reopen it -
  never what was done; a review or a check run is no decision. No file of the directory quotes the GM; history.md names his
  words by feature and task, or, for a ruling no feature, task or dated rulings file (`rulings-<YYYY-MM-DD>.md`) records, by its date and the
  commit or file that holds it, saying none records it - never a task made up to fit (FR-015; US5 scenarios 4 and 6, US7
  scenario 5).
- `no_always_true` (judged): no line or reason true of every ident or of the project in general, one that would stand unchanged in
  another guarded ident's files - why a rule is a guard and not a note, what an ident's files are for (US5 scenario 1, US6 scenario
  3).
- `particular_reasons` (judged): `why.md` opens with why the rule exists and is built so, and holds only reasons particular to its
  ident (US5 scenario 5, US6 scenario 3).
- `behavior_named` (judged): a `why.md` paragraph describing behavior names the rule it explains; one naming none is an unnamed
  rule - name it on the card and cite it in the code - or not particular to the ident and cut. A limit of what a rule sees is
  written beside that rule (US7 scenarios 2, 3 and 5).
- `no_duplication` (judged): nothing is said twice across `CLAUDE.md`, `why.md`, `history.md` and `refs.json`; each fact stands in
  the file whose job it is (US6 scenario 4). Between `why.md` and `history.md` the split is: a rejected option's reason stands only
  in its `history.md` Rejected bullet; the Taken bullet names the choice, points to `why.md`'s rule for its reason and adds only
  its figures; `why.md` says why the current rule exists and is built so, never a rejected option or an event (the GM
  2026-12-09, `request/02-the-gm-s-review-of-the-pilot-2026-12-09.md`: history shows "what led us to reject it").
- `task_share_thresholds` (judged): a Reopens threshold is a share of tasks over a recent window (the last N landed tasks or
  amendments), never a count per hour, day or week (US7 scenario 1). Where the log counted names no task (the guard log
  names a tree and a time), the share is bounded from above: the escapes in the window's span over its landed tasks, each
  escape taken as a task of its own, and the trigger or the measurement says it is a bound.
- `quantities_stated` (judged): every quantity the card or `why.md` names - a cap, a knob, a threshold, a window - states its
  value and its basis there (a GUESS, a measurement with its figure, or a ruling, as `history.md` and `ident.json` say), and
  what the rule does past it where a reader would ask; `no_duplication` admits this one restatement, since a reader of the card
  and `why.md` alone must not take a GUESS for a measured value or an unknown. Scenario: `why.md` named `TEXTS_CAP` with
  neither its 4 MiB nor its GUESS sized from a measured 728 KB a pass, nor its prune order, least recently read first, all
  of which stood only in `history.md` and the code; the quiz's reader without history.md missed two of the three (483 T48,
  from the third quiz of 2026-12-12, its Q6).

## The stopping rule

<!-- PROCESS: DECISION_FILES_HELD_TO_FORMAT.two_fix_rounds -->
<!-- PROCESS: DECISION_FILES_HELD_TO_FORMAT.later_run_reads_change -->
<!-- PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.asked_first -->
<!-- PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds -->
483 T31 (spec US8 scenario 6, FR-033, SC-020; plan D17), from the pilot's four runs
(`docs/process/DECISION_FILES_HELD_TO_FORMAT/measurements/2026-12-12/483-t31/`:
after the first run, 4 of 31 findings fell on text a fix wrote and 27 on text an earlier run had read whole; none on a file new
to its bundle). The session applies it. A first run's bundle is judged whole; a later run's (`make process-format-bundle
IDENTS=<IDENT> PREVIOUS=<the last run's verdict file>`, 485 T131) carries that verdict and the diff of the ident's files since
its bundle, and is judged on the changed text and the previous run's BROKEN items only (of 520 findings on ten decisions, 65
of run 3's 103 fell on text there from the start).

- `fix_rounds`: an ident is run and fixed at most twice; its third run is its last (2, a GUESS against the pilot's runs 2 to 4:
  15 of 16, 4 of 5 and 8 of 10 findings on text an earlier run saw).
- `third_run_classed`: each of the third run's findings is classed by a fixed-string search of its WORDS in each earlier run's
  bundle (`<git common dir>/l7r-process-format/<UTC>/`), each file's section joined to one line: the words in that file of an
  earlier bundle, text an earlier run saw; the file there and the words not, text a fix wrote; the file in none, a file new to
  the bundle. WORDS standing whole in the third run's own text of the file are one passage, whatever quotations it holds; others
  are split where one quotation is joined to the next, each passage classed alone. `make procedure-sort` does it, on
  the reading `make procedure-close` holds the record to.
- `new_ground_fixed`: a third-run finding on text a fix wrote or on a file new to the bundle is fixed, with no further run.
  Where every finding is, that verdict is the passing one: `make procedure-close` takes it, and `make builder-brief`'s opening
  check once each file it names has a commit written after its bundle (490 T51).
- `old_text_to_arbiter`: the third run's findings on text an earlier run saw go to the round arbiter in one ask (`make arbiter-ask
  SUBJECT=<IDENT>-format WHY="<the findings>" FILES="<the verdicts>"`), whose ruling - continue, accept or process fault - binds;
  a fourth run only where it rules one.
- `closing_run`: the text a close-out writes after its last run (a drift fix, the entry naming the faults it filed, the third run's
  fixes) is judged by one more run before the record, where a file of the directory but `refs.json` differs from what the last
  run read (`make process-format-bundle IDENTS=<IDENT> CHANGED=1 PREVIOUS=<that run's verdict file>`, which writes no bundle where
  none does). It ends as a third run does, whatever its number: its new ground is fixed once, the rest goes to the arbiter, and no
  run follows. WHY: 5 of the 12 findings of a later check of `BUILDER_TREES_FROM_POOL` stood in text its close-out wrote after
  its last run (495 T22; measured 2026-12-19,
  `docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-19/citation-trials/CONFLICT_MARKERS_NEVER_STAGED.md`, section 6).

## The conversion's source notes

<!-- PROCESS: BUILDER_BRIEF_FROM_TOOLING.source_notes_named -->

477 T410 (the GM's four cuts, 2026-12-12, 483 request.md): 483 T33's fix round 1 spent 6 of its 14.7 minutes rereading every
source its conversion had read (2026-12-12). A notes file is the builder's, never
the ident's: the agent judges none, and no check reads it.

- `source_notes`: the builder that converts, rewrites or changes an ident writes, before it hands in, `<git common
  dir>/l7r-handoffs/<feature>-<task>-sources.md` (the task it was briefed as): a bullet a source it read - the commit, the
  feature and task with the spec, plan or research item, the ruling, the file - with its path, bytes and line, the reasons and
  figures it took from that source into which file. The common git directory is every pool tree's, so a fix round in
  another tree reads it, and no landing's sweep takes it. `make builder-brief` names it for that task's later briefs in the
  SHAPE line's place; the fix round reads it first and rereads a source only for what it lacks, adding what it read.

## The capture rules

What a decision must capture so that its files are not misunderstood (483 T29; spec US8 scenario 5, FR-032; plan D16), learned
from the pilot's quiz: its Q9 answered confidently wrong from a reason restated from memory, its Q7 and Q10 left unanswerable
for want of a reason and a scope. Each is judged on every new, rewritten or changed ident, as the rules above; a scenario after
each says what breaks it.

<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.changed_exit_cites_rule, DECISION_RECORDED_WHERE_MADE.changed_rule_in_same_hand_in -->
- `history_on_change` (judged): every change to a rule's behavior adds a `history.md` entry weighing it, naming the task that
  made it. Two parts are mechanical: a changed exit names its rule, and the hand-in asks for the entry (483 T19, below); and
  `check process-idents` refuses a ticked task line of a `specs/open/features/*/tasks.md`, `tasks-done.md` or its `archive/tasks-done/` parts
  that carries the marker `` changes `<IDENT>.<rule>` `` of a new-layout ident, or whose file's `rule` field changes or adds one, unless that ident's `history.md` names its
  `<feature> T<n>`, the refusal naming this rule. A task line changing a rule carries the marker; a line that only mentions a
  rule owes no entry, since `history.md` records decisions weighed, never what was done. Scenario: a task widens a rule's exit
  to a new path and its entry is never written; the agent names the rule whose behavior the files and the code no longer share (US8 scenario 5).
  Two more read the work itself (483 T19), a changed EXIT: a refusal, its condition or a numeric setting the delta adds, changes or takes out in
  tooling. `check process-idents --delta` refuses one citing a new-layout ident bare - it names `<IDENT>.<rule>`, on the card - and
  `make builder-done` refuses the work until, for each decision whose exits it changes, `history.md` changes with it, naming the
  task, or MSG says `Rule unchanged: <IDENT> - <why>` (`process_idents/exits.rs` in `rust/gate/crates/process_checks/`).
<!-- PROCESS: CLOSE_OUT_RUN_BY_SCRIPT.old_rules_kept -->
- `old_rules_kept` (judged): a conversion keeps every rule of the `decision.md` it replaced. The bundle carries that file as it
  stood at the conversion's base commit, and the agent rules each old rule KEPT, CHANGED (its condition, its reach, its figure or
  its escape is another) or LOST (no file states it); a CHANGED or LOST one is BROKEN unless a `history.md` entry records the
  ruling that changed it, a task counting only where the entry gives the ruling it carried out. That the code does otherwise changes no rule: the card keeps the old rule, `why.md` says where
  the code falls short, and the fault is filed. An ident first written in the new layout replaced none and holds: its bundle says so.
  Where git cannot give the old text no bundle is written, and a bundle that says neither is BROKEN. Scenario: the
  old decision lets "an engine edit or a commit" reset a streak and the card says an edit of a `.py` file does, the code never
  having been moved to the Rust engine; four runs passed it, none holding the old text (500 T85, from
  500 T58). The converting builder's half is `decision_as_decided` in `docs/process/conversion-content-rules.md` (500 T84).
- `reasons_sourced` (judged): each entry's reasons are taken from the source it names - the feature and task, the ruling, the
  GM's words by feature and task - never restated from memory. The bundle carries, under each entry's heading, the text of
  each source it names (or that none was found): `<feature> T<n>`'s task line, `<feature> D<n>`, `<feature> research R<n>`, `<feature>
  amendment <n>`, `<feature> T<n>'s plan section` or `brief`, `RN-<n>`, an `ask:` ruling. A converted ident's old `history.md` follows
  them, a source of any entry's reason. The agent judges each reason against that text. Scenario: an entry gives "the repairs were Python edits" where its task's line says they were shell writes
  the Edit tool's permit does not cover; the agent quotes both (US8 scenario 5).
<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.outside_practice_dated -->
- `outside_practice_dated` (judged): where a choice rests on how others do it, the entry's Weighed bullet says when that was looked
  up, what was found and how sure we are, in a line or two. Whoever weighs the question again reads it first, and searches again only
  where it may have changed since. Answers RN-012.
- `rules_testable` (judged): each named rule gives, on the card or in `why.md`, what happens when it fires, its escape (or that
  it has none), the case each escape is for - the situation it is meant to pass, not only the rule it opens - and what to do
  instead - enough for a reader to answer "given this situation, what does the guard do, which
  escape applies, what do I do instead". Scenario: a card names a refusal and an escape token but not which rule the token
  opens; the agent names the rule a reader could not answer for (US8 scenario 5).
- `scope_and_reason` (judged): each named rule states what it covers and where it stops, and why it is drawn there, on the card
  or in `why.md`. The reason is the boundary's own - the census, incident or cost that put the line there (a rule reading
  make and cargo alone because the census found only those left untracked) - not the rule's reason restated; where no source
  gives one, `why.md` says the boundary is unexplained rather than supplying one. Scenario: a rule refuses a read "of a scratchpad file" and nowhere says whether another session's scratchpad
  is one, nor why; or an agent "only drafts" with no reason given (US8 scenario 5; the pilot's Q10 and Q7).
<!-- PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule -->
- `tested_behaviors_stated` (checked): each test of the code citing the ident - a Rust `#[test]` of the files found from
  its citing code as the tree stands, never the stored `refs.json` (the file's own tests, its module's `tests.rs` and `tests/`, its parent's `tests/<stem>.rs`, a guard's
  suite `tests/hooks/test-<guard>.sh`, the guard in the guard crate or a shared one) or a suite's case - names the rule it asserts, the card's or another's, on a comment line opening `Asserts`: a Rust
  test as `// Asserts <IDENT>.<rule>.` in its doc comment or a body comment, a suite case as `# Asserts <IDENT>.<rule>.` in its section (opened by `echo "<n>. ..."` or `# --- ...`). A suite's cases are the calls of the
  helpers it defines to count a pass (`ok`, `check`, `expect_block`) and the passes it counts in place. A test that states no
  rule (a seam, a parser's corner, plumbing) is listed in `ident.json`'s `untested_by_design`, `{"tests": "<file>",
  "<file>::<test>" or "<directory>/", "why": "<why>"}`, a file's or a directory's entry covering each test under it, so one reason is said
  once (495 T29; `make process-untested-fold IDENT=` folds a list so); an entry with no why, or naming no test
  found, is refused. A file naming the ident on `Asserts` lines alone is no citing code. A rule named on no such line is refused too, entry or not: a test that only mentions a rule names the decision without it (495 T80). The tests standing unstated when the rule was made checked, or when its reading first reached them, are counted by file in
  `rust/gate/crates/process_checks/tested-behaviors-baseline.jsonl`, which only shrinks: a file past its row is refused, and a row above what
  is found is refused until lowered. Scenario: the guard's tests refuse a `replace_all` Edit, pass a rewrap, judge a diff
  then an apply by the diff's paths and pass a subagent's report under the git directory, and neither file says so (483
  T44). Judged from the bundle, the rule's tests section
  was 107 KB of GUARD_MESSAGE_TERSE's 173 KB bundle and drew 131 of 520 findings, so 485 T131 made it a check.
