# Tasks - feature 496, retire Spec Kit

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-18 round 3, 7b6bbaf521); `plan.md`, its decisions D1 to D10.

T02 to T24 are written out in `plan/d10-task-list.md`; the session files them from it by `make task-add`, in its order.

## Tasks
- [ ] T01 [kind: docs/tooling] the inventory, unit a: constitution Principle VI and the Development Workflow (plan D1; spec FR-001, US1 scenarios 1 to 3): one row a rule in inventory/a-verify-and-workflow.md - where it stands, the rule in a line, its ruling (enforced, wanted or dropped) and the ground, the enforcing decision or check opened and the clause found there, a rule enforced in part as two rows, every heading and clause covered or marked as holding no rule; reads and writes rulings only, deletes nothing
      research: rendering
- [ ] T02 [kind: docs/tooling] the inventory, unit b: constitution Principles X and XVIII and the Technical Standards, in inventory/b-code-and-guards.md, by unit a's rules (plan D1; spec FR-001); deletes nothing
      research: rendering
- [ ] T03 [kind: docs/tooling] the inventory, unit c: constitution Principles XII and XIX, in inventory/c-research-and-placement.md, by unit a's rules (plan D1; spec FR-001); the research doctrine and its parts are read for what already holds each rule; deletes nothing
      research: rendering
- [ ] T04 [kind: docs/tooling] the inventory, unit d: the constitution's opening before Principle I, its Principles XIII, XIV, XV and XVI and the Governance section, in inventory/d-defects-and-fidelity.md, by unit a's rules (plan D1; spec FR-001); deletes nothing
      research: rendering
- [ ] T05 [kind: docs/tooling] the inventory, unit e: constitution Principles I to V, VII to IX, XI and XVII, in inventory/e-writing-and-pool.md, by unit a's rules (plan D1; spec FR-001); deletes nothing
      research: rendering
- [ ] T06 [kind: docs/tooling] the inventory, unit f: the rules of ours in the files this feature deletes (plan D2; spec FR-007, US3 scenarios 2 and 3): the sha256 search run again and each file it gives read whole, a row for each rule of ours in inventory/f-spec-kit-files.md; each template ruled ours or unused by a recorded search; deletes nothing
      research: rendering
- [ ] T07 [kind: docs/tooling] (waits: T01-T06 land) the second reader and the list (plan D3; spec FR-002, SC-001, SC-002), by a builder who ruled no row: a search for a rule with no row, each found one ruled; inventory/list.md with every dropped rule and why, every enforced rule and what enforces it, the constitution's and unit f's, and the change log named as not carried; deletes nothing
      research: rendering
- [ ] T08 [kind: docs/tooling] (waits: T07 lands) the session's, no builder's: the GM shown inventory/list.md (plan D3; spec FR-002, US1 scenarios 4 to 6) by make gm-question, his answer quoted with its date in request.md, the rows he changes changed, the wanted rows counted by unit; ticked only on a message of his that answers the list
      research: rendering
- [ ] T09 [kind: docs/tooling] (waits: T08 lands) the homes, units a and b (plan D4; spec FR-003, US2 scenario 1): each wanted row of verification, workflow, code and guards written into its home with the GM's words and their date, the row marked with where it now stands; waits on the GM's answer to the list, which may change a ruling
      research: rendering
- [ ] T10 [kind: docs/tooling] (waits: T08 lands) the homes, unit c (plan D4; spec FR-003): each wanted row of research and placement written into its home as T09's are; waits on the GM's answer to the list
      research: rendering
- [ ] T11 [kind: docs/tooling] (waits: T08 lands) the homes, units d, e and f (plan D4; spec FR-003, FR-007): each wanted row of defects, fidelity, writing, pool data and Spec Kit's files written into its home as T09's are; waits on the GM's answer to the list
      research: rendering
- [ ] T12 [kind: docs/tooling] (waits: T09-T11 land) the citations in code (plan D5; spec FR-005, US2 scenarios 2 and 3): every form of a constitution citation in rust/, scripts/, the Makefile, .gitignore (its line 3 cites Principle X clause 6) and tests/ (HELD files among them) repointed to its row's home, or removed where the rule was dropped, FR-005's exceptions left; the guards' messages read whole after; waits on the GM's answer to the list
      research: rendering
