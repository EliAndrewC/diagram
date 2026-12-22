<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/04-t11-to-t12.md`
- `plan/05-t13-to-t15.md`
- `plan/07-t21-to-t23.md`
- `plan/08-t22-to-t26.md`
- `plan/09-t24-to-t29.md`
- `plan/10-t31-to-t19.md`
- `plan/11-t35-to-t33.md`
- `plan/12-t37-to-t36.md`
- `plan/13-t38.md`
- `plan/15-t43-to-t40.md`
- `plan/16-t46-to-t48.md`
- `plan/17-t49-to-t50.md`
- `plan/18-t52-to-t59.md`
- `plan/19-t60-to-t61.md`
- `plan/20-t62-to-t65.md`
- `plan/21-t56-to-t64.md`
- `plan/22-t66-to-t68.md`
- `plan/23-t69-to-t71.md`
- `plan/24-t72-to-t73.md`
- `plan/25-t74-to-t75.md`
- `plan/26-t76-to-t84.md`
- `plan/27-t85-to-t78.md`
- `plan/28-t86-to-t90.md`
- `plan/29-t81.md`
- `plan/30-t88-to-t91.md`
- `plan/31-t92-to-t94.md`
- `plan/32-t96-to-t95.md`
- `plan/33-t97-to-t98.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T91 repair r693 (a flow test of 501 T68's whose stand-in builder ended at a moment of its own)

T91's own section is archived (`archive/plan-done/031-T91-T91.md`); its copy the eject left open here is taken out. Its code is unchanged.

- **Cause**: `flow/tests/stopped.rs` (501 T68) asks two sweeps of the lane's runner in a row, and that the second sends nothing. Its
  stand-in builder was a bare `cat`, which ends as soon as it has read its prompt. While it lives its tree has no room for another task;
  once it is gone the tree stands idle and the runner gives its place to the next listed task, 900 T02, as 501 T09 says it should. Where
  it lived through the first sweep and was gone by the second, the second sent T02 and the test failed, as in check-3580.
- **T91 had no part in it**: the test runs none of the hand-in's code. T91's change to the lane crate brought the crate's tests to that run.
- **How it was read**: the test's own log printed, 2026-12-22. With `cat` the first sweep had sent T01 and T02 both; with a stand-in
  held alive neither sweep sent T02. The red is the case between the two.
- **Built**: the stand-in works until the test tells it to end, or its directory is gone. The test then asks both halves: while the builder
  is at work the next sweep sends nothing; once it has ended, its end not read yet, T01 is still not briefed twice and T02 is.
- **The other sites**: the lane crates' tests with a stand-in that ends by itself, listed by `git grep`, 2026-12-22 (`last_check.rs`,
  `restart.rs`, `run/tests.rs`, `run/tests/resume.rs`, `run/tests/resume/restart.rs`, `run/tests/retry.rs`). In none can the
  runner give a freed place to a second task: they list one task, or name each pick themselves, so none has this race.
- **Tests**: the test itself; no code but the test's is changed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T91 Approach (repair r693, checklist part A)

1. **The goal, in the world.** T91's turns reach `develop`, and no later change is ejected for this test's timing.
2. **The constraints.** A stopped task is briefed again once (501 T68); an idle held tree gives its place to the next task (501 T09).
3. **Where each comes from.** O: the red's output, `/diagram/.git/l7r-lane/attempts/check-3580.log`, and the test's log as above.
4. **Do they describe the world here?** Yes: the failing line is the second sweep's, and both orders were run in this tree.
5. **The order.** After T97, which this tree hands in first.
6. **The exits.** Green: `make builder-checks` over `lane` and `land_hand_in`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The test passes whichever moment its builder ends, since the test names that moment.
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks the correctness tier, which ejected T91.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
