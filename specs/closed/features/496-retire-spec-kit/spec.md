# Feature 496: retire Spec Kit - its commands, scripts and extensions deleted, our own files moved out of its folder, its name out of our code, and every constitution rule ruled

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-18

**Status**: Open

**Affects**: tooling

**Approved**: the GM, 2026-12-18, "Yes, please open the feature to retire Spec Kit and file the two measurements."

**Input**: both sections of `request.md` as it stood at 0ca936b87f: "2026-12-18: the GM on Spec Kit, and on features and tasks"
(cited here as "his words") and "2026-12-18: what the session proposed, and his yes" (cited as "the proposal"); amended to its
section "2026-12-19: no sign-off on the deletions", as it stood at d3f62ecd75 (cited as "his words of 2026-12-19"). Four sources
stand behind this spec, and each requirement says which it rests on:

- **His words**, mostly the reason and a question: "I wonder if we should just get rid of Spec Kit entirely", the parts he does
  not understand being ones he is "using in kind of a square peg, round hole way", and since "we have essentially built our own set of tooling around how we do
  features and tasks". On the constitution: its things "would, in some cases, get saved and put into things like CLAUDE.md files
  and other documentation", some "we might be able to just delete it as redundant", and some "might not matter anymore because it
  is essentially duplicative of our various process decisions, which are going to be the canonical place for all of that".
- **The proposal**, which his yes answers: delete the 14 commands, the scripts and the extensions; move our own templates and data
  files out of its folder; rename "speckit" in our code after the `l7r_shared` split (494 T39, T40); sort the constitution rule by
  rule; "Its first task rules on every constitution rule, and nothing is deleted until you've seen what would be dropped."
- **His words of 2026-12-19**, which replace that last condition, his seeing the list: "I don't need to sign off on the speckit
  deletions, I trust you to handle them based on the plan you've outlined." The rest of the plan he trusts stands.
- **The session's choices**, neither his words nor the proposal's, each marked "a choice" where it stands: the constitution's
  change log is not carried, its citations are repointed, Spec Kit's unused templates go with its scripts, and what this spec adds.

## Why

Spec Kit came in as an experiment in breaking larger work into documented, enumerated parts. What the project uses today is its own
tooling over files that stand in Spec Kit's directories, "just doing their own thing completely apart from the Spec Kit process"
(his words), and the project enforces its rules by checks, hooks and review agents, not by a text a session is asked to remember. He
would rather drop the parts he does not understand or use as intended, in favor of the process decisions he has "really taken the
time to nail down". His further reason is that he plans to extract the parts of the process "that are not specific to making maps"
into their own project; that extraction is not this feature's work.

