A plan review costs a dispatch, the author's rewrite and a fresh `make decide`. A review handed a section it cannot check, because a
quotation is not where it can read it or a figure does not say how it was measured, sends it back having judged nothing. Those gaps
are patterns in text, so they are looked for in the second before the dispatch, and the review's round is kept for what needs
judgment.

- **`before_review`: the refusal stands where the review would be asked.** A review is dispatched on the prompt `make decide` prints
  or the bundle `make plan-delta` writes; with neither, there is nothing to dispatch. Only a section that is written is read: a task
  that writes none, at a review tier past `builder` or under a procedure that replaces the plan review, has nothing to lint, while a
  section whose filing checklist stands in place of the review is linted all the same. An archived section is never read, since
  neither command reads `plan-done.md`. `make plan-delta` reads only the blocks a review is owed on. The tick and the push do not ask
  these rules: what they hold is the verdict, `PLAN_REVIEWED_BEFORE_TICK`'s (`docs/process/PLAN_REVIEWED_BEFORE_TICK/`).
- **`all_at_once`: an author told one finding a run pays a run for each.** Every rule reads to the section's end, and the Approach
  gate's refusal (`TASK_APPROACH_ANSWERED`, `docs/process/TASK_APPROACH_ANSWERED/`) joins `make decide`'s report. Two figure findings
  on the very same words are one, since one label clears both; a clause inside a longer finding keeps its own, since its own label is
  owed. Where a rule's unit surprises its authors - a bullet list with no full stop is one sentence - the refusal says so, as that is
  where it is met. A plan cut into parts is named by the part's file and line, where the text stands. The check on a process rule tells all
  its faults at once too. What waits is what cannot be known: the entries to read, before a rule is named.
- **`gm_words_held`: the review judges a section against the GM's words in `request.md`.** A quotation is the double-quoted text
  after "the GM" in the same sentence, or before the paragraph's end; case and punctuation aside, its words must run in `request.md`
  or a part of it, each piece of an elided one by itself. Text in a code span names words and quotes no one, and a mention of the GM
  inside a quotation attributes nothing. Every length is checked; why a span under 4 words is not passed here, as `task_line_held`
  passes it, is unexplained. Instead: append his words to `request.md`, or correct the quotation. No escape.
- **`task_line_held`: the review is not judging from `tasks.md`.** Words put on the task's box line and nowhere else are missing
  from what it judges by. Single quotes count here, since that is how task lines quote him. A span under 4 words (`MIN_WORDS`, a
  GUESS) is a term in quotes and passes, and a single quote more than 80 characters (`REACH`, a GUESS) past "the GM", or past the
  quote before it, is not his. Words cited by reference ("the request of that day") are not seen (history.md). It is asked at the
  decision alone because `make plan-delta` reads blocks, not task lines. No escape: instead, append the words to `request.md`, or
  correct the line, which cures a wrong refusal in one edit.
- **`figures_labeled`: a figure with no method cannot be checked by its reviewer.** The label is `measured <YYYY-MM-DD> (<method>)`,
  `observed <YYYY-MM-DD>, method: <how>` or a measurement's `m:<key>`; a size that was decided takes its research label, its page or
  its knob. Item 4 of an Approach block, which says whether the constraints describe the world, is stricter: any number in it is a
  figure, and only the `measured` and `m:` forms pass; why the `observed` form does not is unexplained. A performance checklist's
  item 4 is not read, since that list prompts and holds nothing. Elsewhere, the section's heading line included, a
  figure is a number with a unit, a multiple (`704x`), or a count of a thing plans count by measuring, in numerals or in words;
  "one" is left out, since it names more often than it counts. Not figures: dates, ids, a rule's limit on a count or a multiple
  ("at most 10 keys", "past 2x"), the coverage floor ("100% coverage"), the plan's own parts ("two tasks"), each naming or
  limiting and measuring nothing. Any other limit with a unit ("at most 30 s", "the cap is 10 GB") is read as a figure and owes
  its label; why it is, where a count's limit is not, is unexplained. A unit figure's label must stand in its clause, cut at `;`
  too, a count's anywhere in its sentence (history.md). "Three of the six" is not read as a count (history.md), nor a bare
  number with neither unit nor counted noun outside item 4; why the bare number is not is unexplained. No escape.
  Instead: write the label, measuring again where none was taken.
- **`section_labeled_once`: a method is said once where it is one.** Most figures of a section come of one look, and the same label pasted
  into each sentence told a reviewer nothing more. A decision's label (`GUESS`) is not taken there, since it would pass every figure and
  name no method. A figure that came another way and has no label of its own is the reviewer's to find.
- **`differential_cited`: the incremental rerun can be too narrow.** `make diff-run` reruns only the cases whose declared sources
  moved, and a declaration can miss one, so the count a plan reports comes from a run with `VERIFY=1`, which reruns every case's new
  side and whose report carries `diff-run-verify` in its name. Read only in a sentence that speaks of a differential or of the same
  outputs, since other cases are counts like any other. No escape: instead, run it with `VERIFY=1` and cite the report it writes.
