## Q1
answer: make under-load refuses the run and starts nothing, printing its usage. MAX_MINUTES=90 is past MAX_MINUTES_CAP (60). COPIES=50 BURNERS=30 is past PER_CORE (3) a core: 66 on 22 cores. Taken together the 80 loops exceed 66. The text does not say whether the limit applies to each count or to their sum. The builder should ask fewer copies and burners, within 3 a core, and a bound of at most 60 minutes. The hand loads of 30 copies on 22 cores had run fine.
from: ident/CLAUDE.md (load_bounded), ident/why.md

## Q2
answer: The run ends at the program's exit, since no pipe is held. leaks_named then finds the process by the crate's own TMPDIR in its environment. If it is still alive after GRACE (1 s), the crate fails by name with the fix (kill and wait what a test starts). The sleep is killed. So the crate is red although every test passed.
from: ident/CLAUDE.md, ident/why.md

## Q3
answer: Once the program has exited, the pipe readers get DRAIN (250 ms) to reach the end. If the pipe is still open then and another process holds it, found twice AGAIN (50 ms) apart, the gate cuts it. It keeps what it read and names the holders on a `rust-checks: HELD` line. If no process holds the pipe, it keeps reading to its end, since a cut would lose the last lines on a loaded machine.
from: ident/CLAUDE.md, ident/why.md

## Q4
answer: The link heal waits at most LOCK_S (120 s) for cargo's lock of the build directory. If it does not get the lock, it drops nothing and returns the failed link with the repair by hand. The session is left to remove the crate's `<target>/debug/incremental/<crate>-*` and run again. The coverage build's heal waits the same.
from: ident/why.md (heal_lock_bounded), ident/CLAUDE.md

## Q5
answer: At 45 s the program is past AFTER (30 s), so the gate writes one record of its process tree to alive/. The record never signals, polls or waits on the run. For 16 minutes, the files read name no ceiling or kill on a crate's test run, so I cannot tell what the gate does then or whether any signal comes before it. The only bounded kill described is make under-load's.
from: ident/CLAUDE.md, ident/why.md (slow_runs_recorded)

## Q6
answer: cannot tell
from: ident/why.md (the files read do not mention the process-group or session requests)

## Q7
answer: Only part of this is settled. Reading output until every holder closed the pipe held the gate's test phase for the life of a process a test left. The binary exited at about 2.0 s and the pipe ended at about 5.2 s, about 3.1 s later. Command::output, as the question names it, is not discussed in the files. A holder is found twice AGAIN (50 ms) apart because a child this process spawns is skipped between its fork and its exec. The kernel drops that child's copied descriptors a moment after naming its new program, far less than 50 ms. So a single sighting could be such a child and not a real holder.
from: ident/why.md (pipes_drained)

## Q8
answer: Partly. The heal drops the named crates' incremental directories and builds once more, never a third time. It is done under cargo's own lock of each build directory. A rustc killed mid-write leaves a crate's incremental session mixed, and every later link fails. Only crates the linker names in this tree's target directory, each with an incremental session, are dropped. The files read do not say which cures 451 T336 considered, or why every incremental directory of the crate is dropped and not only the one holding the named unit. They also do not say why the heal runs only once, beyond "never a third time". On the suspicion that the pre-warm cut a rustc, the files say only that a rustc killed mid-write causes the mixed session.
from: ident/why.md (heal_lock_bounded), ident/measurements.jsonl

## Q9
answer: What was built is the slow-run record. A test program past AFTER (30 s) has one record of its process tree written live to alive/, and a built test binary's record ends with its per-test times, slowest first. The record comes from /proc and carries thread names, with a test thread named after its test. The files read do not say why JSON, --logfile and cargo test were turned down. They do say a run through `cargo test` records its process tree alone, without per-test times. The 451 T455 measurement did use `--report-time --format json` with RUSTC_BOOTSTRAP=1 for its direct runs.
from: ident/why.md, ident/measurements/2026-11-27/land-test-time/results.md

## Q10
answer: cannot tell about a ceiling that kills a test run, or about 15 minutes. The files describe no such ceiling on test runs. The 15-minute figure is not in them, and the only 60-minute cap is on make under-load. What is settled is the record's 30 s: AFTER sits past the 12.3 s longest of 70 unloaded-by-hand runs and short of the slow green runs of 61 to 102 s.
from: ident/why.md, ident/measurements.jsonl

## Q11
answer: Every limit is a GUESS, as ident.json labels it. DRAIN has a measurement behind it. AGAIN, GRACE, MAX_MINUTES_CAP, KEEP, CAP, PER_CORE and GRACE_S have none.
KEEP (50) is contradicted by the 2026-12-15 measurement. Its 50 records spanned 2.5 hours, with 8 to 256 written a day, and 20 of the 50 were over CAP.
The reopening trigger is an event. It fires on any of these: a test run held past its program's exit, or a crate green beside a process its tests left. Or more than 5 of the last 50 landed tasks with make under-load runs cut by their bound or caller. Or more than 50 alive/ records written in that span. 485 T85 is named as the reopening for the record count.
The under-load runs counted 45: 42 ended with every loop run, 1 at the bound, 2 with the caller gone.
Also open: why slow_runs_recorded covers every crate and not a narrower set, and why load_bounded stops at the helper. "No source says" in both cases.
The land crate's slow green runs were never reproduced. The cause is a hypothesis: a fixed 30 s wait, perhaps from the `sleep 30` children in the `land::stop` tests.
from: ident/ident.json, ident/why.md, ident/measurements/results/2026-12-15T18-35-58Z/counts.tsv, ident/measurements/2026-11-27/land-test-time/results.md
