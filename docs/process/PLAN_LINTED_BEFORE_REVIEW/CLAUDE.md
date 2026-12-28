A plan section reaches its review only once what a script can find in it has been mended

`make decide` judges the task's section, `make plan-delta` each plan block it would bundle.

- `before_review`: a finding refuses the command, so no review prompt and no bundle is written. Instead: mend it, run again.
- `all_at_once`: one run reports every finding by file and line, with the words to write and the unit its rule reads. A task's process
  rule, its questions and the history entries it leaves out are told together too.

**Refused by both:**

- `gm_words_held`: a quotation given as the GM's that `request.md` does not hold;
- `figures_labeled`: a measured figure or count with no label in its own sentence;
- `section_labeled_once`: a paragraph `**Figures.** measured <YYYY-MM-DD> (<method>)`, or `observed <YYYY-MM-DD>, method: <how>`, labels every
  figure and count of its section; item 4 takes the first form alone. A figure got another way keeps its own label;
- `small_change_unlabeled`: `figures_labeled` is not asked of a small change
  (`QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none`), nor is `block_owed`; every other finding still refuses;
- `differential_cited`: a differential's case count citing no `diff-run-verify` report;
- `red_exit_routed`: an Approach block's item 6, where it writes one, naming neither `make arbiter-ask` nor `make budget-change`;
- `deferral_formed`: a found-and-left item lacking why it is not fixed here, its filed task or the task it lands before;
- `class_fix_shown`: a fix of a class of defect not saying how every instance was found.

**By `make decide` alone:**

- `task_line_held`: the GM's words on the task's own line of `tasks.md`, or in the title of its own file, that `request.md` does not hold;
- `deferral_open`: a deferral naming a task no longer open;
- `measurement_is_perf`: "Performance work?" answered no of a measurement;
- `built_here_stands`: a `Built here:` line no tick could act on, or one naming a task another builder's tree holds
  or whose section somebody has worked on: a template left unfilled, or the text its filing wrote in its own file, is nobody's work.

**By `make plan-delta` alone:**

- `block_owed`: an open task whose plan section has no Approach block.

**Asked, not refused:**

- `open_decision_sketched`: a decision left open says in two or three lines what the next session would do: where the change lands, what
  holds it, and what is left out on purpose. Question 16 of `docs/process/map-work-checklist.md` asks it.
- `left_out_said`: a section that a plan review reads says of each case, form or part of its task it leaves as it is why that cannot be
  covered, or which open task holds it. The line `**Left as it is?**` of the section `make task-add` writes asks it.

**Escape**: `DEFER_FORM_OK="<reason>"` on either command, for `deferral_formed`, `deferral_open` and `class_fix_shown`; the
other rules have none.

- `escape_kept`: it is recorded, and `make plan-delta` takes it later for a section decided under it.
