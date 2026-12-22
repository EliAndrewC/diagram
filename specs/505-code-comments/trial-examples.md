# The trial: comments before and after

The four files of spec FR-004, a chosen set of comments from each, easy and hard. Only comments changed. The whole files as they
were: `git show 5028fbf6e0:<path>`. The count and the reader's report are in `batches/T01.md`.

| file | comment lines before | after | of them naming a task, a date or the like, before | after |
|---|---|---|---|---|
| `wake.rs` | 232 | 167 | 92 | 0 |
| `follow.rs` | 21 | 22 | 5 | 0 |
| `leftover.rs` | 27 | 36 | 4 | 1 |
| `house_style_hooks.rs` | 94 | 93 | 29 | 10 |

The 11 lines left in the last column are ones the standard allows: an example path, a file the code reads, and the GM where he is
what the code is about. Three files are no shorter, or hardly: their old comments were dense, and saying the same thing plainly
took as much room.

## `rust/gate/crates/lane_watch/src/wake.rs`: the coordinating session's wake-up

### 1. Two parts of the opening comment (a hard case)

As it was:

```rust
// A BATCH STALLED (461 T107): batch 461-4's gate ran 4 h 51 min (06:42Z to 11:33Z 2026-11-28), a test binary hung, the runner alive
// and the log silent, and nothing above wakes for that, so the coordinator learned of it only when the GM asked. So with the runner
// alive the wait reads the log each tick (about 56 KB that day, against a 5 s period) and, once the open batch has written no line
// but an `owed` one for [`STALL_S`] - nor its runner started within it, a resume counting from its `start` line - writes one `owed` line itself ([`stalled`]): the batch, its silence, its state and its newest
// attempt file, `"why": "stalled"` - said once a silence, so a re-armed wait is quiet until the batch writes again. It is a wake
// FR-005 does not list: the GM's words of 2026-11-28 ("things look like they've been idle since 3am ... sounds like our tooling needs
// a fix for that!") ask it. Label: the easier route - the wait, which the Stop rule keeps armed over an open batch, rather than the
// stall watchdog, which reads a session's processes and not the lane's log. A batch PARKED by the switch `validation` `off` (489
// T08, `l7r_lane::validation`) is no stall, silent or awaiting its fix-up (489 T23): the runner writes none of its lines and takes
// no fix-up while the switch stands - lane-571, parked, woke the session at 45 minutes - and once it is `on` the bounds read as ever.
```

As it is:

```rust
// - A batch gone silent under a live runner ([`stalled`]), as when a test hangs. The check is here and not in the stall watchdog
//   because that one reads a session's processes, not the lane's log.
// ...
// A batch that is parked, by the `validation` switch or by the runner on an error, is silent on purpose and is no stall.
```

- **Removed**: the story of one hung gate, the GM quoted, the size of the log on one day, and the task numbers.
- **Where the reason stands now**: in the code: what is checked, and why here and not in the watchdog. That a resumed batch counts from its resume is in the comment on `stalled`. The hung gate was already in `docs/process/COORDINATOR_KEPT_AWAKE/history/02.md` and `docs/process/audits/test-run-ceiling.md`.

### 2. A setting

As it was:

```rust
// GUESS knob (`LANE_STALL_S`, 461 T107): how long a live runner's open batch may write no line before the wait says it stalled. WHY
// 45 minutes: the lane's honest attempts ran 0.3 to 28.5 minutes (15 `run` lines of `l7r-lane/lane.jsonl`, 2026-11-28T02Z to 11Z,
// read 2026-11-28; the 16th was batch 461-4's 290.5-minute hang), so 45 is 1.6 times the slowest; a test hung past the checks'
// ceiling (`L7R_RUST_CEILING_MS`, 15 minutes) is ended before it, and this says what the ceiling does not end - a build, a claims
// round, a push.
```

As it is:

```rust
// GUESS knob (`LANE_STALL_S`): how long a live runner's open batch may write no line before the wait says it stalled. 45 minutes is
// 1.6 times the slowest honest attempt measured, 28.5 minutes. A hung test is ended sooner by the checks' own ceiling
// (`L7R_RUST_CEILING_MS`, 15 minutes), so this one is for what that ceiling does not end: a build, a claims round, a push.
```

- **Removed**: when the attempts were read, how many there were, and the batch that hung.
- **Where the reason stands now**: in the code: what the value rests on, without its date. The dated reading was already in `docs/process/COORDINATOR_KEPT_AWAKE/history/02.md`.

### 3. A setting that rests on nothing

