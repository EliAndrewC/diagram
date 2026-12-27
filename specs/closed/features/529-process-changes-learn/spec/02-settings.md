# 529 - A setting's value: each setting we tune has its own sheet

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. It holds story 5 whole.

The GM's words here are "the third words", "the settings words", "the split words" and "the trial words", all of `../request.md`.

## Why

A new value for a setting is no process change, and yet "It's very important to know what we're measuring, and it's something that we've made
mistakes about in the past. And so that needs a process, but it needs a different process" (the third words). Today a set asks for a reason
and nothing else, and nothing looks at what it did. The number of compiler places was set eight times between 8:13 and 10:49 AM ET on
2026-12-24, and none of the reasons names the tasks landed (observed 2026-12-25, method: the commits of `docs/settings/switches.json`).

One list for every setting would not do: "we want our own set of metrics right down to the questions of like, 'Hey, what tools do you run to
get the particular numbers on the things that you're checking?'", which is "something that a generalized checklist can't tell you" (the
settings words). So a general list is "a fallback and kind of a hole in our measurements".

Most settings are not tuned. Of the 48 in `docs/settings/knobs.json`, 6 changed value since 2026-12-01, 58 times in all: `builders` 39,
`compiler-places` 12, `builders-light` 3, `session-restart` 2, and `validation` and `check-tier-checks` once each. The first value of 14 was
written down in the same weeks, which is not counted (observed 2026-12-25, method: each commit of `docs/settings/switches.json` on `staging`,
and of `dev/switches.json` before it moved, compared with its parent).

## User Story 5 - A setting is moved by its own figures (Priority: P1)

**Independent Test**: set the compiler places once. The figures of before are kept with nobody typing a command, the look comes by itself, and
the setting's sheet then says what this trial showed.

**Acceptance Scenarios**:

1. **Given** a setting with its own sheet, **When** its value is set, **Then** the sheet's commands are run by the tool, their figures are
   kept with the change, and the set waits for none of it.
2. **Given** the sheet's span has passed, **When** the look is taken, **Then** the same commands give the figures of after, and the sheet says
   what the tasks landed an hour did, in all and for each kind of task.
3. **Given** waits that rose or a kill by the memory guard, while the figures the set is judged by (FR-022) did not get worse, **When** the
   look is read, **Then** it does not send the value back; it names what to mend.
4. **Given** a setting moved again within the span of its own trial, **When** it is set, **Then** it is set, and that trial is recorded as not
   judged, since the value it tried is gone.
5. **Given** a setting with no sheet of its own, **When** its value is set, **Then** the general sheet serves and the answer says that the
   setting has none.
6. **Given** a setting that in practice is never moved, **When** the settings are listed, **Then** a line says so, and nothing more is asked.
7. **Given** more documentation places, a total that rose and compiled tasks that fell by more than the sheet's line, **When** the look is
   read, **Then** it says that compiled work was squeezed, and does not call it a gain.
8. **Given** the same figures and a set that put documentation first, **When** the look is read, **Then** the value stands as long as the
   total is fine, and the split is still reported.
9. **Given** a trial running on one setting, **When** another setting is set, **Then** it is set at once, and whoever sets it is shown the
   trial and answers whether the change spoils it or is not enough to matter, with the reason.
10. **Given** a change answered as not enough to matter, **When** the trial's look is read, **Then** the trial is judged, and the look names
   the change and the reason beside its figures.
11. **Given** a change nobody answered for, **When** the look is read, **Then** the answer the trial's own sheet gives has stood, and the look
   says that nobody gave one.

## Requirements

- **FR-019**: Setting a value owes none of the block, no task and no review. It is one command with a reason, as now
  (`SETTING_CHANGED_WITHOUT_TASK`). Adding a setting, or changing what one does, is a process change.
- **FR-020**: Every setting is gone through once and placed: its own sheet, the general sheet, or never moved in practice, with a line saying
  why. That is the 48 in `knobs.json`, the switches that `switches.json` holds beside them, and the two other settings records
  `MISSING_SETTINGS_RECORD_SAID` names: `step-back.json` and `builder-policy.txt`. The GM's example of the last kind is the branch the tools
  are built from. A new setting is placed as it is added.
- **FR-021**: A setting's own sheet holds: the figures the setting is judged by (FR-022); the figures that explain them; the exact command for
  each; the span a trial needs before it can be judged; how large a difference counts as one, for each figure; the other settings that do
  affect a trial of it, from what the past trials showed, each with the reason; and what the past trials found, each with its date, its values
  and its figures or that none were taken.
