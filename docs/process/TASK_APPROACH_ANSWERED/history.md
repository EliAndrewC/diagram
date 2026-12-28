## 2026-12-24: converted to the present format (526 T52)

- **Weighed**: whether the hold on a set-down is this decision's. The old text gave it to the set-down guard's row, and neither
  `FEATURE_RUN_UNATTENDED` nor `SESSION_SET_DOWN_CHECKED` takes it.
- **Taken**: it is, as `set_down_waits_ruling`: what it holds on is a part B this decision owes.
- **Taken**: the text stands where the code does less than was decided, in `trigger_answered` and `where_section_owed`, and the code is to
  follow, filed as 527 T71.
- **Reopens**: a set-down held for a part B that another decision turns out to owe.
- **Measurements**: what was owed and what was written.
  - `2026-12-24T20-41-49Z`: 318 owings ever, 165 of them by red gates, the last on 2026-11-29; 198 part B headings and 5,544 Approach headings in
    `specs/`; one owing withdrawn.

## 2026-12-24: the questions of map work are this decision's (526 T78)

- **Weighed**: whose rule it is that map work answers `docs/process/map-work-checklist.md`, a list 503 T44 wrote and no rule named:
  this decision, `PLAN_LINTED_BEFORE_REVIEW`, `MAP_RULE_KEPT_BY_ITS_PLACER`, or an ident of its own.
- **Taken**: `map_work_questioned`, here. The placement checklist's first question is a yes: the same rule, an approach answered in the
  plan, for the same reason, that no check can judge it.
- **Rejected**: `PLAN_LINTED_BEFORE_REVIEW`: it holds what a script can find, and no script asks these. It keeps question 16 alone.
- **Rejected**: `MAP_RULE_KEPT_BY_ITS_PLACER`: its rule is one of those asked (question 3), not the asking.
- **Rejected**: an ident of its own: one that stands fits.
- **Reopens**: a map task lands with a question of its occasion unanswered, and the fault it asks about is found after.

## 2026-12-24: a property of the engine is traced before it is built on (526 T92)

- **Weighed**: whose rule it is that a session asks whether anyone decided a property before building on it. The passage stood in the
  engine guidance under no rule. It came of the reed marsh drawn from one edge of the canvas to the other, a width nobody had decided
  (commit 302b3e9864, 2026-08-13): a routing rule, four connectors routed again and a claim made to the GM were built on it, and two of
  the four went back the same day.
- **Taken**: `property_traced`, here. The placement checklist's first question is a yes: the same rule, that a constraint's source is
  found and not remembered, asked of what the work stands on as well as of what it is judged by.
- **Taken**: the extent taken from the canvas is its sign and no rule apart: such an extent is one nobody decided.
- **Rejected**: `MAP_RULE_KEPT_BY_ITS_PLACER`: it says which code keeps a rule, not whether the rule was ever decided.
- **Rejected**: `RESEARCH_CLAIMS_CHECKED`: it asks a claim of the code for each decision, not whether work standing on the
  code asked where a property came from.
- **Rejected**: `MAPS_FOLLOW_RESEARCH_UNASKED`: it says what is done once the research has answered.
- **Rejected**: a question of its own in `docs/process/map-work-checklist.md`: item 3 of the approach checklist asks it already of
  every constraint.
- **Reopens**: work is undone because the property it was built on turns out to be one nobody decided.

## Where the code and the text disagreed at the close-out (526 T52, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `redecided_tasks` in `record.rs` (527 T68): the pattern `^#{2,4}\s+([ST]\d+[a-z]?)\s+Decisions\b` takes a heading of one task only, so a bundle's `### T1, T2 Decisions` block changed after its CLEAR and reviewed again owes no task its Approach.
- **Taken**: the text stands, decided before the conversion ("a task's Decisions block re-reviewed after a CLEAR and changed by more than a typo"), and the code is to follow, filed as 527 T68.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: make tick ticks each task of a bundle whose decisions changed after CLEAR on the Approach written for the old ones.
- **Reopens**: bundles whose shared Decisions block was rewritten after its CLEAR are found, each time, to have an Approach that still answers for every member unchanged (527 T68).

