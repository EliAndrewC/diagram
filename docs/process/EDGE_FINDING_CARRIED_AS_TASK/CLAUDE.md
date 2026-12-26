A batch review's finding on an edge case becomes a task and does not hold up the batch

- `edge_carried`: when a batch's own tier review is recorded, each finding classed `edge` is filed as a task tied to its commit, under its
  change's feature, and deferred to that task. It holds nothing and draws no fix-up. A trivial one is folded into the next fix-up's
  list.
- `closed_to_standalone`: where that feature takes no task - it is closed, at its cap of tasks or not there - the finding is filed as a
  standalone task instead. So is a finding that no one feature's change drew.
- `others_in_place`: `scope`, `redo` and `interface` findings, and every red of the gate, hold the batch and are fixed in place.
- `prose_held_back`: a `prose` finding is fixed in place too, until the GM rules that it is carried. The reason is the trial's guard:
  tooling tasks filed for each one closed, which was 0.92 at the start against the GM's bar of 0.7.
- `refused_filing_red`: a finding whose filing fails stays red, and the command to file it by hand is printed.

**Escape**: none is needed. A finding of another class that can wait is carried by the fix-up's check, which marks it as one that
does not stop the batch.
