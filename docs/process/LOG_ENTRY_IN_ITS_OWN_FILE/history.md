## One log file, or a directory (2026-08-24)

- **Weighed**: a single file of lines, simple to read, against a file for each entry.
- **Taken**: `one_file_an_entry`. The GM had asked for a directory before and found a single file built:
  `specs/503-top-level-tidy/rulings-2026-08-24.md`.
- **Reopens**: a store that takes lines from many writers without a conflict, and that every reader can use.

## A record left as it was written (2026-08-23, 55e9998486; 2026-08-24, 083fa70193)

- **Weighed**: no other choice is recorded.
- **Taken**: `never_edited`, for the performance records first, then the bypasses and the gate runs: no entry is changed or deleted to make
  a trend or the history look better.
- **Reopens**: a wrong record that misleads whoever counts them.

## A folder for each month (2026-10-02, bdd0135b1f)

- **Weighed**: the two logs that grow without end, about 1,100 files a week between them that day and 2,208 in all, left flat or
  divided.
- **Taken**: `month_folders`, for the bypasses and the gate runs.
- **Rejected**: the flat folder: a glob over it fails near 25,000 files, and a tracked directory was then held to 5,000.
- **Reopens**: a month's folder too large to list.

## The review ledger merged by row (2026-11-28, 461 T149)

- **Weighed**: git's union for the ledger, as it stood, against a merge by its rows.
- **Taken**: in `committed_log_merges_by_union`, the merge by row, in `rust/gate/crates/land_carry/src/carry/ledger.rs`.
- **Rejected**: plain union there: one carry had added again five rows that main already held.
- **Reopens**: a ledger row found twice, or lost, after a merge.

## Tracked with the code, or kept beside it (2026-11-29, 462 T595)

- **Weighed**: the logs in the repository, against the git common directory with a copy sent to a private one.
- **Taken**: `one_store`, by the GM's ruling as the head of `rust/guard/shared/records/src/records.rs` gives it. Answers RN-049 with `one_store`.
  Answers RN-050 with `one_store`.
- **Rejected**: the logs in the repository: they were about 10,000 of its 31,652 tracked files (462 T595, counted by 2026-11-29).
- **Reopens**: a reader that needs a record in the commit it belongs to.

## The header of a module, or a decision (2026-12-23, 503 T43)

- **Weighed**: the rule left in the header and a page on one log, against a decision they cite.
- **Taken**: a decision (503's request, 2026-12-22, about 10:45).
- **Rejected**: the header and the page: there the GM ruled that no ruling is kept apart from the process decisions, which hold its source,
  its reasons and its history.
- **Reopens**: the logs moved to a database.
- **Measurements**: what the store holds
  - `2026-12-23T17-31-51Z`: 11,470 files in six logs

## The rulings and the carried claims, appended to by every tree (2026-12-15, 477 T565)

- **Weighed**: git's text merge, as it stood, against its `union` merge, for the committed files of a feature that many trees append to.
  `arbiter.jsonl` had stopped three merges that day.
- **Rejected**: union for `gm-review.jsonl` and `found.jsonl` as well, which 477 T565's line asked for, taking both as append-only. Their
  writers rewrite a row in place (`reviews/gm_review.rs` marks it reviewed, `record.rs` closes it), so a row changed on both sides
  would stand twice, and every later row number would shift.
- **Taken**: `committed_log_merges_by_union`, for `arbiter.jsonl` and `claims-carried.jsonl`, as `noted.jsonl` had it before (0447d74516).
- **Reopens**: a file under union found with one row in two states.

## Every log of several sessions, or the records alone (2026-12-25, 528 T93)

- **Weighed**: the summary's "a log that several sessions add to", which the hook event log and the log of check passes both are and
  neither follows, against the records its rules name.
- **Taken**: the records alone. The GM's words of 2026-08-24 are of the run record.
- **Rejected**: the two logs remade as a file for each line: what a shared file costs is the merge conflict, and they meet no merge.
- **Reopens**: a line of either log found lost or broken by two writers at one moment, once.

## Where the union merge belongs (2026-12-25, 528 T63)

- **Weighed**: the rule stood in no decision (finding 03.9 of
  `specs/528-undocumented-process-decisions/findings/MARKDOWN_SIZE_CAPPED.jsonl`). Its owner: this decision,
  `FILING_REPLAYED_NEVER_MERGED` and `CONFLICT_MARKERS_NEVER_STAGED`.
- **Taken**: this one, as weighed together: a file for each entry would need no union, and union is what lets a shared file stand.
- **Rejected**: `FILING_REPLAYED_NEVER_MERGED`: it says how a filing's commits reach `staging`, whichever files they hold.
- **Rejected**: `CONFLICT_MARKERS_NEVER_STAGED`: it is about a conflict left in a file, and union leaves none.
- **Reopens**: the committed logs moved to a file for each row.
