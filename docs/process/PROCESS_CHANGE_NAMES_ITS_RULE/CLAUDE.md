A change to our process names the rule it serves, changes or adds, and learns what was tried before

A process change is any change to how our process behaves or what it asks: a rule, hook, check, tool, lane step, checklist or reviewer.

- `rule_named_at_filing`: a task's file names its rule in the field `rule`, which `make task-add RULE=` writes: `serves <IDENT>.<rule>`,
  `changes <IDENT>.<rule>` or `adds <IDENT>.<rule>: <the rule in a sentence>`, several with `;`, the one its figures judge first; or
  `none: <why>`, for work that changes nothing of our process. One filed by a program is
  written `unsettled`, which its builder settles before `make decide`. Map work is asked nothing. A finished task whose field changes or adds a rule is held to a history entry, as the
  marker in a task's line is.
- `confirmed_at_the_start`: where the rule a task names was reworded, taken off its card or put on it since the filing, or a rule was
  added near it (one of the same decision, or one cited in the files the task names), the builder's
  brief points to a file, in a folder that holds no handoff (`karo-task-rules/`), that gives the rule as its card has it and as it stood. The
  builder then writes `rule-confirmed: <commit> <why it fits>` in the task's file, the commit being the one the file gives, and first names
  another in `rule` where that fits now, before anything is built. A task briefed again is compared with that commit, not its filing. A moved
  task's filing is its first, under the name it had then. Otherwise there is no file and no line in the brief: a new history
  entry is left to `block_asked`, and a rule that is `unsettled`, cannot be read or is not named to `unnamed_refused`.
- `earlier_attempts_printed`: `make rule-history RULE=<IDENT>.<rule> [FILES="<paths>"]` prints the heading and `Reopens` line of each
  history entry to look at, newest first. To read first: those that name the rule, and those of any decision whose heading shares a reviewer
  note or a task with the heading of one of them, a note counting the tasks its own text names. Near: the decision's others, and those that name a rule the files
  cite. A plan review's bundle holds the same for each rule its tasks name, in the file opened last, those to read first with all their words.
  A builder runs nothing for it and opens no page of the decision: until question 2 is answered `make plan-section` shows, for each rule its task names, its
  words on the card, those to read first, the ones that name the rule whole while 6,000 bytes hold them, how many others the decision holds, and
  the form of the trigger it owes. A field with no rule yet is told so, and nobody is sent to find one there.
- `block_asked`: a tooling task's file carries six questions, written there by `make task-add` from `docs/process/tooling-checklist.md`: the
  rule; whether this is a further attempt; why each earlier one was not enough and what mends that; three figures; whether the first
  could look good while the trouble goes on; which would mean damage that goes on. "No rule" and why ends them, and so does
  `none: <why>` in the field. `make decide` refuses a process change with one open, a small change too, and prints them for a task filed before
  they were asked. Nor does it pass answers that leave out an entry which `make rule-history` prints to read first: each is named by its task, or
  its date, as an earlier attempt or as another trouble. The decision's other entries it shows beside its
  dispatch, and those of any decision that name a file the work changes or touches. What is answered, the plan's
  reviewer judges.
- `past_cases_counted`: a task whose field adds a rule or changes one is asked a seventh: how many past cases of the fault it would have caught, and
  how many sound ones it would have stopped, before it is built. It is answered `caught 14 of 20, stopped 1 of 30` with what lists them, or `none on
  record: <where that was looked for>`. A program counts over any number; an agent that must read each starts with about 5 and 2. `make decide` and the
  hand-in refuse it unanswered. The counts stand in the change's `looks` trigger as `past_cases`, and in each look's record. `make past-cases` counts
  who gave neither, who was refused for it twice and who gave counts. A hand fix is not asked.
- `first_tasks_say_what_changed`: under them, the first twenty tasks say which answers changed what was done, by number, or `none`.
  `make decide` asks for the line until twenty have it.
