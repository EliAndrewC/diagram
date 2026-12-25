A fix mends the cause of a fault wherever that cause reaches, not the one case that failed

It covers every fix of a fault, planned or made by hand.

- `cause_and_sites_named`: before the fix, its plan section names the cause, why the case failed and not only which input, and every other
  site that shares it. A fix made by hand names both in its checklist's answers, with how the cause is known: a measurement or the line of
  code. A suspect is called a suspect.
- `class_mended`: the fix and its test cover every site of that cause. A hand fix may file a site as a task in the same turn instead.
- `one_case_says_why`: a fix of the one case alone says why in a line.
- `limit_not_raised`: a limit that keeps being passed is not raised to fit, nor is a check let go on unanswered, a retry added or a message
  silenced. The fix stops and looks for why the thing is slow or failing. What cannot be answered in its time stops with an error.

**Asked, not refused**, so there is no escape: by `scripts/container/builder/fix.md` of a planned fix, and by
`docs/process/hand-edit-checklist.md` of a hand fix.
