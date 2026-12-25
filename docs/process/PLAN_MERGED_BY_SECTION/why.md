Two tasks filed at one end of a plan leave two unfilled stubs, alike but for their ids. Git's text merge takes the lines they share once
and marks a conflict around the headings alone. Keeping both sides of each conflict, the natural answer, then puts two headings over one
body, and nothing says that a task has lost its own until a later review of the feature is refused for it.

- `sections_kept_whole`: a section has a heading of its own, which is unique where its lines are not, so it is what is compared. The
  merge that lost a body was run by hand, so the driver is git's own setting and not a step of the tools' merges.
  - A plan's numbered parts hold the same sections. `tasks.md` has no driver outside the pulls of main: its boxes are a line each, in
    their own words, so no shared body can be taken once.
- `rest_left_to_git`: no merge that settled before the driver may stop because of it, so its last word is the merge there was.
  - Words added to a section the other side archived belong in an archive part, a second file, and a driver may write only its own.
  - With several merge bases git merges those first, and the base it hands the driver may be a text neither side ever had.
  - So a hand can still leave two headings over one body here. The spec lint finds that afterwards.
- `git_merge_alone`: the driver must know the commit merged in, to ask which side archived a section. Git names it to a driver only in
  a `git merge`. The carry, the hand-in and the filings lose nothing: each has its own rule for a plan git stopped on.
- `set_for_every_tree`: a driver's command is local git config, which no checkout carries, and every tree shares the main checkout's.
  - A merge may leave a Rust source holding conflict markers, and a rebuild of the gate would fail on them, so an old binary is run.
