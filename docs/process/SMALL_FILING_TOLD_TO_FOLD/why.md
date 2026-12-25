Each task costs a builder of its own, who reads the same rules and runs the same checks however small the change. Tasks in one crate gain
nothing by being apart, since the run list works them one after another.

- `told_never_refused`: the GM left open when a finding must be folded, so the tool gives the filer the fact and leaves the choice.
  Fixes in different crates can be built at the same time, and one that needs a decision is better alone.
  - A brief holds three jobs at most, `BUILDER_BRIEF_FROM_TOOLING.sized_first`, so more than a few names are no use to the filer. The 5,
    `MOST`, is a GUESS; a line naming a common crate would otherwise list a feature's whole backlog.
  - The hint comes after the filing, so its commands withdraw the new task first and then fold it.
  - Why the hint and `FOLD_INTO=` stop at the filing's own feature, though a task of another may touch the same files, no source explains.
  - The hint is not logged, so how often it is followed cannot be counted.
- `note_adds_no_task`: a note is part of T<n>, and what asks for a builder is a task. `make plan-section` prints it beside T<n>'s section,
  where the builder reads what to build. A finished or withdrawn task has no builder to come.
- `late_note_kept_open`: the tasks a hint names are often the ones being worked, and their builder read the section before the note was
  there, so the note still needs a builder. One the builder's tree held was printed beside the section, so it is built with T<n>.
  - The new task takes T<n>'s number and a letter, because the tick does not hold the lock under which numbers are given. Where every
    letter is used the note stays under T<n>, and the tick says so.