- **FR-022**: Tasks landed an hour is "probably the most important metric", but "it's not enough to look at tasks per hour" (the split words).
  It is read split by kind of task: compiled, documentation, research. Beside it stands the time a compiled task takes, from when it is taken
  to its hand-in.
  - A total that rises or holds while the compiled tasks fall, or take longer, by a significant amount is a squeeze and not a gain, and is
    said as such. What is significant is a line on the sheet, above the ordinary scatter from hour to hour, which is measured first (a GUESS,
    a knob).
  - The squeeze may be wanted. Whoever sets a value says which kinds are put first for now, or none, and the look judges by that. With
    documentation or research first, the value stands "as long as our overall throughput is fine". With compiled work first, the compiled
    tasks and their time judge, whatever the total did. With none, the total judges and a squeeze is told. The split is reported every time.
  - What else the GM names explains it and says what to mend: waits on the disk, memory, the processor, the time builders wait for a compiler,
    how long tasks and promotions take. No wait and no kill sends a value back alone. `MEASURED_MAX_BUILDERS.count_recorded`, which judges by
    the total alone, is reworded to agree.
  - A sheet whose setting does not bear on tasks landed names another figure to be judged by, and why.
- **FR-023**: A tool runs the sheet's commands, over the span before when the value is set and over the span after at the look, and keeps both
  with the change; nobody types them again. The look comes due by itself. It adds to the sheet's past trials what this one showed: higher,
  lower, no difference that counts, or a squeeze. With each trial it keeps which kinds were put first and what else was set, and the look says
  which changes fell inside its span. Where a figure the set is judged by got worse by a difference that counts (fewer tasks landed, or, where
  compiled work is first, compiled tasks taking longer), or a squeeze shows that nobody asked for, the session is told once; the tool sets no
  value itself. A set is never refused or held for a trial under way.
  - Another setting's change does not end a trial by itself: "sometimes two settings will not affect each other enough to invalidate the
    measurements" (the trial words). Whoever sets a value is shown the trials then running and answers of each, as part of the sheet's
    questions, what this change does to it. Either it is not enough to matter, with the reason, and the trial goes on with the change noted
    beside it; or it spoils the trial, which is then not judged.
  - The starting answer is the running trial's own sheet: a setting it names as affecting it spoils the trial, and any other does not. Where
    nobody answers, that stands, and the look says so. An answer can be given until the look.
  - A setting set again within the span of its own trial ends that trial, not judged: the value it tried is gone.
- **FR-024**: The general sheet is the fallback, for a setting with none of its own. It asks for the figures of FR-022, what else changed in
  the same hours, what the last moves of the setting showed and when to look. A set through it says that the setting has no sheet, and one
  moved a second time through it owes a sheet: a task is filed for it (a GUESS, a knob).
- **FR-025**: The first four sheets are those of `builders`, `compiler-places`, `builders-light` and `research-trees`, each from its past
  trials: the reasons in its commits, `docs/process/audits/build-slot/`, `docs/process/audits/builder-count-auto.md`, and RN-241, RN-252,
  RN-254 and RN-255. The GM takes memory to be "kind of the limiting factor" for the documentation places. The last time they were lowered, on
  2026-12-25, the reason given was the processor. Which it is, is established by measurement, and the sheet says so. The sheets of
  `builders-light` and `research-trees` name what they take from compiled work, in processor and in memory.

## Choices

The answer to his "what do you think about that?" is ours, and so is this design; the simpler route was taken in each.

- **A sheet for each tuned setting, all of them judged by the tasks landed an hour, split by kind.** The split and its kinds are his. The time
  a compiled task takes, from its take to its hand-in, and what a value is judged by for each kind put first are how we carry it out. His list
  of what to look at is kept, as what explains.
- **A set is never refused.** Limits are to be raised quickly and lowered at once where they hurt (RN-254), so the price of moving two at once
  is a question about the trial under way, not a wait.
- **A set that names no kind is taken as putting none first**, and its answer says so, since a set is not to wait on a question.
- **Where nobody answers for a running trial, its sheet's own answer stands** (FR-023). The set has gone through by then, so there is nothing
  to hold; and a look that says nobody answered shows whether the question is being passed over.
- **A setting set again during its own trial ends it.** He spoke of a setting changed while another one is tested; this case is ours.
- **The tool sets no value.** It measures and says what the figures show, and the session or the GM sets.
