# The question list for a changeover

A draft for the GM's review (500 T63, 2026-12-22). Nothing reads this file, and nothing is in force until he signs it off.

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase -->
A changeover replaces the way something works with a new way, while work goes on ([shapes.md](shapes.md)). It goes through four
phases, and a phase's questions are answered **once, for the feature**, at the gate where that phase ends. A task answers only what
the section "What a phase adds" gives it.

As in the other lists, **SETTLED BY** is the cheap look that answers a question in the common case, and **DEEPER WHEN** says what
sends you further and how far. A bar marked GUESS has not been measured.

Every question comes from something that went wrong, or nearly did, in one of our seven changeovers: the port to Rust (449, 478), the
landing lane (461, 464), the develop branch (463, 476), one home for the documents (484), one way to record that a task is done (486),
Spec Kit retired (496) and standalone tasks (498). The last is still being built, and is answered below as the worked example.

| # | The question | Asked at the end of |
|---|---|---|
| 1 | Does everything the old way does have a place in the new one? | settle |
| 2 | Who still reads or writes the old one? | settle |
| 3 | What happens to work already under way? | settle |
| 4 | Can both act at once, and if so, which one decides? | settle |
| 5 | Has an ordinary day's work been done the new way before the move? | build |
| 6 | What must be true before the move, who makes it, and how long does work stop? | build |
| 7 | How is the move undone, and until when can it be? | build |
| 8 | Did everything arrive, and has real work gone through? | move |
| 9 | What shows that nothing uses the old one? | delete, before anything is deleted |
| 10 | Is the old one gone, in the code and in what people read? | delete |

# Settle the new way

## 1. Does everything the old way does have a place in the new one?

- **SETTLED BY**: a list of what the old one does, each line with its new place or the word "dropped" and who agreed. The list is
  made from the old thing itself, not from its description.
- **DEEPER WHEN**: something is to be deleted that also checks or refuses things. Then list each rule it holds, and name what will
  hold that rule afterwards.
- **What happened**: the port deleted the Python tests on 10 November. Ten rules about the research record had been held by those tests
  alone. Nobody noticed until 18 December, when Spec Kit was being retired. A count that day found 64 footnotes in a form that is not
  allowed. Retiring Spec Kit began with such a list, checked by a second reader before anything was deleted.
- **From**: 449 T78; 496 T26, T32 and T01 to T08.

## 2. Who still reads or writes the old one?

- **SETTLED BY**: one search, its command written down, and each reader and writer it finds given to a task.
- **DEEPER WHEN**: the old one's name is put together in code, or something outside the repository uses it: a setting, a cache, a
  running program. A search for the name misses those. Then look at each by hand.
- **What happened**: the check that asks for a review of a changed drawing knew only where the Python drawing code was. A drawing changed
  in Rust, and no review was asked for. In the move to the develop branch, three readers of the shared research sheet were still on the
  old path after the tasks that should have moved them. That was found before the move.
- **From**: 449 T237; 463 T92.

## 3. What happens to work already under way?

- **SETTLED BY**: one line for each state work can be in when the move comes: not started, in a builder's hands, handed in, waiting to
  land. Each line says whether it finishes the old way, is carried over, or is waited for.
- **DEEPER WHEN**: work would have to be done again, or would be carried over by hand. Then test one piece in that state, started
  before the move and finished after it.
- **What happened**: just before builders were switched to branches of their own, a check found that the new code took a branch with
  no work on it yet for finished work, and refused the builder's own. A review found that starting a task again could lose work handed
  in on its branch. Both were fixed about three hours before the switch. When the tick moved into the hand-in, one task finished the
  old way was left without its tick. A task planned for exactly that picked it up.
- **From**: 463 T161, T162; 486 T13.

## 4. Can both act at once, and if so, which one decides?

