- The lane's attempt logs (`<git common dir>/l7r-lane/attempts/`), their `== static: rust format --check ==` lines counted green
  and red, and the crate a `format FAILED` line names; the red line's commit is found by `git log -S`.
- `replay.sh`: that commit's text of the file, staged in a scratch repository that has the hook - whether the hook would have
  formatted it, and what it says where it does not. Run it with the PATH the commit was made under.
- `probe.sh`: which git commands that make a commit run a pre-commit hook at all.
- The session transcripts (`~/.claude/projects/`), for the lines the hook says. A hand-in shows a commit's words only where the
  commit fails, so these counts are a floor.
- `git log origin/develop`'s landed-task subjects: the window of the last 50 landed tasks.
- `2026-12-16/477-t658-format-reds/` - the lane's reds and fix-up rounds that were formatting alone, 2026-12-09 to 12-16.
