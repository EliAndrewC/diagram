A builder that runs on in a long context costs more than a fresh one started from a handoff file. Measured on 2026-11-25 over 61,271
builder turns, the time from 300k to 800k tokens was a wash (within 2.5 minutes) while the tokens favored the handoff, 34% fewer at 300k
and 65% fewer at 800k by the median; on 2026-12-01 per-call speed was flat by context, 10 to 12 ms an output token from 50k to past 450k.
So `cap` stops a builder at `CAP_TOKENS`, 300,000 (measured on those figures). What it saves is tokens, not time: a fresh builder re-read
a median 3.7 minutes (p90 12.5) before its first edit. Past the cap the builder writes its handoff and stops, and the session dispatches a
fresh builder from it. `CONTEXT_OK` is for a call the builder must make past the cap all the same, its reason recorded; `make context-ok`
is the session's, for a builder it lets go on, and lasts an hour, a length no source explains.

`builders_only` reads no main session and no defined agent, so a review agent finishing is never held: a builder is a payload with
an `agent_id` and an `agent_type` that names no `.claude/agents/` file, as the captured payloads showed, or names `builder`:
builders launch as that defined agent so they load no root `CLAUDE.md`, and its file must not turn them into a check. The lane
runner's headless builder carries no `agent_id`, so it is known by its process marker and its brief's first line; until that
reading, the cap never saw it.

`own_iteration` reads the builder's own last iteration because a row carrying an advisor call sums the builder's two iterations either
side of it, about twice its context: 33 of the cap's first 34 refusals read such rows at 151k to 290k. The read goes back `TAIL_BYTES`, 16
MiB of the transcript, a GUESS: the window's largest builder transcript, 50 MB, scanned whole in 0.07 s (measured 2026-11-20, research
R2), shows a read of that size is cheap, but it does not measure how far back a last call can sit, and no source has counted that. A last
call further back, or a transcript that will not read, passes, since a guard that cannot see the context does not guess it.

`handoff_exit` takes the session's tree's git directory, not the call's working directory: a builder whose shell was reset to the
mirror wrote its handoff in the mirror's `.git`. It takes the report file because a builder's full report is a file there, its
final message a headline; and a file the brief names, because a build half is told to end at `<task>-build.md` and the session's
briefs name `done-pending-<task>.md`, which a name ending `<agent id>.md` refused. The Read passes so a written handoff can be
written again. What it holds is said because nothing asked for what had been read: 38 builders that went on from a stop at the cap in one
day spent up to 11.7% of their price on the whole diff and on files the first had read.

`wrap_up_band` exists because the cap priced new work, never a builder with a few mechanical commands left: on one night three of about 35
builders reached the cap, two of them (at 308k and 310k) refused only their plan review's dispatch, `make plan-delta`, `make
claims-triage` and a filing, which the session then ran. It lets through nine make targets of the stop point and no other (`decide`,
`plan-delta`, `wait-reply`, `plan-verdict`, `task-add`, `task-withdraw`, `builder-checks`, `builder-done` and
`dispatch-dropped`, which the turn's end asks for), `git status` and `git
diff`, programs that only read, a redirect landing under `/tmp` or in the handoff, an Edit of the builder's own plan section and the one
plan review's dispatch; a code edit goes to a fresh builder. `CEILING_TOKENS`, 340,000, is a GUESS: 40k is about ten mechanical turns near
300k.

`stop_point_split` keeps the claims round out of a code builder because that round - its agents, replies and re-bundles - is what
ran builders out: six reached the cap and handed off in two days, each handoff 10 to 20 minutes of a fresh builder's re-reading.
Instead the builder reports at its stop point and the session runs the claims round as its own dispatch, whose prompt opens `Run
the claims round` and is never held. It holds a code builder alone, known by the `STOP POINT` line its brief carries; of the 12
builders briefed so when it was built, none dispatched a claims agent. `no_sub_agent` holds the same code builder to its own work: a
fix-up that split its crates to two forks waited about 74 minutes and ended with 39 files uncommitted and nothing handed in.
Instead the builder works every crate itself, `make builder-checks` taking them all, and what it cannot do it reports or files for
the session to dispatch. A defined check of its tree (the plan review's `spec-fidelity`, a `message-check`) passes because its stop
point asks for one: the plan review is a step of the stop point, and a changed guard message is judged by a `message-check` in the
first tier (`docs/instructions/builder/common.md`). `SPLIT_OK` has no settled case in any source: it passes a dispatch the session
or the GM has asked of that builder all the same (the guard's tests use "the GM asked for it"), the session deciding, its reason
recorded.

`resume_refused` holds that a builder serves one task: once that task has landed or been ticked, a resume would hand it other
work, and a builder past the cap resumed would run on in the context `cap` ends; so the refusal names a fresh dispatch with the
handoff. The task is the brief's marker alone, never a log line's or another tree's start: read otherwise, a repair's builder was
refused as on a task it never served. A resume with no task found passes under the cap only, recorded.
`CONTEXT_OK` in the `summary` has no settled case in any source; the guard's tests use a resume that asks a builder past the cap
for the one pass that writes its handoff, not yet written. Any other resume is the session's to decide, its reason recorded.

`idle_shared` keeps one value for the cap and the idle check, so the idle check tells a builder past it - which only a fresh
dispatch resumes - from a stalled builder that a message would wake.

`call_reads_barred` works before the cap does: large reads are much of what fills a context up to it. The reads of one call are added up
because calls of many reads brought in 84,000 of the 173,000 tokens of reads in a session that passed the cap. The bar was
8,000 bytes on an estimate. It is 16,000 since refusals were priced over 297 builders: under 12,000 bytes one cost more than the text it kept
out, to 16,000 about as much, and past that about a third (`docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-28/s2538-read-bar/results.md`). It
counts a Read, whole or by its range, and what `cat`, `nl`, `sed`, `head` and `tail` print. It leaves out a file the brief orders read
whole, on its `Read first` or `REPORT` line or as the procedure its `PROCEDURE` line runs, since the builder needs all of it; an image or a PDF, which is shown and not printed; a
read piped on or written to a file; and what cannot be sized before the call runs, such as what `grep` prints or a `sed` address by
pattern. Two calls sent together are two calls, because the guard sees one at a time. Instead: `grep -n` for the place, then
`sed -n '<a>,<b>p'`. `WHOLE_READ_OK` is for a file every line of which the work needs. It holds a builder in a pool tree alone, as the rest of the
guard that carries it does. Since the bar
counts a call's reads together, 8.1% of builders pass the cap, against 25.5% before, though their tasks changed over the same days. A refused read
itself saves about nothing, 89% of it being read back (`docs/process/audits/builder-read-bar.md`). Under a third of `cap` the bar is
half as high again (the third a GUESS): a builder there has room for what it reads, and small tasks, which peaked at 187,000 tokens at the
90th percentile, paid 1.5 turns each for refusals. The 24,000 bytes still print whole under the harness's 30,000 characters.

`conversion_reads_in_parts` is the same economy where a guard cannot judge it. A conversion has more to read than any other kind of
task: one builder read for five minutes, passed the cap and lost the one command that would have written the directory, and two later
ones had used 245,000 and 254,000 tokens at their first write. So the sources are listed with their bytes first. One over 10,000 bytes
(a GUESS) is read by `grep` with about 15 lines round each hit (a GUESS), the decision's own old files excepted. Another decision's
directory is never read as a model, `docs/process/process-format.md` being the model. Files written part by part are still in the tree
if the builder is stopped. What reading less can lose is a behavior or a reason, which the format review names. It covers conversions
alone because the builders measured were converting.
