A task's approach is answered in its plan before its tick, and again after a trigger

- `checklist_by_domain`: a task answers the checklist of the domain its kind tag names (`[kind: <kind>/<domain>]`), for every feature's plan.
  Map work answers all of `docs/process/approach-checklist.md`. Tooling work, on our whole software factory, answers part A of
  `docs/process/tooling-checklist.md`: the goal, where each constraint comes from, what shows it done, and what is actually wrong. It owes
  no part B. `make task-add` writes each its own items.
- `finding_takes_domain`: a finding a tool files takes the domain of the task it names or was found on, else of the files it names, else the
  word its reviewer wrote (`[domain: map]` or `[domain: tooling]`). Where none of these says it, it is not filed: the line that says so
  asks for it by hand, with its kind.
- `small_change_not_asked`: a small change (`QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none`) is asked no item of part A: its
  section says what changed and why. What a trigger owes is still asked.
- `property_traced`: a task that builds on something the engine does says who decided it: the research, the GM or us. What nobody
  decided is ours, free to move, and is never given to the GM as a finding.
- `map_work_questioned`: work on a map answers, in the same plan section, the questions of its occasion in
  `docs/process/map-work-checklist.md` too, a line each. No tool asks them, so nothing is refused.
- `mechanical_first`: before reading at length, any task asks whether a tool's output, a search or a script answers it, and reads what that
  leaves. Part C of `docs/process/approach-checklist.md`, which holds for all work; no tool asks it.
- `line_remedy_weighed`: a remedy or a figure in a task's line that the GM's words do not hold is the session's own. The line says what else
  was weighed, or leaves it open; no tool asks it at the filing. Item 3 of the tooling checklist asks the plan section for it, and the plan's reviewer blocks a section
  that does not say. A figure nobody measured or sourced may stand in the line, called a guess, and is not what shows the work done.
- `where_section_owed`: every task answers them, but one briefed past review-tier `builder` and one whose procedure replaces the plan
  review. A task built inside another's section is answered for by that section's Approach, which names it.

**Refused**, by `make tick` and `make decide`:

- `no_domain_refused`: a task whose line names no domain. Neither checklist is a default. Instead: `kind: <kind>/map` or
  `kind: <kind>/tooling` in its file's header. `make task-add` refuses such a filing. No escape.
- `answered_before_tick`: a task with no `### T<n> Approach` block, or one that leaves an item of part A it is asked unanswered. A bundle's
  block answers for each task its heading lists.
- `asked_where_written`: an item the checklist marks `(asked where written)`, only where the block writes its number and leaves it empty.
- `trigger_answered`: a task that owes a part after a trigger, until a block stamped at or after it answers every item.
- `stamp_not_ahead`: a block stamped later than the clock; `make plan-delta` refuses it too.
- `beside_its_task`: a `### T<n> part B` section that stands apart from its task's other sections; `make decide` alone.

**Owed**:

- `trigger_owes`: a round arbiter's ruling on an `hour:` or `red-gate@` trigger, or a cohort seed that fails and passed at its baseline
  on main, owes part B, of map work alone. A Decisions block reviewed again after a CLEAR, changed by more than a typo, owes the Approach answered again.
  The checklist's part B names further triggers; no tool charges them.
- `every_task_in_flight`: an `hour:` ruling or a seed charges the active task and each open one, tooling work aside, started since the feature's last tick.
- `one_section_a_gate`: a red gate's ruling owes one part B for all it charges: the open tasks of the landing it names, or, naming none,
  those in flight.

**Way out**: no escape; the answer is a few lines in the plan.

- `misfiled_withdrawn`: a part B charged by a ruling that is not the task's goes by `make approach-withdraw F= T= TRIGGER= WHY="<reason>"`.
- `set_down_waits_ruling`: `make set-down` is refused while an open task owes a part B and the round arbiter has ruled on nothing since.
  Instead: `make arbiter-ask`. Escape: `SET_DOWN_OK="<reason>"`, for the usage cap's wind-down.