- `block_cost_logged`: a finished task's line in the usage log says how many of its builders' turns and tokens the six questions took: a call
  that reads their page or the earlier attempts whole, one that writes by the part of its text that is theirs. A reviewer's are not in it.
- `rule_verdicts_kept`: each verdict on a task's process rule is a row of its own in the plan review's record, `rule_rounds`: the rule named, a digest
  of the answers judged, and which of the criterion's four it blocked on. A block then cleared on other answers was borne out; one
  cleared on the same answers was withdrawn, or overruled by the round arbiter. A clear row by `make decide` is a block whose findings were
  mended, none naming a harm.
- `changes_counted`: `make process-changes` prints, of the finished changes that answered the six, how many were tried again and why, what the
  questions took and which changed the work; then what became of the reviewer's blocks, and their cost. A repeat that its task did not call
  one is counted beside them. Of the rules that Sonnet and Opus read on the same answers it prints the blocks Sonnet let by and its false alarms, with their tasks. It calls no reviewer too harsh or too lenient:
  `REVIEWER_CALIBRATION.one_ident` does that, for every reviewer by one measure.
- `reviewer_finds_the_rule_first`: the bundle of a tooling task, or of any that names a rule, takes the rule and the answers out of its files
  and holds them in `open-last.md`, with the rule's card and its earlier attempts. The reviewer finds the rule that fits, runs its history
  and searches the histories in its own words, by the headings and the lines found, writes that down, and only then opens that file and rules by
  `criteria.md`. After that it opens a history only for an entry it found that the file does not hold.
- `histories_open_to_the_reviewer`: for that search, and nothing else, the decisions' cards and histories and `make rule-history` are open to the
  rule's reviewer, who otherwise reads the bundle alone. The task's own file and `plan.md` stay closed.
- `own_entry_left_out`: the cards and histories are searched at the commit the tree stood on when the bundle was built, never as they stand in
  the tree, where a builder may be writing its entry while the review runs. Where that commit itself holds words of the judged change, the
  bundle holds the decisions they stand in, with those left out and nothing else: its own entry, and each card as it stood before the change.
  `make rule-history HISTORIES=`, by `RULE=` or by `WORDS=`, reads those in the bundle and the rest at the commit, in one search. The card's
  new words are in `open-last.md`. A rule that stood on a card before the change may be the one the reviewer found.
- `small_change_judged_at_first_look`: a small process change (`PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed`), or one of documents alone with its
  filing checklist answered, waits for no reviewer. Its hand-in asks that its rule is named and its questions are answered. One that changes or
  adds a process rule, by its field `rule` or by a card its commit touches, is judged, where it is drawn, with the hand fixes once on `develop` for its first look; one that does neither is judged by nobody.
  Of either, a block for left-out names, with no harm named, files no task; the other blocks of these two share one open task.
- `rule_judged_apart`: before the hand-in, the rule and the earlier attempts are judged by `rule-check`, on Sonnet, and never by the plan's
  reviewer, whose bundle says so and holds none of it. `make decide` prints each dispatch under a line that names its agent. Of tasks whose number
  divides by five, `rule-check` reads the rule on Opus too (`model: "opus"`), until 100 tasks are read twice: once a task, on the answers
  the first read judged. Where either blocks, the next round is Sonnet's and answers both. The second verdicts are kept in `second_reads` of the plan reviews'
  record. Where Sonnet misses more than one in ten of the blocks that changed the work, the check goes back to Opus.
- `one_in_five_judged`: one process change in five has its rule judged, by the setting `rule-judged-one-in` (5; 1 judges every one). A task is drawn
  where its number divides by it, the number it was first judged under where it was moved; a landed change by a digest of its subject, as it is
  kept. The others answer the same questions, are refused without them, and wait for no verdict. One with a verdict already goes on by it. A speed-up's sum is judged whatever is drawn.
