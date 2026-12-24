- The backups standing on GitHub, each asked whether main holds it, how far ahead of main it is and when its last commit was made, by the
  commands in a run's `commands.txt`. One main holds is a sweep that did not run or a delete that failed; an old one it does not hold
  is work never landed, or landed as other commits.
- The pushes of `staging` and `develop`, from the lane log's `backup-push` lines: how many, how many failed, their seconds, and how many
  came under `STAGE_BACKUP_S` after the branch's last, which only the count bound fires while main stands still.
- The bounds: a backup made and deleted between two runs is not seen, no log keeps the stop's step's lines, and the step's time is not taken.
