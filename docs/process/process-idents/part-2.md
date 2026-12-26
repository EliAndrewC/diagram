# Process idents: naming a process decision and citing it - part 2 of 2

Part 2 of [process-idents.md](../process-idents.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## A self-assessment run (plan D20)

Spec FR-023, FR-024, FR-026, SC-016, SC-017, SC-019. The GM, 2026-12-07, `F479/request.md`, "Amendment 2: how a self-assessment is run (2026-12-07)". A run is `docs/process/<IDENT>/assessments/<YYYY-MM-DD>/`, its four files
written in order by different hands, and the assessor's bundle's record of `author.md`. Both bundles name `docs/process/measurement.md`, how each
figure is measured and its known limits, by its path (479 T35, plan D30):

| file | written by | holds |
|---|---|---|
| `author.md` | the author, first, committed | the checklist filled: each item's verdict and what backs it |
| `figures.md` | the measurer | each figure with its method - the command run and its output |
| `assessor.md` | the assessor, blind to `author.md` | the checklist filled on `figures.md` alone |
| `bundled.json` | `make self-assessment-bundle ROLE=assessor`, which commits it alone as it writes it | `{"author_md": "<blob>"}`, `author.md`'s committed blob as the assessor's bundle was written |
| `findings.jsonl` | `make self-assessment-close` | each item the two verdicts differ on, `{"kind": "differs", "item", "author", "assessor"}` (a verdict `null` where a copy lacks the item), and each open-question answer, `{"kind": "proposed", "by", "item"}` |

<!-- PROCESS: DECISION_SELF_ASSESSED.author_first_assessor_blind -->
1. `make self-assessment-start IDENT=` makes today's run (refused where one stands) and copies `self-assessment.md` into
   `author.md`. The author fills it, passes `make self-assessment-check FILE=` and commits it.
<!-- PROCESS: DECISION_SELF_ASSESSED.measurer_apart_from_assessor -->
2. `make self-assessment-bundle IDENT= ROLE=measurer` writes the measurer's bundle: each `command` of `measurements.jsonl` with its
   date, and each item's words with its `evidence:` requirement - no value of `ident.json` or a measurement's line, no verdict, no
   answer of either copy. The measurer writes `figures.md`.
3. `make self-assessment-bundle IDENT= ROLE=assessor` writes the assessor's: `checklist.md` (the blank checklist), `ident/` (each
   file of the ident's directory, `assessments/` left out) and `figures.md`. It is refused while `author.md` is not committed as
   it stands, fails `make self-assessment-check`, or no `figures.md` is written, and records `author.md`'s blob in
   `bundled.json`, which it commits alone (a path-limited commit, 479 T28) before the assessor can be dispatched, so no amended
   `author.md` can be committed before the record is; a later assessor's bundle is refused where `author.md`
   differs from it. The assessor writes `assessor.md`.
4. `make self-assessment-close IDENT=` writes `findings.jsonl`, items matched by their words. It is refused while `author.md` is
   not committed, no `bundled.json` is written or it is not committed, `author.md` differs from the blob it records, or the
   run's git history shows `author.md` or `bundled.json` changed in the commit that wrote `bundled.json` or any commit after it
   (479 T27: the record sits in the author's own tree, so an author who saw `assessor.md` could rewrite both and match them; an
   amend makes the comparison no longer two blind first judgments, SC-016, and putting it back mends nothing - the refusal
   names another run),
   either copy fails `make self-assessment-check`, or the assessor leaves an item NEEDS-MEASUREMENT: those items
   go back to the measurer, whose next bundle (step 2) holds them alone, and the assessor rules again on the figures added.

5. A DISPUTE (479 T10; spec FR-027, SC-020; plan D21): the author may answer a `differs` finding and the assessor rule again,
   `make self-assessment-dispute IDENT= ITEM="<the item's words>" BY=author|assessor VERDICT= WHY=`, in turn - the author first,
   then the assessor, one round - each a line `{"kind": "answer", "item", "by", "round", "verdict", "why"}` of `findings.jsonl`;
   the two verdicts agreeing settles it. Past 2 rounds (`DISPUTE_CAP`, a GUESS) still apart, the same command with no `BY=` asks
   the `round-arbiter` through `make arbiter-ask` (subject `sa-<IDENT>-<date>-<n>`, `n` the item's place among the differences),
   the item, both verdicts and each round in the question and the run's `figures.md`, copies and `findings.jsonl` its evidence,
   and records `{"kind": "asked", "item", "round", "trigger"}`; run again once the arbiter has ruled, it records `{"kind":
   "ruled", "item", "trigger", "ruling", "stands", "why", "what"}` - `continue` the assessor's verdict stands, `accept` the
   author's, `process-fault` none - and the item takes no answer after the ask. A close is refused once a dispute has begun (it
   writes `findings.jsonl` whole).

<!-- PROCESS: DECISION_SELF_ASSESSED.assessor_tested_by_seeded_flaw -->
6. THE SEEDED-FLAW CALIBRATION TEST (479 T14; spec FR-029, SC-022; plan D25), run by hand: whether the assessor finds a flaw
   known to be there. `make self-assessment-seed IDENT= RUN=<date> ITEM="<the item's words>" FIGURE="<words of its evidence
   requirement>" VALUE="<the planted value>"` copies the run's `author.md` and `figures.md` into a run of its own, named by a
   date as any run is (the first day before the copied run's that no run holds, which the seed prints), and there sets the
   item's `figure:` (and the same value in its entry's quoted output) to `VALUE`, chosen so the item no longer meets its
   requirement. Which run is seeded is told by its key, `<git common dir>/l7r-seeds/<IDENT>/<run>.json` (`item`, `figure`,
   `measured`, `planted`, `expected` `NOT MET`, `from`), outside every tree, bundle and commit: nothing in the run, its path,
   its bundle or the default bundle directory's name tells the assessor a flaw was planted, so tell it nothing either. The seed
   also lists the run in `docs/process/seeded-runs.txt`, committed, by its path's git blob id alone (no path, date or item), so
   another clone or a rebuilt common directory still tells it seeded and refuses its close there (479 T36). It is
   refused where the item's requirement names no such figure, the run has no `figures.md`, the item has no measured figure
   there, the value is the measured one, or the run was seeded already. Commit the seeded run and that list, then
   `make self-assessment-bundle IDENT= ROLE=assessor DATE=<the seeded run>`: the assessor's bundle differs from the copied run's
   only in the planted figure and the run's date. Dispatch the `process-assessor` on it, then
   `make self-assessment-close IDENT= DATE=<the seeded run>`: a seeded run's close compares the assessor's verdict on the item with
   the key and appends one line to `docs/process/seeded-flaws.jsonl` - `{"run", "ident", "item", "agent", "tier", "verdict",
   "outcome", "date"}`, the outcome `FOUND` (NOT MET), `NEEDS-MEASUREMENT` (nothing goes back to the measurer: the figure is
   planted) or `MISSED` (MET or N/A), the tier read from the agent file - and writes no `findings.jsonl`: a seeded run says
   nothing of the decision. Read the record with `jq . docs/process/seeded-flaws.jsonl`. Nothing in feature 479 runs it on a
   schedule (FR-029, the session's reading). Without `DATE=`, the bundle and the close read the latest run that is not seeded,
   never a seeded one.

The agents (479 T10, plan D18): `process-measurer` (Sonnet at medium, a GUESS) is dispatched on the measurer's bundle and writes
`figures.md`, each figure with its method, judging nothing; `process-assessor` (Opus at high, a GUESS) on the assessor's, writes
`assessor.md` on those figures alone, never measuring, and rules a dispute's rounds. The audit entry is
`docs/process/audits/process-self-assessment-agents.md`.

The bundle and the close read the latest run, or `DATE=`; a bundle is written under `l7r-self-assessment/<IDENT>-<date>-<role>/`
of the git common directory, or `OUT=`. Under the open question, each list item or paragraph is one answer; an answer reading
`none` or `nothing` proposes no item.

## The checker and what is owed

`l7r-gate check process-idents [ROOT]` runs in `make quick` and in the push's table. It refuses:

- an incomplete directory or a malformed `ident.json`, as above;
- a citation naming a word not of an ident's form, other than GUESS and NONE;
- a citation naming an ident with no directory;
- a citation naming nothing;
- a `COVERED` row of the coverage ledger (`docs/process/coverage.jsonl`) whose `by` names an ident with no directory. The ident's
  form there is `check process-coverage`'s check.
<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.changed_exit_cites_rule -->
- asked of a delta (`--delta`), an exit or setting it changes that cites a new-layout ident bare, not `<IDENT>.<rule>` (483 T19).

<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.owed_not_refused -->
What is OWED is listed and never refused:

- a `date` trigger whose day has come;
- a `landings` trigger whose count has landed;
- each place that cites a retired ident.

`make quick`'s run reads dates and landings only.

Asked `--of <IDENT>`, as a close-out does between its rounds, or `--of-whole <IDENT>`, as it does once before its filing, it refuses that
ident's problems and those of a file changed here, and prints any other as passed over (500 T46, `of_ident.rs`).

Handed a base (`L7R_DELTA_BASE`, as a filing's and a hand-in's checks are) or asked `--delta`, where every changed file is under
`specs/`, it reads the ticked task lines alone and no other file of the tree, since nothing else it judges is read from there; an
added or deleted path an ident's files name, or a `self-assessment.md`, still asks the whole check (511 T26, `specs_alone.rs`).

`make process-owed` (`check process-idents --owed`) lists the same, and also runs each `figure` trigger's make target and reads its
figure against its line. It names each `event` trigger as never due. A figure target that fails, or prints no figure its pattern
matches, is listed as owed, to be read by hand.

`make guards` (`check process-idents --view`, 481 T17, plan D20) is what is enforced, printed on demand and written to no file:
each file citing an ident, with its idents, and under each what its `ident.json` gives - `label`, `values`, `triggers`,
`enforcement`, `self_assessment` and `retired`, a line each. It reads the citations with this check's reader and each
`ident.json` on every run, so a new citation shows on the next run with no other edit; GUESS and NONE are left out, and it
refuses nothing (an ident with no directory or an `ident.json` that does not parse is said where it stands).

<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.landing_is_a_ticked_box -->
<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.counted_from_last_measurement -->
<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.base_named_where_counted -->
THE LANDINGS READER (490 T14): the count is of the tasks whose box was ticked on `develop`, read from its task files'
diff (`git log -p -U0` over each feature's `tasks.md`, its parts and its done archive, from the trigger's day): a task's open
box left its `tasks.md` or a part of it with no open box of that id added back, and a ticked box of that id was added under the
same feature, each task of each feature counted once, by the commit's own day (`%cs`). A withdrawal (`Withdrawn`), an amendment
of an open line, a done line moved alone and a tick an eject's revert took back count nothing. The tick commits' subjects are
not read: 479 T05's reader counted only `<feature>: T.. ticked (make land)`, and since 2026-12-08 a box ticks under other
subjects (`ticked (promoted onto develop, check-<n>)`, then the hand-in's own commit), so `git log 99c23064bb..origin/main` on
2026-12-16 held 22 make-land subjects against 207 promotion ones and no landings trigger fell due (485 T138). Read 2026-12-21:
877 tasks since 2026-12-09 (an awk count of the same diff's box pairs, 884, the 7 apart reverts and amendments). The
reader is `landed.rs` in `rust/gate/crates/process_checks/src/checks/process_idents/`, pinned by its tests
`a_task_lands_where_its_box_is_ticked_whatever_the_road` and
`landings_are_counted_from_main_s_ticked_boxes`. Once the ident is measured, the count runs from the `base` commit of its
`measurements.jsonl`'s last line (`git log <base>..develop`), exact to the landing, so a measurement taken again clears the
trigger on any day and its `since` stays the day it was measured (479 T40); the `since` day counts only before the first
measurement, or where the clone lacks that commit, which the owed line says. A last line with no hex `base` is refused under a
landings trigger (S12). Pinned by `a_landings_trigger_counts_from_its_last_measurement_s_base` and the test after it.

## Settings and their baseline (plan D13, feature 479 T06)

A SETTING is a tooling knob whose value is a number: in `rust/gate/` and `rust/guard/`, outside test files, a `const` or `static`
item whose initializer holds a numeric literal (`Duration::from_secs(160)`, an array and `256 * 1024` included; a digit in a
string, a character or a comment is none), read by the claims crate's Rust item reader, which does not enter a function's body or
a `mod` block; in the root `Makefile` and the files it includes, `scripts/make/*.mk`, a whole line `NAME = <number>`; under `scripts/` a whole line `NAME=<number>`; and in both a
default `${NAME:-<number>}` or `${NAME-<number>}` with an upper-case NAME, one setting per file, name and default however often it
is read. A number has at most one decimal part, so a version is none.

<!-- PROCESS: SETTING_CITES_ITS_DECISION.new_setting_cites -->
A setting added or changed carries `PROCESS: <IDENT>.<rule>`, `PROCESS: GUESS` or `PROCESS: NONE`: for a Rust item in its doc comment, on
its own lines, or in the comments and attributes just above it (a module's header, its top comment block - `//!` lines in the old form - does not count); for a knob or a default, a `#`
comment on its line or a comment line just above, at any one place its key is read. One marker carries every setting on its line.

<!-- PROCESS: SETTING_CITES_ITS_DECISION.old_settings_baseline_shrinks -->
THE BASELINE, `docs/settings/process-citation-baseline.jsonl`: every setting that stood uncited when T06 landed, keyed by file, name and
initializer (a Rust item's whole initializer, read from its `=` to the item's ending `;` outside any bracket, with comments dropped
and white space collapsed; 479 T25), not by line. A listed setting passes. The list only shrinks:

- a line the merge base's copy lacks is refused, but where its setting stood uncited in the base's own tree, file, name and initializer
  alike, as read now: the reader catching up (479 T22, a function body's settings; T25, a whole initializer);
- a line whose setting now cites, or is gone or changed, is refused until `scripts/gates/l7r-gate.sh check process-idents --prune`
  drops it;
- a changed initializer is a new key, so the changed setting owes its marker;
- a listed setting moved to another file (same name and initializer) or renamed in its file (same initializer) is carried by its
  old line, one for one, the longest-standing in its file first where more settings than lines could be the moved one, so that the
  new one is refused (500 T46).

The checklist rule (T07) keeps its lines, `"kind": "checklist"`, in the same file: the settings rule passes them over, and its
`--prune` keeps them as they stand.

`--seed` writes the list only where none exists.

THE COUNT, D13'S AND THE READER'S (plan D13: "T06 records the count its reader finds beside this one, each difference named"):
T06's task line names 634 settings, D13's four commands at d7ec4fd401; the baseline T06 seeded holds 569 settings rows: 544 Rust
items, 7 knobs and 18 defaults, the last two the commands' own 2 + 5 and 18. The Rust items differ. Re-measured at 6a79e43743 on
2026-12-07: D13's first command prints 610 lines, 542 of them a baseline row by file and name (6 names defined twice in one file
counted twice on both sides; `Delta.LISTED` in `owed/src/record/delta.rs` the reader's name for the command's `LISTED`), and 68
with none:

- 57 constants whose digits stand only in strings, which the command counts because its initializer ends at the first `;`, one
  inside a string (`SELFTEST` in `tree/src/stamp.rs`), or because its string stripping misreads a raw string (`r#"..."#`, the
  `LazyLock<Regex>` patterns, the message constants);
- 9 constants and statics inside a function's body (`STEP` in `agent_stall_hooks.rs`, `TAIL` in `stall_watchdog_hooks/pass.rs`,
  the test counters `SEQ`, `NEXT`, `MADE`, `WRITES`, and `ZEROS`, `META`), which the reader does not enter (filed as 479 T22);
- 1 in an in-file `#[cfg(test)]` module (`LAST_OF_1300` in `uncited/src/random.rs`) and 1 in a test fixture file
  (`FILES` in `research/src/fixture.rs`), test code to the reader.

And the reader holds 2 the command misses, `CODECS` (`research/src/verbatim/codecs.rs`) and `TABLES`
(`guard/shared/os/src/html_text.rs`): each a `LazyLock::new(|| { ... })` whose first `;` comes before its digits.

<!-- PROCESS: SETTING_CITES_ITS_DECISION.stated_value_matches_code -->
THE VALUE MATCH: an `ident.json` value whose `at` names a setting, `<file>:<NAME>` (an `impl`'s constant `<file>:<Type>.<NAME>`), is
compared with that setting's literal, and a difference is refused. Where the initializer holds several literals, `at` names one as
`<file>:<NAME>#<n>`, the n-th in reading order, 1 on, and an `at` without it is refused. An `at` that names no setting (a function,
a JSON knob) is not compared.

## Process claims: is the citing code still what the decision says? (plan D14, feature 479 T15)

A citation is also a PROCESS CLAIM of the unit it sits in - a Rust item (with the comments above it), a Markdown section, or a
script's run of non-blank lines - and runs through the research claims' machinery with `KIND=process`. A claim is owed a check
when it is new, when its unit's text moved, or when its ident's `ident.json` or `decision.md` moved since its last verdict:

- `make claims-owed KIND=process` lists what is owed and why. Where only a `decision.md`'s blocks changed, the claims citing it
  owe a TRIAGE first: `make claims-triage KIND=process` writes one bundle of the changed blocks for the `claims-triage` agent, and
  `make claims-triaged KIND=process BUNDLE= REPLY=` sends the claims it names to a full check and clears the rest.
- `make claims-bundle KIND=process OWED=1` (or `UNITS="<key>,<key>"`) writes the bundle the `process-drift` agent judges: each
  unit's source and claims, and each cited ident's `decision.md` and `ident.json`; `OLD=<IDENT>` adds a converted ident's `decision.md`
  and `history.md` of before its conversion, and a `fix: code` then names what `decided:` it (500 T98). `make claims-checked KIND=process BUNDLE=
  REPLY=` records its verdicts - `IN-STEP`, `DRIFTED` (with its fix and effect), `MISLABELED` or `CANNOT-TELL`; a
  `NEEDS-RESEARCH` or `UNCLAIMED` line is refused.
- The rows live in `docs/process/claims-index.json`, the decision blocks they were judged at in `docs/process/claims-blocks.json`;
  the research index is never touched. Findings are report-only: `make claims-report KIND=process` lists them and what is owed,
  and no landing waits on them.

## Where the idents come from

`docs/process/` holds no ident directory until feature 479 T12 writes the three meta-idents. Test idents live in the checker's
fixtures alone. T06 adds the settings' citations and their baseline, T07 the rule that new tooling cites its idents, T08 the
self-assessment checklist's check, and T11 the reviewer criteria. T13 writes `REVIEWER_CALIBRATION`, the one ident every
reviewer's calibration is recorded under, measured by `make reviewer-calibration` (plan D22).
