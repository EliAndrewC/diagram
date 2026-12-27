# Feature 531: the scheduler works only what the GM designates, and what comes of it

**Created**: 2026-12-27

**Status**: Draft

**Affects**: tooling

**Approved**: the GM, 2026-12-27, "So yes, please build that and only that."

**Input**: `request.md`, "2026-12-27, about 9:25 AM Eastern: the question" and "2026-12-27, about 9:35 AM Eastern: the GM's answer",
which approves Q7 as put in the section between them; "2026-12-27, about 9:45 AM Eastern: showstoppers and what the goal needs", which
adds to it

## Why

When usage is limited the GM wants "to designate a set of tasks/features to do, along with whatever fixes and followup tasks get
automatically filed", without "putting everything ELSE on hold", and expects "this to come up a lot" (2026-12-27).

## Scope

In: Q7 as he approved it, "designate tasks or whole features, and the scheduler works only those, plus what they wait on and the repairs
and follow-ups they lead to [...] until your usage resets or you say stop", and the status line showing it; and what
he added about 9:45 AM, "any new critical showstopper bugs or anything else you later realize is necessary to reach this goal".

Out:

- the work he names to follow the build (S2117, 503, 529, 530, the needless rebuilds): the mode's first use, done by the session;
- a priority threshold, his other idea, which the answer he approved replaced: "Priorities still set the order within the set";
- an end at a time of one's choosing: he agreed two ends, the reset and his word.

## The mode

Today's nearest thing is the run list (`make pool-run`, `rust/guard/shared/lane/src/pool_hold/run.rs`): it takes single tasks in a given
order and holds what is filed meanwhile. The rules this changes: `POOL_TREES_KEPT_BUSY.run_list` and `BUILDER_SCHEDULING_POLICY`.

- **FR-001**: One command, `make designate WORK="530 503 S2117"`, sets the designated work, tasks and whole features together; `ADD=` and
  `DROP=` change it, `LAST=` adds work at its end (FR-016), `CLEAR=1` ends it. While it stands the scheduler hands out members of the set and nothing else. A
  builder already at work outside the set finishes. If it stops short, its task is not started again while the mode stands, unlike under the
  soft cap's pause, because the scheduler "works only those".
- **FR-002**: A designated feature brings in each of its open tasks, one filed later too.
- **FR-003**: The set is transitive ("it could be transitive"), with no limit of depth or count: whatever a member waits on is a member, in
  its own feature or another, and so is every follow-up filed from a member's work, whoever files it: a filing from
  its builder's tree is known by the tree, and one from elsewhere names on `make task-add` the member it comes of. A
  follow-up stays in once the task it came of is done.
- **FR-004**: "any promotion repair or validation fix-up is automatically 'designated'", whatever work it repairs, and so are its
  follow-ups.
- **FR-014**: "any new critical showstopper bugs" are "automatically designated": a task tagged `[blocking]` while the mode stands, whoever
  files or tags it, is a member with nothing more to type. So is a `[bugfix]` filed then that names a stopped lane, runner or landing,
  which ranks as `[blocking]` today (`BUILDER_SCHEDULING_POLICY.stopped_bugfix_blocking`).
- **FR-015**: "anything else you later realize is necessary to reach this goal" is a member too: a filing by naming on `make task-add` the
  member it is needed for, as a follow-up names the one it comes of, and a task that stands already by `ADD=`.
- **FR-005**: Nothing else enters: nothing that is not designated, a wait, a follow-up, a repair, a new showstopper or needed by a member.
  Any other filing is filed as ever and passed over, whatever its kind, class or place in `make prioritize`'s list, and no hold is written
  on it, so that ending the mode leaves nothing to clear.
- **FR-006**: The ranking that stands without the mode orders the members; the order they are named in does not.
- **FR-016**: Work designated by `LAST="525"` goes at the end, "only if we end up with the usage" (about 10:10 AM): what is a member on its
  account alone is handed out only once no other member is open, apart from those that are held and those that wait, directly or through
  others, on a held one. A task that is a member on another account too, a repair
  and a new showstopper are not last. Among the others `make prioritize` puts a task first, as FR-006 has it.