What stands today (observed 2026-12-18 at 0ca936b87f, method: `git ls-files`, `wc -c` and `git grep` over the coordinator's tree):

- 14 skills, `.claude/skills/speckit-*`, 117,793 bytes of `SKILL.md`; 40 tracked files under `.specify/`.
- `.specify/memory/constitution.md`, 177,726 bytes, of which the opening comment, its change log, is the 54,104 bytes before the
  title at line 727.
- 139 files under `rust/`, `scripts/` and the `Makefile` name `.specify/`, many in a comment only; 348 files there hold "speckit" in
  any case, on 821 lines.
- 247 lines in 165 files cite the constitution by numeral, as "constitution XIV" or "Principle XII" (the pattern
  `([Cc]onstitution,? +([Pp]rinciple +)?|[Pp]rinciple +)[IVX]+\b`, outside `specs/`, `docs/records/`, the constitution, the skills and
  `tests/hooks/fixtures/`). A bare "(XIII)", as CLAUDE.md writes it, is not in that count.

## Scope

In: (1) an inventory ruling every rule of the constitution, and the coordinating session's rulings on the list of what would go,
before anything is deleted (US1); (2) the rulings carried out, the constitution deleted and its citations repointed (US2); (3) Spec
Kit's commands, scripts, extensions and unused templates deleted (US3); (4) our own templates and data files moved out of `.specify/` (US4); (5) the name
"speckit" replaced in our code and make targets, after the split (US5).

Out:

- What features, tasks and a backlog should become, and whether a task should have steps or be batched: his second paragraph, which
  waits for the two measurements, 489 T92 and T93.
- Extracting the process tooling into its own project: his reason, not this work.
- How features and tasks are recorded day to day: `specs/open/features/NNN-slug/`, `request.md`, the spec, plan sections, tasks, reviews and our
  tooling over them go on working as they do (FR-012). Nothing here changes their format.
- The environment variables `SPECIFY_FEATURE` and `SPECIFY_FEATURE_DIRECTORY`, which our tooling and every session's shell use: the
  proposal names "speckit", and these are not it (a choice, the simpler reading).

## User Scenarios & Testing

### User Story 1 - Every rule ruled, and what would go checked before it goes (Priority: P1)

The first task is the inventory. It takes the constitution whole - the principles and their clauses, the Technical Standards, the
Development Workflow and the Governance section - and gives each rule one ruling. A rule is one obligation a session, a tool or a
document is held to; a clause holding several is split into them (a choice, so that a part nothing enforces is not lost under one
that is). The coordinating session rules on the list, in the GM's place, before anything is deleted (a choice: FR-002).

**Acceptance Scenarios**:

1. **Given** the constitution at the inventory's commit, **When** the inventory is done, **Then** every rule in it has one row: where
   it stands, the rule in a line, its ruling and the ground. The rulings are the proposal's three: already enforced, so deleted;
   still wanted, so moved; no longer matters, so dropped.
2. **Given** a rule ruled already enforced, **When** its row is read, **Then** it names the process decision or check that enforces
   it, and the inventory's author has opened that decision or check and found the rule there, not judged it by its title.
3. **Given** a rule ruled still wanted, **When** its row is read, **Then** it names the decision or document that owns the subject
   and will hold it.
4. **Given** the inventory done, **When** the list is read, **Then** it gives every rule ruled dropped (US3 scenario 3's
   among them), with why it no longer matters, and every rule ruled already enforced, with what enforces it, says that the change
   log is not carried, and marks each rule dropped on judgment, not on a RETIRED mark in its own text.
5. **Given** the session has not ruled on each row so marked, **When** any task of this feature would delete a file or a rule,
   **Then** it waits; the moves of US4 and the rename of US5, which delete nothing, do not wait on it. No task waits on the GM.
6. **Given** the session's ruling changes a row, **When** the rulings are carried out, **Then** the row gives the new ruling with its
   ground and is followed.

### User Story 2 - The constitution goes, and no rule still wanted goes with it (Priority: P1)

**Acceptance Scenarios**:

1. **Given** a rule ruled still wanted, **When** the constitution is deleted, **Then** the rule already stands in the home its row
   names, with the GM's words it quotes and their date.
2. **Given** a live file citing the constitution by numeral, by "Principle N", by a clause number or by its path, **When** the
   constitution is deleted, **Then** the citation names the decision, check or document that now holds that rule; a citation of a
   rule that was dropped is removed, and the sentence around it still reads.
3. **Given** a review agent, a guard's message or a template that told its reader to judge by a principle, **When** it is read after
   the deletion, **Then** it names where the rule is now and the reader can open it.

### User Story 3 - Spec Kit's own files are gone (Priority: P1)

**Acceptance Scenarios**:

1. **Given** the list ruled on (US1 scenario 5), **When** the deletion lands, **Then** the 14 `speckit-*` skills, and `.specify/`'s
   `scripts/`, `extensions/`, `extensions.yml`, `integrations/`, `workflows/`, `integration.json` and `init-options.json` are gone,
   with the code of ours that served only them: `l7r-gate speckit` (`rust/gate/crates/author/src/speckit.rs`) and its tests.
2. **Given** a template under `.specify/templates/`, **When** it is ruled ours or unused, **Then** it is ours where anything outside
   Spec Kit's own commands and scripts reads it, by a search the task records, and unused otherwise.
3. **Given** any file this feature deletes - a skill, a script, an extension or its settings, a template - carrying a rule this
   project wrote into it, **When** the inventory is made, **Then** that rule is a row in it like the constitution's, ruled and
   listed with them. The search that finds them: each file to be deleted whose sha256 is not the one Spec Kit recorded at its
   install (`.specify/integrations/claude.manifest.json` and `speckit.manifest.json`), or that they do not list, is read whole. Known
   today: `speckit-specify/SKILL.md` (no feature branch, the claimed number, the request saved verbatim, the speed-feature and port
   rules), `extensions.yml` (no feature branches), `setup-plan.sh` (never over an existing plan) and `tasks-template.md` (the three
   research boxes).
4. **Given** a live document that sends a reader to a `/speckit-` command, **When** it is read after the deletion, **Then** it gives
   the route this project uses: the claim, the GM's words, the spec and its review, the plan sections, the tasks.

### User Story 4 - Our own files stand in a home of ours (Priority: P2)

**Acceptance Scenarios**:

1. **Given** the move landed, **When** the tooling runs, **Then** it reads the templates that are ours (`trial-template.md`,
   `derivation.md`, `phase-checklist.md` and any other US3 scenario 2 finds) and `affects.json` from their new home, and the checks
   that scanned them under `.specify/` scan them there.
2. **Given** the plan template's Constitution Check, **When** the rulings are carried out, **Then** each of its lines follows the
   ruling of the rule it checks: kept and pointed at the new home, or deleted (a choice).
3. **Given** the state kept under a `.specify/` and never committed, **When** the move lands, **Then** it stands in the new home with
   nothing lost, downloaded again or committed: each tree's `feature.json`, and in the mirror everything
   `git -C /diagram status --porcelain --ignored -- .specify` lists at the move - on 2026-12-18 `feature-numbers.jsonl`,
   `download-ids.jsonl`, `prefixes.jsonl` and `sources-consulted.jsonl`, each with its `.lock`, `source-archive/` with its `.lock`
   and `source-archive.unpushed`, `search-seen/`, `page-cache/` and `model-cache/`.
4. **Given** sessions and builders' trees on code from before the move, **When** one of them and one on the new code both take a
   number from the same shared ledger - a feature number, a download id, or a glossary, question or source number
   (`prefixes.jsonl`) - **Then** they get different numbers: the two never hold separate locks or ledgers.

### User Story 5 - The name leaves our code (Priority: P2)

**Acceptance Scenarios**:

1. **Given** 494 T39 and T40 landed, **When** the rename lands, **Then** our modules, commands, make targets and scripts no longer
   carry "speckit" in a name, `make speckit-todo` and the shared crate's `speckit` module among them, comments in code files no
   longer name Spec Kit (FR-005's and FR-011's exceptions aside), and each behaves as it did before.
2. **Given** 494 T39 or T40 still open, **When** this feature's tasks are offered, **Then** the rename, the comments in code files
   with it, is not, and the rest are, FR-008's live documents among them.

### Edge Cases

- A rule partly enforced: split into the part that is and the part that is not, each with its own ruling (US1).
- A rule still wanted that no decision or document owns: the process tooling's own rules for a concern's home
  (`CONCERN_FITS_EXISTING_IDENT`, `CONCERN_NEEDS_OWN_IDENT`) say whether it joins one or gets its own.
- The constitution amended, or a new citation of it written, while this feature is open: the inventory gains the row, and the search
  before the deletion (SC-003) finds the citation.
- 494 T39 or T40 withdrawn instead of landed: the rename no longer waits on it.
- Code that reads records written before the change, such as the where-time reader of event-log rows in the category
  "spec-kit step": FR-011's exception.

## Requirements

- **FR-001**: The feature's first task is an inventory giving every rule of the constitution, in all its sections, one ruling with
  its ground: already enforced by a process decision or check, so deleted; still wanted, so moved to the decision or document that
  owns it; no longer matters, so dropped (the proposal; US1 scenarios 1 to 3).
- **FR-002**: Nothing is deleted before the coordinating session has ruled on the list of what would go, and nothing waits on the GM
  seeing or answering it (his words of 2026-12-19). "Nothing" is read literally: Spec Kit's commands and files wait as the
  constitution does. The list gives the rules dropped and the rules deleted as already enforced, the constitution's and FR-007's, and
  names the change log. The session reads it whole, rules on each row dropped on judgment, not on a RETIRED mark, and records each
  ruling and its ground in the inventory. (The list, the proposal; its extent, the session's check in his place and its record,
  choices; US1 scenarios 4 to 6, US3 scenario 3.)
- **FR-003**: A rule still wanted stands in its new home, with the GM's words it quotes, before the constitution is deleted or in the
  same landing (the proposal; US2 scenario 1).
- **FR-004**: The constitution is deleted once its rulings are carried out, and its change log is carried nowhere; git history holds
  both (the change log, a choice; US2).
- **FR-005**: Every citation of the constitution in a live file, in whatever form, is repointed to what now holds the rule, or removed
  where the rule was dropped (a choice; US2 scenarios 2 and 3). Exceptions, for `spec-fidelity` to rule on: the GM's quoted words and
  his source blocks, which are never edited, and the records of past work - `specs/`, `docs/records/`, a decision's `history.md` and
  its `measurements/`, the captured commands in `tests/hooks/fixtures/`, and tracked captured output such as `.scratch/` - which say
  what was so when written.
- **FR-006**: Spec Kit's 14 commands, its scripts, extensions, integrations, workflows and their settings are deleted, with the code of
  ours that served only them (the proposal for the commands, scripts and extensions; the rest, Spec Kit's own files too, is this
  spec's reading; US3 scenario 1).
- **FR-007**: A template nothing outside Spec Kit's commands and scripts reads is deleted with them. A rule of ours in any file this
  feature deletes - skill, script, extension, settings or template - is first a row in the inventory, found by US3 scenario 3's
  search; one still wanted is moved as FR-003 says, before its file goes (choices; US3 scenarios 2 and 3).
- **FR-008**: Live documents that direct a reader to Spec Kit's commands give the route this project uses instead, CLAUDE.md first (a
  consequence of FR-006; his words: "our own custom instructions"; US3 scenario 4). Live documents that only name it, as in
  "a spec-kit feature", drop the name, and need not wait for the split; comments in code files drop it with FR-011, after the split
  (a choice, from his "get rid of Spec Kit entirely").
- **FR-009**: Our own templates and data files, tracked and untracked, move out of `.specify/` to a home of ours, and every reader and
  writer of them follows; where that home is, and its name, are the plan's (the proposal; US4 scenarios 1 to 3).
- **FR-010**: While trees on the old and the new code both run, the shared state has one lock and one ledger, so no feature
  number, download id or prefix is given twice and no row is lost; how is the plan's (a consequence of FR-009; US4 scenario 4).
- **FR-011**: "speckit" is replaced in our code's names, its comments and make targets after 494 T39 and T40 land, with no
  behavior changed; the new names are the plan's (the proposal; US5). Exceptions: FR-005's, the GM's quoted words among them; and,
  for `spec-fidelity` to rule on, code that reads records written before the rename, which goes on recognizing the old name in them.
- **FR-012**: At every landing of this feature, filing, claiming, specifying, planning, reviewing, building and ticking work as they do
  before it, on features already open as on new ones (a choice, resting on his "keep doing more or less what we are doing"; US4, US5).

## Success Criteria

- **SC-001** (FR-001, FR-007): every heading and numbered clause of the constitution, and every file US3 scenario 3's search gives,
  is covered by at least one inventory row or marked as holding no rule of ours, checked by a second reader who looks for a rule
  with no row.
- **SC-002** (FR-002): the list holds every inventory row ruled dropped or already enforced, the constitution's and FR-007's, and
  names the change log; every row it marks as dropped on judgment has the session's ruling, its ground and its date in the
  inventory, and the first commit that deletes anything comes after them.
- **SC-003** (FR-004, FR-005): `constitution.md` is gone, and a search for "constitution" and for "Principle" or a bracketed "(N)" with a
  Roman numeral, each in any case, over tracked files finds only FR-005's exceptions and uses of the words that do not mean this
  document.
- **SC-004** (FR-003, FR-007): for every row ruled still wanted, the home it names holds the rule at the landing that deletes the
  file the rule came from.
- **SC-005** (FR-006, FR-007, FR-009): `git ls-files .specify .claude/skills` lists no Spec Kit file, and no `.specify/` directory is
  needed by any tool: the gate, a claim, a trial's start and the source archive's search run in a tree without one.
- **SC-006** (FR-010): for each ledger that hands out numbers - feature numbers, download ids and prefixes - a test in which the old
  path's taker and the new one run at once yields two different numbers.
- **SC-007** (FR-011, FR-008): once the rename has landed, a search for "speckit", "spec-kit" and "spec kit" in any case over live
  files, comments in code files among them, finds only FR-005's and FR-011's exceptions.
- **SC-008** (FR-012): `make done` is green at each landing, and the open-feature list gives the same features before and after the
  rename.

## Review history

- 2026-12-18, round 1: CHANGES REQUIRED, 4 items (rules in all deleted files; shared state and ledgers; records excepted elsewhere;
  comments wait for split), applied.
- 2026-12-18, round 2: CHANGES REQUIRED, 1 item (GM's quoted words in comments), applied.
- 2026-12-18, round 3: FAITHFUL.
- 2026-12-19, round 1: CHANGES REQUIRED, 2 items (tasks still wait on GM; unit a's judgment rows incomplete), applied.
- 2026-12-19, round 2: FAITHFUL.

## Assumptions

- The process decisions are the canonical place for how the work is run (his words), so a rule found in both the constitution and a
  decision keeps the decision's wording.
- The numerals are not reused: a past record citing "constitution XIV" is read against git history.
