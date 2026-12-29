## Said, not read as unset (2026-12-08, 477 T174)

- **Weighed**: 484 T13 had moved the settings, and two tools took the files for unset. The hourly step-back, suspended since 2026-10-21,
  refused every builder's dispatch; the lane's runner batched staged hand-ins as ones from `origin` (477 T176). Neither said that a file was
  missing. The remedies: read the switch at both paths during a move; run the build of the tree being judged; or have the reader say that
  the record is missing. The reasons below are those of the hand-in, commit `7c5f15512f`.
- **Rejected**: both paths: a build cannot know a path chosen after it was made, so that mends only the direction that did not fail.
- **Rejected**: the judged tree's own build as the whole answer: it would build the coordinator's gate inside a dispatch hook, and the
  runner is one process for every tree.
- **Taken**: `never_read_as_unset`, in the step-back's refusal and the knobs' reader, and `rule_kept_meanwhile` for the step-back.
- **Reopens**: a record missing from a tree of this project for a reason other than a move or a deletion.

## The other readers of the switches (2026-12-08, 477 T179)

- **Weighed**: for the research switch, `make switches` and the port switch, each found reading a missing record as unset: refuse, or
  answer with a state and say that the record is missing.
- **Rejected**: a refusal by the shared research reader itself: its callers want a state. The guard on research starts refuses instead
  (the hand-in, commit `56fc4acf65`).
- **Taken**: `rule_kept_meanwhile` for the three, `make switches` treating a missing record as it does a malformed one.
  What the claims switch's two states refuse is 445 T02's.
- **Reopens**: a reader whose kept state stops work that the missing record had allowed.

## An ident of its own (2026-12-25, 528 T89)

- **Weighed**: which decision owns the rule: `SETTING_CHANGED_WITHOUT_TASK`, `RESEARCH_WAITS_ON_SWITCH`, `SESSION_STEPS_BACK_HOURLY`, or an
  ident of its own.
- **Rejected**: `SETTING_CHANGED_WITHOUT_TASK`: it says where a setting is kept and how it is changed. What a reader concludes from an
  absent file is another choice, and either could change without the other.
- **Rejected**: `RESEARCH_WAITS_ON_SWITCH` and `SESSION_STEPS_BACK_HOURLY`: each says what its own switch does when its file is missing, and
  neither speaks for the other readers.
