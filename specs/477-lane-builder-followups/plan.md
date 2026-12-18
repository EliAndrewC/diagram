# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t31.md`
- `plan/02-t122-to-t151.md`
- `plan/04-t312-to-t319.md`
- `plan/10-t338.md`
- `plan/11-t340-to-t339.md`
- `plan/13-t344-to-t348.md`
- `plan/14-t349.md`
- `plan/18-t350-to-t355.md`
- `plan/21-t364-to-t369.md`
- `plan/24-t374-to-t378.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
- `plan/28-t386-to-t388.md`
- `plan/30-t392.md`
- `plan/31-t396.md`
- `plan/34-t403-to-t406.md`
- `plan/46-t434.md`
- `plan/48-t438-to-t443.md`
- `plan/49-t445-to-t447.md`
- `plan/53-t456-to-t459.md`
- `plan/54-t460-to-t461.md`
- `plan/55-t462.md`
- `plan/55-t464-to-t465.md`
- `plan/56-t468-to-t470.md`
- `plan/59-t479-to-t475.md`
- `plan/66-t483.md`
- `plan/67-t485-to-t492.md`
- `plan/69-t496-to-t499.md`
- `plan/71-t495-to-t501.md`
- `plan/72-t503-to-t502.md`
- `plan/74-t504-to-t507.md`
- `plan/75-t506-to-t508.md`
- `plan/81-t514-to-t515.md`
- `plan/82-t518.md`
- `plan/83-t521-to-t523.md`
- `plan/84-t522.md`
- `plan/85-t525-to-t527.md`
- `plan/86-t531-to-t536.md`
- `plan/87-t540-to-t545.md`
- `plan/88-t547-to-t549.md`
- `plan/89-t552-to-t557.md`
- `plan/90-t563-to-t567.md`
- `plan/91-t576-to-t568.md`
- `plan/92-t570-to-t574.md`
- `plan/93-t575-to-t573.md`
- `plan/94-t577-to-t581.md`
- `plan/95-t583-to-t586.md`
- `plan/96-t587.md`
- `plan/97-t588-to-t591.md`
- `plan/98-t592-to-t595.md`
- `plan/99-t596.md`
- `plan/100-t603-to-t605.md`
- `plan/101-t610-to-t609.md`
- `plan/102-t607-to-t612.md`
- `plan/103-t621-to-t622.md`
- `plan/104-t623-to-t626.md`
- `plan/106-t629-to-t632.md`
- `plan/108-t636-to-t643.md`
- `plan/110-t620-to-t650.md`
- `plan/111-t635-to-t640.md`
- `plan/112-t643-to-t649.md`
- `plan/113-t651-to-t652.md`
- `plan/115-t652-to-t641.md`
- `plan/116-t655-to-t656.md`
- `plan/117-t657-to-t659.md`
- `plan/118-t660-to-t662.md`
- `plan/119-t663-to-t664.md`
- `plan/121-t666-to-t669.md`
- `plan/122-t670.md`
- `plan/123-t671-to-t676.md`
- `plan/125-t679-to-t673.md`
- `plan/126-t674.md`
- `plan/127-t675-to-t683.md`
- `plan/128-t685.md`
- `plan/129-t689-to-t694.md`
- `plan/129-t689-to-t692.md`
- `plan/130-t693.md`
- `plan/131-t695-to-t697.md`
- `plan/132-t699.md`
- `plan/133-t700-to-t703.md`
- `plan/134-t704.md`
- `plan/135-t706-to-t710.md`
- `plan/136-t712-to-t707.md`
- `plan/137-t708-to-t709.md`
- `plan/139-t715.md`
- `plan/140-t686-to-t716.md`
- `plan/141-t718-to-t721.md`
- `plan/142-t719-to-t724.md`
- `plan/143-t723-to-t726.md`
- `plan/144-t731-to-t732.md`
- `plan/146-t734-to-t736.md`
- `plan/147-t737.md`
- `plan/148-t741-to-t745.md`
- `plan/149-t746-to-t739.md`
- `plan/150-t747-to-t749.md`
- `plan/151-t738-to-t750.md`
- `plan/152-t751-to-t755.md`
- `plan/154-t757.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T756 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T756 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T758 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T758 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T733 (477 T730's measurement: the lane runner reads its logs whole many times a poll)

- **Approach**: the logs are kept parsed in the runner's process and only their appended bytes are read again. The new
  `l7r_shared::lane_log::tail` module keeps, for the lane's log and the pool's alone (`KEPT_LOGS`: `lane.jsonl`,
  `builder-pool.log`), read while the switch is on, its device, inode, the offset
  read to, a hash of the bytes before that offset and of its first bytes (`HEAD`, a GUESS knob beside `kept`'s `TAIL`), and its
  complete lines' rows (each with its text, for the token readers). Each reading reads from that offset on and parses only the
  new lines.
  - `lines_of`, `lines_with` and `kept::lines_kept` serve from the kept rows while the switch is on. With the switch off, each
    reads as before.
  - The lane crate's `log::read` and the new `log::pool` return the kept rows shared (`Arc<Rows>`, a slice of `Value` by
    `Deref`), with no copy. Every pool-log read of the crate's library goes through `log::pool`.
  - The runner's `work_cli`, and the correctness tier's, turn the switch on at start (`runner::keep_logs`). One process switch,
    so the step's thread and the run-list sweep's thread share one copy.
  - One reading of the live `lane.jsonl`, measured 2026-12-17 (`Instant` around each call in a temporary test of the shared
    crate's test build, then removed): whole parse 102.9 ms, a copy out of the kept rows 61.8 ms, the shared rows 0.11 ms.
  - One reading of the live `builder-pool.log`, measured 2026-12-17 (the same temporary test): whole parse 157.6 ms, a copy 31.4
    ms, the shared rows 0.07 ms.
  - Red first, measured 2026-12-17 (`/proc/thread-self/io` `rchar` around the call, test
    `a_second_reading_reads_only_the_appended_bytes`): a second reading of a 10,000-line log after a one-line append read
    949,013 bytes on the old code, and reads under 4,096 bytes now.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T733 Approach (checklist part A)

1. **The goal, in the world.** The lane runner reads each log once, then only what was appended to it, so its step and its
   run-list sweep stop re-reading and re-parsing the whole history every poll.
2. **The constraints.** Every reader's lines stay the same as a whole-file read, in order. A torn last line is not kept. A line
   that is not JSON is skipped. A file with a byte no UTF-8 holds reads as no lines, as `read_to_string` failing gave. A
   truncated, replaced (another inode) or missing log is read afresh, as is one whose first bytes or bytes before the kept
   offset changed; a log grown in place with both of those alike reads as appended, which no writer of the two logs does
   (Found and left). Every other file is read whole, as before. A short-lived process (a guard, `make lane`) gains no kept copy beside
   its own, so its peak memory does not rise.
3. **Where each comes from.** O: 477 T730's `docs/records/measurements/2026-12-17/477-t730-runner-memory/results.md`, the
   runner's per-thread reads and CPU. R: the task line. The rewrite test is the one `lane_log::kept` (477 T371) keeps, reused
   (`tail_of`).
4. **Do they describe the world here?** Yes, by the red-first test and the live-log timings in the Approach, measured
   2026-12-17 (`rchar` and `Instant`, as there).
5. **The order.** After T730 (the measurement) and beside T732 (the arena cap). T734 (typed rows, or archived landed rows)
   builds on this reader.
6. **The exits.** Green: the shared and lane crates' tests, with the red-first test green. Red: what failed recorded and the
   task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** In tests: a grown log's second reading reads only the appended bytes, and every edge case's lines match a
   whole read (`lane_log/tail/tests.rs`). Live: the task line's per-thread `/proc` counters can only be read on a runner built
   from this commit, after it lands - 489 T24 reads them.
10. **Before moving a constant.** n/a: `HEAD` is a new GUESS knob.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on the map. What changes is the runner's CPU and reads, so memguard and the builders it competes
    with see a lighter runner.

**Found and left?**
- The switch is off in the lane crate's test build (`runner::keep_logs`'s `#[cfg(test)]` no-op): one test process runs every
  lane test, and some rewrite a log in place at its length (`runner::run::tests::stream`'s squash test failed with the switch
  on). That test rewrites `lane.jsonl` by hand to fake a corrupt line; no process does. Not a defect: the reader keeps only
  the two logs (`KEPT_LOGS`; any other file read whole, test `another_file_is_read_whole`), and their writers only append,
  observed 2026-12-17, method: `grep -rnE "builder_queue::LOG|join\(LOG\)|lane_log::write::path|lane_wake::FILE" rust
  --include=*.rs` outside tests for writes - `lane_log::write::append` and the task crate's `builder_tree.rs` pool-log writer
  each open with `append(true)`, and no other non-test code writes, truncates or renames either log. A grown in-place rewrite
  keeping both hashed runs alike is the risk the `kept` index's `TAIL` GUESS already takes, labeled in `tail.rs`.
- Not a defect: the live reading of the runner's counters (done item 9) is the task's measurement after landing, which 489
  T24 takes (the successor feature: 477 is at its task cap).
- Shared-crate readers outside the lane crate (`builder_queue::policy::on_main`, `wait_for`, `handout::idle`) still take a copy
  out of the kept rows when the runner calls them, cheaper than the parse they replaced (the timings above). Not a defect: 489
  T24's live counters say whether they matter against the task's bar.

**Performance work?** Yes (`[perf]`, the gate's runner): it cuts the lane runner's reads and CPU. It is no engine-speed task, so
no performance checklist applies.

**Decided by a measurement?** No: the approach is the one T730's record names, and the live figure is 489 T24's.

### T733 repair r608 (check-3064 red: T751's new callers of `log::read` met T733's shared rows)

- **Approach**: T733 changed the lane crate's `log::read` from `Vec<Value>` to `Arc<Rows>` (a slice of `Value` by `Deref`), and
  T751 (50d5ce4753), landed on develop meanwhile, added three callers (observed 2026-12-17, method: the compiler's errors in
  check-3064.log) written against the old `Vec`: `dispatch/builder/wound.rs` takes the last matching `owed` row by
  `.into_iter().rev().find(..)`, and `hold/tests/wind.rs` takes the last row by `.pop()` three times. Each now borrows the shared
  rows and clones the one row it keeps: `.iter().rev().find(..).cloned()` in `wound.rs`, `.last().cloned()` in `wind.rs`. The
  rows a caller sees are the same, in the same order; no copy of the whole log is made, as T733 meant.
- **Red first**: the snapshot check-3064 (bd530abc16 over e408249cbe) did not compile the lane crate - 1 error in the library
  (E0308 at `wound.rs:66`, `Vec<&Value>` for `Vec<Value>`) and 4 in its test build (that one and 3 E0599, no `pop` on
  `Arc<Rows>`, at `wind.rs:40`, `:53`, `:94`), `/diagram/.git/l7r-lane/attempts/check-3064.log`. With the fix the crate's 1,252
  tests pass and its coverage is clean, measured 2026-12-17 (the test summary line of `make builder-checks
  CRATE="rust/gate/crates/lane"`). The hooks-test reds of that run (check-tool-signals, rust-tooling, pipe-race) are the same
  compile failure: `l7r-gate` was not built.
- **Decided by a measurement?** No: a type mend of the files the compiler names.
