# The conversion's content rules, checked before the hand-in

Load this file when: you run the process-decision conversion
(`docs/process/procedures/process-decision-conversion.md`) and are about to hand in. Its working checklist names this file at
that step; the check was moved here whole from it when it neared the 20,000-byte bar (500 T10).

Before the hand-in, check the directory against the six content rules of `process-format.md` below: they drew 269 of the 520
format findings on ten decisions (69% of those beside `tested_behaviors_stated`'s 131), and 65 of the third runs' 103 fell on
text an earlier run had seen (485 T135). Each is judged on meaning, so the check is the builder's own read.

- `history_on_change`: each `<feature> T<n>` the ident's citing code and tests name (`make process-history-gaps IDENT=`
  lists those history.md lacks) that changed a rule's behavior has an entry weighing it; the notes call the rest no change.
  - Pitfall: 64 findings, each a task the code credits with a change no entry names.
- `reasons_sourced`: each entry's reason read against the line of the task it names; a figure or cause it lacks is cut.
  - Pitfall: 59 findings, a reason restated in other words or a figure its source does not give.
- `decisions_weighed`: each Taken or Rejected bullet holds the options, the choice and why; one recording what was done - a
  test added, a suite's count, a red-first - is cut, and the GM's words are named by feature and task, never quoted.
  - Pitfall: 54 findings, most a Taken bullet recording a check run.
- `scope_and_reason`: each card rule says where it stops and the boundary's own reason from its source, or `why.md`
  says it is unexplained.
  - Pitfall: 42 findings, a boundary with no reason, or the rule's own reason given for it.
- `rules_testable`: for each card rule the card and `why.md` alone answer "in this case, what fires, which escape with its
  exact command, what do I do instead"; a rule with none says it has no escape.
  - Pitfall: 27 findings, an escape named without its command (`OVER=` with no `make guard-messages`) or no "instead".
- `quantities_stated`: each knob, cap or bound the card or `why.md` names carries its value and basis (GUESS, a measured
  figure, a ruling) there too.
  - Pitfall: 23 findings, a knob named bare (`LANE_HEARTBEAT_S`, `POLL_CHECK_S`).

Then read the card against the old `decision.md`, rule by rule (500 T84; the old text is
`git show <the conversion's base commit>:docs/process/<IDENT>/decision.md`):

- `decision_as_decided`: the card states each rule as it was decided, never as drifted code does it. Where the code does less or
  other than the old `decision.md` says, the card states the decision, `why.md` names the difference as a fault of the
  code, and a task is filed for the code (`make task-add`), which `history.md` names (`why.md` carries no task id, `why_no_ids`). A rule changes only by a ruling or a task that weighed the
  change, and its `history.md` entry names that one; a limit found by reading the code alone is no such ruling, and a boundary
  "no source explains" is where to ask whether it is one of these faults.
  - Pitfall: 500 T58 wrote the measure guard's reading, an edit of a `.py` file under `karo/`, as the rule where the decision says
    an engine edit, and no engine file is Python now. Its close-out then filed the messages and the table row that still had the
    decision's words as the faults, and four format runs passed it.

Then read `history.md` once more, entry by entry, for a seventh (495 T34):

<!-- PROCESS: PROCESS_CITATION_FORM.every_rule_site_cites -->
- `behavior_named`: each behavior an entry weighs that still stands has a rule on the card, the entry's Taken bullet and its
  `why.md` paragraph name that rule, and `refs.json`'s `citations` (written by `make process-refs`) list a site citing
  `<IDENT>.<rule>`; one lacking any of the three gets it before the hand-in. A behavior withdrawn since needs none, and a site
  in a file with no comment form is noted as uncited (`docs/process/conversion-sites.md`).
  - Pitfall: trial 6's history weighed what a push's escape skips and the card gave the escape as an unnamed line, cited
    nowhere; the one comment line it lacked took a builder's round of 13.64 min and 1,142,036 tokens (495 T28).
