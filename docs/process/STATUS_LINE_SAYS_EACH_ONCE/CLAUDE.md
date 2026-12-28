The status line says each fact once, counts only work under way or sure to start, and takes its words from a template

- `said_once`: a repair, a fix-up or a rebuild that a stage's phrase names as running is named nowhere else on the line. A repair the
  phrase names as queued, or one no phrase names, keeps its place among the builders.
- `one_stage_at_a_time`: a hand-in that waits is counted for one stage alone: promotion while only `staging` holds it, validation once
  `develop` does. `make lane` splits its waiting count the same way.
- `at_work_over_allowed`: the line opens with the builders at work over the number the system allows, as in `6 / 6 builders`. That number
  is the setting `builders` (`MEASURED_MAX_BUILDERS`). A held tree with no live builder in it is not counted.
- `outside_count_apart`: builders that number does not bound stand apart from the counted ones: the light builders, whose trees
  compile nothing, as `doc`, and lane repairs, fix-ups and correctness-tier repairs as one sum,
  `6 + 2doc + 1fix / 6 builders`.
- `queued_leaves_out_held`: `queued` counts the run list's open tasks that a builder will get as trees free. A chain behind a queued task
  counts whole. A task that is held, or waits on one that is held or off the list, is left out. While `make designate` stands it counts that work
  alone, by the same rule, and says `21 designated queued`, 0 too. With neither, it counts the tasks the ranking would hand out now.
- `words_in_template`: every word, its order and its conditions stand in `.settings/status-line.jinja`, and the code fills named
  fields with plain values. A template that does not read gives way to the last one that did, and the line says so.
- `since_first_entry`: `since` is the earliest entry of any change still in the stage. A snapshot or batch cut again does not reset it; a
  change's own ejection drops that change's entry.
- `stuck_means_idle`: promotion reads `stuck` only once the search for the red's change is over with nothing taken out, and no check of the
  promotion runner's is running. Until then it reads `finding bad commit`.
- `empty_while_scheduled`: the held trees with no builder in them are named only while the scheduler runs (`run-dispatch` at `runner`).
- `busy_day_said`: once the coordinating session's turns today pass 300 (GUESS), the template has their number and three largest causes to
  print. It prints none of them now, at the GM's word (2026-12-25).
  The watchdog counts them from the session's transcript each minute. `make session-turns` prints each day's turns by cause, with the
  tokens read, and the words and lines written to the GM in turns they did not start; and those of these turns that ended with nothing to
  tell, by what woke them, those by a lone mark apart; and how many of them showed the GM a text (with the texts held back on a day when some
  were, 2026-12-25 to 28), and the session's verdicts on the wakes of hooks. The ended
  day's figure is given to the session with the GM's next prompt.

Nothing is refused, so there is no escape. When the line is redrawn, and when a held tree reads as empty, is `STATUS_SEGMENT_KEPT`.
