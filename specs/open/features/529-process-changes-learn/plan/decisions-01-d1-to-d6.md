<!-- Part 1 of feature 529-process-changes-learn's plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

### D1 Where each piece lives

| piece | reused | where |
|---|---|---|
| the rule a task names (FR-004) | the task file's header, which keeps fields it does not know; the `changes` marker | `make task-add RULE=`, a field `rule:`, read by `process_idents/capture.rs` |
| the rule at the start (FR-005) | the builder's brief | `task_brief`, `builder_brief` |
| the history command (FR-006) | the readers of entries, ids and notes in `process_idents/` | `make rule-history RULE=<IDENT>.<rule>` |
| the block (FR-003, FR-007, FR-011) | S1089's page form and S1090's check | the tooling checklist's page |
| the reviewer's criterion (FR-009) | `criteria.md` and the bundle of `make decide` and `make plan-delta` | the new decision's `criteria.md`, for `spec-fidelity` |
| the refusals at the hand-in (FR-008) | the checks `changed_rule_in_same_hand_in` and `history_on_change` | `process_idents/` |
| the looks (FR-012, FR-013) | the `figure` trigger's fields, the landings count, `make process-owed` | `process_idents/owed.rs`, `ident.rs`, `landed.rs`; taken from `lane_watch` |
| the daily run (FR-014, FR-010) | the lane's start of a headless agent | `lane_dispatch` |

`process_idents/` is `rust/gate/crates/process_checks/src/checks/process_idents/`; the crates named alone are under `rust/gate/crates/`.

### D2 The rule in the task's file (T01; FR-004, FR-005)

- `RULE=` takes `serves <IDENT>.<rule>`, `changes <IDENT>.<rule>`, `adds <IDENT>.<rule>: <the rule in a sentence>`, or `none: <why>`;
  several with `;`, the one its figures judge first. `adds` names a standing decision or a new one. Those three words are the marker
  extended to all three ways: `capture.rs` reads them in the field as it reads `changes` in a line today.
- A rule on no card is refused from the first day, since a wrong name helps nobody. A filing that names none is told so and passes until T05.
- A filing by a tool writes `rule: unsettled`. A task filed before this, with no field, is read the same way at its start, so no open task
  is edited.
- The brief prints the rule as its card has it. It compares the card and the history (for `adds`, those of the decision it joins) with what
  stood when the task was filed, and lists rules added since that are near. Only where it finds something does it ask for a line that
  confirms the rule or names another; the builder writes that in the task's file.

### D3 Two checklists and no default (T02; FR-001, FR-002)

- This builds on S1103's change and takes back one thing in it: the one page with marks. S1103's history entry rejects a second page, since
  `one_checklist` keeps one. T02 adds the entry that reopens that, with his words of 11:55 AM ET, and changes `one_checklist`.
- `docs/process/tooling-checklist.md` is new: what "tooling" means, the questions S1103 marked, the block and the worked example. The
  approach page keeps its name, is retitled the map checklist, and loses the marks. CHOICE: a page each over one page in two parts. The page
  is 13,886 bytes and the bar for a page is 20,000 (observed 2026-12-25, method: `wc -c` on `staging`), which the block and the example would
  pass. CHOICE: the old name is kept, so only the places that speak of tooling change, and not all 63 files that name the page
  (observed 2026-12-25, method: `git grep -l` over the documents, code, scripts, agents, tests and standalone tasks).
- The reader in `plan/approach.rs` picks the page by the task's domain. With none, `make decide` refuses and names both. The 69 are given
  theirs once, in the same work: `map` for a task of the type Map, else by the files it names, the doubtful ones read by the builder.
- **The size, honestly**: large. The code is small, as S1103 left it one reader. The writing is most of it: the new page, the block, the
  example shown twice, the hand-edit question, S1509's history and the 69 tasks.
- A tool's finding takes the domain of the task it names, else of the files it names; where neither settles it, the tier review's finding
  carries the word its reviewer gives. `change_kind::carried` stops ending in "tooling".

### D4 The history command (T01; FR-006)

`make rule-history RULE= [FILES=]` prints the heading and `Reopens` line of each entry, newest first, in two parts:

1. **To read first**: each entry that names the rule, and each of any decision that shares a reviewer note or a task with one of those.
2. **Near**: the decision's other entries, and those that name a rule cited in the files named.

