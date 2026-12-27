# 529 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar.

### User Story 1 - A process change names its rule and learns from what was tried before (Priority: P1)

**Independent Test**: replay a past repeat from the tree as it stood before it; the answers name the rule, find the earlier attempts and say
why they were not enough.

**Acceptance Scenarios**:

1. **Given** a process change being filed, **When** no rule is named, **Then** the filing is refused and says the three ways to name one.
2. **Given** a task whose rule was changed after its filing, **When** the task is started, **Then** the brief says so, and its rule is
   confirmed or named again before anything is built.
3. **Given** an earlier attempt that a decision beside the named one holds, **When** the history is read, **Then** that attempt is found.
4. **Given** a repeat whose earlier attempt failed because nothing enforced the rule, **When** the task is handed in, **Then** the same work
   gives the rule something that enforces it.
5. **Given** a repeat whose earlier attempt had a plain bug, **When** the task is handed in, **Then** it brings the test that would have
   caught the bug, and owes no change of rule, checklist or reviewer.
6. **Given** a figure that could look good while what was complained of goes on, **When** the block is answered, **Then** another figure is
   taken, or what it cannot see is counted besides.

### User Story 2 - The reviewer finds out for itself (Priority: P1)

**Independent Test**: give the reviewer a plan that calls a known repeat a first attempt; the verdict names the attempts it left out.

**Acceptance Scenarios**:

1. **Given** a plan section that names the wrong rule, **When** it is reviewed, **Then** the reviewer blocks it, naming the rule that fits.
2. **Given** a plan section that says "never tried before", **When** it is reviewed, **Then** the reviewer has run the search itself before
   it accepts that.
3. **Given** the first twenty process changes, **When** the reviewer's record is read, **Then** the GM has what its blocks caught, what they
   got wrong, what it let through and what it cost, with a recommendation to loosen or tighten it.

### User Story 3 - What we expected is looked at afterwards, cheaply (Priority: P2)

**Independent Test**: land a process change with its three figures; the looks come due with nobody remembering them, and each leaves a line.

**Acceptance Scenarios**:

1. **Given** a landed process change, **When** a look comes due and every figure is within its line, **Then** a line is recorded and
   no session is woken; no agent runs but the day's one (FR-014) and the first-look run for hand fixes (FR-010).
2. **Given** a look at which a figure is past its line, **When** it is read, **Then** a task is filed naming the rule, the look and the
   figures, and the change stands. Ongoing damage puts it at the front of the queue and wakes the session; a minor miss does neither.
3. **Given** a change that nothing has used by its last look, **When** that look is taken, **Then** it is not said to work.
4. **Given** a fix made by hand, **When** it has landed, **Then** it has the same three looks at the same times as any other change, and its
   block is judged at the first.

### User Story 4 - No checklist is assumed (Priority: P1)

**Independent Test**: file one task for the map and one for the tooling, and try one that says neither.

**Acceptance Scenarios**:

1. **Given** a tooling task, **When** its plan section is written, **Then** no question about the reader of a map is in it.
2. **Given** a task that says neither, **When** it is filed, **Then** it is refused and both checklists are named.

### Edge Cases

- A change serving several rules names each; the first is the one its figures judge.
- The rule was retired, or another was written that fits better, while the task waited: the check at the start names it.
- The earlier attempt is still under way, or landed less than a look ago: the task says so, and why it does not wait.
- The history does not say why the earlier attempt fell short: the answer says "not recorded" and what the code or the logs show.
- A figure's command prints no number: the look lists it as owed, to be read by hand, as `DECISION_REMEASURED_AT_TRIGGER` has it.
- A change is taken out again: its looks end with it.
- Only a setting's value changed: none of this is owed; [`02-settings.md`](02-settings.md) says what is.
