Several sessions write these logs at once, each from a tree of its own.

- **`one_file_an_entry`: two lines added at the end of one file conflict at every merge**, and somebody then mends it by hand and drops
  rows. New files with different names never meet. It is for the records of the six logs the store holds:
  the bypasses, the gate runs, the performance records, the cohort records, the Rust stage gate's and the idle runs' verdicts (`LOGS` in
  `rust/guard/shared/records/src/records.rs`). A list written in one place may be one file. The two logs the card leaves out stand outside
  git, so they meet no merge; no source says why
  they were made files of lines.
- **`month_folders`: a flat folder with no end to it outgrows the shell**, whose limit on arguments fails a glob over it. Only the
  bypasses and the gate runs grow so (the count is in `history.md`); the other four logs are flat. The readers search below, so a file laid flat still
  counts.
- **`one_store`: every tree writes the one place, so nothing is merged.** Two writers at one moment is what remains. The measurement
  files stay committed because specs cite them.
- **`never_edited`: the record is the measurement.** Tidied, it no longer says what happened. What to do with a record that
  is itself wrong is not recorded; the rule leaves it standing.
- **`committed_log_merges_by_union`: these rows are committed with their feature**, so the store outside git does not hold them, and
  two rows added at one end conflict at a merge. Union answers that by writing both sides' lines. It knows nothing of rows: where
  both sides changed one row it would keep the old state and the new, which is why a file rewritten in place is left to stop. It can
  also write twice a row that both sides hold, so the review ledger, under the same attribute, is merged row by row by the tools that carry
  it. `claims-section-words.jsonl` is rewritten whole, sorted, and still has the attribute: each line is one block's, and the next
  write sorts and prunes what union left.