- `judged_without_a_plan_review`: a process change that is drawn (`one_in_five_judged`) has its process rule judged alone, beside its plan review or where its procedure or
  wording-only line lets it skip one: `make decide` prints the dispatch, and the hand-in and the tick refuse the work until the
  verdict is CLEAR. Of work that skips the review, it is one that names a rule, or that lands code or changes any page but a record: a card, a reviewer's criterion, a
  checklist, a page of how the work is done. "No rule" said of such work is judged too.
  The first verdict names all that blocks. A later one is given it, with what it judged, and judges the answers to it alone, with no new
  search, unless a rule is named that it never met.
  A finding that names no harm is ended with no later round, as a plan review's is (`PLAN_REVIEWED_BEFORE_TICK.harm_earns_a_round`). A rule
  named anew is judged, unless a finding asked for another.
- `hand_fix_asked_too`: a fix made by hand answers the same six, as the tenth question of `docs/process/hand-edit-checklist.md`.
- `hand_fix_answers_kept`: `make hand-fix COMMIT=<commit> ANSWERS=<file>` keeps the answers to that page by the commit, in
  `karo-hand-fixes/` of the git common directory. `DO=bundle` prints the dispatch that judges the landed fix's rule, `DO=bundle-sum` the one
  that judges its speed-up's sum, and each verdict is kept beside the answers.
- `hand_fix_judged_at_first_look`: once the fix has been on `develop` for its first look, about an hour, the watchdog starts one `rule-check`, on
  Sonnet, on the process rule of every such fix that is drawn (`one_in_five_judged`) and still unjudged, whatever its answers say. The sums of the landed speed-ups among them go to
  one `spec-fidelity`, on Opus, in an asking and a verdict of their own, and neither waits for the other. One ruled BLOCKED stays landed, and what blocked it, but for a name
  left out with no harm named, is filed as a task.
- `hand_fix_with_no_answers_listed`: once a UTC day the commits new on `develop` that change what `judged_without_a_plan_review`
  judges (code, and any page that is no record), and that no hand-in, tool or kept answers account for, are listed in one open task. So are answers kept
  for a commit that never came to `develop`.
- `example_shown_twice`: that page shows one real case, S1509, by what it answered at first beside what it should have.

**Refused**, by `make task-add`, `make decide`, `make plan-verdict`, `make hand-fix` and `make builder-done`:

- `unnamed_refused`: a tooling task that names no rule and gives no reason for none, at its filing, and at `make decide` for one filed before
  that or by a program. At `make decide` also a `none` whose files cite rules and whose reason names none on a card: a bug that broke what a rule
  says serves it. Instead: one of the three ways, or `none: <why>`, saying of the nearest rule why it does not bear. No escape: that reason is one.
- `finished_change_recorded`: the hand-in of a task that names a rule, where no file it changes cites the rule on a `PROCESS:` line, that
  decision's history has no entry naming the task, or the `ident.json` of the first rule has no `looks` trigger of it, or one that leaves a
  figure to a person with no word why no command could print it (`DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at`), or no `looks`
  trigger of the task, in any decision, marks a figure `ongoing` where its sixth answer names one whose miss is damage that goes on. Instead: write what the refusal lists. A rule taken off
  its card owes the entry alone, a change of the decision's own pages no citation, and a build half nothing, its closing half owing it for the
  files of both. A repair's citation may stand in an earlier commit of its task. No escape: a rule the work does not bear on is taken out of the field.
- `rule_on_a_card`: `serves` or `changes` with a rule that stands on no card, `adds` with one that stands already, and words of none of
  these forms. Instead: the rule that fits, found by `docs/process/placement-checklist.md`, or `adds`. No escape: `none: <why>` is there
  for work that has no rule.
- `verdict_shows_the_search`: a verdict on such a task that does not say which rule the reviewer found, the words it searched for and the
  attempts it found, `[]` for none; a later round on the rule alone keeps the search of the one before. Instead: search, then add the field the refusal prints. No escape: it is a minute's work.
- `hand_fix_answered_whole`: answers to the hand-edit checklist with one left out, or with a rule on no card. Instead: answer it; work that
  bears on no rule says `10.1 no rule: <why>`, and owes the other five of the tenth no answer.
