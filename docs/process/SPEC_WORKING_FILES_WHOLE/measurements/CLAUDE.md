- `bash docs/process/SPEC_WORKING_FILES_WHOLE/measurements/damage.sh`, from the repository's root, counts the damage standing in `specs/`
  by rule, as the lint names it, and by UTC day the lines of the lane's log that say a snapshot was held for a second task line.
- The bounds: what a check refused before it was committed is logged by no rule, so a 0 says that nothing stands, not that the rule never
  fired. An owed line may repeat one hold.
