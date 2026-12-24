- How much of the suites a full gate runs again, and how many suites pass the 20 s of `long_suite_split`, by the commands in a run's
  `commands.txt`.
- The bounds: a red `make hooks-test` prints no such line, so only green runs are counted; a lane's batch carries several tasks, so its
  figure is no single change's; and a run that kept suites across a fix-up is left out, that keep being
  `CHECKS_RERUN_ONLY_WHAT_CHANGED`'s.
