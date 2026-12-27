## 2026-09-19: the caller is asked, nothing is filled in (252)

- **Weighed**: what a dispatch with no model meets: a hook that fills in `opus`; the same, with `sonnet` for the read-only built-in types;
  a written rule alone; or a refusal that prints the rule for choosing. The GM's choice (252, `request.md`).
- **Taken**: the refusal (`undecided_refused`), with `sonnet` for reading, and `haiku` for a plain page description alone, as 251's
  research R7 measured the same day (`reading_names_sonnet`) and, until 451 T216, `opus` named for judging; any named model passed. A fork
  passes (`fork_passes`). No escape: the compliant dispatch is one field away.
- **Rejected**: the two defaults, which decide without knowing whether the agent will read or judge; the written rule alone, under which the
  62 runs on Fable had happened; a refused fork, since the harness discards a model on one.
- **Reopens**: the harness lets a dispatch say in a field of its own that the session's model is meant.

## 2026-11-24: judging and building follow the session's model (451 T216)

- **Weighed**: every builder had been sent as `opus` under a Fable session, 415 of the 432 dispatches that named a model from 2026-11-20.
  The GM asked that judging work inherit the session's model and that `sonnet` stay enforced for reading (451, `request.md`, 2026-11-24).
  Open was how a caller says so. The task line would have refused only a named `opus` or `fable` that is not the session's.
- **Taken**: no `model` and a marked line (`judging_inherits_session`); every name but `sonnet` and `haiku` refused, the session's own
  included (`other_names_refused`), stricter than the task line (451 T216's plan section, Decision (b)); a script's calls the same
  (`scripts_held_alike`), which until then had only to name some model. The line's reason must meet the floor of every guard's escape, two
  words and eight characters (`GUARD_ESCAPE_STATES_REASON`, the GM, 2026-08-30) and the refusal's own placeholder pasted back is refused
  (`judging_inherits_session`); a script's model is read from the call's options only (`scripts_held_alike`).
  Answers RN-141 with `judging_inherits_session`.
- **Rejected**: the marker in the description's head or the prompt's first line, both read for the task a dispatch serves; an unmarked
  dispatch let through, which puts reading work back on the session's model; a list of refused names in place of allowed ones, which
  passes the next alias unread.
- **Reopens**: work that needs a judging model other than the session's and cannot have an agent file.

## 2026-11-24: the line passes only where it is true (451 T217)

- **Weighed**: a marked `Explore` was logged as on the session's model while it ran Opus, its own definition's. The guard could list the
  types found to set their own model, or the types measured to inherit.
- **Taken**: the measured list (`line_on_measured_types`), read by both guards; a script's untyped call counts as unmeasured
  (`scripts_held_alike`).
- **Rejected**: a list of the types found pinned, which passes one nobody has probed; the untyped call passed on the word of the harness's
  reference, a lower standard than the listed types met.
- **Reopens**: a probe showing that a listed type no longer inherits, or that another one does.

## 2026-12-04: a defined type that pins no model (470 T111)

- **Weighed**: `builder` was made a defined type that pins no model, and the guard passed a defined type before reading `model`, so a
  `builder` sent as `opus` or `sonnet` went through. Either its file pins `model: inherit` and the check of the agent files is changed to
  accept that, or the guard tells a file that pins a model from one that does not. The guard could tell them apart by the file itself or by
  that check's own list of such types (`SESSION_TIER`), and could refuse every named model or let a reading tier through.
- **Taken**: the guard reads the file (`file_decides_defined_type`). A `builder` with no model was probed on an Opus session, which was
  also the default and so showed no switch, then on a Sonnet session with the default still Opus: it ran Sonnet.
- **Rejected**: a reading tier let through on `builder`, which does no reading-only work; the check of the agent files' own list of such
  types, which the guard's crate does not build on (both in commit `f9bcca78be`'s Decisions); `model: inherit` pinned in the builder's file,
  which the task line offered: why it was not chosen is unexplained, no source recording a reason.
- **Reopens**: a harness that stops running such a file on the session's model.

## 2026-12-04: a script sends a builder as a builder (470 T116)

- **Weighed**: a script could send a `builder` only as `general-purpose`, as `claude` or with no type, each of which loads the root
  `CLAUDE.md`, since every defined type was refused in a script of its own. The guard could leave a script's builder on those types, admit
  `builder` alone, or admit other defined types too.
- **Taken**: `builder` passes in a script with no model and is refused with one, as an Agent dispatch of it is (`scripts_held_alike`,
  `file_decides_defined_type`), and only while its file pins no model; a builder file that pins one is refused as any other defined type is.
- **Rejected**: a script's builder left on an ad-hoc type, which left a marked builder no correct way to be sent; any other defined type
  admitted, since `builder` is the one defined type with no check guards (bundle, owed, round caps) that a script would skip
  (commit `4ef30d6c92`'s Decisions).
- **Reopens**: another defined type that pins no model and is to be sent from a script.

## 2026-12-16: the line read behind an escaped line break (485 T145)

- **Weighed**: the saved close-out workflow stands `general-purpose` in for an agent type the session lacks, its judgments marked for the
  session's model. The guard did not see a marker written after an escaped line break (`\nSESSION_MODEL:`), no word boundary standing
  between the `n` and the `S`, and so refused a correct call as naming no model (485 T145's plan section and its commit, `2a3aef275d`; the
  task line does not record it). No other option is recorded as weighed.
- **Taken**: the marker is read there too, its reason ending at the next escape (`scripts_held_alike`).
- **Reopens**: a script's call refused though it carries the line.

## 2026-12-22: the rule is watched by the marked dispatches that read (502 T57)

- **Weighed**: with no escape to count, what shows the rule failing: its refusals, or reading work sent under the line. A refusal is the rule
  at work; the line on reading work is the drift it was made against, and the log keeps each reason.
- **Taken**: the marked dispatches whose reason opens on a reading verb, over the last 200 landed tasks (`judging_inherits_session`).
- **Rejected**: the count of refusals, 14 in the month measured, none of which shows a wrong model used.
- **Reopens**: more than 20 of them in the span of the last 200 landed tasks (10%, a GUESS; a bound from above, each dispatch counted as a
  task of its own, since the log names no task).
- **Measurements**: the guard log from 2026-11-22 to 2026-12-22.
  - `measurements/results/2026-12-22T21-59-31Z/`: 1,580 marked dispatches, 3 of them opening on a reading verb and none in the last 200 landed
    tasks; 360 named a model, 14 were refused.
