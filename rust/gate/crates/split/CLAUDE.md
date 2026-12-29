# `split` - the factory told apart from the map project

`make split-count` (F532): which side each tracked file is on, by the lists of `.settings/split/`. Under `src/`:

| file | look here when |
|---|---|
| `sides.rs` | how a side is found from the lists, and what a list is refused for |
| `tasks.rs` | which side a task and its own file are on |
| `ties.rs` | what a tie between the two sides is, of six kinds, and what a line of a file is asked |
| `ties/words.rs`, `ties/paths.rs` | which words of a line are the map project's, by `words.json`; which side a path in it is on |
| `ties/code.rs`, `ties/modules.rs` | what a Rust file declares, brings in and names; which file each path in the code leads to, through re-exports |
| `ties/single.rs` | where factory code takes it that there is one project: `TIES=one-project` |
| `ties/place.rs` | whether a tie stands in code, a comment, a test or a record of work done |
| `count.rs`, `count/tied.rs` | what `make split-count` counts and prints; its table of ties |
| `added.rs` | `check split-ties`, the step of `make builder-checks`: which ties and unplaced files a change adds, and which stood before |
| `rename.rs`, `rename/names.rs`, `rename/live.rs` | `make split-rename`: `l7r` and `diagram` renamed in a tree for the move; what a name becomes; the folders and refs of a `.git` or a cache |
| `source.rs` | the files read from a work tree or from a commit |