## Where the code and the text disagreed at the close-out (526 T52, drift run 2)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `The development workflow of the root CLAUDE.md, in full` in `part-3.md` (527 T76): "T`<n>` is judged by the host's plan gate and its current CLEAR verdict, not an Approach block of its own" makes a third exception to where_section_owed's two. `refusal` in `refusal.rs` (527 T77): a task with a host is asked for no Approach, and the plan gate asked of the host does not ask that the host's Approach answers for it, a third exception where where_section_owed has two. `refusal` in `refusal.rs` (527 T77): `later`, true where the brief's tier is not `at_builder()`, rightly drops part A but also skips `approach_refusal` whole, so a part B charged by a trigger is not asked past tier builder. `refusal` in `refusal.rs` (527 T77): this match is where both faults of lines 492 and 498 take effect: `Some(h) => inside_refusal(..)` asks a built-inside task for no Approach.
- **Taken**: the text stands, decided before the conversion ("answers every item of its part A for each task before that task is ticked"; "the tick refuses until a block of that part stamped at or after it answers every item. No escape"; "`make tick` refuses a task whose block is missing or short" and "the tick refuses until a block of that part stamped at or after it answers every item"), and the code is to follow, filed as 527 T76, 527 T77.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: a reader following this text ticks a task built inside another's section though no Approach answered for it; a wrong write passes: make tick ticks a `Built here:` task whose constraints no Approach block answered; a wrong write passes: make tick ticks a task past tier builder with its part B still in approach-owed.json; `Some(h) => inside_refusal(..)` asks a built-inside task for no Approach, and `None if later || procedure => String::new()` drops an owed part B with part A.
- **Reopens**: hosts' reviews are found to have questioned every constraint of each `Built here:` task, though the host's Approach never named that task (527 T76); tasks built inside a host's section are found, case after case, to rest on no constraint that the host's own Approach had not already traced (527 T77); part B answers written past tier builder after an `hour:` or `red-gate@` ruling are found to change no approach that the tier's batched review had not already changed (527 T77); tasks ticked through these arms with a part B owed, or no Approach naming them, are found never to have needed rework for a constraint nobody had traced (527 T77).

## 2026-12-25: the host's Approach answers by name, and an owed part is asked at every tier (527 T76, 527 T77)

- **Weighed**: how a section's Approach shows that it answers for a task built inside it: a heading listing both, the task's name in the
  block's items, or the section's CLEAR alone.
- **Taken**: `where_section_owed`: the name in the items, asked by `make decide` and the tick. `trigger_answered`: what a trigger owes is
  asked past review-tier `builder` and of a procedure's task too.
- **Rejected**: the heading: it fills the task's stub, and the tick refuses a filled one.
- **Rejected**: the CLEAR alone: the review may never have been told that the task had constraints of its own.
- **Reopens**: Approaches are found to name the tasks built inside them in a word, their constraints questioned nowhere.

## 2026-12-25: tooling work is asked four questions, and no part B (S1103)

- **Weighed**: the same twelve questions for every task, against a list cut by the kind of work, in the table of checklists the GM signed
  off on 2026-12-22 (`F495/question-lists/checklists-in-use.md`, "Approach" and "When work resists").
- **Taken**: `tooling_asked_less`: the goal, where each constraint comes from, how it is known done and what is wrong. The kind tag tells
  the work apart. A part B charged to tooling work before this holds neither its tick nor a set-down.
- **Rejected**: a second checklist file for tooling: `one_checklist` keeps one, so an item is marked where it stands.
- **Rejected**: the short list for a task with no kind tag: map work filed without one would lose its questions unseen.
- **Reopens**: tooling tasks found reworked for a constraint, an exit or an order that one of the cut questions would have asked of, and
  that their types' lists did not; the same tooling work failing again and again with nobody made to stop and look.

## 2026-12-25: a change under ten code lines is asked no part A (S1839)

- **Weighed**: the four questions of `tooling_asked_less` for every tooling task, against none for a change its reviewer reads whole.
- **Taken**: `small_change_not_asked`: the section says what changed and why, in words of its own.
- **Reopens**: small changes reworked for a constraint that part A would have asked of.

## Whose stamp is read: every task's, or those being decided (2026-12-26, S1835)