- **SETTLED BY**: for each thing both can write, or both can decide, the name of the one that does it at each step of the change.
- **DEEPER WHEN**: both must write for a while. Then they share one lock and one record, and a test has both write at the same moment.
- **What happened**: while the landing lane was new, finished work was also put on main by hand. The lane did not know. It gave a
  builder a task that was already done, and it undid 90 files of other work on staging, which were restored by hand. Retiring Spec Kit
  did better: the old and the new both hand out feature numbers, so the old path was made a link to the new record, and this was
  tried first with both writing.
- **From**: 464 T37, T77; 496 T17, T19; 449's rule that the old version and the new "never both decide".

# Build it

## 5. Has an ordinary day's work been done the new way before the move?

- **SETTLED BY**: one run on a copy that has already been moved: file a task, take it, hand it in, land it, close it. For another
  kind of changeover, name its own everyday steps and run those.
- **DEEPER WHEN**: a step cannot be run on a copy. Then write it down, and make it the first thing tried after the move.
- **What happened**: minutes after the move to the develop branch, the session could not file anything. The filing tool refused the
  very place it now had to work from, and the move's own record could not be filed until that was fixed. The rehearsal had taken a task
  from its start to its landing, and had not filed one.
- **From**: 463 T112, T140, T144.

## 6. What must be true before the move, who makes it, and how long does work stop?

- **SETTLED BY**: a list of conditions that a tool checks, and that stops the move when one fails. Beside it, who runs the move and how
  long nothing else can.
- **DEEPER WHEN**: work would stop for more than an hour (GUESS). Then do beforehand whatever can be done while work goes on.
- **What happened**: this went well for the develop branch. Ten conditions were checked, the new working copies had been made
  earlier the same day, and new work was held for 8 minutes. One thing nearly went wrong: the move was the session's to make, but
  its two tasks were offered to builders like any others, and had to be held by hand.
- **From**: 463 T136, T139, T140.

## 7. How is the move undone, and until when can it be?

- **SETTLED BY**: the command that undoes it, tried once on a copy, and the step after which it no longer works.
- **DEEPER WHEN**: new work would be lost by undoing it, or the order of the steps changes. Then say what happens to that work, or read
  the way back again from the start.
- **What happened**: the develop branch had a way back for every step up to the last. When two steps changed places, the undo command
  still printed instructions for the old order. A review caught it before the step was run.
- **From**: 463 T188 and its record of the move.

# Move over

## 8. Did everything arrive, and has real work gone through?

- **SETTLED BY**: the same count before and after for each thing moved, and the first real task to go through the new way from start to
  end, by its number.
- **DEEPER WHEN**: a count differs, or something runs slower than before. Then look for what still points at the old place.
- **What happened**: the counts for the develop branch were right, and the first task landed. But two things nobody had listed stayed
  behind. The model file one test needs was missing from the lane's new copy, so that test failed in every landing. And the setting that
  says where the shared tools come from pointed at the old copy for about 11 hours, so each working copy built its own.
- **From**: 463 T145, T147.

# Delete the old

## 9. What shows that nothing uses the old one?

- **SETTLED BY**: the search from question 2, run again, and a check that no working copy and no waiting work still needs the old one.
  For files, that each one has a copy elsewhere or is named as not needed.
- **DEEPER WHEN**: what is deleted cannot be brought back. Then set it aside first, let real work land without it, and delete it after.
- **What happened**: before the old clone was deleted, a check found three saved pieces of work in it that existed nowhere else. The
  clone was set aside, work landed without it, and then it was deleted. In the documents' move, a folder of 46 entries was deleted after
  only 44 had been compared with their copies. What the other two were cannot be known now.
- **From**: 463 T187, T191, T193; 484 T19, T21.

## 10. Is the old one gone, in the code and in what people read?

- **SETTLED BY**: the search once more, over code, messages and guidance. Each thing left is named with the reason it stays, or with
  the open task that removes it.
- **DEEPER WHEN**: what is left goes into another feature. Then that feature says what finishes it, and the changeover is not called
  finished before that.