As it was:

```rust
// GUESS knob (`LANE_FIXUP_STALL_S`, 461 T120): how long an open batch may await its fix-up builder's commit before the wait says
// so, once. A batch in that state is WAITING, not stalled: [`STALL_S`] never fires on it, nor a death line, its runner alive or
// ended (it ends idle while the builder works). WHY a bound at all, and not none: the fix-up's one wake may be the last line the
// lane writes until a commit arrives, so a builder never briefed, or one that died, would leave the batch open - and every later
// hand-in behind it (the freeze) - with nothing said. WHY three hours: nothing - no fix-up builder has run yet, so no time of one
// is measured; a GUESS to be set from the first fix-up builders' own times (their `fixup` line to the next `carry`).
```

As it is:

```rust
// GUESS knob (`LANE_FIXUP_STALL_S`): how long an open batch may await its fix-up builder's commit before the wait says so, once.
// Such a batch is waiting, not stalled, so neither [`STALL_S`] nor a dead runner's line covers it. It needs a limit because the
// request for the fix-up may be the last line the lane writes: a builder never briefed, or one that died, would leave the batch open
// and every later hand-in stuck behind it with nothing said. The three hours rest on no measurement.
```

- **Removed**: a statement of how things stood that day ("no fix-up builder has run yet"), and an instruction for later.
- **Where the reason stands now**: in the code: why there must be a limit, and that the number rests on no measurement. `docs/process/audits/lane-fixup.md` already says it is to be measured.

### 4. A function whose reasons were buried in its history

As it was:

```rust
// The open batch a dead runner left, where the wait owes the coordinator that line (asked only once no runner holds the lock): the
// log's last batch open, and no `owed` line since the last `start` that tells its death - a [`DEAD`] line, or the runner's own line
// for that batch that it stopped with the batch open ([`STOPPED`]: today a `make land` with no exit code, `run.rs`), after which a
// death line would wake the coordinator twice for one stop, a wake FR-005 does not list (461 T20's plan review). WHY that field and
// not any line of the batch (T20's rule, written for T14's red stand-in, which stopped the runner): since T15 a red attempt's
// ejection owes its line and the runner goes on to the next attempt, so a runner killed after it left an open batch no line said.
```

As it is:

```rust
// The open batch a dead runner left, where nothing has told the coordinator yet. The caller asks only once no runner holds the lock.
//
// It counts as told where an `owed` line since the last `start` is a [`DEAD`] line, or is the runner's own line saying that it
// stopped with this batch open ([`STOPPED`]); a death line after that one would wake the coordinator twice for one stop. No other
// line of the batch counts: a runner owes a line for a red attempt and goes on to the next, so one killed after that has left an
// open batch that no line explains.
```

- **Removed**: which task wrote the rule first, for what, and what a later one changed.
- **Where the reason stands now**: in the code, both of them: why a second line would be wrong, and why no other line of the batch counts.

### 5. A comment on a helper (an easy case)

As it was:

```rust
// THE SUPERVISOR GAVE UP (486 T12, plan D9, US4 scenario 4): the `owed` fields for the first `gave-up` line of `full` (the lane's
// log whole, either runner's supervisor) no `owed` line has said yet - its runner, its `utc` and its words; none where each is said.
```

As it is:

```rust
// The fields of the `owed` line for the first `gave-up` line of `full` that none has been written for; none where each has. `full` is
// the lane's log whole, because the supervisor of either runner may give up.
```

- **Removed**: the number of a task, a plan decision and a user story.
- **Where the reason stands now**: in the code: why the whole log is read, now said as a reason.

### 6. A comment that went altogether

As it was:

```rust
// 468 T184: a pick offered with no builder in flight ([`offer`])
```

As it is: no comment.

- **Removed**: the whole comment. The line of code below it says the same, and so does the list above the function.
- **Where the reason stands now**: there was none in it.

## `rust/gate/crates/land_carry/src/carry/taken/follow.rs`: an incident told at length

### 7. The whole opening comment (a hard case)

As it was:

