Every live decision names what makes it due to be measured again, and what is due is listed as owed

Read by `l7r-gate check process-idents` from the `triggers` of each `ident.json`; a retired decision's are not read.

- `trigger_says_when_owed`: a live decision names one trigger or more, or is refused. Each is of one of four kinds:
  - A `date` is due on its day, and until the day in the file is moved.
  - A `landings` is due once its count of tasks has landed.
  - A `figure` is due when the number a make target prints crosses a line. One that prints no such number is owed too, to be read by hand.
  - An `event` is a case in words, for what no tool can see. It is named and never due; someone who meets the case measures again.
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
- `landing_is_a_ticked_box`: a task has landed when its box is ticked on `develop` (`origin/main` where there is no `develop`), or its own
  file moves to the closed folder, whatever the commit's subject says. A withdrawn task, an amended line and a tick taken back count nothing.

No rule has an escape: a missing or malformed trigger, or a missing `base`, is mended, and nothing else is refused.
