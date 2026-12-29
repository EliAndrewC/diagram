A count or toggle of how the process runs is a recorded setting, changed by one command, never by a task or code

- `set_without_a_task`: how many of a thing run at once (builders, compiler places, research trees), and any other number, switch or choice of
  the tooling that is moved to see how it goes, a model's name too, is a setting. An agent's model and effort are set by a command and a file of
  their own, outside this card's other rules (`CHECK_AGENT_PINS_ITS_TIER.set_by_command`). To change any other: `make tiers SET=<knob>=<value> REASON="<why>"` in the
  coordinator's tree, which records the value, the reason, who and when, or takes the entry out where the value is the default, and commits it; it also files
  that commit onto `staging`, as the claims, port and research switches do. `make tiers` names a setting that
  differs from `staging`'s, with the command that ends the difference. No task is filed for the change; one is filed
  to make a setting of a number still fixed in the code. `make tiers` lists the settings.
- `limit_raised_quickly`: a limit on how much runs at once is raised by several at once where the machine has carried more before, then
  watched, and lowered at once where the load slows the work. One never reached while tasks wait is too low, and one reached all the
  time is too high. A crash or a stall now and then is no reason to raise it slowly. Kept by hand, by whoever sets the value.
- `action_throttled_not_workers`: as much as possible runs at once. Where the machine is short of something, the one action measured to use it
  up is limited, never the workers that sometimes take that action; a count of builders or sessions is lowered last. The limit goes once
  its cause is mended. Kept by hand, by whoever sets the value.
- `unsure_keeps_higher`: a trial of a value is judged by `make how-sure`, given beforehand the smallest difference that would matter. Its
  word is BETTER, WORSE, THE SAME or CANNOT TELL. CANNOT TELL is never written as no difference, and of a limit on how much runs at once
  the higher value then stays. The command says both; no tool refuses a verdict given without it.
- `limit_read_at_each_value`: a limit that a measurement sets (lines, minutes, sizes) is read from each case by its own value, never from
  ranges chosen beforehand: the share under every limit it could be, and at the limit itself, both with error bars. An assumption never
  outweighs a count. Asked by question 8 of `docs/process/question-lists/measurements.md`; no tool refuses a limit set without it.
- `judged_by_kind`: a value is judged on the tasks landed an hour, read by kind: compiled, documentation, research, and beside them the
  minutes a compiled task takes. A total that holds while compiled tasks fall or take longer is a squeeze, told as one and no gain; as a
  possible one where they got worse by what matters and `make how-sure` cannot tell. Which figure judges follows the kind put first for now, none unless whoever sets the value says so. No wait and no kill sends a value back.
  What must not get worse stands beside it: the price of a finished task and the reds of a hundred handed in. Either one worse by what matters,
  sure or possible, is written after the word whatever is put first, as a trade and no gain (`NO_SINGLE_MEASURE_IS_THE_AIM.trade_stated`): a sure
  one is told, a possible one beside BETTER alone.
  On a sheet with no tasks landed the price judges instead, and the minutes and the reds stand beside it (a model or an effort).
  The trial's look applies it from the setting's sheet (`.settings/sheets/CLAUDE.md`); `make tasks-landed` prints the figures.
- `trial_looked_at`: every command that sets a setting opens a trial of the value and never holds the set. It starts the sheet's commands
  over the hours before, and shows whoever sets it each trial running on another setting, with the command that says whether the change
  spoils it (`make trials SET= CHANGE= IS=<spoils|goes-on> WHY=`); unanswered, the sheet's own answer stands. `FIRST="<kinds>"` on the
  set says which kinds of task are put first. The lane's runner takes the look once the sheet's hours have passed; its line, with every
  other change of those hours, goes to `.tooling/logs/setting-trials.jsonl`. The session is told once, and only of a figure that judges
  called WORSE, of a squeeze nobody asked for, or of a higher price or more reds. A spoiled trial is not judged, nor one with under half an hour on a side, as after a second set within minutes. A set of a `never moved` setting makes its place
  `general`; a second set through the general sheet files the task for a sheet of its own. `make trials` lists them.
- `result_stands_while_near`: a trial's answer, or a measurement's that something rests on, is kept with the figures it held under: the settings
  beside it, the waits for processor, disk and memory, the memory in use, the processors' speed, the minutes of compiling a task. The look keeps them for a
  setting's trial; any other answer is added to `.settings/results.json` by whoever took it. `make settled [SET=<setting> TO=<value>]
  [ASK="<words>"]`, asked before a trial, says SETTLED while each is near what it was, OWED AGAIN once one has moved further than that file
  allows, or NEVER TRIED. An answer owed again is not relied on, and is tried again only where another answer would change what is done. A
  set prints this for its value; the four-hourly look tells the session once of an answer that has moved. Nothing else asks for a trial again.
- `read_from_the_record`: every reader takes the value from the one record, `.settings/switches.toml` of the coordinator's tree, as
  it runs: never from its own tree's copy, nor from an environment variable. A setting's variable on a command
  is ignored where the record is read, and nothing says so. Two exceptions: a build reads
  `compiler-places`, `build-wide`, `critical-places` and `short-places` from the files the set writes beside the compiler tokens, and
  its own `KARO_BUILD_*` variable stands over each; `KARO_MEM_MARGIN_GIB` on `make sampler-report` stands over `mem-margin-gib`. No tool
  refuses a reader that takes its value elsewhere: that is left to review.
- `row_not_a_constant`: a new setting is a row of `.settings/knobs.json` (what it takes, its default, what it sets), and its
  reader names it as text. It has a row in the compiled `built_in.json` too only where the shared crates' own code names it.
  No tool refuses a count written as a constant, or a built-in row nothing there names: both are left to review.
- `placed_when_added`: every setting has a place, which says how a new value of it is judged: a sheet under
  `.settings/sheets/`, its own (`sheet`) or one it shares (`sheet: <page>`), the general sheet there, or `never moved: <why>`. It is the `place` of its row of `knobs.json`, for the claims,
  port and research switches too, and a line in `.settings/CLAUDE.md` for `step-back.toml` and `builder-policy.toml`. `make tiers` prints
  it. A test of the list (`make builder-checks`) refuses a setting with no place, a `sheet` with no page, a page whose setting does not say
  `sheet` and one that no setting names. To choose: one that has been moved to see how it goes is `general` until its sheet is written.

**Refused** by `make tiers SET=`, nothing written: no reason, a tree other than the coordinator's, a name not on the list, a switch with a
command of its own (named), and a value the setting does not take or already has. No escape: give what the refusal names. That a task was filed for a mere change of number is refused by no tool.

**Refused** by `make static` (the scan `constant_tiers.rs`): outside tests, a `const` or `static` of the Rust under `rust/` holding a
string that is a model's or an effort's word, alone or in a list, a tuple or a struct, and such a word straight after `--model`, `--effort` or `--fallback-model`. Escape: a
`// no setting: <why>` comment above it, saying why no one would move it.

Which value a setting should hold, and on whose word it moves, is the decision it belongs to: `MEASURED_MAX_BUILDERS` for the builders.
