# Process idents: naming a process decision and citing it - part 1 of 2

Part 1 of [process-idents.md](../process-idents.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The rule (plan D15, D5; the root `CLAUDE.md`'s "Process idents" points here)

<!-- PROCESS: CONCERN_FITS_EXISTING_IDENT.existing_ident_used, SETTING_CITES_ITS_DECISION.new_setting_cites -->
- New and changed tooling - a setting, a check, a hook, an agent file - cites the process idents it carries out, in a comment
  opening `PROCESS:` (below), or `GUESS` where no ident stands yet, or `NONE` where no process decision is behind it. Which ident,
  or a new one: `docs/process/placement-checklist.md`.
- A checklist carries the ident of the process it encapsulates, and work done by a checklist cites that ident and any others
  relevant ("Checklists", below).
<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.one_place_for_notes -->
- A new note for the process reviewer is written in `docs/process/reviewer-notes.md` alone; any other file that needs it points at
  it there, never copies it.
- `l7r-gate check process-idents`, in `make quick` and the push, holds the citations and the checklists' tags.

## The ident names the decision, not its outcome

The GM, 2026-12-07, `F479/request.md`, "The GM's request". His example: `MEASURED_MAX_BUILDERS` for the decision
that measured capacity and throughput set the most builders at once, never a name like "the max number of builders is 5". The ident
stays while the value it governs, and how that value is measured, change. Several settings may cite one ident.

<!-- PROCESS: CONCERN_NEEDS_OWN_IDENT.changed_rule_same_ident -->
A CHANGED RULE, like a changed value, stays in its ident, with an entry in its `history.md` (`docs/process/process-format.md`,
`history_on_change`). A NEW IDENT is for a decision that is itself replaced, so that the old name no longer says what is decided.
The old ident's `ident.json` then gains `retired`, naming the new one (each new one where it was split), and every place that
cites the old one is listed as owed a check (`make process-owed`) until it is moved.

## The ident's form (plan D8)

Upper snake case, two words or more, matching `^[A-Z][A-Z0-9]*(_[A-Z0-9]+)+$`, at most 40 characters (a GUESS), no word all digits
(a number in a name is an outcome). The name says what the decision is. A label word in it (`MEASURED_...`) is allowed, never
required.

## The citation, in each kind of file (plan D9)

<!-- PROCESS: PROCESS_CITATION_FORM.citation_bare -->

| file | the citation |
|---|---|
| Rust | a `//` comment opening with `PROCESS:` (the one comment form, 477 T576; an old `///` or `//!` reads alike), e.g. `// PROCESS: <IDENT>` |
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

To read what a citation means without loading the decision's files whole, `make process-rule RULES="<IDENT>.<rule> <IDENT> ..."`
(485 T53) prints, per `<IDENT>.<rule>`, the decision's title (its card's summary line), the rule's CLAUDE.md bullet and the why.md
bullet whose bold head names it; a bare `<IDENT>` prints its title alone, and an unknown ident or rule is refused naming the
decision's rules.

## Checklists (plan D15)

A checklist carries `<!-- PROCESS: <IDENT> -->` for the process it encapsulates (or `GUESS`, no ident standing yet), and work done
by a checklist cites that ident and any others relevant (the GM 2026-12-06, `F479/request.md`, "The GM's request"). A checklist, for the check: a
file named `*checklist*.md` under `docs/` or `.tooling/`, or a `self-assessment.md` anywhere. One with no tag is refused; its tag
is judged as any citation is, under `.tooling/` and `docs/process/` too. The checklists standing untagged when 479 T07 landed are
rows of `rust/gate/crates/process_checks/process-citation-baseline.jsonl`, `{"kind": "checklist", "file": "<path>"}`, which only shrinks: a row whose
checklist is now tagged or gone is refused until taken out, and so is a row the merge base's copy lacks.

## The directory and its files (plan D10)

<!-- PROCESS: CONCERN_NEEDS_OWN_IDENT.own_ident_given -->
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
| `history/<nn>.md` | `history.md`'s oldest entries, moved whole by the hand-in or `make file-staged` once it stands past the md-size bar, numbered from 01, oldest first; every reader of the history reads them before `history.md` (477 T695) | where it rolled over |
| `measurements/<YYYY-MM-DD>/<unit>/` | a measurement unit the decision rests on, kept here (484 T10, 503 T68) | where there is one |

<!-- PROCESS: DOCS_IN_ONE_TREE_BY_KIND.measurement_with_its_decision -->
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
  "retired": {"date": "2027-01-10", "replaced_by": "<the new ident>", "why": "the decision was replaced: ..."}
}
```

- `label`, one of the five (plan D11). It is the basis of the current outcome, so it may change while the ident stays.
  - `MEASURED`: a measurement in `measurements.jsonl` backs the current value. The checker requires that file, each line with its
    `date` and `command`. How a figure is measured, and its known limits: `docs/process/measurement.md`.
  - `RULED`: the GM's ruling, the record of his words named as `check gm-attributions` requires.
  - `CONVENTION`: a choice made for consistency, with no figure behind it.
  - `GUESS`: a value stands with no measurement behind it.
  - `UNMEASURED`: no value stands yet, or there is nothing to measure yet (a meta-ident with no procedure yet).
<!-- PROCESS: MAP_DECISIONS_MARKED_APART.about_maps_marked -->
- `about`, `"maps"` on a decision about the maps, the research record or the checks of either, and left out of every other;
  `make split-count` reads it and refuses any other word.
- `values`, where a value stands: each `{name, value, date, measurement, at}`. `measurement` is its line in `measurements.jsonl`, or
  `null`. `at` is the code item that holds it (plan D13).
<!-- PROCESS: DECISION_REMEASURED_AT_TRIGGER.trigger_says_when_owed -->
- `triggers`, one or more (plan D12), each of five kinds:
  - `{"kind": "date", "due": "YYYY-MM-DD"}`: due on that day.
  - `{"kind": "landings", "count": <n>, "since": "YYYY-MM-DD"}`: due once n tasks have landed on `develop` since that day.
  - `{"kind": "figure", "target": "<make target>", "figure": "<a pattern whose first group is the number>", "above": <n>}`, or
    `"below"`: due when the target's printed figure crosses the line.
<!-- PROCESS: IDENT_SPLIT_WHEN_OVERGROWN.overgrown_split -->
<!-- PROCESS: IDENT_SPLIT_WHEN_OVERGROWN.first_case_writes_procedure -->
  - `{"kind": "event", "case": "<the case in words>"}`: never due by any tool. A meta-ident with no procedure yet has
    "the first case that arises".
  - `{"kind": "looks", "task": "<what landed>", "rule": "<its rule, bare>", "figures": {"works": {}, "unbroken": {}, "used": {}}}`, beside a
    trigger of another kind: the looks at a process change (529 T06). A figure holds `target` (`{start}` and `{now}` stand for the times),
    `figure`, `above` or `below`, `before`, and `ongoing: true` where a miss is ongoing damage; or `by_hand`: who reads it and how. `used`
    may say `by`, the look that judges it. `"landed": "<commit>"` where the change landed before its trigger was written.
<!-- PROCESS: DECISION_SELF_ASSESSED.declared_apart -->
- `enforcement` and `self_assessment`, two fields kept apart (plan D16; spec FR-018, FR-019). Each is either a list of `{kind, what}`,
  `kind` one of `tool`, `checklist` or `reviewer`, or `{"none": "<why>"}`.
  - `enforcement` says how the process itself is carried: a tool (the mechanically detectable), a checklist step (a judgment at a
    known moment), an adversarial reviewer's criterion (a judgment the author cannot make of their own work).
  - `self_assessment` says how we know the decision is doing a good job when it is evaluated, measured again or tuned. What
    enforces a decision does not answer for its self-assessment.
  - The checker refuses either one missing, a `none` with an empty why, an empty list, an entry without its `what`, or a kind
    outside the three. A fourth kind is added when one is needed (FR-019's named exception).
<!-- PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule -->
- `untested_by_design`, optional (485 T131): `[{"tests": "<file>" | "<file>::<test>" | "<directory>/", "why": "..."}]`, the tests of the code
  citing the ident that name no card rule on purpose. `check process-idents` holds each such test to name a rule as
  `<IDENT>.<rule>` in its comments (`tested_behaviors_stated`), be listed here, or be counted by
  `rust/gate/crates/process_checks/tested-behaviors-baseline.jsonl`; it refuses an entry with no why, naming no test it finds, or covering only tests that owe no rule.
  An entry covers every test under the file or directory it names. `make process-untested-fold IDENT=<IDENT>` folds two
  or more entries of one why into one naming their file, where it is the reason of every test there that cites no rule, or their
  `tests/` directory, where no test cites one (495 T29). Where two branches
  both changed the list, the carry and the taking of main merge it by whole entry and write `refs.json` again.
- `retired`, once the ident is retired: `{date, replaced_by, why}`. `replaced_by` names the new ident, or a list of the new idents
  where a split made several, each of which must have a directory, or is `null` where the decision was dropped with no successor;
  anything else, an absent key or an empty list included, is refused. A retired ident's triggers are no longer read.

## The self-assessment checklist (plan D19)

<!-- PROCESS: DECISION_SELF_ASSESSED.checklist_is_answer_form -->
Spec FR-021, FR-022, FR-024, FR-025. The GM, 2026-12-07: a self-assessment's checklist has the reviewer actually consider each item and check it off, not merely be told to consider them (`F479/request.md`, "Amendment 2: how a self-assessment is run (2026-12-07)"). So `self-assessment.md`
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

<!-- PROCESS: REVIEWER_CRITERIA_IN_BUNDLE.criterion_kept_with_decision, REVIEWER_CRITERIA_IN_BUNDLE.no_agent_for_one_criterion -->
An `enforcement` entry of kind `reviewer` is `{"kind": "reviewer", "what": "<the criterion>", "agent": "<the agent>"}`. `what`
names a criterion of the ident's own `criteria.md`, which holds each criterion as a `## <the criterion>` heading and the text under
it; `agent` names the existing agent that applies it, a file `.claude/agents/<agent>.md` (no new reviewer is made for a criterion).
The checker refuses such an entry with no `agent`, an `agent` with no file, and a criterion `criteria.md` has no heading for. A
`self_assessment` entry of kind `reviewer` is the assessor's (plan D18) and names no agent.

<!-- PROCESS: REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria -->
The criterion reaches its reviewer in that reviewer's bundle, never its brief: the GM asked (2026-12-07) whether the shared standard subagents get a detailed structural brief and are then fed each decision's context (`F479/request.md`, "Amendment 1: enforcement and self-assessment (2026-12-07)"), and the session's answer he
approved was a few shared agents fed each decision's criteria with the work. The lane's tier review (`make tier-review DO=bundle`,
and a fix-up's check) reads each change's diff for its `PROCESS:` lines - added, removed or context, under the paths and in the
kinds a citation is read from - and, for each ident cited whose entry names `spec-fidelity` (the tier review's agent), adds its
criteria as they stand at the last citing change, under `## The process decisions' reviewer criteria`, a `### <IDENT>` heading
each. The reading is `checks`' `process_idents::criteria` (`cited`, `for_agent`); another agent's bundle takes the same functions
when a criterion first names it.
