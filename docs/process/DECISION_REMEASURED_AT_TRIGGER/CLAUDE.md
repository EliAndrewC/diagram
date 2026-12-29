Every live decision names what makes it due to be measured again, and what is due is listed as owed

Read by `karo-gate check process-idents` from the `triggers` of each `ident.json`; a retired decision's are not read.

- `trigger_says_when_owed`: a live decision names one trigger or more, or is refused. Each is of one of five kinds:
  - A `date` is due on its day, and until the day in the file is moved.
  - A `landings` is due once its count of tasks has landed.
  - A `figure` is due when the number a make target prints crosses a line. One that prints no such number is owed too, to be read by hand.
  - An `event` is a case in words, for what no tool can see. It is named and never due; someone who meets the case measures again.
  - A `looks` stands for a process change that landed, beside a trigger of another kind (`process_change_looked_at`). The rule it
    names is on the decision's card, or it is refused.
- `owed_not_refused`: what is due is listed as `owed` and stops nothing. `make quick` lists the dates and the landings. `make
  process-owed` lists the figures too, and prints each event as `never due`. A check of one change, its base named, reads no landings.
  Instead of ignoring a line, measure the decision again and add the measurement to its `measurements.jsonl`. What clears the line:
  - a `landings`: that measurement naming as its `base` a commit held here.
  - a `date`: its day moved in `ident.json`.
  - a `figure`: the target printing a number back within the line, or the line moved in `ident.json`.
- `counted_from_last_measurement`: a landings trigger counts from the commit named as `base` on the last line of the decision's
  `measurements.jsonl`. With no measurement yet it counts from its `since` day; so it does where that commit is not held here, and the
  `owed` line then says so.
- `base_named_where_counted`: where a live decision has a landings trigger, the last line of its `measurements.jsonl` names a `base` in
  hexadecimal, or is refused. Whether that commit is held here is not asked. A decision with no landings trigger needs none.
- `process_change_looked_at`: a change to our process writes a `looks` trigger in the decision of the rule it serves: its task, and three
  figures, each with its command and its line or with who reads it - that it works, that it broke nothing else, that it was used. `make
  process-looks`, started by the watchdog every ten minutes (GUESS), takes three looks once 10, 100 and 1,000 tasks and an hour, a day and a
  week have passed, at the latest at three times the time (GUESSES), and records them in `measurements/looks.jsonl`, which restarts no count.
  A figure past its line, or whose command gives no number, files a task and undoes nothing. One marked `ongoing` at twice its line is put
  first, and logged with no wake. After the third look the trigger is taken out.
  - A mean over few cases moves by chance alone. Where the command prints the mean's standard error behind it (`138.92 ± 24.37`), a miss
    within twice that (GUESS) of its line is `cannottell` at the first two looks and files nothing. The last look's miss and ongoing damage
    stand. A command that prints a mean over cases prints it so.
  - A figure left to a person is read by an agent (`measure-reader`), at the second and the third look, and at the first where one is
    marked `ongoing`: 8 changes at a time (GUESS), one agent after the other. It is told which card says what the figure's words mean. What
    it finds is written into the look's record, where no rule it names is asked, and a miss is a miss as above. One that had nothing to
    count since the change stands as `nothing`, neither good nor a miss, and is asked again at the next look; at the third it counts as
    one nobody could read. Those that nobody could read are one task together. The hand-in refuses a new one with no `no_command`, the
    reason why no command could print it: instead, name the command.
  - Each figure counts what is so when the look is taken. One that counts what a saved reading or results file says, or runs a script whose
    dates are fixed, gives the same number for ever: instead, name what is to be read again, or say that the dates are moved.
  - A time in a figure's words, such as the last 7 days, never reaches back past the landing: the count runs from the landing or from that
    time's start, whichever is later, and what came before is only what it is compared with. A figure not past its line, with too little of
    that time gone to judge it, is `early`, or `nothing` where no occasion came.
- `time_judged_with_load`: a tool that prints or judges a clock time sets the machine's load beside it, from the sampler's lines: how much
  of the time work waited for a processor, the disk and memory, and the processors' mean speed, which is said and judges nothing. A figure
  of a `looks` trigger that is a clock time says `"clock": true`;
  one that only reads like one says `false`, and a hand-in with neither is refused. A look compares the load since the change with that of
  as long before it. Where an unchanged step would take 1.1 times as long, or as short, a miss that a busier machine could
  have made, or a pass that a quieter one could, is recorded as `cannottell` and files nothing. One too far from its line for that stands,
  up to a slowdown of 2.24, past which no time put right is trusted. The last look's miss and ongoing damage are filed all the same. A
  report of times that shows no load says above it what prints it.
- `unmeasured_asked_daily`: once a UTC day at most, one agent (`spec-fidelity`) is given the changes looked at since the last time, with
  their rules and figures, and names at most one thing a change that nobody thought to measure, with a command that would show it. It
  measures nothing itself. `make process-looks` runs the command, one that only reads, and files a task only where the number is past its line.
- `standing_things_looked_at`: what already stands is looked at again every 30 days (GUESS), by the `date` trigger here: settings that
  work against each other, structural decisions with no priced alternative, mechanisms with no audit entry, paths left behind by a switch,
  figures that are a GUESS, builders' steps never asked whether a later stage could do them once, and agreed rules not carried to every
  place. Each list is made whole by the last look's `commands.txt`, its worst few are filed or declined with the reason, and the date is
  moved on. A look that files nothing worth doing ends them: the trigger is taken out.
- `landing_is_a_ticked_box`: a task has landed when its box is ticked on `develop` (`origin/main` where there is no `develop`), or its own
  file moves to the closed folder, whatever the commit's subject says. A withdrawn task, an amended line and a tick taken back count nothing.

No rule has an escape: a missing or malformed trigger, or a missing `base`, is mended, and nothing else is refused.
