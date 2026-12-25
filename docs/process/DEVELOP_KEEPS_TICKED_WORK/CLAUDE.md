Promotion does not move `develop` onto a `staging` where an eject has reverted work that `develop` holds

- `standing_revert_holds_snapshot`: before promotion moves `develop`, it reads each lane eject (`eject: revert ...`) among the commits it
  would take. One that reverted a hand-in `develop` already holds, and still leaves a file outside `specs/` without that work, holds the
  whole snapshot red: `develop` stays and nothing is ejected for it.
- `edited_file_read_by_lines`: a reverted file that a later commit edited still counts as reverted while a line the hand-in added is
  missing from it, or a run of lines the hand-in removed stands in it again. A file the same as `develop`'s never counts.
- `later_repair_cancels`: an eject holds nothing where a later hand-in on the same snapshot repairs one of its tasks (its subject opens
  with the task and says `repair r<n>`) and is not itself ejected. What still differs from `develop` is written to the attempt's log.
- `said_once_a_state`: the session is told once, with each task, eject and file named. It is told again when the ejects, the files,
  `develop` or the repair's progress change, or after an hour (a GUESS). A snapshot held in between is held without a word.

**What to do instead**: in a repair's tree put each named file back as `develop` has it (`git checkout develop -- <files>`), drop any second
plan stub the eject left, and hand it in. **No escape.** A repair that mends the work rather than restoring it passes by its subject.
