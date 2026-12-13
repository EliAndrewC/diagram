The gate begins with the checks that cost seconds, and gives no green on a tree that moved while it ran

**Run by** `make done` through `rust/gate/crates/measure/src/preflight.rs`; `make quick`'s lines and order pinned by
`rust/gate/crates/checks/src/checks/documents/derived_quick.rs`.

- `cheap_first`: `make done` first refuses a probe test left in the tree (`tests/**/test_zz_probe*.py`), then regenerates
  `make docs`, `building-programs` and `glossary`, builds the record (`make record CHECK=1`), resolves its research pointers
  and runs `make quick`; the first failure stops the gate (`GATE FAILED: preflight`) before any expensive phase.
- `verified_skips`: where `state verified-done` holds and `FULL` is unset, the preflight stands aside and the gate reuses.
- `derived_in_quick`: each file `cheap_first` regenerates has its check line in `make quick` and its row in
  `derived_quick.rs`'s `CHECKED`.
- `quick_engine_last`: `make quick` runs its text, size and ident checks first and the engine build (`mode-a`) last.
- `tree_still`: after the preflight the gate snapshots HEAD and the hash of each tracked file of its own tree differing from
  it; before green it reads them again, and a change fails the gate (`GATE NOT GREEN: the tree moved`), naming each file, or
  `HEAD`. A write in another tree moves nothing. No escape: leave the tree still, run `make done` again, land the edit after.
- `unseen_changes`: a change the gate does not read moves nothing: the same bytes, `docs/settings/known-seeds.txt`, the
  claims round's records (`preflight.rs`'s `RECORDS`), the review ledger's month files, and the active feature's `found.jsonl`, `noted.jsonl`,
  `arbiter.jsonl`, `claims-carried.jsonl` and `tasks.md` with its parts. The gate-write guard asks this question
  (`--would-write`).

**Escape**: `PREFLIGHT_OK="<reason>"` skips `cheap_first` alone, logged as `preflight-ok`; `tree_still` stands. Its case is
unstated (why.md).
