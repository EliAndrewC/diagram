A defect found on the way is fixed there and then, or filed as a task in the same turn

- `fixed_here`: a defect in the code being worked on is fixed there, with its test, whoever caused it and however old it is. No one is
  asked first. Three exceptions: what `filed_same_turn` files, what `redesign_deferred` lets wait, and a check's finding on text the
  change did not write, which is filed or kept as `DEFECT_IS_WRONG_OUTCOME.outside_note_filed` says.
- `filed_same_turn`: a defect that needs other files or another review round, or that is an edge case (a rare case of work that otherwise holds), is
  filed as a task in the turn that found it, even where it lies in the code being worked on. None is left unsaid.
- `known_first`: the known defects of a step are fixed before the next step's new code is begun.
- `redesign_deferred`: a fix that would change the architecture may wait. Its task carries the measurement that shows the
  defect, how it arises and a sketch of the fix. That it would take a while is no reason to wait.
- `cost_is_no_reason_to_leave`: a small defect is not dropped because fixing it costs a builder's time. Where it is not worked now, it is
  kept whole on record, to be fixed later. The record is closed only when the defect is already fixed or its fix is no longer needed.

**Asked, not refused**, so there is no escape:

- `end_named`: item 9 of part C of `docs/process/approach-checklist.md`, and a builder's report, which names each defect fixed in
  passing and each one filed.
