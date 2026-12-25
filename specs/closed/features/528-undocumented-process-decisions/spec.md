# Feature 528: the process decisions made since the idents were assigned, found and documented

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-24

**Status**: Open

**Successors**: 527

**Affects**: tooling

**Approved**: the GM, 2026-12-24, "There is one big documentation task I want to do"

**Input**: this feature's `request.md`, whole.

## Why

The GM, 2026-12-24: "since we created our process decisions weeks ago, we have probably implemented a lot of features which, by all
rights, are effectively new process decisions or new process decision rules." He asks to "go back to the point where we created our
process decisions and kind of assigned idents to everything", to "look at our commit history in the develop branch, not main", to
"find all of the things that we've done which are effectively either new process decisions, which should result in a new ident, or
new process decision rules", and then: "Document the current state of it, and then do the annotation in the code and in the
documentation".

That point is 2026-12-07: the first idents were written in commit `52f3a7c222`, and 104 of the 163 standing now were written that
day, under `dev/process/`; `6b5c607486`, of 2026-12-08, moved them to `docs/process/`. (Observed 2026-12-24 on develop at
`3379d5f11d`, method: each standing ident's first `decision.md` or `ident.json` at either path, dated by git.) The other 59 came
later, so part of what was decided since is documented already.

## Scope

In: every process decision made on `develop` in that span, a process decision being what `docs/process/process-idents.md` says it
is, "a choice about how the project's work is done", decisions about how maps are drawn included.

Out: changing what any tool does; a check or procedure to keep the gap from opening again, which the GM did not ask for here.

## User Scenarios & Testing

### User Story 1 - The undocumented decisions are found (Priority: P1)

**Independent Test**: take any commit of the span; the findings list accounts for what it decided, or a standing card states it.

**Acceptance Scenarios**:

1. **Given** a change that reached `develop` in the span and chose something about how the work is done, **When** no card states that
   choice, **Then** the findings list holds it, as a new rule of a standing ident or as a new ident.
2. **Given** a change that altered what a standing card says, **When** the card still says the old thing, **Then** the list holds it
   as a stale card.
3. **Given** a change on `develop` that has not landed on `main`, **When** the survey is taken, **Then** it is read like any other.

### User Story 2 - Each is documented as it stands now (Priority: P1)

**Independent Test**: read a finding's card beside the code that carries it; the two agree, or `why.md` says where the code falls
short and a task is filed for it.

**Acceptance Scenarios**:

1. **Given** a finding that fits a standing ident, **When** it is documented, **Then** that ident's card holds it as a named rule.
2. **Given** a finding that fits none, **When** it is documented, **Then** it has an ident and a directory of its own.
3. **Given** a decision made in the span and changed again later in it, **When** it is documented, **Then** the card says what holds
   now, not what was first decided.

### User Story 3 - What carries each decision cites it (Priority: P1)

**Independent Test**: from a finding's rule, its citations lead to the code and documents that carry it.

**Acceptance Scenarios**:

1. **Given** a documented finding, **When** the code or document that carries it is read, **Then** a `PROCESS:` citation there names
   its ident and rule, in place of any `GUESS` or `NONE` that stood for it.

### Edge Cases

- No source gives a decision's reason: its files say that the reason is not recorded; none is supplied.
- The survey finds a tool that does not do what was decided: the card keeps the rule, `why.md` says where the code falls short, and
  the fault is filed as a task (`old_rules_kept` in `docs/process/process-format.md` treats a conversion so).
- A decision made in the span and since withdrawn: ruled out in the list, with that as its reason.
- A number the survey raised that chooses nothing about how the work is done is no process decision: it is ruled out in the list,
  with that as its reason. A number that carries such a choice is a finding like any other, whether or not its value was ever
  measured, and cites its `<IDENT>.<rule>`.

## Requirements

- **FR-001** (US1): The survey reads what reached `develop` from `52f3a7c222` to `develop`'s tip when the survey is taken, landed on
  `main` or not, and compares each choice about how the work is done with the cards as they stand.
- **FR-002** (US1): The feature's folder holds the findings list. It names the span's two commits, and gives each finding its source
  (commit or task), its kind (new rule, new ident, stale card) and its outcome: the `<IDENT>.<rule>` that documents it, or ruled out
  and why.
- **FR-003** (US2): Each finding not ruled out is documented in `docs/process/<IDENT>/`, in the current state of the decision, by
  `docs/process/process-format.md`, under the ident `docs/process/placement-checklist.md` gives it.
- **FR-004** (US2): A reason is taken from a source that is named; where none records it, the files say it is not recorded.
- **FR-005** (US3): The code and documents that carry each documented finding cite it, in the form
  `docs/process/process-idents.md` gives.
- **FR-006** (US2, US3): Only documentation and comments change. No tool's behavior does; a fault found becomes a task.

## Success Criteria

- **SC-001** (FR-001, FR-002): the list names both ends of the span, every commit between them was given to a reader, and no finding
  lacks an outcome.
- **SC-002** (FR-003, FR-005): each `<IDENT>.<rule>` the list names stands on its card and is cited where it is carried, and
  `l7r-gate check process-idents` passes.
- **SC-003** (FR-004): the `process-format` agent's verdict on each ident written or changed leaves no reason standing unsourced.
- **SC-004** (FR-006): the feature's changes to code files are to comments alone.

## Assumptions

Choices of this spec, none of them the GM's words:

- A stale card is a finding: he names new idents and new rules, and "Document the current state of it" is read to reach a card that
  says what no longer holds.
- The span opens at the first ident written, not at the end of that day's writing, so that nothing decided between is missed; what
  the day's later idents already cover is no finding.
- He asks for "as much of that knocked out as tonight as possible": each finding is documented and cited on its own, so whatever is
  done tonight stands without the rest.

## Review history

- 2026-12-24, round 1: CHANGES REQUIRED, 2 items (tuned-number exception removed; US2's test admits code falling short), applied.
- 2026-12-24, round 2: FAITHFUL.
