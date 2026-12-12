# The process ident's format standards

Load this file when: you write, rewrite or change a new-layout ident's directory (`docs/process/<IDENT>/` holding `CLAUDE.md` and
`why.md`), or you are the `process-format` agent reviewing one.

Feature 483 T14 (spec US7 scenario 5, FR-026, FR-027, SC-016; plan D13). Each standard the GM set in his reviews of the pilot ident
(2026-12-09, -10 and -11) is one rule here, named once. A rule marked `checked` is refused by `l7r-gate check process-idents`
(`make quick`), its refusal naming the rule; a rule marked `judged` is the `process-format` agent's (`.claude/agents/process-format.md`),
dispatched on the bundles `make process-format-bundle` writes. The agent reads the checked rules too and reports one the check
missed. An old-layout ident (`decision.md`) is neither checked nor reviewed until the roll-out rewrites it (FR-001); `no_ok_ident`
holds every ident. The format doc, `docs/process/process-idents.md`, is rewritten at the roll-out; this file is not it.

A rule's line is `` - `<name>` (checked|judged): `` its text, then its source in the spec (`specs/483-process-ident-format/`).

## The rules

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
  bare, and each `<IDENT>.<rule>` names a rule of the card (US6 scenarios 5 to 7).
- `no_clone_words` (checked): no "clone" in the card, in `why.md`, in `measurements/CLAUDE.md`, or in `history.md`'s Taken and
  Reopens bullets; a Weighed or Rejected bullet or a run's line keeps its date's term (US6 scenario 8, US7 scenario 5).
- `escapes_backticked` (checked): an escape token, `[A-Z][A-Z0-9_]*_OK`, is written in backticks as the literal the guard matches
  (US7 scenario 4).
- `no_ok_ident` (checked): no ident's name ends `_OK`, so an escape token is never read as a decision (US7 scenario 4).
- `terse_card` (judged): the card is the rule, terse, about 1-1.5 KB, and holds no rationale; the why is `why.md`'s (US1 scenario
  1).
- `decisions_weighed` (judged): `history.md` records decisions weighed - the options, the choice and why, what would reopen it -
  never what was done; a review or a check run is no decision. No file of the directory quotes the GM; history.md names his
  words by feature and task (FR-015; US5 scenarios 4 and 6, US7 scenario 5).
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
  2026-12-09, `request/02-the-gm-s-review-of-the-pilot-2026-12-09.md`: history shows "what led us to reject it"; with
  `decisions_weighed` and `particular_reasons`).
- `task_share_thresholds` (judged): a Reopens threshold is a share of tasks over a recent window (the last N landed tasks or
  amendments), never a count per hour, day or week (US7 scenario 1).

## The stopping rule

<!-- PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE -->
483 T31 (spec US8 scenario 6, FR-033, SC-020; plan D17), from the pilot's four runs (`docs/records/measurements/2026-12-12/483-t31/`:
after the first run, 4 of 31 findings fell on text a fix wrote and 27 on text an earlier run had read whole; none on a file new
to its bundle). The session applies it; the agent judges each bundle whole, whatever its run.

- `fix_rounds`: an ident is run and fixed at most twice; its third run is its last (2, a GUESS against the pilot's runs 2 to 4:
  15 of 16, 4 of 5 and 8 of 10 findings on text an earlier run saw).
- `third_run_classed`: each of the third run's findings is classed by a fixed-string search of its WORDS in each earlier run's
  bundle (`<git common dir>/l7r-process-format/<UTC>/`), each file's section joined to one line: the words in that file of an
  earlier bundle, text an earlier run saw; the file there and the words not, text a fix wrote; the file in none, a file new to
  the bundle.
- `new_ground_fixed`: a third-run finding on text a fix wrote or on a file new to the bundle is fixed, with no further run.
- `old_text_to_arbiter`: the third run's findings on text an earlier run saw go to the round arbiter in one ask (`make arbiter-ask
  SUBJECT=<IDENT>-format WHY="<the findings>" FILES="<the verdicts>"`), whose ruling - continue, accept or process fault - binds;
  a fourth run only where it rules one.
