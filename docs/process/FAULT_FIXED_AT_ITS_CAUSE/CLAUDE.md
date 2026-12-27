A fix mends the cause of a fault wherever that cause reaches, not the one case that failed

It covers every fix of a fault, planned or made by hand.

- `cause_and_sites_named`: before the fix, its plan section names the cause, why the case failed and not only which input, and every other
  site that shares it. A fix made by hand names both in its checklist's answers, with how the cause is known: a measurement or the line of
  code. A suspect is called a suspect.
- `class_mended`: the fix and its test cover every site of that cause. A hand fix may file a site as a task in the same turn instead.
- `one_case_says_why`: a fix of the one case alone says why in a line.
- `limit_not_raised`: a limit that keeps being passed is not raised to fit, nor is a check let go on unanswered, a retry added or a message
  silenced. The fix stops and looks for why the thing is slow or failing. What cannot be answered in its time stops with an error.
- `load_kept_until_mended`: load that exposes a bug is kept on until the bug is found and mended. No count is lowered, and no work paused, so
  that the bug does not trigger. An exception is rare, such as other urgent work that the trouble would hold up, and is named in the reason
  given when the load is lowered. The fix is called done on a reading taken under that load, never at rest. Load that only slows the work, with no bug behind it, is
  `SETTING_CHANGED_WITHOUT_TASK.limit_raised_quickly`'s.

**Asked, not refused**, so there is no escape: by question 3 of `docs/process/question-lists/aim.md` of every task filed with a question list, by `docs/instructions/builder/fix.md` of a planned fix, by
`docs/process/hand-edit-checklist.md` of a hand fix, by question 11 of `docs/process/question-lists/checks.md` of a planned change to a
check's limit, and by `docs/settings/sheets/general.md` of a setting about to be lowered.
