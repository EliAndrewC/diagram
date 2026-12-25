# Implementation Plan: feature 498

## Decisions

**D1 - a feature's task is a file** (FR-001, FR-002, FR-004, FR-005, FR-012; the GM's words and the dispatch of 2026-12-19, the
details this plan's choices). An open task is `tasks/F498.T06.md` in its feature's directory, a finished one
`tasks/closed/F498.T06.md`. The GM's words put a feature's tasks in `tasks/`, so an open one stands there itself, with no `open/`
between; `closed/` keeps the finished ones out of the listing of what is left to do. `tasks/` comes with the first task filed, since git
keeps no empty directory.

Until the move `tasks/` also holds today's parts of `tasks.md`, `tasks/<nn>-<first>-to-<last>.md`. The name tells the two apart: a
task's file is `F<n>.T<n>.md` (a letter after the last number where an old id has one), and a part's name begins with a digit. Each
reader takes its own form by that name: the reader of parts skips a task's file, and the reader of task files a part. Today's test of a
part (`Series::is_part`) takes any `.md` there, so it is narrowed to a part's name in the change that writes the first task file (T06).
The move turns each open line in a part into a file and removes the part, with its place in the list in `tasks.md`; anything in it that
is no task goes back into `tasks.md`.

One parser reads a feature's task file and a standalone task's. Where each thing a filing writes today goes:

| today | then |
|---|---|
| the line in `tasks.md` or its part: title, tags, `(waits: ...)`, the `research:` line | the header: title, type, waits-on, and one field for each other tag |
| the plan stub in `plan.md` or its part | the text under the header |
| the queue entry in `queue.txt`: waits, files; its place | waits-on, touches; its place goes out of git (FR-013, T08) |
| the GM's words for the one task, where a filing adds them to `request.md` | quoted in the text under the header |

`plan.md` keeps the feature's decisions, `tasks.md` what is no task, such as the box for the GM's review. T01 lists every tracked file a
filing or a claim of a feature writes today beyond these, and each is taken out of the filing, since one is enough to send it through
`staging`.

**D2 - an id is never given twice** (FR-001). Two locks do this today and both stay, each shared by every tree of the clone. A
feature's task: `make task-add` takes the next number under the feature's lock, past those in its files here and on the branches it
reads, and past those recorded in `task-ids.txt` in the git common directory, where it records its own before it writes
(`task_add/id.rs`). A feature: `make claim` does the same with its ledger (`author/src/claim.rs`). A standalone task takes its number as a
feature's task does, with one lock and one record for all of them. Two changes: the search for numbers in use reads the new files, open
and closed, beside the old lines; and a file that already stands under the id, in the tree or on `develop` or `staging`, refuses the
filing. The limit: one clone on one machine, as the pool is today. Clones that gave the same number would each add a
file of the same name, which git stops on and never merges into one.

**D3 - the way onto `develop`** (FR-014). `make file-staged` puts every filing onto `staging`, and `fast_track.rs` (468 T192) lays a
spec-only one onto `develop` too where its text merges. It then asks first: is every path the filing changes new, and each a new task's
file or in the directory of a feature that neither `develop` nor `staging` holds? Yes: onto `develop` at once, `staging` taking it by a
merge, so that nothing is left to conflict. No: as today, through `staging`. 497 T45, which puts a filing's additions into `develop`'s
own copy of the shared files, is the stopgap until then, and this change removes it. The change waits until the tools work a feature's
task from its file (T07), since only then does no filing add to a shared file.

**D4 - the order**. New tasks of a feature are files once T07 stands, before the move, so this part does not wait for the GM's
review of the types of work (495 T43), which holds T13. The open lines of real features become files in the move itself (T12, T13), and
the tools read a feature's tasks in both forms, line and file, until the old layout's reading goes (T14); the archives of tasks closed
before the move are still read after it.

## Task sections