- **`red_exit_routed`: an author who cannot finish must not be the judge of that.** Item 6 says where a red result goes: recorded, the
  task set down, and a claim that it cannot be done put to the round arbiter. Reviews had blocked rounds on its absence, so
  `make task-add` writes it into each section. `make budget-change` passes too, since a work phase over its budget is rebuilt or its
  budget raised, never set down. Only the command's name is looked for, in each `### T<n> Approach` block that writes an item 6:
  tooling work is not asked it, and `TASK_APPROACH_ANSWERED` asks it of map work. No escape: instead, paste
  the sentence the refusal prints.
- **`deferral_formed`: fixing is the default, and a deferral shows it was a choice.** An item of `**Found and left?**` passes when
  the answer is `none`, or when it says `fixed here` or `not a defect`. Any other item defers, and gives its reason after
  `Not fixed here:`, `Filed as T<n>` and `lands before T<m>`, the two ids different and each a box of `tasks.md` or `tasks-done.md`. An item
  naming such an id is judged as a deferral whatever else it says. A task of another feature is written with its feature's number
  before it and read from that feature's boxes, since a feature past its task cap files its follow-ups in its successor; a task that
  was moved is read where it went, and a closed feature's tasks are not read. Instead: fix it in the task, or `make task-add` and
  write the form. The form has no words for a follow-up that no task waits on or that has no order, which is what most of the
  escape's reasons say, matched by words: filed (history.md).
- **`open_decision_sketched`: whoever leaves a decision open has all three in mind**, and the next session has to work them out again. One
  such follow-up spent its longest turn, 75 seconds, on what the one before it already knew. It is a question, since no script can
  tell a decision left open from one not thought of.
- **`left_out_said`: the author knows what they left out, and the reviewer has to find it.** 30 of 40 blocked reviews read by hand were
  for a case, form or part left out, or an exemption drawn too wide (history.md). It is a question, since no script can tell
  what a section fails to cover. `**Found and left?**` is about defects met on the way, and does not ask it.
- **`deferral_open`: deferring to a finished task defers nothing.** It is asked once, as the section is decided, and not at
  `make plan-delta` (history.md). Instead: file an open task and order it before one. A builder's stop asks it again, and honors no
  escape: `BUILDER_STOPS_READY_TO_LAND` (`docs/process/BUILDER_STOPS_READY_TO_LAND/`).
- **`class_fix_shown`: one instance left behind costs a second fix.** Read in each found-and-left item and in item 12 of an Approach
  block, where a class is named by "every", "all the" or "each of the" before the words a defect's reach is told in: writers,
  readers, forms, files, callers, instances, copies, sites, guards. Why it is read in these two places and not in the rest of the
  section is unexplained. "Every crate", "every test" and "every suite" pass (history.md). Instead: add
  `observed <YYYY-MM-DD>, method: <how every instance was found>`.
- **`measurement_is_perf`: the order of work counts measuring where time goes as performance work.** A section answering no of a
  measurement was sent back by its review, so the no is refused and the sentence to write is printed. It reads the answer's first
  word and the word "measurement" on that line, no more, since the sections sent back answered "no: a measurement". No escape: a
  task that measures nothing about time says no without that word. Asked at the decision alone; why not at `make plan-delta` is
  unexplained.
- **`built_here_stands`: the host's review is the only one the absorbed task's work gets.** So `Built here: T<n> - <what>` must name an
  open task whose plan section is unfilled, absent or still what its filing wrote (a look of the watchdog writes its finding there, with no
  template), or, the section decided again, one already ticked as built in it; a section worked on since holds decisions no review of the
  host reads. Nor may another builder's tree hold the task: ticked under a builder at
  work, it is built twice. A host that owes no plan review holds the task as a CLEAR one does, its own
  tick checking what it says of its work. The line stands on its own, bare, as a list item or as a bold field:
  mid-line or indented no tick reads it, and the absorbed task's tick is refused at a later landing. A mention goes in a code span.
  Asked at the decision alone, `make plan-delta` reading sections already decided. No escape: instead, name an open task, empty its
  section back to the template, or put the line on its own.
- **`block_owed`: the Approach is what the review reads a task's choices from.** Only a plan that opted into the Approach checklist, by
  naming it or by holding one block, is asked: one written before the checklist owes none. A task with no section of its own is not
  asked, since its block is written with its section, where `make decide` asks for it: a builder's review was otherwise refused for
  tasks it had no part in. A bundle's block covers every task its heading lists, and a task whose procedure replaces the plan review
  writes none. No escape: instead, write the block in `make task-add`'s form.
- **`escape_kept`: a deferral can be right and still not fit its form.** A brief may bar its builder from filing, or nothing may wait
  on the follow-up: both are `deferral_formed`'s cases. `deferral_open` and `class_fix_shown` take the escape because the spec
  that made these refusals asks one, with a recorded reason, of each (history.md); what situation it is meant to pass for either is
  unexplained.
  Each rule without an escape says above what clears it instead. The reason's floor, two words and eight characters, is
  `GUARD_ESCAPE_STATES_REASON`'s (`docs/process/GUARD_ESCAPE_STATES_REASON/`). It is written to the guard log (guard `plan-gate`, rule `defer-form-ok`) and the bypass records only by a run that passes, since a refused section was not
  decided under it, and by `make plan-delta` only where it excused a finding. The section keeps it when its block later changes, as its
  decision stands; `make plan-delta` takes the escape itself for a section never decided. What was decided under it is read from the
  log's live day alone, so it is lost once the day is archived: a fault, filed (history.md).