- [ ] T13 [kind: docs/tooling] (waits: T09-T11 land) the citations in text (plan D5; spec FR-005, US2 scenarios 2 and 3, US4 scenario 2): CLAUDE.md, .claude/agents/, docs/, research/, pool/, l7r/, legacy-hand-authored-pool/ (its notes' citations only, never a map) and our own templates, as T12's; each line of the plan template's Constitution Check kept and repointed or deleted by its row; docs/process/spec-kit-and-reviews.md and its parts renamed docs/process/feature-work.md, each link repointed; waits on the GM's answer to the list
      research: rendering
- [ ] T14 [kind: docs/tooling] (waits: T08-T13 land) the constitution deleted (plan D5; spec FR-004, SC-003, SC-004): a rule added since the inventory's commits given its row first, the builder handing back with nothing deleted where such a rule would go until the GM has answered on it, every wanted row found in its home, .specify/memory/ deleted with docs_mechanism.rs's list and the house-style case that name it, then SC-003's search clean but for FR-005's exceptions and the files T16 deletes, each named in the record; deletes, so waits on the GM's answer to the list
      research: rendering
- [ ] T15 [kind: docs/tooling] the live documents give our own route (plan D6; spec FR-008, US3 scenario 4): CLAUDE.md first, then every live document naming Spec Kit or a /speckit- command - the claim, request.md, the spec and its review, the plan sections, the tasks; only sentences that give a route or name Spec Kit change, each sentence stating a rule left; make speckit-todo keeps its name until T22; deletes no rule and no file
      research: rendering
- [ ] T16 [kind: structural/tooling] (waits: T08-T15 land) Spec Kit's files deleted (plan D6; spec FR-006, FR-007, US3 scenario 1, SC-004): every wanted row of unit f found in its home, then the 14 speckit- skills, .specify/'s scripts, extensions, integrations, workflows and their settings, the templates ruled unused, and l7r-gate speckit with its tests, with the lines plan D6 names for the same landing; deletes, so waits on the GM's answer to the list
      research: rendering
- [ ] T17 [kind: structural/tooling] the new home's paths and the shared state's move (plan D7; spec FR-009, FR-010, SC-006): one function of the shared crate (HELD) giving each path under .tooling/, the old one read while the new is absent, asked by every reader and writer of the mirror's ledgers, locks, archive and caches; .gitignore's lines for the new paths, and the old directories' lines without their closing slash, which matches no link; make tooling-home, which swaps each name by exchange and leaves a link at the old; SC-006's test for feature numbers, download ids and prefixes; deletes nothing; a lock or ledger first created while old and new code both run stands at one path, never two (the plan review's note, against FR-010)
      research: rendering
- [ ] T18 [kind: structural/tooling] (waits: T17 lands) our own tracked files and each tree's pointer move (plan D7; spec FR-009, US4 scenarios 1 and 3): the templates ruled ours and affects.json moved by git mv to .tooling/, .specify/affects.json and each moved template left a tracked link, feature.json written at the new path with a link at the old, every reader and scan asking T17's function, with the lines plan D7 names for the same landing; deletes nothing
      research: rendering
- [ ] T19 [kind: local/tooling] (waits: T17-T18 land) the session's, no builder's: make tooling-home run on /diagram once main holds T17 and T18 (plan D7; spec US4 scenarios 3 and 4): the status listing before and after recorded, each name a link at the old path and the file itself at the new, one make claim PEEK=1 from a tree on the old code and one from the new giving the same next number; deletes nothing
      research: rendering
- [ ] T20 [kind: structural/tooling] (waits: T16-T19 land) the old paths end (plan D7; spec SC-005): once every tree of git worktree list holds T18's commit, the fallback, the links and the old .gitignore lines removed, the session running the removal in /diagram; the gate, a claim, a trial's start and the source archive's search run in a tree with no .specify/
      research: rendering
- [ ] T21 [kind: structural/tooling] the shared module speckit renamed features with its users (plan D8, D9; spec FR-011, US5): waits on 494 T39 and 494 T40, both landed, by its queue entry's waits 494:T39 and 494:T40; names alone change (HELD files), every crate's tests green with no test's expectation changed but for a name; nothing is renamed or reworded for holding the word "specify", the SPECIFY_* settings included (the GM 2026-12-18, request.md)
      research: rendering
- [ ] T22 [kind: structural/tooling] (waits: T21 lands) the commands, make targets, scripts and log category renamed (plan D8; spec FR-011, SC-008): make open-features and l7r-gate open-features in place of speckit-todo, every caller, document and test fixture name with them, HELD files among them; the event log's category written feature step and old rows' words still read to the same column, tested; the open-feature list the same before and after; nothing is renamed or reworded for holding the word "specify", the SPECIFY_* settings included (the GM 2026-12-18, request.md)
      research: rendering
- [ ] T23 [kind: docs/tooling] (waits: T21-T22 land) comments in code files drop Spec Kit's name (plan D8; spec FR-011, US5 scenario 1): every comment in rust/, scripts/, the Makefile, .gitignore and tests/ naming it reworded, the GM's quoted words and FR-011's exception left; no code line changes; nothing is renamed or reworded for holding the word "specify", the SPECIFY_* settings included (the GM 2026-12-18, request.md)
      research: rendering
- [ ] T24 [kind: docs/tooling] (waits: T01-T23 land) the closing searches over the whole tree (plan D9; spec SC-003, SC-005, SC-007, SC-008): SC-003's with FR-005's exceptions alone, each run and its result recorded, each hit named as one of the spec's exceptions or fixed here; nothing is renamed or reworded for holding the word "specify", the SPECIFY_* settings included (the GM 2026-12-18, request.md)
      research: rendering