- **FR-007**: The mode ends by itself when the account's weekly usage resets, the first reset after it was set, or at `CLEAR=1`. The
  ordinary ranking then stands again. Where no usage reading is at hand as it is set, the first one that comes gives the reset.
- **FR-008**: When every member is done, nothing else is handed out while the mode stands, and the session is told so once.
- **FR-009**: A pause, the soft cap's included, works as today, and designating lifts none: he will "designate a bunch of tasks
  and then have you turn the scheduler back on".
- **FR-010**: A task the GM names by itself has its own hold (`make pool-hold`) lifted as it is designated, and the command says so, as
  `make pool-run` does today: he designates tasks "to do". The hold stays on a member brought in any other way, and on
  one the session adds without his word. Research while its switch is off, and a category on hold, stay held in every case.
- **FR-011**: `make designate` alone lists what was designated, every open member with why it is in, and every held member with its hold's
  reason. It also lists the open `[blocking]` tasks outside the set, those that stood before it, so that one can be added.
- **FR-012**: While the mode stands the status line's count of queued tasks counts members alone and says so, "e.g. `21 designated queued`",
  through a field of `docs/settings/status-line.jinja`; "don't list them individually" (about 10:05 AM). With no designation the line is as
  today.
- **FR-013**: The watchdog "will just work as intended when running in this mode": it does not wake the session over trees left empty
  because no member can start, nor over work outside the set, beyond FR-008's one message. Its other findings stand.

## Success Criteria

- **SC-001** (FR-001 to FR-006, FR-014, FR-015): A test designates one feature and one task over a queue that also holds unrelated tasks
  ranked higher. The picks are, in the ranking's order, only the members: the feature's tasks, one filed after, a task of another feature
  that a member waits on, a follow-up of a follow-up, a repair with its follow-up, a new `[blocking]` filing that names no member, a
  standing task tagged `[blocking]` meanwhile, and a filing named as needed by a member. A `[blocking]` task that stood before is listed and
  not picked. An unrelated filing is not picked and carries no hold.
- **SC-002** (FR-007, FR-009): A test passes the reset, and another gives `CLEAR=1`: the next pick is the ordinary ranking's, with no hold
  left behind. A third designates work under a pause: the pause still stands, and its end leaves the designation standing.
- **SC-003** (FR-008, FR-010, FR-011, FR-013): Tests show a held task named by itself with its hold lifted, that said, and the task picked;
  a held task brought in by its feature listed with its reason and not picked; a set worked out said once with nothing else picked; and the
  watchdog silent over the empty trees.
- **SC-005** (FR-016): A test designates one feature, and another by `LAST=`: the second's tasks, ranked higher, are not picked while a
  member of the first is open, apart from a held one and another that waits on it, and are picked after; a task both need is picked with the first.
- **SC-004** (FR-012): `make status-line` prints `<n> designated queued`, n the members waiting, and names none of them.

## Choices

The session's, not the GM's words:

- The command's name and arguments, and FR-011's listing.
- FR-014: "critical showstopper" is read as the `[blocking]` tag. "New" is his word, so one that was `[blocking]` before the mode was set is
  not in by itself; one found to be blocking while it stands is.
- "Usage resets" is read as the weekly reset, the one his soft cap is counted by.
- FR-010: a hold stays on a member he did not name himself, since naming a feature says nothing of a hold on one of its tasks. The listing
  makes it seen.
- A follow-up filed before its parent was designated is not looked for, since a filing's parent is not written on the task
  today (`rust/gate/crates/task_add/src/task_add/parents.rs` hands it to the run list and the priority); `ADD=` takes it.
- `DROP=` takes back what was designated, and with it whatever was in only on its account. One task is kept out by holding it.
- The mode extends the run list if it can, rather than standing beside it; whether `make pool-run` stays as it is, the plan decides.

## Review history

- 2026-12-27, round 1: CHANGES REQUIRED, 2 items (hold lifted when GM names; stopped builder outside not restarted), applied.
- 2026-12-27, round 2: FAITHFUL.
- 2026-12-27, round 3: FAITHFUL.
- 2026-12-27, the words of 10:05 and 10:10 AM: CHANGES REQUIRED, 1 item (a member that waits on a held one holds back no last work),
  applied as worded.
