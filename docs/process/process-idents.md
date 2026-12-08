# Process idents: naming a process decision and citing it

Load this file when: you write or change a setting, a check, a checklist or an agent file that a process decision governs; you
write an ident's directory under `docs/process/`; or `l7r-gate check process-idents` or `make process-owed` names something.

Feature 479 (spec FR-007 to FR-012, FR-018, FR-019; plan D8 to D12, D16). A process decision is a choice about how the project's
work is done - how many builders run at once, when a review is asked, what a check refuses - as distinct from what the map draws.
Each such decision has a stable name, its IDENT, and a directory of files with predictable names. Code cites the name; a checker
says when a citation is dangling, a directory incomplete, or a decision due to be measured again.

## The rule (plan D15, D5; the root `CLAUDE.md`'s "Process idents" points here)

- New and changed tooling - a setting, a check, a hook, an agent file - cites the process idents it carries out, in a comment
  opening `PROCESS:` (below), or `GUESS` where no ident stands yet, or `NONE` where no process decision is behind it.
- A checklist carries the ident of the process it encapsulates, and work done by a checklist cites that ident and any others
  relevant ("Checklists", below).
- A new note for the process reviewer is written in `docs/process/reviewer-notes.md` alone; any other file that needs it points at
  it there, never copies it.
- `l7r-gate check process-idents`, in `make quick` and the push, holds the citations and the checklists' tags.

## The ident names the decision, not its outcome

The GM, 2026-12-07: "the thing being cited is not the specific result of the decision, but rather what the decision even is". His
example: `MEASURED_MAX_BUILDERS` for "Max builder count is set based on measured capacity and throughput.", never a name like "the
max number of builders is 5". The ident stays while the value it governs, and how that value is measured, change. Several settings
may cite one ident.

A CHANGED RULE (not a changed value) is a new ident. The old ident's `ident.json` gains `retired`, naming the new one, and every
place that cites the old one is listed as owed a check (`make process-owed`) until it is moved.

## The ident's form (plan D8)

Upper snake case, two words or more, matching `^[A-Z][A-Z0-9]*(_[A-Z0-9]+)+$`, at most 40 characters (a GUESS), no word all digits
(a number in a name is an outcome). The name says what the decision is. A label word in it (`MEASURED_...`) is allowed, never
required.

## The citation, in each kind of file (plan D9)

| file | the citation |
|---|---|
| Rust | a `//`, `///` or `//!` comment opening with `PROCESS:`, e.g. `// PROCESS: <IDENT>` |
| shell, a Makefile, TOML | a `#` comment opening with `PROCESS:`, e.g. `# PROCESS: <IDENT>, <IDENT>` |
| Markdown (an agent file, a checklist, a doc) | an HTML comment, `<!-- PROCESS: <IDENT> -->` |
| a JSON knob file (`dev/*.json`) | none: JSON has no comments, so the code that reads the knob cites |

Two words stand in an ident's place: `PROCESS: GUESS`, a setting chosen with no ident behind it yet, and `PROCESS: NONE`, no
process decision behind the item. Several idents are comma-separated.

How the checker reads a citation:

- The comment marker counts only at the start of a line or after white space, so a string literal holding the form, as a test
  fixture does, is no citation. A citation may close a line of code (`X = 4  # PROCESS: GUESS`).
- `PROCESS:` must open the comment. A sentence that says "in process:" partway through a comment is no citation.
- A citation whose words open with `<` is the form written out with a placeholder, as this page writes it, and is no citation.
- A citation is read under `rust/gate`, `rust/guard`, `scripts`, the Makefile, `.claude/agents` and `docs`, from every tracked file
  and every untracked file git does not ignore.

## Checklists (plan D15)