A shared note counts the tasks its own text names. Without that the search misses an attempt the spec lists: for
`COORDINATOR_KEPT_AWAKE.woken_only_to_act` the entries that share a note or task are 13 in all with it and 11 without, 524 T13's among the
missed (observed 2026-12-25, method: the script named below). One step is taken and no more: two steps give 23 entries, and starting from
the whole decision gives 102 (observed 2026-12-25, method: a script over every entry of `docs/process/*/history*`). A rule named in no
entry says so.

### D5 The block, and what answers it (T02, T03, T05; FR-003, FR-007, FR-008, FR-010, FR-011)

- The block asks: the rule; is this a further attempt; why the earlier one was not enough; what mends that; the three figures;
  whether the first could look good while what was complained of goes on; and which of them, missed, would be ongoing damage.
  "No rule" with its why ends it. It is in the form S1089 reads, so it is written into a tooling task's file as a type's list is.
- Until T05 the page says that the block is on trial and that nothing refuses work without it.
- The history entry says it in fixed words, so that a tool can count them: its `Weighed` bullet opens "a further attempt after <tasks>, not
  enough because <reason>", the reason one of FR-007's.
- **The worked example** (FR-015) has two columns. S1509 at first: a lone `.` for a turn with nothing to say, and a count that leaves such
  turns out. What it should have answered: the cause is the needless wake, which was left standing; and the count cannot see its own failure,
  so the turns that end with nothing to tell are counted as well. S1532 is named as what followed.
- At the hand-in T05 refuses a process change whose rule is cited in none of the files it changed, or whose rule's history names no such
  task. A rule taken away owes the entry alone. It also refuses there a process change that wrote no `looks` trigger (D8).
- The hand-edit checklist gains the same block as its question 10. The refusal for a hand fix is in the coordinating session's own scripts,
  outside the repository. So T03 adds `make hand-fix COMMIT= ANSWERS=<file>`, which checks the lines and keeps them in the git common
  directory, and the session's scripts call it. Those scripts are the session's to change, so T03's report tells it, on a line of its own,
  that `make hand-fix` is live, from which commit and in what form; until then a hand fix answers the checklist as it does today. The reader
  of the hand fixes (D8) also lists any commit on `develop` that no hand-in, filing or such record accounts for, so a fix that went round the
  command is found.

### D6 The reviewer looks first (T03; FR-009, FR-010)

- The criterion is a section of the new decision's `criteria.md`, for `spec-fidelity`. `make decide` and `make plan-delta` put it in the
  bundle of every tooling task's section, "no rule" ones too. No criterion reaches this reviewer in a bundle today: that is a known gap of
  `REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria`, closed here for the plan review.
- **The bundle is split.** The first file holds what the task changes, the files it names, the GM's words and the criterion. It does not hold
  the rule the task named: the `rule:` field and any `serves`, `changes` or `adds` marker are taken out of the task's lines. The second file
  holds the task's answers, the card of the rule it named and the output of `make rule-history` on that rule. The MANIFEST names the second as
  the one to open last.
- **The criterion's order** (FR-009). Before opening the second file the reviewer finds the rule that fits, or that none does; runs
  `make rule-history` on the rule it found; and searches the histories in its own words. It writes down the rule, the words it searched for
  and the attempts found. Then it opens the second file and compares. `make plan-verdict` refuses a verdict on a tooling task's block that
  lacks those three, so a search left out shows.
- **How it can search.** Its tools allow it (Read, Grep and Bash); what stops it is an instruction, that it read the bundle "and nothing in
  the repository", which stands in the MANIFEST, in the line that starts the review and in `spec-fidelity`'s MODE 4. T03 opens that by one
  named exception in all three places: `make rule-history`, and reading and searching the cards and histories under `docs/process/`, in the
  tree the MANIFEST names. The rest of the repository stays closed, and the task's own file and `plan.md` are named as closed, since they hold
  the answers.
- **A change judged when its own history entry is written already** (T03): a hand fix, which has landed, and the change of the next point. The
  reviewer searches the histories as they stand now, with that one entry left out and nothing else, so that another attempt that landed
  meanwhile is found. The bundle holds a copy of the cards and histories so cut. The MANIFEST names the copy in the tree's place, and
  `make rule-history` is pointed at it.
- A process change whose procedure or filing checklist stands in the place of the plan review still gets this one criterion judged, on its
  block alone, before its hand-in. Its own history entry may be in the tree by then, so it is searched as a hand fix is.