- **Weighed**: a stamp ahead of the clock anywhere in the plan refusing every command, against one of the tasks being decided alone.
- **Rejected**: anywhere: the standalone tasks share one home, so one builder's mistyped stamp would refuse every other's `make decide`, and
  none of them may mend it.
- **Taken**: `stamp_not_ahead`, of the task `make decide` or the tick is asked, and of a held tree's own at `make plan-delta`.
- **Reopens**: a stamp ahead of the clock found in a section whose task was ticked.

## Two checklists, and no default between them (2026-12-26, 529 T02; reopens S1103's entry of 2026-12-25)

- **Weighed**: the one page whose items are marked for tooling, as S1103 left it, against a page for each domain. The GM, 2026-12-25, 11:55
  AM ET: "our general checklist should definitely not be for maps. [...] I think that we need a general tools checklist and a general
  maps checklist, but I don't think that there is one default."
- **Taken**: `checklist_by_domain`, in place of `one_checklist` and `tooling_asked_less`, whose four questions it keeps.
- **Rejected**: one page in two parts: with the questions on a process change and their example it would pass the 20,000 bytes a page may hold
  (529 plan D3).
- **Rejected**: a new name for the map page: 63 files named it (529 plan D3).
- **Weighed**: a task with no domain read as map work, as tooling, or refused.
- **Taken**: `no_domain_refused`. The 64 open tasks that named none were given one by reading them, 51 `map` and 13 `tooling` (observed
  2026-12-26, method: a script over the headers and titles of the open task files).
- **Weighed**: a finding whose domain a tool cannot tell filed as tooling, as before, or left for somebody to say.
- **Taken**: `finding_takes_domain`. The word is asked of the reviewer at the review itself, who has the change open.
- **Weighed**: a first question that asks whether this is the right checklist. **Rejected** for now: the GM called it "a little extreme for now";
  529 T08 counts how often the wrong one was picked.
- **Reopens**: a task found to have answered the wrong one, or a finding filed by hand for want of a domain more than once a week (a GUESS).

## Two habits for every kind of work (2026-12-27, 530 T17)

- **Weighed**: a first attempt for all work: F495's lists ask the one of measurements and the other of task handling alone. An item of part A,
  which each task must answer, or a habit of part C, which holds for tooling too.
- **Taken**: `mechanical_first` and `line_remedy_weighed`, in part C. Answers RN-203 with `mechanical_first`. Answers RN-186 with
  `line_remedy_weighed`.
- **Rejected**: part A: each item there is refused when left empty, a cost for every task, before either is known to go wrong often.
- **Reopens**: a remedy from a task's line found poor after it was built, or a task that read at length what a count would have told.

## A design choice or a guessed figure in a task's line (2026-12-27, S2170)

- **Weighed**: a further attempt after 530 T17, not enough because nothing enforced the rule: it was a habit of whoever writes the line, and the plan's
  review went on taking the line as what was asked. A review of each line at its filing; a question in the plan section with its reviewer
  told that the line is the session's; or the habit left as it was.
- **Weighed**: how common it is. Of 30 open tooling tasks drawn at random from 582 on 2026-12-27, their lines read by one reader, 16 held a
  remedy of the session's own and none of those said what else was weighed; 2 more left the choice open. None had a guess as its target. Of
  all 582 lines, the 13 that hold the word "guess" were read too: one, S1589, measures against a guessed figure, and calls it one.
- **Taken**: `line_remedy_weighed`, asked by item 3 of the tooling checklist and by the plan's reviewer in `.claude/agents/spec-fidelity.md`.
  Answers RN-186 with `line_remedy_weighed`.
- **Rejected**: a review at the filing: about half of all filings would wait for one, before anybody has read the code, and most of those remedies
  are small mends. A change under the setting `small-change-lines` keeps its freedom from a plan review, so there the builder alone is asked.
- **Rejected**: a guessed figure barred from a task's target until a source or a measurement backs it (RN-207): one line in 582 would be
  refused, and that one says it is a guess. An honest guess is a start; what the rule stops is its passing for proof that the work is done.
- **Reopens**: a remedy from a task's line that the GM or a reviewer finds poor after it was built, its section having passed; or a task called
  done because it met a figure that turns out to have been a guess.
