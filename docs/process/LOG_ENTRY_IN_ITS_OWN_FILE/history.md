## One log file, or a directory (2026-08-24)

- **Weighed**: a single file of lines, simple to read, against a file for each entry.
- **Taken**: `one_file_an_entry` and `month_folders`. The GM had asked for a directory before and found a single file built:
  `specs/503-top-level-tidy/rulings-2026-08-24.md`. The session had read the rule that day and not applied it.
- **Reopens**: a store that takes lines from many writers without a conflict, and that every reader can use.

## Tracked with the code, or kept beside it (2026-11-29, 462 T595)

- **Weighed**: the logs in the repository, against the git common directory with a copy sent to a private one.
- **Taken**: `one_store`, by the GM's ruling as the head of `rust/guard/shared/records/src/records.rs` gives it.
- **Reopens**: a reader that needs a record in the commit it belongs to.

## The header of a module, or a decision (2026-12-23, 503 T43)

- **Weighed**: the rule left in the header and a page on one log, against a decision they cite.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: the logs moved to a database.
- **Measurements**: what the store holds
  - `2026-12-23T17-31-51Z`: 11,470 files in six logs

## The rulings and the carried claims, appended to by every tree (2026-12-15, 477 T565)

- **Weighed**: git's text merge, as it stood, against its `union` merge, for the committed files of a feature that many trees append to.
  `arbiter.jsonl` had stopped three merges that day.
- **Rejected**: union for `gm-review.jsonl` and `found.jsonl` as well: their writers rewrite a row in place, so a row changed on both sides
  would stand twice, and every later row number would shift.
- **Taken**: `committed_log_merges_by_union`, for `arbiter.jsonl` and `claims-carried.jsonl`, as `noted.jsonl` had it before (451 T229).
- **Reopens**: a file under union found with one row in two states.

## Every log of several sessions, or the records alone (2026-12-25, 528 T93)

- **Weighed**: the summary's "a log that several sessions add to", which the hook event log and the log of check passes both are and
  neither follows, against the records its rules name.
- **Taken**: the records alone. The GM's words of 2026-08-24 are of the run record.
- **Rejected**: the two logs remade as a file for each line: what a shared file costs is the merge conflict, and they meet no merge.
- **Reopens**: a line of either log found lost or broken by two writers at one moment, once.

## Where the union merge belongs (2026-12-25, 528 T63)

- **Weighed**: this decision, `FILING_REPLAYED_NEVER_MERGED` and `CONFLICT_MARKERS_NEVER_STAGED`.
- **Taken**: this one, as weighed together: a file for each entry would need no union, and union is what lets a shared file stand.
- **Rejected**: `FILING_REPLAYED_NEVER_MERGED`: it says how a filing's commits reach `staging`, whichever files they hold.
- **Rejected**: `CONFLICT_MARKERS_NEVER_STAGED`: it is about a conflict left in a file, and union leaves none.
- **Reopens**: the committed logs moved to a file for each row.
