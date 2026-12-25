- `bash docs/process/PLAN_MERGED_BY_SECTION/measurements/plan-merges.sh <since> <until> <commit>...` takes each merge the commits reach
  and each plan file both its sides changed, and merges the file again by the driver and by git's text merge. It prints the files, those
  in conflict in the text merge, those the driver settles, and those in conflict that it settles. `LIST=1` names each file the driver
  left, and why.
- The bounds: it is a replay by the gate binary there is, and does not show what the merge did on its day: a tool may have settled the
  file by its own rule. A text merge in no conflict may still be wrong, and is not looked at. Where a merge has several merge bases the
  text merge is replayed on the first alone, where git would merge them first.
