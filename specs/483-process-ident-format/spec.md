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
Amended 2026-12-10: the pilot revised to the GM's second review (US6). Out, the rollout's too: its watch for clone-era wording.
Amended 2026-12-11: the pilot's third revision, a format review, a history quiz (US7); the clone-era watch now a check.
Amended 2026-12-12: the decision quiz, capture rules, a stopping rule (US8). Out, the roll-out's: process-format's wave.

## User Scenarios & Testing

### User Story 1 - The pilot ident, restyled (Priority: P1)

Its scenarios are in `spec-us1-pilot.md` (kept apart for the bar).

### User Story 2 - The summary on every citation (Priority: P1)

Its scenarios are in `spec-us2-summary.md` (kept apart for the bar).

### User Story 3 - The tooling reads both layouts (Priority: P1)

Its scenarios are in `spec-us3-layouts.md` (kept apart for the 20,000-byte bar).

### User Story 4 - 482's proposal, written not built (Priority: P2)

Its scenarios are in `spec-us4-proposal.md` (kept apart for the 20,000-byte bar).

### User Story 5 - The pilot revised to the GM's review (Priority: P1)

Its scenarios are in `spec-2026-12-09.md` (kept apart for the 20,000-byte bar); they amend US1 to US3 where they differ.

### User Story 6 - The pilot revised to the GM's second review (Priority: P1)

Its scenarios are in `spec-2026-12-10.md` (kept apart for the bar); they amend US5 where they differ.

### User Story 7 - The pilot's third revision, the format review and the history quiz (Priority: P1)

Its scenarios are in `spec-2026-12-11.md` (kept apart for the bar); they amend US6 where they differ.

### User Story 8 - The decision quiz, the capture rules and process-format's stopping rule (Priority: P1)

Its scenarios are in `spec-2026-12-12.md` (kept apart for the bar); they amend US7.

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
- **FR-013**: The pilot's history.md records decisions weighed, never what was done, and quotes no one (US5 scenario 4; its form,
  FR-020).
