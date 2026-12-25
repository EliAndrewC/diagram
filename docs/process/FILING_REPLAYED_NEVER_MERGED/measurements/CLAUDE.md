- `bash docs/process/FILING_REPLAYED_NEVER_MERGED/measurements/filing-merges.sh <since> <until>` counts, by UTC day, the filings `staging`
  took as a merge (their commit's subject says so) and those whose two parents have more than one merge base, the shape the rule is
  there to end.
- The bound: a merge is `own_merge_taken`'s work, no fault. A replayed commit keeps its own message, so replays are not counted.