- **Taken**: this ident, its rules as the two tasks above decided them; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-53-19Z/` - 6 source files ask whether the record is missing; of the 9 that name one and do not ask, 3 read it; the
    records were moved once, on 2026-12-08, and never deleted.
- **Reopens**: a reader found to need a third answer to a missing record.

## The moved record's fix command is named (2026-12-25, S1565)

- **Weighed**: a message check of a refusal carrying the sentence of `never_read_as_unset`: it gave a command for a deleted record alone, and
  did not say that the build is the older side where the layout moved it.
- **Taken**: both causes with a command each; for a moved record, the refresh of develop's shared tools (`tool-source.sh wait`), since every
  hook and most calls run those.
- **Rejected**: `L7R_GATE_OWN_BUILD=1` or `L7R_GUARD_OWN_BUILD=1` as the command: no hook's call takes the tree's own build.
- **Reopens**: a reader whose program is not among develop's shared tools.

## 2026-12-27: an empty record is every default, a missing one still a fault (503 T70)

- **Weighed**: with every setting at its default the file would hold nothing: deleted then, or kept empty with its comment.
- **Taken**: kept, so that `never_read_as_unset` can tell the two apart. A tree that holds only a record's old file is read from that.
- **Rejected**: deleted: a missing file would then be a choice in one tree and a fault in another.
- **Reopens**: a record deleted as empty.

## 2026-12-28: the project's names are a record too (F532.T10)

- **Weighed**: a further attempt after 477 T174 and 477 T179, not enough because nothing enforced the rule on a new record: each had its readers named one by one, and `.settings/project/names.toml` came
  with a reader of its own that passed a missing file in silence.
- **Taken**: the one reader says a missing file with the sentence of `missing`, and a broken one with its reason, once in each process. It goes on, with the names of the checkout or its coordinator where
  they have the file, since a guard that stopped at a merge's conflict marks would stop the mending of them.
- **Taken**: `missing` stands in `l7r_project`, below the crate it was in, since this reader is below it too.
- **Rejected**: a refusal by the reader: it runs inside every guard and gate, the restoring commands among them.
- **Reopens**: a guard or a command that lost a path the file names, with nothing said.

## 2026-12-28: a program the project lists is said where it cannot be started (F532.T20)

- **Weighed**: a further attempt after F532.T10, F532.T09 and 526 T57, not enough because nothing enforced the rule beyond the one record or the one caller each mended: 526 T57 a review round's search, F532.T09 the
  checkpoint's `reviews-owed`, F532.T10 the names. F532.T21 to F532.T27 bring many programs and callers. The cause: the tools were written for one project, so each caller had its own way to ask.
- **Taken**: `program_unstarted_said`, in the one function that starts them, `l7r_os::listed::start`: a program not found, a shell's 126 and 127, the gate launcher's 75 and an end by a signal are errors, so a
  caller has no exit code to misread. Any other exit is the program's answer, which its caller reads.
- **Taken**: `never_read_as_unset` for the lists, a file a kind in `.settings/project/`: a broken one is an error, where a broken `names.toml` is passed over, since an empty list would pass all. A tree older
  than a list is asked by its checkout's or its coordinator's.
- **Taken**: `.settings/project.toml` is gone, its one line in `commands.toml`.
- **Rejected**: one file for all kinds: seven tasks would edit it at once (F532's plan, D7).
- **Rejected**: the starting in `l7r_project`: it stands below the crate that starts programs, and would hold a second copy of that code.
- **Rejected**: a time limit on each: no figure says how long a check may take, and the callers differ. A guard's call has its hook's own limit.
- **Weighed**: what a guard does where its program is not built (75), which is left for F532.T21 to settle: the GM ruled by 489 T01 that a hook skips such a tool and starts its build.
- **Reopens**: a listed program that hangs its caller, or one that exits 75, 126 or 127 as its answer.

## 2026-12-28: a listed guard that gives no answer is said, and the call goes on (F532.T21)

- **Weighed**: another trouble than F532.T20's, which left open what a guard does with the error it brought. No attempt at it before.
- **Taken**: `guard_unanswered_said`. A program not built, not startable or crashed is told once a session and logged each time, and the call goes on: the GM ruled by 489 T01 that a hook skips a tool that is not
  built, and `HOOK_AND_GUARD_BRANCH.crash_falls_back` lets a call past a crashed guard of ours where no other copy answers.
- **Taken**: a list broken in the tree at hand refuses, since one edit there turned its guards off and one edit mends it. The call that names the file passes, and `LISTED_OK` opens the rest.
- **Taken**: a list missing from a tree is said and refuses nothing: every tree older than `guards.toml` would stand still.
- **Taken**: what a program counts waits for the whole call to pass (`onPass`, a second start), as a guard built in has it (`Answer::OnPass`).
- **Taken**: `deny` and `ask` refuse, and an answer that says something the guard does not read is no answer: passed over, another project's refusal would let the call through unsaid.
- **Rejected**: a refusal for a program that crashed: one bad landing would stop every tree, and the mending of it.
- **Reopens**: a listed guard that went unasked for hours, seen in the log's `failed-open` entries of `listed-hooks`.

## The list of projects is such a record (2026-12-28, F532.T42)

- **Weighed**: a first attempt for this file, new here. F532.T10 did the same for the project's names.
- **Taken**: `never_read_as_unset`, unchanged: `.settings/project/projects.toml` missing or broken is an error, in any repository, since read as empty no place would be in a project.
- **Reopens**: a place found in no project because the list was not read.

## 2026-12-28: a listed program is that of the tree its list was read from (F532.T24)

- **Weighed**: a further attempt after F532.T20, not enough because of a plain bug: it started an older tree's own launcher with the words of a newer line, which that launcher does not know. Seen in the code, before any tree met it.
- **Taken**: `Listed::program` takes the tree of the list; `an_older_tree_is_asked_as_its_checkout_has_it` holds it.
- **Taken**: `l7r_os::listed::asked` gives a caller the launcher's "not built" (75) as an answer to hand on, byte for byte, and `start` still makes it an error.
- **Reopens**: a caller that reads 75 as a review not owed.

## 2026-12-28: the gate's `measure` starts the project's reports by the list (F532.T23)

- **Weighed**: a first use of F532.T20's list by a command with words of its own, so `l7r_os::listed::named` hands the caller's words over whole, each as it was given.
- **Taken**: a report the tools do not know is asked of `.settings/project/measures.toml`; one that gave no answer fails with its sentence, exit 1, and a name in no list gets the usage.
- **Taken**: the lines start the program by the launcher's `project <folder>` (F532.T24), which develop's refresh builds and keeps.
- **Rejected**: a launcher arm of this task's own, each tree building the program as it does the drawing engines: a landing tree compiles nothing, and its push asks `work-budget-review`.
- **Reopens**: a report refused or skipped because no kept build of its program stands.

## 2026-12-29: a listed guard is started as a hook's query, and its kept program with no launcher between (532 T62, F532.T62)

- **Weighed**: a first attempt at this trouble. F532.T21 said what is done where a guard's program is not built, but its start was no hook's query, so the launcher would have waited for the build, up to half an hour, and
  never answered "not built". A plain bug: `a_program_is_asked_as_a_hook_s_query_so_nothing_is_built_in_the_call` failed on that code. No guard was listed yet, so no call met it.
- **Taken**: `guard_unanswered_said`, unchanged. `l7r_os::listed::start_in_hook` asks as `TOOL_BUILD_SHARED_BY_CONTENT.hook_never_compiles` has it; `start` and `asked`, which commands use, still wait for a build.
- **Taken**: a program that develop's tools keep is started itself. Through the launcher `rust/maps/reviews` took 0.52 to 1.25 s, itself 0.04 to 0.06 s (5 runs each at load 42, 2026-12-28), and a guard's program is paid
  for at every tool call. This is a second way of starting one; the keeping stays the launcher's (F532.T24), and what it does not keep goes to the launcher.
- **Taken**: a suite's call (`--only`, marked by `l7r-guard.sh`) goes to the launcher as one typed, so a tree that changes a listed program has its suite judge that program and not develop's.
- **Taken**: the program is built after the guard, so for some minutes a new guard may ask the last build's. They share the hook protocol alone, and an answer not understood is said.
- **Rejected**: holding the guard back until the programs are built: a program that fails to build would hold back every guard's mending.
- **Reopens**: a hook's call that stood while a listed program was built, or a guard and its program that had to change together.

## 2026-12-29: the first listed guards' program is kept before it judges (532 T63, F532.T63)

- **Weighed**: a first attempt at moving guards out of `l7r-guard`. F532.T62's `Reopens` foresaw it: a guard and its program that have to change together.
- **Taken**: `guard_unanswered_said`, unchanged. Two landings: this one builds `rust/maps/guards` and lists it at `SubagentStart`, which none of its 12 guards judges, so
  develop's tools keep it; F532.T77 then takes the guards out of `l7r-guard` and lists it at their events.
- **Taken**: until then its modules are links to the one text of each in `rust/guard/`.
- **Rejected**: one landing: all 12 would be unasked from the guard's build to the program's. The files moved now with `l7r-guard` built on them: what tells that a
  guard is out of date looks in `rust/guard/` alone.
- **Reopens**: the program not kept an hour after its landing; or F532.T77 landed and a call of those minutes that went unjudged.

## 2026-12-29: a build that lacks a listed verb is waited past, and its usage is no refusal (532 T86, F532.T86)

- **Weighed**: a first attempt. F532.T20 left every exit but 75, 126, 127 and a signal as the program's answer; a project's program kept from before a verb answers that verb with its usage and exit 2, its refusal's
  code. Seen 2026-12-29 in b9. The cause: develop's gate and a project's list move minutes before the programs kept beside them are built.
- **Taken**: `program_unstarted_said`: `l7r_os::listed` takes `usage: <the program> ` with exit 2 as no answer. A typed call of such a verb first waits for develop's build of the program (`tools_side_verb`).
- **Rejected**: the side programs built before the gate is stamped good: every hook would wait on them.
- **Rejected**: waiting at every call of an older kept build: a call waits for no newer build than the one named as running.
- **Rejected**: the verb skipped where the build lacks it: a check not asked would pass.
- **Reopens**: a task call refused with a program's usage, or one that waits and still lacks its verb.

## 2026-12-29: the map project's 12 guards are asked in their own program alone (532 T77, F532.T77)

- **Weighed**: a further attempt after F532.T63, not enough because it stopped by plan: with no program kept, the 12 would have gone unasked. It is kept since 06:36Z that day.
- **Taken**: `guard_unanswered_said`, unchanged: it now covers the 12 at `PreToolUse` and `Stop`.
- **Taken**: `make dispatch-dropped` asks a listed command, as `switches` is asked (`program_unstarted_said`). Its verb of the gate runs under make
  alone, by a row of `via_make::OPERATIONS`; the first landing lacked the row and was taken out again (repair r765).
- **Taken**: a list of `SubagentStart` alone, F532.T63's, has its program asked at a call and a turn's end too, so a tree that has not taken
  this landing keeps its 12 guards. It goes by F532.T87, once no tree holds such a list.
- **Taken**: `l7r-guard dropped drop`, which such a tree's `make dispatch-dropped` runs, is handed on to that program: with its arm gone it
  would have exited 0 with nothing recorded, and the refusal that names it held the session. It goes by F532.T87 too.
- **Rejected**: older trees left unjudged until they take develop: a map under review could be edited there with nothing said. The new lines
  landed first beside the built-in guards: each call judged and counted twice, and a still older tree unjudged all the same.
- **Reopens**: a tree found days later with such a list; or a call that waited on the program.
