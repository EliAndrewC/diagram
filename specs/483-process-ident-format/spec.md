# Feature 483: the process ident directory's format - one pilot ident for the GM's review, and the summary on each citation

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-08

**Status**: Open.

**Affects**: tooling, review process

**Approved**: the GM, 2026-12-08, "And also do whatever other parts of 483 it makes sense to do in advance of that review, of course."

**Input**: `request.md`, every section, and `specs/482-coverage-sources-format/request.md`, folded in (482#0, the GM 2026-12-08: "yes
definitely"). The GM's words are under 483's headings "The question (2026-12-07)", "The direction he gave, and the filing
(2026-12-07)", "483#0 / 483#2, answered (2026-12-07)", "482 folded in (2026-12-08)" and "The overnight pilot (2026-12-08)", and under
482's "His concerns (2026-12-07)"; the session's escalation-checked answer is under "The coordinating session's answer". This spec
points to them and quotes only a short phrase a requirement rests on. The settled specifics are under 483's section "The
talk-through, recorded (2026-12-08)": the session's escalation-checked answers the GM accepted, in its subsections "The session's
answer on CLAUDE.md and the layout" (cited here as the talk-through's answer A to F), "The citation summary, as the session laid it
out after 483#0/#2" and "The overnight plan, as the session answered the GM's request". They hold the pilot ident
(`COORDINATOR_ONLY_ORCHESTRATES`); the layout (a CLAUDE.md rule card of about 1-1.5 KB, why.md, history.md taking the rulings,
decision.md going away, the checker, the claims fingerprint and the process-drift bundle following both layouts); the `summary`
field, its citation check and the make target that rewrites citations; and 482's proposal. They are the session's words, accepted by
the GM, not his own. That section also records that the talk-through ran, which meets the 2026-12-07 status line ("No spec is
drafted until ... talked the specifics through").

## Why

The GM finds decision.md hard to read: large blocks of text in table cells (request.md, "The question"). Measured on main at
22c14a227c (the session's answer): 92 of 104 decision.md files carry an "Its guards" table whose rule cell is a whole paragraph on
one physical line; the median file's longest line is 1,246 characters, the longest 6,930. A cell mixes the rule, its why, his quoted
words, the feature history and the enforcement, and history.md holds provenance alone. He asked whether the ident directory should
carry a CLAUDE.md, kept "light, keep it small and terse", with what need not load every time kept elsewhere (request.md, "The
direction he gave"); that the rule reach the code citing it as a one-line summary on each citation, "mechanically checkable"
(483#0); and that it be tried on one ident he reviews before any other is touched.

## Scope

In (request.md, "The overnight plan"): one pilot ident, `COORDINATOR_ONLY_ORCHESTRATES`, restyled to the new layout (US1); the
`summary` field and its citation check, and a make target that rewrites an ident's citations from its ident.json (US2, "The citation
summary"); the tooling reading both layouts (US3); a written proposal for 482's open questions (US4).

Out: the other 103 idents and their summaries. They wait for the GM's review of the pilot ("The overnight plan") and are restyled
only after he has agreed it, "then and only then" (request.md, "The direction he gave"); the rollout is a later amendment of this
spec. The pilot's card follows the sections of the talk-through's answer C (US1 scenario 1), but no check enforcing a card's length
or its sections is built for the pilot (the length check the session's first answer proposed is left to his review). Out too:
building anything 482's proposal names; 482's own files are not edited here.

Amended 2026-12-09: the pilot revised and reviewed again (US5); the other 104 idents wait (FR-001). Out, the rollout's: refusing an old-layout `"none"`, an empty history.md, the format doc.

## User Scenarios & Testing

### User Story 1 - The pilot ident, restyled (Priority: P1)

The GM opens `docs/process/COORDINATOR_ONLY_ORCHESTRATES/` in the morning and finds the layout proposed for every ident, filled in for
this one, beside a note of what was moved where.

**Acceptance Scenarios**:

1. **Given** the pilot's directory, **When** it is restyled, **Then** it holds (the talk-through's answer C and "The overnight
   plan"): `CLAUDE.md`, a terse rule card opening with the ident's one-line summary word for word ("The citation summary"), then the
   rule (1-3 sentences), enforced by (bullets), escape (when fair), and trigger; about 1-1.5 KB and never holding the rationale (answer A); `ident.json` with a `summary`; `why.md`; `history.md`; and its `measurements/`, which 484 T10 moved
   into the folder. decision.md is gone, split into CLAUDE.md and why.md (answer C).
2. Superseded 2026-12-09 by US5 scenario 4.
3. Superseded 2026-12-09 by US5 scenario 9.
4. **Given** material about this ident tracked outside its directory (the GM: "Perhaps even pull in some things that are currently
   being tracked elsewhere"), **When** the pilot looks at the candidates the talk-through's answer D names (the ident's entry in
   docs/process/process-decisions.md, its rows in docs/gm-rulings.md and docs/process/audits/, and the arbiter rulings that name it),
   and a search for the ident's name over docs/, dev/ and specs/ (the spec's choice, to catch what D did not name), **Then** each is
   either moved into the directory or pointed to from it, and the note lists each with how much exists and why it was moved or
   pointed to (answer D: "the pilot will show ... whether moving it or pointing to it is better"); a hit in a request.md, his words,
   is never moved.

### User Story 2 - The summary on every citation (Priority: P1)

A builder editing a file that cites an ident sees the rule in one line beside the citation, without the ident's CLAUDE.md loading.

**Acceptance Scenarios**:

1. **Given** an ident.json with a `summary` (one line of about 80 characters, "The citation summary"; the check refuses one over
   120 characters, a GUESS bound on "about"), **When** check-process-idents runs, **Then** every citation naming that ident carries
   the summary word for word after the ident, in the form `PROCESS: <IDENT> - <summary>` ("The citation summary"), and a citation
   lacking it, or carrying other words, is refused with a message printing the exact line to paste ("The citation summary") and
   naming the make target of scenario 3.
2. **Given** an ident.json with no `summary`, **When** the check runs, **Then** it passes the ident and its citations as today.
   EXCEPTION (this spec's, for `spec-fidelity` to rule on): the summary is optional until the rollout gives every ident one (the
   other 103 idents' summaries wait for the GM's review, "The overnight plan").
3. **Given** an ident with a summary, **When** the make target runs with that ident, **Then** every citation naming it is rewritten
   from ident.json to carry the summary ("The citation summary"), and a second run changes nothing.
4. **Given** a citation naming several idents (an upper bound: 50 lines at 0a223fff90 hold `PROCESS:` and a later comma, `git grep
   -h 'PROCESS:' -- rust scripts .claude Makefile mk tests | grep -c 'PROCESS:[^,]*,'`, prose and string literals among them), **When** one of its idents has a summary, **Then** the make target splits off
   that ident onto its own citation line carrying its summary, and the rest stay on the original line (the spec's choice: one
   summary per line keeps the check a match on one line). The pilot's citation, `` //! PROCESS: `COORDINATOR_ONLY_ORCHESTRATES`,
   `WHO_MAY_WRITE_WHERE` `` in `rust/guard/src/guards/coordinator_hooks.rs`, becomes two lines, the second bare.
5. **Given** a new-layout ident with a summary, **When** the check runs, **Then** its CLAUDE.md's first line carries the summary
   word for word, or it is refused (the card opens with the summary, "The citation summary"; that the check holds it there too is
   the spec's choice).

### User Story 3 - The tooling reads both layouts (Priority: P1)

While the pilot waits for review and the rollout runs in waves, 103 directories keep the old layout and at least one has the new.
check-process-idents accepts both layouts during the rollout, and the process claims' fingerprint and the process-drift bundle follow
both ("The overnight plan"). Answer C says the claims are "bundled with" each cited ident's decision.md as well as fingerprinted on
it; the triage bundle in `rust/gate/crates/claims/src/claims/process/bundles.rs` reads decision.md's changed blocks too, so the
spec reads C's "bundled with" as taking in the triage bundle, and it follows both layouts as well (the spec's reading). The
`process-drift` and `claims-triage` agent contracts (`.claude/agents/process-drift.md`, `.claude/agents/claims-triage.md`) tell
the agents reading those bundles to judge against decision.md, so they name both layouts too. The list is what
`git grep -n 'decision\.md' -- rust scripts .claude Makefile mk tests` turned up at 315d1803df that reads the file by name: the
check (`ident.rs`), `found::decision` (`found.rs`, used by the fingerprint and both bundles) and those two agent contracts. Docs
that only describe decision.md (`docs/guards/CLAUDE.md`, `docs/process/process-idents.md`) wait for the rollout; the process
self-assessment, `scripts/land-tooling.sh` and the coverage check go by the folder, not the file name.

**Acceptance Scenarios**:

1. **Given** an ident directory holding `decision.md`, **When** check-process-idents runs, **Then** it is read as the old layout
   (decision.md, ident.json, history.md required), as today.
2. **Given** one holding `CLAUDE.md` and `why.md` and no decision.md, **When** the check runs, **Then** it is read as the new layout
   (CLAUDE.md, ident.json, why.md, history.md required; the optional files as today).
3. **Given** one holding decision.md beside CLAUDE.md or why.md, or neither layout's required files, **When** the check runs,
   **Then** it is refused, naming the two layouts.
4. **Given** a new-layout ident cited by code, **When** the process-claims fingerprint is taken, **Then** it reads CLAUDE.md's and
   why.md's blocks, in that order, folded as decision.md's are, in place of decision.md's; and the triage bundle and the
   process-drift bundle copy CLAUDE.md and why.md where they copy decision.md for an old-layout ident.
   EXCEPTION (this spec's, for `spec-fidelity` to rule on): two layouts are accepted until the rollout ends ("The overnight plan":
   "during the rollout"); the rollout's amendment says when the old one is refused.

### User Story 4 - 482's proposal, written not built (Priority: P2)

The GM reads, beside the pilot, a short written proposal, not built ("The overnight plan"), for `docs/process/coverage-sources.md` (482: hand-written, 35,082 bytes at 0a223fff90
by `wc -c`; "The items kept elsewhere" restates coverage.jsonl by hand; "Every matched line outside the notes" is a pasted grep).

**Acceptance Scenarios**:

1. **Given** 482's open questions, **When** the proposal is written, **Then** it answers each: the format he wants; whether each
   section becomes its own generated file or a make target prints it on demand and nothing is stored; and whether the same
   treatment applies to other hand-kept lists of references (481 handles docs/guards.md).
2. **Given** the proposal, **When** the pilot is handed over, **Then** it sits in 483's feature folder beside the pilot's note, and
   nothing it proposes is built before his direction.

### User Story 5 - The pilot revised to the GM's review (Priority: P1)

Its scenarios are in `spec-2026-12-09.md` (kept apart for the 20,000-byte bar); they amend US1 to US3 where they differ.

### Edge Cases

- Adding a summary to ident.json, rewriting a citation and restyling the pilot each change what the process-claims fingerprint reads
  (ident.json, the citing unit's text, the decision's blocks), so the claims citing the pilot become owed a re-check (report-only
  while the claims switch stands at report, the session's answer).
- A citation in a Markdown file (`<!-- PROCESS: ... -->`) or a shell file (`# PROCESS: ...`) carries the summary the same way,
  inside its comment form.
- A summary containing `-->` would end a Markdown citation's HTML comment early; the check refuses such a summary in ident.json.
- The format doc, `docs/process/process-idents.md`, is rewritten at the rollout; until then pilot.md describes the new layout
  and holds the always-true facts.
- The ident's CLAUDE.md loads whenever a session reads a file in its directory with the Read tool, why.md or a measurement among
  them; a grep, a bash read or check-process-idents does not load it (answer A). The GM named this cost ("The direction he gave");
  a sweep that Read-s many idents is why the card stays about 1-1.5 KB with no rationale (answer A).

## Requirements

- **FR-001**: The pilot ident is restyled to the new layout of US1 scenario 1; no other ident's files change until the GM has
  reviewed the pilot and agreed it (request.md, "The direction he gave"; 2026-12-09, "keep iterating until I like what I
  see"): no commit of 483 before then changes another ident's directory.
- **FR-002**: Superseded 2026-12-09 by FR-019.
- **FR-003**: Superseded 2026-12-09 by FR-013.
- **FR-004**: Superseded 2026-12-09 by FR-014 and FR-015.
- **FR-005**: What US1 scenario 4 finds about the pilot outside its directory, answer D's named candidates and the search's hits,
  is each moved in or pointed to from it, and the note lists each with how much exists and why it was moved or pointed to; nothing
  in a request.md moves.
- **FR-006**: ident.json takes an optional `summary`: one line of about 80 characters ("The citation summary"), refused over 120
  characters (a GUESS) or holding `-->`.
- **FR-007**: check-process-idents holds every citation of an ident with a summary to carry it word for word, printing the exact
  line to paste when it refuses one, and a new-layout CLAUDE.md to open with it; an ident with no summary passes (US2, its named
  exception).
- **FR-008**: A make target rewrites every citation of one ident from its ident.json, splitting a several-ident citation as US2
  scenario 4 says, and is idempotent. Its name is the plan's.
- **FR-009**: check-process-idents, the process-claims fingerprint, the triage bundle, the process-drift bundle, and the
  `process-drift` and `claims-triage` agent contracts that read them, accept both layouts and refuse a mix (US3, its named
  exception; the list is US3's search).
- **FR-010**: A proposal for 482's open questions is written in 483's feature folder and not built (US4).
- **FR-011**: FR-006 to FR-009 are built before the GM's review ("The overnight plan", under the GM's "do whatever other parts of
  483 it makes sense to do in advance of that review"). Where his review renames or changes the new layout's files, the check,
  the fingerprint and the bundles follow it in the amendment that applies that review (FR-018 for 2026-12-09).
- **FR-012**: The pilot's files hold no line true of every ident, no title restating the path and no index of the standard set;
  the card opens with the summary alone (US5 scenarios 1 to 3).
- **FR-013**: The pilot's history.md records decisions weighed, never what was done, and quotes no one (US5 scenario 4).
- **FR-014**: The pilot's why.md opens with why the rule exists and is built so; origin in a line (US5 scenario 5).
- **FR-015**: No pilot file quotes the GM; his words are named by feature and task (US5 scenario 6).
- **FR-016**: The pilot's `self_assessment` names a measure; `measurements/` holds its runs in `results/`, indexed by
  history.md, and a CLAUDE.md naming its tools (US5 scenarios 7, 11 and 12).
- **FR-017**: A JSON file a make target generates in a new-layout ident's directory lists its citations, the files naming it, and
  the tracked paths and feature and task ids its own files name; the check refuses it stale. It replaces why.md's FR-005 list (US5
  scenario 8, its named exception).
- **FR-018**: check-process-idents refuses a new-layout ident with no run in `measurements/results/`, a `"none"` self-assessment or a
  card not opening with the summary alone, amending FR-007 (US5 scenario 10, its named exception).
- **FR-019**: pilot.md lists each block of the 2026-12-08 files as kept, rewritten or cut; then the pilot goes back to the GM,
  FR-001's gate holding until he agrees it (US5 scenario 9).

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-005): the pilot's directory holds exactly US1 scenario 1's files; no commit of 483 touches another
  ident's directory; the note lists every block of the old decision.md as kept, rewritten or cut (SC-012), and each item US1 scenario 4 found
  outside the directory with how much exists and why it was moved or pointed to. FR-002's part: SC-012.
- **SC-002** (FR-004): Superseded 2026-12-09 by SC-010.
- **SC-003** (FR-003): Superseded 2026-12-09 by SC-009.
- **SC-004** (FR-006, FR-007): with a test summary, the check refuses a citation lacking it or carrying a changed word, its message
  holding the exact line to paste, and a CLAUDE.md not opening with it; it passes every ident without a summary; it refuses a
  summary holding `-->` or over 120 characters.
- **SC-005** (FR-008): run on the pilot, the target leaves the citation in coordinator_hooks.rs as two lines, the first carrying the
  summary; run again, it changes nothing; the check then passes.
- **SC-006** (FR-009): the check passes the tree with the pilot new and 103 old; it refuses a test directory holding both
  decision.md and CLAUDE.md; `make claims-owed KIND=process` and both bundles run with the pilot new, and the bundles carry its
  CLAUDE.md and why.md; the `process-drift` and `claims-triage` agent contracts name CLAUDE.md and why.md beside decision.md.
- **SC-007** (FR-010): the proposal answers each of US4 scenario 1's three questions by name, and no file outside 483's feature
  folder changes for it.
- **SC-008** (FR-011): the commits building FR-006 to FR-009 are made before the pilot is handed to the GM for his review.
- **SC-009** (FR-012, FR-013, FR-014): a grep of the pilot finds none of US5 scenario 1's four lines, "Files here" or a line
  opening `# COORDINATOR_ONLY_ORCHESTRATES`; each history.md entry names its option, choice, why, reopener, feature and task;
  why.md opens with why the rule exists and is built so; one line names its features and tasks.
- **SC-010** (FR-015, FR-016): no phrase the 2026-12-08 pilot quoted from the GM remains; `self_assessment` is a list; each run is in
  `results/<UTC time>Z/` with its command and listed by history.md; `measurements/CLAUDE.md` names `git-writes.py`.
- **SC-011** (FR-017, FR-018): the pilot's generated file lists the coordinator_hooks.rs citation, WHO_MAY_WRITE_WHERE's
  decision.md and 461 T148; a second run changes nothing; the check refuses it edited, and a test new-layout ident lacking each of
  FR-018's three, and passes the tree.
- **SC-012** (FR-019): pilot.md lists every block of the 2026-12-08 files, results.md's among them.

## Review history

- 2026-12-08, round 1: CHANGES REQUIRED, 1 item (FR-009 adds the agent contracts), applied.
- 2026-12-08, round 2: FAITHFUL.
- 2026-12-08, the plan's round 1 (25a4d67abd): FAITHFUL, SC-001's last clause and SC-008 judged with the plan.
- 2026-12-09, round 1 (8e9362c06c, D10 refs.json amendment): FAITHFUL.

## Assumptions

- Each new file is under 484's 20,000-byte bar.
- The ident's CLAUDE.md is loaded by Claude Code when a file in its directory is read with the Read tool, as a subdirectory's
  CLAUDE.md is today (the talk-through's answer A).
- Closing 482 as folded into 483 stays with the session, once this spec carries 482's questions (request.md, "482 folded in");
  this spec does not close it.
