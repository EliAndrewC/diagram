A change to our process names the rule it serves, changes or adds, and learns what was tried before

A process change is any change to how our process behaves or what it asks: a rule, hook, check, tool, lane step, checklist or reviewer.

- `rule_named_at_filing`: a task's file names its rule in the field `rule`, which `make task-add RULE=` writes: `serves <IDENT>.<rule>`,
  `changes <IDENT>.<rule>` or `adds <IDENT>.<rule>: <the rule in a sentence>`, several with `;`, the one its figures judge first; or
  `none: <why>`, for work that changes nothing of our process. A tooling filing that names none is told so and filed. One by a program is
  written `unsettled`, which its start settles. Map work is asked nothing. A finished task whose field changes or adds a rule is held to a history entry, as the
  marker in a task's line is.
- `confirmed_at_the_start`: the builder's brief points to a file that gives the rule as its card has it, whether its card or its
  decision's history has changed since the filing, an entry reworded among the changes, and the rules added since that are near: those of
  the same decision, and those cited in the files the task names. A moved task's filing is its first, under the name it had then. Where something has, the builder writes `rule-confirmed: <why it still fits>` in the task's file, or names
  another in `rule`, before anything is built. A task whose rule is `unsettled`, or cannot be read, is asked for it
  there; one that has no such field is asked nothing at its start. Nothing is refused.
- `unnamed_asked_at_decide`: `make decide` tells the builder of a task that names no rule to name one where its work changes how our process
  behaves or what it asks, before the review is sent. Other work writes nothing, map work is not told, and nothing is refused.
- `earlier_attempts_printed`: `make rule-history RULE=<IDENT>.<rule> [FILES="<paths>"]` prints the heading and `Reopens` line of each
  history entry to look at, newest first. To read first: those that name the rule, and those of any decision whose heading shares a reviewer
  note or a task with the heading of one of them, a note counting the tasks its own text names. Near: the decision's others, and those that name a rule the files
  cite. A plan review's bundle holds the same for each rule its tasks change or add, to be read last.
- `block_asked`: a tooling task's file carries six questions, written there by `make task-add` from `docs/process/tooling-checklist.md`: the
  rule; whether this is a further attempt; why each earlier one was not enough and what mends that; three figures; whether the first
  could look good while the trouble goes on; which would mean damage that goes on. "No rule" and why ends them. On trial until
  529 T05: nothing refuses work that leaves them unanswered, and no reviewer is asked to judge them.
- `hand_fix_asked_too`: a fix made by hand answers the same six, as the tenth question of `docs/process/hand-edit-checklist.md`. On trial
  as they are.
- `example_shown_twice`: that page shows one real case, S1509, by what it answered at first beside what it should have.

**Refused**, by `make task-add`:

- `rule_on_a_card`: `serves` or `changes` with a rule that stands on no card, `adds` with one that stands already, and words of none of
  these forms. Instead: the rule that fits, found by `docs/process/placement-checklist.md`, or `adds`. No escape: `none: <why>` is there
  for work that has no rule.
