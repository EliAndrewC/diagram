# 516-lane-builder-followups-11 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-23 -->
### T26 (a plan command waited in the launcher: 49 kept builds compared one by one, and a tree at staging refused all of them)

- **Approach**: `scripts/hooks/lib/tool-source.sh` alone. (1) `tools_may`, new, reads the object ids of every kept build's sources in one
  `git cat-file` process and names the builds that may match; `tools_same` and `tools_beside` run `git diff` on those alone. (2) `tools_beside`
  takes a builder's HEAD that staging holds, as it took one that develop holds. No Rust moves, and the gate's own lint stays as it is.
- **The cause** (observed 2026-12-23, method: a shell trace of the launcher in the pool tree b7, with `make decide` timed around it). The task
  line's first suspect is half of it. (a) Each call ran one `git diff` for each kept build, up to four times over: 196 diffs, 20.3 s of one call (measured 2026-12-23 (the shell trace)). The kept
  builds had grown to 49. (b) Trees are handed out at staging's tip, while the kept-build rule of 489 T65 asks for a commit of develop, so
  a tree with no edit stood in line for a compiler token: the first `make decide` was stopped at 10 minutes, still waiting (measured 2026-12-23 (timed in b7)). The gate's own
  work, on a ready build, is 1.3 to 2.3 s (measured 2026-12-23 (timed in b7)).
- **Every site of the cause** (method: `git grep` of `diff --quiet` and of the kept builds' listing in `scripts/`): the loops over kept builds in
  `tools_same` and `tools_beside`, both changed, which every `l7r-gate` and `l7r-rust` call of a pool tree goes through, the light trees'
  too. The loop in `tool-refresh.sh` runs in the detached refresh, where no builder waits, and is left. The ask for a develop commit stood in
  `tools_beside` alone; `process-refs`, the other paperwork commands and `l7r-rust` gain from it too.
- **Kept as it was**: a tree that edited the command's own crates (plan, checks), the dispatch or a workspace file still builds its own, since a
  verdict comes from the code it judges (451 T41); so does a HEAD neither branch holds. The bound of ruling `ask:t65-t66-kept-tool-build`, the
  own crate judged by its own code, is not moved: what changes is which branch may hold the commit.
- **The filter cannot serve a wrong build**: `tools_may` only leaves builds out. Each one it names is still held against the tree by the same `git diff` as
  before, and where its one answer comes back short it names every build.
- **Tests**: `tests/hooks/test-l7r-gate.6.sh`, its last section, run with the code. A tree at staging is served staging's build. Where staging's tip has no
  build, the older build HEAD holds answers. With the plan crate edited, the tree builds its own. An uncommitted edit, or an uncommitted removal, that
  brings a tree back to a kept build's sources is served that build. A tree that matches no kept build asks no `git diff` of any.

### T26 Approach (checklist part A)

1. **The goal, in the world.** A builder's `make decide` or `make plan-delta` answers in seconds.
2. **The constraints.** 451 T41 (a verdict from the code it judges), the ruling `ask:t65-t66-kept-tool-build`; the plan review stays with the builder.
3. **Where each comes from.** G: RN-243, the task line. O: the trace above.
4. **Do they describe the world here?** Yes: traced and timed in a pool tree on the busy host, 2026-12-23.
5. **The order.** After nothing; 516 T21 asks about `builder-checks` and is not touched.
6. **The exits.** Green: the calls answer in seconds, timed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: two causes, each removed.
8. **The budget.** One landing.
9. **Done, measured.** `make decide` through its full wrapper: 14 calls, 1.6 to 6.8 s, median 3.7, and `make plan-delta`: 5 calls, 2.0 to
   2.6 s, and three calls before those took 13 to 31 s with under 2 s of CPU, where no wait in the tool was found and the disk was under pressure,
   the likely cause and not a shown one (measured 2026-12-23 (timed in the pool tree b7)).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The finding: builders wait 620 min a day on commands that read text (measured 2026-12-23 (the task line's own count of the transcripts)).

**Found and left?** none

**Performance work?** yes: the builders' loop (tooling, no engine stage).

**Decided by a measurement?** Adopted, in `docs/process/audits/build-slot/part-7.md`, the figures in its text; no results file saved.

### T26 Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** In the launcher, `scripts/gates/l7r-gate.sh`, before the gate starts: the compare with the kept builds, then the wait for a build.
2. **Removes work, or only moves it?** Removes it: up to 196 git processes become a few, and a build is not made at all.
3. **What do you expect it to save, and why?** Up to 20 s of a call (measured 2026-12-23 (the shell trace)) where no kept build matches, and the whole build where the tree stands at staging
   with the plan and checks crates unedited.
4. **How does the work grow with the settlement?** n/a; it grew with the number of kept builds, and now barely does.
5. **What did the before and after show, and under what conditions?** One look over the kept builds, old and new in turn, load 36 to 45, measured 2026-12-23 (timed in the pool tree b7): 4.6, 4.6 and 2.5 s
   against 0.6, 0.6 and 0.3 s with a gate file edited, and 2.8 and 4.2 s against 0.2 and 2.3 s with none.
6. **Did any map move, and does it still keep the research?** No map code is touched.
7. **What was decided, and where is it recorded?** Adopted: `docs/process/audits/build-slot/part-7.md`.
