- `bash docs/process/FIXUP_MERGED_BY_ITS_BUILDER/measurements/fixup-merges.sh <since> <until>` counts the fix-ups merged into `staging` by
  their builders and those with a conflict resolved, by the merge's subject on `staging`; and the takings of main, clean and stopped, from
  the lane's log. `docs/process/FIXUP_MERGED_BY_ITS_BUILDER/measurements/2026-12-19/497-t42-validation-repair-return/replay.py` gives the minutes `staging` lacked main.
- The bound: no taking is logged where `staging` holds main already, so few takings after a merge is the rule at work and not a gap.
