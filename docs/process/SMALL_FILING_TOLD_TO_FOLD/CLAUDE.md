A small finding can ride on an open task over the same files: its filer is told which, and is never refused

- `told_never_refused`: when a filing is kept, `make task-add` names the open tasks of its feature that name a file or a crate it names,
  5 at most (a GUESS) and a count of the rest, with the commands that fold it into one. A task's files are read from its title, its
  header or its run-list entry, a filing's from its title and `FILES=`. The filing stands whatever its filer does. A filing that names no path, or
  shares none, is told nothing.
- `note_adds_no_task`: `make task-add FOLD_INTO=T<n>` writes the finding as a note in open task T<n>'s own file, which takes no id, no plan section
  and no place in the run list; T<n>'s builder builds it. A standalone task takes one as `FOLD_INTO=S<n>` with no `F=`. It is refused,
  nothing written, where the task is not open there.
  No escape. Instead: fold it into an open task, or file it as its own.
- `late_note_kept_open`: a note is late where T<n>'s builder had already started, or had handed in, when it was filed. It is taken all
  the same, and T<n>'s tick makes it an open task of its own, unless the builder's tree held the note by the hand-in.