- **FR-014**: The pilot's why.md opens with why the rule exists and is built so (US5 scenario 5); its origin line is cut by FR-021.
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
- **FR-020**: Each history.md entry is a bulleted list with bold labels, each run a Measurements bullet inside the entry it
  informed, and no separate run index, amending FR-016 (US6 scenarios 1 and 2, the latter's named exception).
- **FR-021**: why.md holds only reasons particular to its ident, no origin line, nothing history.md or refs.json holds, and no
  feature or task id (US6 scenarios 3 and 4).
- **FR-022**: The card's lettered items become named rules, cited bare in the decision's own files and as `DECISION.rule`
  elsewhere, the pilot's code and `PROCESS:` lines among them, and checked, amending FR-007, FR-008, FR-017 and FR-018 (US6
  scenarios 5 to 7, the last's exception).
- **FR-023**: No pilot file uses clone-era wording for the system as it stands, and the rollout watches for it; pilot.md
  describes the revision, then the pilot goes back to the GM, FR-001 holding (US6 scenarios 8 and 9, the former's exception).
- **FR-024**: A Reopens threshold is a share of tasks, never a count per hour, day or week (US7 scenario 1).
- **FR-025**: The pilot's scope paragraph and why.md's behavior paragraphs become named rules on the card, each cited at its exit
  in the code, a rule's limit written beside it (US7 scenarios 2 and 3, the former's exception).
- **FR-026**: An escape token is written backticked, and check-process-idents refuses an ident name ending `_OK` (US7 scenario 4).
- **FR-027**: His reviews' format standards are named rules in one file, reviewed by a `process-format` agent on each new,
  rewritten or changed new-layout ident, the testable ones refused by check-process-idents, amending FR-023 (US7 scenario 5,
  its two exceptions).
- **FR-028**: A history quiz, its questions from the source (transcripts only for the pilot or as an answer's only record), a
  blind reader, a control without history.md and, on the pilot alone, one with the full source, and a separate grader, in
  `measurements/quiz/`, run on the pilot before he decides, on a sample at the roll-out (US7 scenario 6, its exceptions).
- **FR-029**: pilot.md lists each 2026-12-11 note's change; the pilot returns to the GM, FR-001 holding (US7 scenario 7).
- **FR-030**: The quiz is the decision quiz (`make decision-quiz`): about half scenario questions on the rules, keyed from outside
  the decision; a run names its readers, a rerun the reader and grader alone, amending FR-028 (US8 scenarios 1 to 3, its exception).
- **FR-031**: The pilot is edited and its quiz rerun until none is confidently wrong, Q7 and Q10 closed (US8 scenarios 4, 5).
- **FR-032**: process-format.md and its agent hold the three capture rules, amending FR-027 (US8 scenario 5).
- **FR-033**: process-format's pilot findings classed by new ground; its stopping rule set from them (US8 scenario 6).
- **FR-034**: pilot.md lists each 2026-12-12 note's change, answering his questions; FR-001 holds (US8 scenarios 7, 8).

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
  why.md opens with why the rule exists and is built so; its features and tasks are named in history.md alone (SC-013).
- **SC-010** (FR-015, FR-016): no phrase the 2026-12-08 pilot quoted from the GM remains; `self_assessment` is a list; each run is in
  `results/<UTC time>Z/` with its command and listed by history.md; `measurements/CLAUDE.md` names `git-writes.py`.
- **SC-011** (FR-017, FR-018): the pilot's generated file lists the coordinator_hooks.rs citation, WHO_MAY_WRITE_WHERE's
  decision.md and 461 T148; a second run changes nothing; the check refuses it edited, and a test new-layout ident lacking each of
  FR-018's three, and passes the tree.
- **SC-012** (FR-019): pilot.md lists every block of the 2026-12-08 files, results.md's among them.
- **SC-013** (FR-020, FR-021): each history.md entry's body is bullets, each opening with a bold label or a run nested under
  Measurements; no "Measurement runs" heading; each run is under one entry; why.md holds no `Origin:` line, no
  `<feature> T<n>` id and no guard-not-note reason.
- **SC-014** (FR-022, FR-023): the pilot's card holds `spec_and_plan_writes` and no lettered item; its code names no letter for a
  rule; the check refuses test idents with a duplicate rule, a lettered item, an unknown `DECISION.rule` (a `PROCESS:` line's
  among them), a malformed rule name, and one whose own files (refs.json aside) name its rule in the full form; passes that same
  reference in its refs.json, and passes a `PROCESS:` line naming a rule of its decision with the summary, which
  `make process-cite` keeps, a second run changing nothing; and passes the tree; refs.json lists the code's rule references; the
  card and why.md say no "clone", nor do history.md's Taken and Reopens bullets (Weighed bullets and run lines excepted, per US6
  scenario 8); pilot.md lists each 2026-12-10 note's change.
- **SC-015** (FR-024, FR-025, FR-026): the pilot's Reopens say no "a day" or "a week"; its card lists `main_session_alone`,
  `pool_required`, `edit_permit`, `escapes_separate` and `git_writes`, each named in the code as `DECISION.rule`; every `_OK`
  token in its files is backticked; the check refuses test idents named `X_OK` or with an unbackticked token.
- **SC-016** (FR-027): each standard is one rule of the file; the check refuses a test ident breaking each testable rule;
  process-format, run on a test ident with a per-day threshold and a ruleless behavior paragraph, names both; its pilot verdict is
  recorded.
- **SC-017** (FR-028, FR-029): the pilot's quiz run holds each question's source (none history.md), the three readers' answers,
  the grader's and token counts; pilot.md lists each 2026-12-11 note's change, the verdict and the counts.
- **SC-018** (FR-030): `make decision-quiz` replaces `make history-quiz`; about half the pilot's questions are scenarios,
  keyed outside its directory; a `READERS=reader` run bundles only the reader and grader.
- **SC-019** (FR-031): the pilot's last quiz run: none confidently wrong, Q7 and Q10 right.
- **SC-020** (FR-032, FR-033): process-format.md and its agent hold the capture rules and the stopping rule; all 43 findings
  have a class and their words.
- **SC-021** (FR-034): pilot.md lists each 2026-12-12 note's change, answers his questions, gives both figures.

## Review history

- 2026-12-08, round 1: CHANGES REQUIRED, 1 item (FR-009 adds the agent contracts), applied.
- 2026-12-08, round 2: FAITHFUL.
- 2026-12-08, the plan's round 1 (25a4d67abd): FAITHFUL, SC-001's last clause and SC-008 judged with the plan.
- 2026-12-09, round 1 (8e9362c06c, D10 refs.json amendment): FAITHFUL.
- 2026-12-10, round 1 (d910852e54, US6 second-review amendment): CHANGES REQUIRED, 3 items (D11 refuses malformed rule names;
  SC-014 measures all four refusals; SC-014 measures history.md clone wording), applied.
- 2026-12-10, round 2 (562e5f8309, the settlements lost off-branch): CHANGES REQUIRED, 4 items (scenario 9 session's answer
  restored; `PROCESS:` rule lines restored, SC-014 merged; scenarios 2, 4, 8 credits restored; round 1 entry made true), applied
  by restoring 54994cc07d and d910852e54 onto 562e5f8309.
- 2026-12-10, round 3 (dffc8d3049, US6 second-review amendment): FAITHFUL.

## Assumptions

- Each new file is under 484's 20,000-byte bar.
- The ident's CLAUDE.md is loaded by Claude Code when a file in its directory is read with the Read tool, as a subdirectory's
  CLAUDE.md is today (the talk-through's answer A).
- Closing 482 as folded into 483 stays with the session, once this spec carries 482's questions (request.md, "482 folded in");
  this spec does not close it.
