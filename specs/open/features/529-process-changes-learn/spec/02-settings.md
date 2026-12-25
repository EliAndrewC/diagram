# 529 - A setting's value: each setting we tune has its own sheet

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar. It holds story 5 whole.

The GM's words here are "the third words" and "the settings words" of `../request.md`.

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
   what the one that decides did.
3. **Given** waits that rose or a kill by the memory guard, while the tasks landed an hour did not fall, **When** the look is read, **Then**
   it does not send the value back; it names what to mend.
4. **Given** a setting moved again within the span, or another its sheet says must stand still, **When** that is set, **Then** it is set, and
   the trial cut short is recorded as not judged.
5. **Given** a setting with no sheet of its own, **When** its value is set, **Then** the general sheet serves and the answer says that the
   setting has none.
6. **Given** a setting that in practice is never moved, **When** the settings are listed, **Then** a line says so, and nothing more is asked.

## Requirements

- **FR-019**: Setting a value owes none of the block, no task and no review. It is one command with a reason, as now
  (`SETTING_CHANGED_WITHOUT_TASK`). Adding a setting, or changing what one does, is a process change.
- **FR-020**: Every setting is gone through once and placed: its own sheet, the general sheet, or never moved in practice, with a line saying
  why. That is the 48 in `knobs.json`, the switches that `switches.json` holds beside them, and the two other settings records
  `MISSING_SETTINGS_RECORD_SAID` names: `step-back.json` and `builder-policy.txt`. The GM's example of the last kind is the branch the tools
  are built from. A new setting is placed as it is added.
- **FR-021**: A setting's own sheet holds: the figure that decides; the figures that explain it; the exact command for each; the span a trial
  needs before it can be judged; how large a difference counts as one; the settings that must not move in the same span; and what the past
  trials found, each with its date, its values and its figures or that none were taken.
- **FR-022**: One figure decides: the tasks landed an hour (`MEASURED_MAX_BUILDERS.count_recorded`, RN-241), at like kinds of work. What the
  GM names - waits on the disk, memory, the processor, the time builders wait for a compiler, how long tasks and promotions take - explains it
  and says what to mend. No wait and no kill sends a value back alone. A sheet whose setting does not bear on tasks landed names another
  figure that decides, and why.
- **FR-023**: A tool runs the sheet's commands, over the span before when the value is set and over the span after at the look, and keeps both
  with the change; nobody types them again. The look comes due by itself. It adds to the sheet's past trials what this one showed: higher,
  lower, or no difference that counts. Where the deciding figure fell by one that counts, the session is told once; the tool sets no value
  itself. A set is never refused or held for a trial under way: that trial is recorded as cut short, not judged.
- **FR-024**: The general sheet is the fallback, for a setting with none of its own. It asks for the deciding figure, what else changed in the
  same hours, what the last moves of the setting showed and when to look. A set through it says that the setting has no sheet, and one moved a
  second time through it owes a sheet: a task is filed for it (a GUESS, a knob).
- **FR-025**: The first three sheets are those of `builders`, `compiler-places` and `builders-light`, each from its past trials: the reasons
  in its commits, `docs/process/audits/build-slot/`, `docs/process/audits/builder-count-auto.md`, and RN-241, RN-252, RN-254 and RN-255. The
  GM takes memory to be "kind of the limiting factor" for the documentation places. The last time they were lowered, on 2026-12-25, the reason
  given was the processor. Which it is, is established by measurement, and the sheet says so.

## Choices

The answer to his "what do you think about that?" is ours, and so is this design; the simpler route was taken in each.

- **A sheet for each tuned setting, and one figure that decides on all of them.** His list of what to look at is kept, as what explains.
- **A set is never refused.** Limits are to be raised quickly and lowered at once where they hurt (RN-254), so the price of moving two at once
  is a trial that is not judged, not a wait.
- **The tool judges no value.** It measures, and the session or the GM sets.