```rust
// A FILE A PICK ADDS FOLLOWS ITS DIRECTORY (499 T27): after [`super::pick_copy`]'s `cherry-pick -n -m 1`, each file the pick added
// whose directory HEAD lacks but the pick's base (its first parent) holds - its siblings moved off since, a held-out change's renames
// taken back - is moved to where those siblings went: the one directory every rename of a file under it from the base to HEAD names,
// its path below kept. A directory renamed to no one place, or a file already standing at the new path, is left as git laid it.
//
// WHY: lane-628 (2026-12-20) held out 497 T92 (e669a92ae9, `land` split into six crates) and picked the merge 6fe654eb50 onto the
// chain without it. Git followed the edit to `land_filing/src/fast_track/spec_files/rolled_parts.rs` back to `land/src/land/...` by
// the file's rename, but the merge's NEW `rolled_parts/tests.rs` sits in a directory the base never held, so no directory rename
// covered it: it was laid at `rust/gate/crates/land_filing/...`, a crate directory with no `Cargo.toml`, and every full run of the
// batch failed cargo's workspace load. Its red named no unit, so the batch was halved, and the half's prefix (staging 0c350f4286,
// T78's and T79's stubs laid twice there by fa63228f1e) was refused at the first pass, which stopped the runner (attempts 3 to 11).
```

As it is:

```rust
// A file a pick adds follows its directory. The lane picks a merge onto a chain that may lack an earlier change, one held out of
// the batch. Where that earlier change moved a whole directory, git takes the picked merge's edits back to the files' old places by
// their renames, but a file the merge adds in a subdirectory of its own is covered by no rename and is laid at the new path. If that
// path is in a crate the held-out change created, the crate stands there with no `Cargo.toml`, cargo cannot load the workspace, and
// every check of the batch fails with a red that names none of its changes.
//
// So after [`super::pick_copy`]'s `cherry-pick -n -m 1`, each added file whose directory the pick's base (its first parent) holds
// and HEAD does not is moved to where the rest of that directory went: the one directory that the renames from the base to HEAD
// give for the files under it, the path below it kept. Where they give none or several, or a file already stands at the new path,
// the file is left where git laid it.
```

- **Removed**: the batch, the commits, the task numbers and what the failure went on to break.
- **Where the reason stands now**: in the code: the incident is told as the general case it was an example of. The tests beside the file still build that case.

## `rust/gate/crates/measure_lane/src/measure/tool_builds/leftover.rs`: a report's explanation

### 8. The opening comment's classes

As it was:

```rust
// The class: the tree's reflog gives no HEAD; no kept build ever held HEAD's paths; one that did began before this build and was among
// the newest `KEEP` begun by then, so it stood (unexplained); every one begun before was older than those, so `tools_prune` had
// removed it (a build a live tree pins is kept besides: the log does not say which, so this is an upper bound on the pruned); or
// every one began building after this build began (the log stamps a build's start alone: its finish is later still).
//
// THE LAUNCHER'S OWN REASON (499 T84): a build whose Phase line says why no kept build ran (`kept_why`, `tool-source.sh`'s
// `tools_beside`) is tabled under its class and that reason, so a class the log cannot explain (a kept build stood) is split by the ask
// that failed: the tree's own paths edited, none of the kept builds standing holding HEAD's, the tree on no task branch or off develop.
```

As it is:

```rust
// - [`NO_HEAD`]: the tree's reflog does not give its HEAD, or git no longer has that commit.
// - [`NEVER`]: no kept build ever held HEAD's paths.
// - [`STOOD`]: one that did began before this build and was among the newest [`KEEP`] begun by then, so it was still
//   there and the log does not explain this build.
// - [`PRUNED`]: those begun before this build were all older than that, so `tools_prune` had removed them. This counts too many: a
//   build that a live tree stands on is kept longer, and the log does not say which those are.
// - [`LATER`]: every one began after this build did. The log stamps only a build's start, so it was finished later still.
// ...
// Where the launcher gave its own reason for running no kept build (`kept_why`, from `tools_beside`), the class is split by it. It
// tells apart the cases the log cannot explain, such as a tree whose own paths were edited or one off `develop`.
```

- **Removed**: one task number. The rest was one sentence of six clauses, and is now a list.
- **Where the reason stands now**: in the code. The reader found that the first class also covers a commit git no longer has, which the old comment did not say.

### 9. A constant

As it was:

```rust
// The kept builds `tools_prune` leaves standing, its `L7R_TOOLS_KEEP` default (a GUESS knob there, 461 T213).
// PROCESS: NONE (read from the launcher, which decides it)
```

As it is:

```rust
// How many kept builds `tools_prune` leaves standing, the default of its `L7R_TOOLS_KEEP`.
// PROCESS: NONE (read from the launcher, which decides it)
```

- **Removed**: a task number. The `PROCESS:` line stays word for word, since a check reads it.
- **Where the reason stands now**: in the code.

## `rust/guard/shared/hooks/src/guards/house_style_hooks.rs`: a guard, dense with citations

