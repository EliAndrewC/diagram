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

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-26 (feature 375 FR-044) -->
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

