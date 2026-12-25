A conversion's close-out is a task of its own, run by a script that holds its order and gives each judgment to an agent

A conversion rewrites a process decision's files; its close-out is the checks, fix rounds and record owed after its hand-in. The steps
are in `docs/process/procedures/process-decision-conversion.md`, "Close-out".

**Who runs it**

- `own_docs_task`: the conversion's hand-in files its close-out as a docs task and leaves the conversion open to it. A light builder
  runs it in its own tree, and that builder's one hand-in ticks both.
- `order_is_code`: the close-out is one run of the saved `close-out` workflow. The script holds the order and every branch; each
  judgment is an agent of its own type, and each `make` command a `close-out-runner` step that judges nothing.
- `same_text_read_at_once`: reviews of the same text run at once; every fix, naming and filing waits its turn.
- `scope_asked_at_hand_in`: a conversion's hand-in is refused, nothing done, while its work changes a file its close-out would refuse.
  Instead: take the change out, and file it if it is needed.

**What it judges**

- `old_rules_kept`: the format review rules each rule of the replaced `decision.md` KEPT, CHANGED or LOST, by its cases and not its
  words. CHANGED or LOST is a finding unless a `history.md` entry records the ruling that changed it.
- `new_citations_judged`: every claim citing the ident that owes a check goes to `process-drift`, those the conversion added included.
- `old_decision_names_the_side`: where the new text and the code differ, the code is at fault only if the old decision, or a ruling its
  history records, decided against it, its words quoted. Otherwise the new text is mended.

**What it does with a fault**

- `text_fix_applied`: a finding on the decision's text goes to the `verdict-apply` agent, not a builder. What that sets aside is
  completed once from the code by `fix-reader` and applied again; a builder gets only what is still left.
- `faults_filed_not_fixed`: a fault in the code is filed, one task a source file, and never fixed in the close-out. One that an open
  task already holds is settled by that task and not filed again.
- `own_reds_stop`: a check stops the close-out only on a red in the ident's directory, a citation of it or a file changed there. Any
  other red is printed and passed over.

No escape opens any of these. A run that stops names its step: mend it and run the workflow again with the arguments it prints.
