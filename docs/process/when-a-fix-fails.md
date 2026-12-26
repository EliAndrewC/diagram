# When a fix fails

Load this file when: a fix did not work and you are about to try another, a measurement surprises you, or part B of
`docs/process/approach-checklist.md` has sent you to step back. The next step is a measurement, not another guess. Find the shape you
are in; each has cost this project days.

## Did the change run at all?

- **The same numbers from different code say the change did not run.** Three fixes gave the same failing distances to the foot, and that
  was written up as a finding about the maps. None of the three had been written to disk: each patch script printed its success line and
  changed nothing. Applied by `Edit`, the same three put every seed right. So a run that repeats an earlier one to the digit, after a
  change that should have moved it, speaks of the tooling first.
- **After an edit, see three things**: the new text in the file, the commit, and the file in the commit's list. A script's success
  message or a clean `git commit` alone shows nothing.
- **Commit, then measure, and name the commit.** A measurement of an uncommitted edit, or against a tip nobody wrote down, cannot be
  used: another session's work may have come in between.
- **An empty record after a run means the run never finished**, not that it passed.

## Is the finding true?

A wrong finding has one of two shapes, and the remedy for one does nothing for the other.

- **The instrument cannot tell.** What it was fed could not hold the fault it names: a pass that never ran, a square measured where the
  rule measures a turned box, zero pairs compared. Remedy: a second measurement that has to disagree - the unchanged tree beside yours, a
  control that shows the setup makes the thing being tested, a reviewer looking at the drawing.
- **The number is right and its cause is misnamed.** A true ripple was charged to the wrong change, because the baseline was an older
  commit and a third change lay between. Remedy: name the commit.

**A true, narrow fact is raised to a broad claim** more often than anything is measured wrongly:

| what was true | what was claimed | what was missed |
|---|---|---|
| a predicate has 7 call sites | "1,329 candidates" | the real figure was 2 of 706 |
| a cohort passed 41 of 48 | "the new search does not help" | the code was not in the tree |
| 3 of 48 seeds share a shape and fail | "the shape is the defect" | how often such seeds pass was not asked |
| there is clear ground beside each stranded house | "the ground is open" | it was flooded paddy, which was not counted |
| "it is not in my tree" | "nobody has taken it" | only whoever gave the work out knows |

- Ask what share of ALL the cases looks like the signal before calling it one.
- **Build the smaller set out of the larger; do not assert that it is one.** Eight seats near a board were taken to be among the 48 the
  search tries. They were not, and seats were ranked that the search never offers.

## Look at the thing itself

- **Log the real list of candidates before pulling another lever.** One run showed the good seat being found and then thrown away, after
  seven tries at making the search better.
- **When a placer or a router refuses, measure the ground it was given.** A search over the map's own record at the clearance really asked
  says in one turn whether there is a way through, and how wide.
- **Clearance does not rise steadily as you move away.** A seat ladder that stops at the first dip misses the pocket past it: list every
  candidate.
- **The number that is wrong is rarely the one that fails.** A band made too narrow for its houses failed as "no room for a well". When a
  check fails for a reason that makes no sense, suspect a size set earlier.
- **A run that hangs is probably slow.** Profile it before you bisect.
- **Read the source's sentence again, whole, when a form taken from it misbehaves.** The clause that explained two lanes that never met
  stood in the very sentence the form was taken from, and had been skimmed as scene-setting.
- **List what binds a thing before you move it.** One reservoir was moved five times, because its three constraints, outside the frame,
  uphill, and on the main channel's last point, were met one failure at a time.

## Is the fix's measure honest?

- **A green gate is not a good map.** A connector drawn anew once deleted a well and a farmhouse, and the gate passed it: compare the
  counts of what is drawn with the run before.
- **A difference from a baseline cannot see a rule the baseline already breaks.** Ask first what the baseline fails.
- **A density over an extent that shrinks with the fault hides the fault.** Compare what is drawn with what was rolled. After keeping
  things off some ground, measure what is left of them, not only the gap.
- **Judge one lever at a time**, with nothing else changed since. A check that reads "whatever is left" passes when the thing it should
  judge was deleted.
- **Compare two records key by key, never as text**: a map's record is one long line. A caption's width moving by a hair on every map is
  the machine's fonts or libraries; a house, a ditch or a count moving is real. Where a value rests on something git does not carry, pin
  that thing; recording the new value only waits for the next change.
- **A correction that never settles is measuring wrongly.** One placer took items off its list as it seated them and another only walked
  its list, so the second reported its whole list as "did not fit", and each correction halved the request. When you add bookkeeping to a
  loop, look whether it consumes its list.

## Is it broken, or only slow?

- **A map drawing that seems to hang is probably slow**, by the shape in `docs/process/OVERLAP_SCAN_INDEXED_ONCE/`. Profile it before you search
  the commits for the one that broke it: a search by timeout cannot tell broken from slow, and one spent an hour blaming a commit that
  had done nothing.