- **What happened**: the develop branch was called done on 6 December and its last step became feature 476. Sixteen days later 26 of
  476's tasks are open, and some messages still send the reader to a clone that no longer exists. After the change to ticks, code went on
  reading a file that nothing wrote any longer.
- **From**: 476 T95 and its open tasks; 486 T22, T27.

# What a phase adds to each of its tasks

These come after the questions of the task's own types.

| Phase | Added to each task | Because |
|---|---|---|
| Settle | nothing | |
| Build | If this landed today, would the old way still work until the move? | code for the new branches took a builder's unstarted branch for finished work (463 T161) |
| Move | Is this the session's to run, and is it held from builders? | the develop branch's move was offered to builders (463 T139, T140) |
| Delete | What was searched, and what outside the repository was looked at? | the shared tools' setting was in no list (463 T147) |

# Tried on a real one: standalone tasks (498)

Each task becomes a file of its own, and the features are split into open and closed. The first tasks are done, the tools are being built,
and the move (T13) is still ahead. So questions 1 to 4 should be settled by now, and 5 to 7 before T13. These answers come from its
request, specification, plan and task list as they stood on 22 December. **A gap is reported here and nowhere else: no task has been
filed for one.**

| # | The answer today | |
|---|---|---|
| 1 | T01 lists what filing a task or opening a feature writes today, and where each thing goes instead. The plan does the same for a task's line, its plan section and its place in the queue. | settled |
| 2 | T01 found 518 lines in 234 files and gave each to one of four tasks. T09 will refuse new references by path. | settled |
| 3 | A task in a builder's hands or waiting to land stays in its feature and is finished there. A working copy made before the move is converted when it lands, with no work by hand (T11), and a test does this with one. | settled |
| 4 | The tools read both forms, but each task stands in only one. Numbers come from one lock and one record. | settled |
| 5 | Tests cover the single steps: filing, closing, and landing an old working copy. The script's dry run counts, but moves nothing. No task runs a day's work on a copy that has been moved. | **gap** |
| 6 | The session runs it, at a quiet moment, with the runners stopped, after the GM's review of the types. No tool checks these, nothing says what counts as quiet, and nothing says how long work will stop. | **gap in part** |
| 7 | Nothing in the feature says how the move is undone, or what would then happen to tasks filed after it. | **gap** |
| 8 | Features and open tasks are counted before and after, each to be there once. Every working copy under way must land or be withdrawn with nothing lost. | planned |
| 9 | The old layout is read until every working copy and every waiting hand-in has the move in it. The commands that show this are written down. | planned |
| 10 | T14 removes the reading of the old layout, and three searches look for old paths. T15 rewrites the guidance, but new tasks are filed the new way from T07 on, and T15 waits until T12. In between, the guidance describes the old way. | planned, with a **gap** |

The four gaps were settled by 498 T20 on 2026-12-25; its plan section holds the answers to 5, 6 and 7, and T15's guidance the one to 10.

**What the trial tells us about the list.** Seven of the ten questions were answered from what 498 already had, so for a feature planned
this carefully most of the list is quick. The three with the clearest gaps, 5, 6 and 7, are about the day of the move, and all can
still be answered before it.

# What this draft does not show

- **Whether the list would have caught the old mistakes.** It was written from them, so trying it on them proves nothing. 498 is a
  fairer test, but it also supplied some of our thinking, and one builder both wrote the list and answered it.
- **How often a changeover has to be undone.** We found no move that was. One deletion, 496's, was taken back by the
  lane and made again the same day, for a fault that was not its own. Question 7 rests on a wrong instruction caught in time.
- **How large a changeover must be to need all ten.** 484 and 486 are much smaller than 463. A small one may need only 2, 3, 4 and 9.
- **What was read.** The request and specification of 463, 476 and 498 were read whole, those of the other seven features in part.
  What went wrong was found in the task lists, in the record of 463's move and in some builders' reports. Something recorded nowhere
  else, or in the parts not read, may have been missed.
