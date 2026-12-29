A new task is a file of its own, named by its id alone, with a header that tools read

- `one_file_a_task`: `make task-add` files each new task, whoever files it, as one file, and changes no other tracked file. A feature's is `F498.T06.md` in its feature's `tasks/`; a standalone one's is `S123.md`. The name is the id and never changes; the
  title stands inside. What a line, a plan section and a queue entry held stands in the one file.
- `standalone_task`: general work that belongs to no feature may be a standalone task, `S123`: no spec, no task cap, never a feature to
  close. It is asked for by `F=standalone`, or by `FORM=file` with no `F=`; with none, the filing is refused.
- `header_fields_read`: the file opens with `key: value` lines between two `---` lines, 40 lines at most (a GUESS). `id` and `title` are
  required; `type`, `waits-on` and `touches` are the other fields every tool knows. A field a tool does not know is ignored, and the
  filing warns of one that looks misspelled. A field that names a task or a feature says which: `S118`, `F123.T118` or `F123`.
- `type_owed`: an open task's `type` is required too, one or more of the twelve in
  `docs/process/question-lists/types.md`. A filing with no `TYPE=` is refused, with the types its line and `FILES=` suggest; one that gives some is told of any other they show, and refused for none but
  Speed-up (`speed_up_asked`) and Token-efficiency (`tokens_asked`). An open file with none, or
  with an unknown one, is malformed. A finished task owes none.
- `speed_up_asked`: a filing whose title or benefit speaks of seconds, minutes, slow, faster, processor, memory, MB or GB, and whose types
  lack Speed-up, is refused until it says which it is: the type added to `TYPE=`, or `SPEEDUP=no:"<why>"`. A
  `FOLD_INTO=` note and a tier review's finding are not asked.
- `tokens_asked`: the same of one whose title or benefit speaks of tokens, context or the prompt cache, or of a builder's step, the wait of a
  builder or an agent, or a turn, a wake or an agent spent for nothing, and whose types lack Token-efficiency: the type added, or
  `TOKENS=no:"<why>"`. A place at the compiler and a guard's escape, named so, are no such tokens. A program's filing is not asked: one
  that takes a step off the builders carries the type.
- `subject_asked`: a filing whose types are Speed-up, Token-efficiency or Move alone, which say what is done and not on what, is refused until it names what
  the work is on too. Measurement alone stands. A tier review's finding is not asked.
- `labels_looked_at`: how rightly new tasks are typed is looked at from time to time. Once `filing-look-every` (1,000, a GUESS) tasks are
  filed since the last look, promotion's runner files the next as a task. Its builder types `filing-look-sample` (100, a GUESS) of them
  again by `make filing-labels`, which shows no label until it has, rules on each difference, and changes what a filing is asked, or
  `types.md`, for a cause seen twice. The shares stand in `measurements.jsonl`. A close-out files a fault of code by the code it is in.
- `compiler_asked`: a filing says what of its task needs a compiler, and its kind is held to that answer and to the files it names:
  `LANDS_CODE="<what code>"` or `LANDS_CODE=none`, or `FILES=` alone. With neither it is refused. Where nothing needs one it is filed as
  `docs`; where answer and files disagree it keeps its kind and the reply says so. A `docs` task, a measurement or a conversion is asked
  nothing, and is refused where it names code to land: file it as its code change. A tier review's finding is `docs` where every file it
  names is a document. A `FOLD_INTO=` note is not asked.
- `long_docs_apart`: a task any part of which needs a compiler is one task, unless the part that needs none would take `docs-apart-min`
  minutes or more (10, a GUESS), given by `DOCS_MINUTES=`: then the filing is refused. Instead: file that part first, as a `docs` task.
- `refused_in_one`: a filing by hand is told everything it lacks or has wrong in one refusal, the whole `make task-add` line under it with
  `NAME='<...>'` for each field not given: fill those in and run it. One left unfilled is no answer. With no `KIND=` it is asked as a `local`
  task is. A type refused lists the sorts of each type it may be and
  says which types do not stand alone, and a sort is asked for by its type, what was given kept:
  `TYPE='Move, <...>' SORT='split, <its type>: <...>'`. Told apart: a fault of the tree, a full feature, a malformed file and a red `make quick`.
- `mark_yes_or_no`: `PERF=`, `BLOCKING=` and `DETECTION=` take 1 for yes, and 0 or nothing for no. Any other value is
  refused: give 1 or 0.
- `severity_said`: a bug's task says how bad the bug is, by what happened, in `BUGFIX=` itself: `BUGFIX="major 2026-12-28 by S2100"`, the
  day it last happened and, where known, the task or commit that brought it in. The word is the first that is true: showstopper (everyone is
  stopped or much slowed), critical (work was lost, or a wrong result passed unseen), major (it costs time or tokens again and again, or
  needs working round), minor (it cost little), theoretical (it never happened to us, so no day). A filing by hand with none is refused:
  give it one. A showstopper is `blocking` by itself, and a bug of the status line is filed as
  critical at the least (`BUILDER_SCHEDULING_POLICY.status_line_bug_next`). For any other it is a fact of the bug, and no priority. A count of bugs gives each
  word its own number and never their sum. Bugs filed before it, or tagged by `make task-tag`, are not gone through.
- `malformed_reported`: a file that breaks the header's form stays in every list, tagged malformed with each fault. Mend the file. The
  filing writes none: one that would be malformed is refused.
- `line_not_read`: no tool reads an open task's line in a `tasks.md`, nor its section in a `plan.md` or a part of it: an open task is its file. A
  closed feature's list keeps the tasks ticked while a task was a line, which are still read. `make spec-lint` names an open task's line in a
  feature that a change touches: file the task by `make task-add` and take the line out. It names such a section too: move it into the task's file, under its header. A ticked task's section in
  `plan.md`, as a repair writes one, is read still. Nothing files a line: `FORM=line` is refused.
- `no_list_in_open`: an open feature has no `tasks.md` and no `tasks-done.md`, and no command makes one. `make spec-lint` names one in a
  feature that a change touches: file its open tasks, move a note that still serves to `plan.md`, delete it. A closed feature keeps its own.

The refusals have no escape: give the filing its `F=` or `FORM=file`, its whole `TYPE=`, its `SPEEDUP=`, its `TOKENS=`, a Speed-up's `FIGURE=`, a bug's severity, its `LANDS_CODE=` or its `DOCS_MINUTES=`, or mend the words it names.