### 10. The opening comment, with two statements that were not true

As it was:

```rust
// PROCESS: HOUSE_STYLE_CORRECTED
// `house-style-hooks` (ported from the shell of the same name and the decision of `lib/hm_house.py`, feature 449 T036): THE TWO HOUSE-STYLE RULES A REGEX CAN DECIDE. Hyphens only,
// and American spellings, corrected rather than refused where the correction is exact (the GM 2026-08-30). The GM's own writing, the files that must quote the rule, and a quotation of
// someone else's text are exempt. A Bash command carries text it WRITES and text it only NAMES, so it is read in ranges: corrected by default, left alone where a word is named, warned
// on where the command is the spelling fix (the GM 2026-09-12). The word table is `house_style_words.tsv`, generated from `hm_house.py`, because this hook would correct a copy typed here.
```

As it is:

```rust
// `house-style-hooks`: the two house-style rules that a pattern can decide, hyphens only and American spellings. Each wrong form has
// exactly one right one, so the guard corrects the call. It refuses only an edit that still holds a wrong form once corrected, and
// an edit with one in a request file, whose words are the GM's and are never corrected. The files that must quote the rule, and a
// quotation of someone else's text, are exempt.
//
// A Bash command carries both text it writes and text it only names, so it is read in ranges: corrected by default, left alone where
// a word is only named (a search pattern, a path), and warned on where the command is itself a spelling fix.
//
// The word table is a file of its own, `house_style_words.tsv`, because the push's delta check reads it too, so that the two never
// disagree on a word.
```

- **Removed**: the shell script and the Python file it was ported from, and the dates of the GM's rulings.
- **Where the reason stands now**: in the code, with two statements corrected. The guard does read the GM's request files: it reports what it finds and never corrects it. And it passes over its own source, so that was never the reason for a separate word table. The reason that holds was already in `docs/process/HOUSE_STYLE_CORRECTED/why.md`; that page repeats the wrong one too, which is filed as a task.

### 11. Performance behind an odd piece of code

As it was:

```rust
// A Python `re` call through its pattern argument's opening quote. The held shape was this and the quoted string after it,
// `(?s)re\.(...)\(\s*[rbuf]{0,2}(['"])(?:\\.|(?!\1).)*\1`, whose backtracking search held an argument nothing closes before forty
// escapes past 30 s of CPU (451 T108); the argument is read by shape's scan (`re_call_patterns`).
```

As it is:

```rust
// A Python `re` call up to the opening quote of its pattern argument. The argument itself is read by a scan (`re_call_patterns`),
// because a pattern that matches a quoted string backtracks: on a quote that nothing closes, followed by a long run of escapes, it
// ran for more than 30 seconds.
```

- **Removed**: the old pattern, written out, and its task number.
- **Where the reason stands now**: in the code: what goes wrong with the plain way of doing it.

### 12. A comment about the history of a message

As it was:

```rust
// The refusal. 451 T174 (message-check, acae655332fe5aa6c, which failed it on FIDELITY, for never naming the way to keep a
// quotation, and on BREVITY): it named no way out but "if this fired on a legitimate quotation of the GM, that is a bug in this hook worth
// fixing rather than working around", which pointed its reader away from the quotation the guard leaves alone, so that line and the
// "NOT flagged, deliberately" paragraph became what the guard leaves alone and how to use it; the rule's thirty spellings became five,
// "CLAUDE.md, project-wide and for everything - generated content, prose, docs, specs, tests, comments and code identifiers alike"
// became "everything here", and the source footer was cut (the files that quote the rule to state it are exempt, as before).
```

As it is:

```rust
// The refusal. It says how to keep a quotation, because text that quotes someone must keep its own spelling, and the guard leaves a
// marked quotation alone.
```

- **Removed**: the review that changed the message, the reviewing agent's id, and every wording that was cut.
- **Where the reason stands now**: in the code: the one thing the review was about, why the message says how to keep a quotation.

### 13. A comment that credited the GM

As it was:

```rust
// Both spellings in one command is a fix, however it is written (the GM's reason for the sed shape).
```

As it is:

```rust
// Both spellings in one command make it a fix however it is written, as a `sed` is, and correcting a fix could make it do nothing.
```

- **Removed**: his name. The rule is stated as a rule, with its reason.
- **Where the reason stands now**: in the code.

## What the trial left alone

- **History inside a string.** `follow.rs` prints `(499 T27)` at the end of a line of its output. That is code, so it stays (FR-002).
- **Short comments that were already plain** are as they were, so the four files are not all in one voice.