A checklist carries `<!-- PROCESS: <IDENT> -->` for the process it encapsulates (or `GUESS`, no ident standing yet), and work done
by a checklist cites that ident and any others relevant (the GM 2026-12-06: "the checklist has an ident, and the checklist also
Uses that ident to refer to the documentation for the process which that checklist encapsulates"). A checklist, for the check: a
file named `*checklist*.md` under `docs/` or `.specify/`, or a `self-assessment.md` anywhere. One with no tag is refused; its tag
is judged as any citation is, under `.specify/` and `docs/process/` too. The checklists standing untagged when 479 T07 landed are
rows of `docs/settings/process-citation-baseline.jsonl`, `{"kind": "checklist", "file": "<path>"}`, which only shrinks: a row whose
checklist is now tagged or gone is refused until taken out, and so is a row the merge base's copy lacks.

## The directory and its files (plan D10)

`docs/process/<IDENT>/`, holding:

| file | holds | |
|---|---|---|
| `decision.md` | the decision, stated as what it is, and its motivation | required |
| `ident.json` | the fields the checker reads (below) | required |
| `history.md` | append-only, a dated entry for each change | required |
| `measurements.jsonl` | dated measurements, one JSON line each, each with its `date` and its `command` | where a value is MEASURED |
| `declined.md` | declined options, each with its numbers and what would reopen it | where one was declined |
| `self-assessment.md` | the self-assessment checklist (plan D19) | where a checklist is declared |
| `criteria.md` | the adversarial reviewer criteria (plan D17) | where a reviewer criterion is declared |
| `assessments/<YYYY-MM-DD>/` | each self-assessment run's record (plan D20) | where one has run |
| `measurements/<YYYY-MM-DD>/<unit>/` | a measurement unit the decision cites, moved from `docs/records/measurements/` (484 T10) | where one is cited |

The checker refuses a missing or empty required file and a file of any other name: the names are predictable so that a reader and
a tool find them, and a misspelled `measurement.jsonl` would hide a record. The coverage ledger's files (`reviewer-notes.md`,
`coverage.jsonl` and the rest) sit at `docs/process/`'s top level and are no ident. A directory there whose name is not an ident's
form is no ident either, but one holding an `ident.json` is refused, since it was meant as one.

