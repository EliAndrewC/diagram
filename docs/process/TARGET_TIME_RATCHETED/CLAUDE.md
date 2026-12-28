A make target that gets slower fails at its ceiling, and its baseline moves only with a written reason

- `slower_fails`: a judged target whose time is at or over its ceiling fails. The message gives the time, the ceiling and the
  baseline. Stop and find what got slower. There is no escape.
- `quick_on_the_run`: `make quick` fails at 15 s, judged on the run itself. A run that built a tool, or that is part of
  `make done`, is not judged.
- `done_on_the_median`: `make done` is judged on the median of its last 25 green runs of the same scope. Once its baseline is 35 s
  or less, it is judged on the run itself and fails at 45 s.
- `full_runs_only`: an incremental `make done` is not judged and enters no median. A full run is one with `FULL=1`, which reuses no result.
- `few_runs_on_the_run`: with fewer than 5 green runs of its scope, a `make done` without `FULL=1` is judged by itself, and one with
  it is not judged.
- `ceiling_derived`: where no ceiling of the GM's is in force, the ceiling is the larger of the baseline + 4 s and the baseline x 1.3,
  never above his number for that target.
- `baseline_pinned`: a baseline is a committed number in `rust/gate/crates/tree/ratchets.json`. It moves, up or down, only by an edit that
  writes the reason beside it. A test fails on a baseline whose written reason is under 5 words. Nothing refuses a number moved
  while its old reason stays: the edit's review holds that. A change that replaces what a judged target runs measures its baseline
  again, or files the task that does. No tool refuses that either: the line at the target's recipe asks it, and the drift check reads
  it when the recipe moves.
- `quick_net_of_load`: a `make quick` run at or over 15 s is divided by the host's measured slowdown, never below 1, before it is
  judged. Both times are printed. A run still over 15 s is not judged where the slowdown is over 2.24, past which
  the correction is not trusted.
- `short_for_many`: `make done` is kept short enough that several sessions working at once can each rely on it. A change proposed to
  the tooling is argued with its measured effect on that time. No number is set for it and nothing refuses: judge by the measurement.
- `target_is_a_row`: a new target is a row of `rust/gate/crates/tree/ratchets.json`. A target with no row, or a row not armed, is not
  judged; `test-full` is not armed.
- `finished_tasks_looked_at`: every four hours the lane's runner holds what the tasks finished since the last look took against what each
  one's change needed, by the logs they left, building nothing. Only the look the runner starts (`make pace KEEP=1`) is kept, by the limits and the steps' list of `develop`; any other call prints its figures and keeps nothing. A library first compiled over a text new to every tree is due, and told apart. Which crates stand on which is told by the manifests and by the dependencies cargo named as it built. The limits, `.settings/pace.json`, come from what the work should take.
  So are its minutes at work, by the size of its change (its code lines, and its test lines too where it took out more of them than it changed
  code, or changed no code), and where they went beside the compiler: checks, refused hand-ins, plan review and the
  time between two builders, less what of it the task stood held off, which is told beside it. What they went to in all is told by part, held to no limit, and what no part names is told too, as is what of
  a run of checks no step names. So is what the
  builds of a change of 1 to 10 code lines compiled, by why: its own crates' tests, those crates, the crates above them, those the base moved, and libraries nothing used. So is, of the day before, how long `develop` took no code while a change waited, over an hour each time, and what the snapshots were red in. The reader asks of each figure whether it still measures the right thing.
  Promotion is held in the same look by the changes it carried, never by the length of a run: its compile minutes a change with Rust in it, and
  how long a change waits from `staging` to `develop`, with the tasks landed an hour beside them. So
  are the crates whose tests take over twice their week's time, the machine's load taken out, by the logs of promotion's own runs. A
  figure past its limit goes to one reader, whose answer is a note in an open task, a new task put first, or a landing taken out by one. A Speed-up names the figure it is to lower as
  it is filed (`FIGURE=`, or `none:` and why); a day of looks after it closed, that reader is told where the figure has not fallen, and files it anew.
- `steps_walked`: the same look takes one task, the median by its minutes at work, and sets its every step beside what the step should take, the
  `should` of its row in the list of builders' steps. The time no step names is a step of its own. Its reader answers each that stands `TIMES`
  times above or more, has no row or a row that says no `should`, or is over `SHARE` of the task and unnamed or a call that no list names, by a task, a note or a chance; not one that a task still open goes on with. A step whose log line holds no
  processor seconds is held by the clock, and said so. A call's time goes to a command only as far as that command ran, where its own log lines say when. The compiler cache's server, and a check that a hand-in runs inside its own step, are no steps. No builder runs or waits for any of it.
- `turns_counted_in_two`: in that look the session's needless wakes and its right ones are counted apart and held to one limit together,
  2 an hour. A right wake is mended in the fault behind it, never by holding it back, and the limit goes down and never up.
