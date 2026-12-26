# How we work, and why: the process decisions with their reasoning and numbers

**Load this file when:** you are about to change how work is organized - running builders, landings, claims rounds or page
sessions in parallel; clones against worktrees (decided 2026-11-26, superseded by 463's layout); starting work before a plan
review is final; the tooling's run time; long-running against small features; what must be a feature - or the GM
asks why we work the way we do, or reopens one of these questions.

*Reading the dated records (463 T165):* each entry keeps the words of its day. Where one written before 2026-12-02 names the
session clone as the place work is carried into and landed from - its builders' trees, `make carry` into it, its backup
branch, a gate repaired in it - that is history: since 463's cutover (2026-12-02, T140) every tree is a worktree of the
checkout `/diagram` at `/diagram/.worktrees/<role>`, and work reaches main through `staging`, `develop` and `main` by name
([`worktrees.md`](../process/worktrees.md), "The layout" and "The three branches and the switch").

The GM, 2026-11-25, `F503/rulings-2026-11-25.md`, "Process decisions are stored where the next session finds their reasoning (2026-11-25)".

Each decision is recorded here once it is made: the question, the GM's words deciding it, the measurements it rested on
(each dated, with its method and the command that reproduces it), the alternatives weighed, and what followed - a task
filed, a rule changed (where), or nothing and why. A later session that reopens a question starts from its entry and
re-measures with the same command before arguing for a change.

## Parts

This file is split by its own headings into 11 parts, each within the 20,000-byte bar (484 T32); a section is read in the part that holds it (its subsections listed under it), and the parts are read in the order listed here: part 11 holds the end of part 4, moved whole when part 4 neared the bar (500 T10). A new entry goes at the end of the last part listed, or in a new part listed here once that one would pass the bar.

- [part-1.md](process-decisions/part-1.md): Open: the talk before the port resumes (449 T437); The audit register (451 T259); Decisions NOT to do something are recorded the same way (the GM, 2026-11-25); Decided
  - Declined so far
  - The builders' report has a fixed format (decided 2026-11-26)
- [part-2.md](process-decisions/part-2.md): Decided (continued)
  - Two tiers of checking: a fast one in the builder's tree, the full gate once where work reaches main (TRIAL, from 2026-11-26)
  - Clones for sessions, pooled worktrees for builders (decided 2026-11-26; superseded by 463's layout, history)
- [part-3.md](process-decisions/part-3.md): Decided (continued)
  - What counts as blocking time (decided 2026-11-25)
  - Building begins before a new feature's plan review returns (decided 2026-11-25)
  - A plan review's later rounds: what a script can see is refused at decide; the verdict stays on the whole section (decided 2026-11-26)
  - The builders' context cap stays at 300k, builders stay, and briefs are sized (decided 2026-11-25)
- [part-4.md](process-decisions/part-4.md): Decided (continued)
  - Two code builders at once, in reused worktrees; three or four only for work that compiles nothing (decided 2026-11-26)
- [part-11.md](process-decisions/part-11.md): Decided (continued)
  - A free pool tree is not left idle: the builders' queue is a file code reads, and a Stop over a free tree and a READY task is refused (decided 2026-11-27)
  - make task-time's lane booking reads its tagged lines once (adopted 2026-12-02, 472 T26)
  - make task-time's batch listings and pool holds are read once (adopted 2026-12-02, 472 T29)
  - Every task is a file of its own, and general improvements are standalone tasks (decided by the GM, 2026-12-19, F498)
  - The time after a failed promotion is measured, and two fixes are filed from it (525 T06, measured by its builder, 2026-12-25)
- [part-5.md](process-decisions/part-5.md): Decided (continued); What counts as a regression in the regression rate (471 T18, decided by the coordinating session, 2026-12-02); The memory line reserves less than the runners' whole peaks; the count is not the peak's lever (470 T40, decided by the measuring session, 2026-12-02); The workspace coverage build is the one holder past the wide slot's budget; the slot count stays (470 T45, decided by the measuring session, 2026-12-02); The build-slot line moves to 6.0; reading only builder-caused waits waits on a live holder census (470 T65, decided by its builder, 2026-12-02)
  - The direct route lands over a batch awaiting its fix-up; the fix-up is folded, not waited for (decided 2026-12-02, 468 T61)
  - For the process reviewer: kinds of new task, counted apart - four examples, the reviewer's own categories (the GM, 2026-12-05)
- [part-6.md](process-decisions/part-6.md): The stepped builder count bounds the trees held, at the handout (470 T66, decided by its builder, 2026-12-02); make hooks-changed keeps a shared module's direct readers; the closure is declined (467 T49, decided by its builder, 2026-12-02); The workspace coverage build stays at -j 10: it costs no wall time and fits a wide slot (470 T51, decided by its builder, 2026-12-02); The workspace coverage build takes one wide slot, not both (470 T76, decided by its builder, 2026-12-03); The handout's memory line moves to 0.7 of the cap (470 T69, decided by its builder, 2026-12-02); No compile runs outside the build slots; the tree-level memory lines are not the throughput lever (470 T100, decided by its builder, 2026-12-04); An informational lane line wakes no wait; it saves wakes, not bytes (468 T129, measured by its fix-up r187, 2026-12-03); An owed item is named only once it is due: 78,758 owed bytes and 8 held Stops in 2 h became 890 and none (468 T116, 2026-12-03); The measurements saved before the push's measurement check, each with its decision (474 T30, backfilled 2026-12-02)
  - 2026-11-25 (one commit, 9d1a6f58b7: the session's measurements kept so a fresh container can pick up)
- [part-7.md](process-decisions/part-7.md): The measurements saved before the push's measurement check, each with its decision (474 T30, backfilled 2026-12-02) (continued)
  - 2026-11-26
  - 2026-11-27
  - 2026-11-28
  - 2026-11-29
  - 2026-11-30
  - 2026-12-01 and 2026-12-02
- [part-8.md](process-decisions/part-8.md): The measurements saved before the push's measurement check, each with its decision (474 T30, backfilled 2026-12-02) (continued); Round two runs unattended under fixed stop rules (the GM, 2026-12-03); The builder cap stays at 4 though 470 T48's step trigger is met (the session, 2026-12-03); Round two passed; the rest runs, its stop rule read as filed-and-open (the session, 2026-12-03 ~15:30Z); The lane's cover step costs compile, not the slot; four families into one build is the lever (472 T25, measured by its builder, 2026-12-03); The held follow-ups: the fixes, the defects, the trial and the measurements released (the GM, 2026-12-03, 468#1); Every launch puts what never changes first and what changes last, for the prompt cache (the GM, 2026-12-04); The 5-builder trial, judged on task throughput alone (the GM, 2026-12-04)
  - 2026-12-03
  - 2026-12-04
  - 2026-12-05
  - 2026-12-07
- [part-9.md](process-decisions/part-9.md): The prompt cache, measured (2026-12-04, a reader agent; scratchpad cache-headless-vs-subagent.md); How a shakedown run is measured (the GM, 2026-12-05); Validation skips the hook tests when no hook changed (the GM, 2026-12-05); Validation re-runs only what the fix-up touched (the GM, 2026-12-05); One repair builder for promotion's ejected commits (the GM, 2026-12-05); The two stages are PROMOTION and VALIDATION; "land" stays generic (the GM, 2026-12-05); The tooling run before the process reviewer and the Rust port, under stop rules (the GM, 2026-12-04, 470#0)
- [part-10.md](process-decisions/part-10.md): The host's io is reported, not deciding; its owed steps given back (470 T119, from 470 T118's measurement, 2026-12-05); A tier review's edge finding is carried as a task, not fixed in place (a prose one fixed in place while its guard reads tripped) - a trial (468 T165, the GM, 2026-12-05); Validation's lint goes back to the small lane (468 T231, measured by its builder, 2026-12-06); The hooks and guards run develop's copy, main's the fallback (477 T45, the GM 2026-12-07; candidate ident HOOK_AND_GUARD_BRANCH, 479); The guard table's process idents counted before any is written (481 T02, spec FR-004 and SC-003, plan D10 and D11, 2026-12-07); Every Rust test timed; three levers filed, the fast-test tier left for the GM (477 T624, measured by its builder, 2026-12-16); Lane `runner::run` after its refactor: builds, not tests, now fill the tier (491 T10, measured by its builder, 2026-12-26)
