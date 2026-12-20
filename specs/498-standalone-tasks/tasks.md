# Tasks - feature 498, standalone tasks

## Tasks
- [ ] T01 [kind: docs/tooling] what the move must touch, listed before anything is built (FR-006, FR-008, the rule on status): plan.md gets (1) the one lookup's interface and the callers to turn to it, grouped so that no two builders share a crate; (2) which open features are general and which are real; (3) what fast-changing status is still written to git, and where it goes instead. Corrects the lines of T03 to T06 where the count says otherwise
      research: rendering
- [ ] T02 [kind: mechanism/tooling] (waits: T01 lands) ONE lookup finds a feature or a task by its number in both layouts (FR-006): specs/NNN-name as today, and open/ and closed/ with features/ and standalone-tasks/; takes an old path by the number in it, with a moved task's old reference; says so where a number is found twice or nowhere. Tests on a fixture of each layout and of one half moved
      research: rendering
- [ ] T03 [kind: structural/tooling] (waits: T02 lands) the callers that build or parse a spec path use the lookup, first group: land, lane* and reviews (FR-006). No change of behavior on today's layout; each crate's tests run on both layouts
      research: rendering
- [ ] T04 [kind: structural/tooling] (waits: T02 lands) the callers use the lookup, second group: task, plan, author, checks, claims and the measure crates (FR-006), as T03
      research: rendering
- [ ] T05 [kind: structural/tooling] (waits: T02 lands) the callers use the lookup, third group: rust/guard and its shared crates, scripts/, the Makefile, .claude/ (FR-006), as T03
      research: rendering
- [ ] T06 [kind: mechanism/tooling] (waits: T02 lands) the standalone task's file (FR-001 to FR-004): S and a number, the header between two --- lines, the parser every tool shares, an unknown field ignored, a malformed file reported and never dropped from a list, and the command that files one, warning of a likely misspelled field; two trees filing at once never get one id
      research: rendering
- [ ] T07 [kind: mechanism/tooling] (waits: T06 lands) the tools work a standalone task from its one file (FR-005): brief, tree, plan section, plan review, decide, hand-in, tick, prioritize, hold, the run list and the overlap rule, which reads touches and not the prose (495 T29 was passed over on 2026-12-19 for two file names given as examples); after T04
      research: rendering
- [ ] T08 [kind: mechanism/tooling] (waits: T01 lands) fast-changing status stays out of git (the GM, 2026-12-19, request.md, tasks stay in git, fast-changing status does not): who works a task, what is held and the order of the queue are written outside it, by what T01 found still in it; a claim, a hold, a release and a change of order write no commit. A task's waits on another task are part of what it is and stay in its file
      research: rendering
- [ ] T09 [kind: mechanism/tooling] (waits: T05 lands) a check refuses a new reference to a feature or a task by its path (FR-007), its message giving the number form; after T03 and after T04. Exceptions only as FR-007 and FR-009 name them
      research: rendering
- [ ] T10 [kind: mechanism/tooling] (waits: T07 lands) closing a feature or a standalone task moves it to closed/ in the change that records it, and reopening moves it back (FR-012); an ejected change that reopens a task moves it back with it
      research: rendering
- [ ] T11 [kind: mechanism/tooling] (waits: T05 lands) a tree cut before the move lands after it with no hand edit (FR-010): the landing puts what it changed or added in the new layout; after T03. Test: a tree that edited a task list and added a file to a feature, cut before and landed after
      research: rendering
- [ ] T12 [kind: mechanism/tooling] (waits: T10 lands) the script that moves everything once (FR-008, FR-009): features by their state, the general features' open tasks made standalone tasks with their plan sections, review records, order, holds and waits, references in living documents and code made numbers, records and the GM's words left as written; a dry run that counts before and after and names each old reference that does not resolve; after T09 and after T11
      research: rendering
- [ ] T13 [kind: local/tooling] (waits: T12 lands) THE MOVE, run by the session at a quiet moment, held until the GM has reviewed the types of work (495 T43; FR-011): the dry run read first, the runners stopped, the script run, the counts compared, the runners started
      research: rendering
- [ ] T14 [kind: local/tooling] (waits: T13 lands) the reading of the old layout is removed once every working tree, with the task branch it stands on, and every hand-in waiting to land has the move in it (FR-010, SC-006's commands); parked and ended refs do not count; an old path written in a text still resolves by its number
      research: rendering
- [ ] T15 [kind: docs/tooling] (waits: T12 lands) the guidance says how a standalone task is filed and worked, when a feature is right instead, and that references are ids (S118, F123.T118): root CLAUDE.md, docs/process/feature-work, scripts/container/builder/; docs/process/process-decisions gets the decision with its numbers and what would reopen it (builders on several machines, others joining, conflicts still common), and closes its line on one file a task, declined 2026-11-26
      research: rendering
- [ ] T16 [kind: mechanism/tooling] (waits: T07 lands) a filing that only adds files goes onto develop at once (FR-014, plan D3): a new feature, a new standalone task, a new task on an existing feature; staging takes it by a merge, and any other change of a feature goes through staging as today. 497 T45, the stopgap on the shared files, is taken out in the same change. Test (SC-010): each pair of the three kinds filed side by side from one develop commit, two tasks of one feature among them, both on develop with no promotion and no conflict, then or at the next promotion; a changed spec, plan and existing task through staging
      research: rendering