A decision's measurements can take its guards' firings (481 FR-013, plan D21; possible, not owed of every ident). `make guards`
names the files citing the ident; for each guard among them, `make guard-log GUARD=<name> SINCE=<YYYY-MM-DD>` lists its firings,
and run again with `EVENT=blocked`, `rewrote`, `escaped` and `reminded` counts each event (an escape is the guard's bypass used);
`make audit`'s second step, `measure audit guards`, counts every guard's at once. The counts are written as one line of the
ident's `measurements.jsonl`: its `date`, its `command` as run, the guards and the `since` date, and the counts. The first is
`docs/process/EVERYTHING_RUNS_THROUGH_MAKE/measurements.jsonl`, the `make-only` guard's firings since 2026-11-30 (481 T17). A
`measurements.jsonl` is owed only under `MEASURED`, so such a line stands under any label.

## `ident.json`

```json
{
  "label": "MEASURED",
  "values": [{"name": "L7R_BUILDERS", "value": 5, "date": "2026-12-01", "measurement": 1, "at": "Makefile:L7R_BUILDERS"}],
  "triggers": [{"kind": "landings", "count": 50, "since": "2026-12-01"}],
  "enforcement": [{"kind": "tool", "what": "make builder-tree refuses a tree past the count"}],
  "self_assessment": [{"kind": "checklist", "what": "self-assessment.md"}],
  "retired": {"date": "2027-01-10", "replaced_by": "<the new ident>", "why": "the rule changed: ..."}
}
```

- `label`, one of the five (plan D11). It is the basis of the current outcome, so it may change while the ident stays.
  - `MEASURED`: a measurement in `measurements.jsonl` backs the current value. The checker requires that file, each line with its
    `date` and `command`. How a figure is measured, and its known limits: `docs/guidance/process/measurement.md`.
  - `RULED`: the GM's ruling, the record of his words named as `check gm-attributions` requires.
  - `CONVENTION`: a choice made for consistency, with no figure behind it.
  - `GUESS`: a value stands with no measurement behind it.
  - `UNMEASURED`: no value stands yet, or there is nothing to measure yet (the meta-idents, which have no procedure).
- `values`, where a value stands: each `{name, value, date, measurement, at}`. `measurement` is its line in `measurements.jsonl`, or
  `null`. `at` is the code item that holds it (plan D13).
- `triggers`, one or more (plan D12), each of four kinds:
  - `{"kind": "date", "due": "YYYY-MM-DD"}`: due on that day.
  - `{"kind": "landings", "count": <n>, "since": "YYYY-MM-DD"}`: due once n tasks have landed on `origin/main` since that day.
  - `{"kind": "figure", "target": "<make target>", "figure": "<a pattern whose first group is the number>", "above": <n>}`, or
    `"below"`: due when the target's printed figure crosses the line.
  - `{"kind": "event", "case": "<the case in words>"}`: never due by any tool. A meta-ident's trigger is "the first case that
    arises".
- `enforcement` and `self_assessment`, two fields kept apart (plan D16; spec FR-018, FR-019). Each is either a list of `{kind, what}`,
  `kind` one of `tool`, `checklist` or `reviewer`, or `{"none": "<why>"}`.
  - `enforcement` says how the process itself is carried: a tool (the mechanically detectable), a checklist step (a judgment at a
    known moment), an adversarial reviewer's criterion (a judgment the author cannot make of their own work).
  - `self_assessment` says how we know the decision is doing a good job when it is evaluated, measured again or tuned. What
    enforces a decision does not answer for its self-assessment.
  - The checker refuses either one missing, a `none` with an empty why, an empty list, an entry without its `what`, or a kind
    outside the three. A fourth kind is added when one is needed (FR-019's named exception).
- `retired`, once the ident is retired: `{date, replaced_by, why}`. `replaced_by` names the new ident, which must have a directory,
  or is `null` where the decision was dropped with no successor. A retired ident's triggers are no longer read.

## The self-assessment checklist (plan D19)

Spec FR-021, FR-022, FR-024, FR-025. The GM, 2026-12-07: a self-assessment's checklist has the reviewer "actually considering each
of the things and then checking them off, rather than just being told to consider each of the things". So `self-assessment.md`
is the form the reviewer answers on, not its brief:

```markdown
# <IDENT>: self-assessment
<!-- PROCESS: <IDENT> -->

- [ ] <the item, a thing to judge>
  evidence: <what its MET needs: a figure, a quote or a command's output>
  origin: <the incident, measurement or coverage ledger item that taught it>

## What is wrong that no item covers?
```

- Each item opens `- [ ] ` at the start of a line; its fields are indented lines under it, `<key>: <value>`, a value running on
  over the indented lines after it (a fenced block of a command's output among them). A heading or an unindented line ends it.
- `evidence:` is required: `check process-idents` refuses an item of an ident's `self-assessment.md` that states none.
- `origin:` names what taught the item (FR-025). An item naming none is a PRUNING CANDIDATE, listed by `make self-assessment-check`
  and never refused.
- The open question, `## What is wrong that no item covers?`, is the checklist's LAST heading, after every item (FR-024):
  `check process-idents` refuses a checklist without it, or with a heading or an item after it. It is no item - it takes no
  verdict, evidence or origin - and each answer written under it is a proposed new item.

A filled copy (a run's record, plan D20) keeps each item's lines and adds, AFTER them, the answer:

| `verdict:` | then |
|---|---|
| `MET` | `evidence:` - the figure, quote or output itself |
| `NOT MET` | `short:` - what falls short |
| `N/A` | `why:` - why the item does not apply |
| `NEEDS-MEASUREMENT` | nothing more: the measurement is owed (FR-026) |

The form's `evidence:` line ABOVE the verdict is what a MET needs; only an `evidence:` after the verdict answers it, so an item left
with the requirement alone is no MET.

`make self-assessment-check FILE=<the filled copy>` (`l7r-gate check process-self-assessment`) checks a reply's completeness, never
its judgment (FR-022): it fails an item with no verdict, with two, or with any word outside the four ("considered" is no verdict),
a MET with no evidence after it, a NOT MET with no short and an N/A with no why; it passes a complete reply whatever its verdicts,
NEEDS-MEASUREMENT included. The lines under the open question are not read.

## A reviewer criterion and the reviewer it goes to (479 T11; spec FR-020, SC-013; plan D17)

An `enforcement` entry of kind `reviewer` is `{"kind": "reviewer", "what": "<the criterion>", "agent": "<the agent>"}`. `what`
names a criterion of the ident's own `criteria.md`, which holds each criterion as a `## <the criterion>` heading and the text under
it; `agent` names the existing agent that applies it, a file `.claude/agents/<agent>.md` (no new reviewer is made for a criterion).
The checker refuses such an entry with no `agent`, an `agent` with no file, and a criterion `criteria.md` has no heading for. A
`self_assessment` entry of kind `reviewer` is the assessor's (plan D18) and names no agent.

The criterion reaches its reviewer in that reviewer's bundle, never its brief: the GM asked (2026-12-07) whether "the shared standard
subagent(s) get a detailed structural brief and then are fed additional context per process decision", and the session's answer he
approved was a few shared agents fed each decision's criteria with the work. The lane's tier review (`make tier-review DO=bundle`,
and a fix-up's check) reads each change's diff for its `PROCESS:` lines - added, removed or context, under the paths and in the
kinds a citation is read from - and, for each ident cited whose entry names `spec-fidelity` (the tier review's agent), adds its
criteria as they stand at the last citing change, under `## The process decisions' reviewer criteria`, a `### <IDENT>` heading
each. The reading is `checks`' `process_idents::criteria` (`cited`, `for_agent`); another agent's bundle takes the same functions
when a criterion first names it.

## A self-assessment run (plan D20)

Spec FR-023, FR-024, FR-026, SC-016, SC-017, SC-019. The GM, 2026-12-07: "two DIFFERENT subagents: one which gathers the metrics
and then a different one that makes the assessment". A run is `docs/process/<IDENT>/assessments/<YYYY-MM-DD>/`, its four files
written in order by different hands, and the assessor's bundle's record of `author.md`. Both bundles name `docs/guidance/process/measurement.md`, how each
figure is measured and its known limits, by its path (479 T35, plan D30):

| file | written by | holds |
|---|---|---|
| `author.md` | the author, first, committed | the checklist filled: each item's verdict and what backs it |
| `figures.md` | the measurer | each figure with its method - the command run and its output |
| `assessor.md` | the assessor, blind to `author.md` | the checklist filled on `figures.md` alone |
| `bundled.json` | `make self-assessment-bundle ROLE=assessor`, which commits it alone as it writes it | `{"author_md": "<blob>"}`, `author.md`'s committed blob as the assessor's bundle was written |
| `findings.jsonl` | `make self-assessment-close` | each item the two verdicts differ on, `{"kind": "differs", "item", "author", "assessor"}` (a verdict `null` where a copy lacks the item), and each open-question answer, `{"kind": "proposed", "by", "item"}` |

1. `make self-assessment-start IDENT=` makes today's run (refused where one stands) and copies `self-assessment.md` into
   `author.md`. The author fills it, passes `make self-assessment-check FILE=` and commits it.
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

What is OWED is listed and never refused:

- a `date` trigger whose day has come;
- a `landings` trigger whose count has landed;
- each place that cites a retired ident.

`make quick`'s run reads dates and landings only.

`make process-owed` (`check process-idents --owed`) lists the same, and also runs each `figure` trigger's make target and reads its
figure against its line. It names each `event` trigger as never due. A figure target that fails, or prints no figure its pattern
matches, is listed as owed, to be read by hand.

`make guards` (`check process-idents --view`, 481 T17, plan D20) is what is enforced, printed on demand and written to no file:
each file citing an ident, with its idents, and under each what its `ident.json` gives - `label`, `values`, `triggers`,
`enforcement`, `self_assessment` and `retired`, a line each. It reads the citations with this check's reader and each
`ident.json` on every run, so a new citation shows on the next run with no other edit; GUESS and NONE are left out, and it
refuses nothing (an ident with no directory or an `ident.json` that does not parse is said where it stands).

THE LANDINGS READER: the count is of the tasks in the tick commits on `origin/main`, whose subject `make land` writes as
`<feature>: T.. T.. ticked (make land)`, each task of each feature counted once, by the commit's own day (`%cs`). A tick
by any other road is not counted: the lane's owed tick (`<feature> T<n> ticked (the lane, ...)`), the direct route's
(`... ticked (the direct route ...)`) and a tick by hand (`T<n> ticked`, `ticked (done by ...)`, `ticked: built inside ...`). A
GUESS that these are rare now: on `origin/main` at 03faa3c7a9, read 2026-12-07 by `git log origin/main --format='%cs %s'`, its
`%cs` at or after the day, the subjects `ticked (make land)`, `ticked (the lane`, `ticked (the direct route` and the other
`T<n> ticked` forms numbered 123, 4, 4 and 11 since 2026-12-04, but 165, 51, 28 and 43 since 2026-12-01. The
reader is `owed.rs` in `rust/gate/crates/checks/src/checks/process_idents/`, pinned by its test
`landings_are_counted_from_main_s_tick_commits`. Once the ident is measured, the count runs from the `base` commit of its
`measurements.jsonl`'s last line (`git log <base>..origin/main`), exact to the landing, so a measurement taken again clears the
trigger on any day and its `since` stays the day it was measured (479 T40); the `since` day counts only before the first
measurement, or where that base is not a commit the clone holds. Pinned by `a_landings_trigger_counts_from_its_last_measurement_s_base`.

## Settings and their baseline (plan D13, feature 479 T06)

A SETTING is a tooling knob whose value is a number: in `rust/gate/` and `rust/guard/`, outside test files, a `const` or `static`
item whose initializer holds a numeric literal (`Duration::from_secs(160)`, an array and `256 * 1024` included; a digit in a
string, a character or a comment is none), read by the claims crate's Rust item reader, which does not enter a function's body or
a `mod` block; in the root `Makefile` a whole line `NAME = <number>`; under `scripts/` a whole line `NAME=<number>`; and in both a
default `${NAME:-<number>}` or `${NAME-<number>}` with an upper-case NAME, one setting per file, name and default however often it
is read. A number has at most one decimal part, so a version is none.

A setting added or changed carries `PROCESS: <IDENT>`, `PROCESS: GUESS` or `PROCESS: NONE`: for a Rust item in its doc comment, on
its own lines, or in the comments and attributes just above it (a module's `//!` doc does not count); for a knob or a default, a `#`
comment on its line or a comment line just above, at any one place its key is read. One marker carries every setting on its line.

THE BASELINE, `docs/settings/process-citation-baseline.jsonl`: every setting that stood uncited when T06 landed, keyed by file, name and
initializer (a Rust item's whole initializer, read from its `=` to the item's ending `;` outside any bracket, with comments dropped
and white space collapsed; 479 T25), not by line. A listed setting passes. The list only shrinks:

- a line the merge base's copy lacks is refused, but where its setting stood uncited in the base's own tree, file, name and initializer
  alike, as read now: the reader catching up (479 T22, a function body's settings; T25, a whole initializer);
- a line whose setting now cites, or is gone or changed, is refused until `scripts/gates/l7r-gate.sh check process-idents --prune`
  drops it;
- a changed initializer is a new key, so the changed setting owes its marker;
- a listed setting moved to another file (same name and initializer) or renamed in its file (same initializer) is carried by its
  old line, one for one.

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
(`guard/shared/src/html_text.rs`): each a `LazyLock::new(|| { ... })` whose first `;` comes before its digits.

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
  unit's source and claims, and each cited ident's `decision.md` and `ident.json`. `make claims-checked KIND=process BUNDLE=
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
