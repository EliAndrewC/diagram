<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/04-t11-to-t12.md`
- `plan/05-t13-to-t15.md`
- `plan/07-t21-to-t23.md`
- `plan/08-t22-to-t26.md`
- `plan/09-t24-to-t29.md`
- `plan/10-t31-to-t19.md`
- `plan/11-t35-to-t33.md`
- `plan/12-t37-to-t36.md`
- `plan/15-t43-to-t40.md`
- `plan/16-t46-to-t48.md`
- `plan/17-t49-to-t50.md`
- `plan/18-t52-to-t59.md`
- `plan/19-t60-to-t61.md`
- `plan/20-t62-to-t65.md`
- `plan/21-t56-to-t64.md`
- `plan/22-t66-to-t68.md`
- `plan/23-t69-to-t71.md`
- `plan/25-t74-to-t75.md`
- `plan/26-t76-to-t84.md`
- `plan/27-t85-to-t78.md`
- `plan/28-t86-to-t90.md`
- `plan/29-t81.md`
- `plan/30-t88-to-t91.md`
- `plan/32-t96-to-t95.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T91 to T45 moved to plan-done.md, 2026-12-23 (feature 375 FR-044) -->

### T96 (the procedures' verbs out of the `plan` crate, 501 T90's third split)

- **Approach**: the cut T90 named, built: `procedure-close`, `procedure-take` and `procedure-apply` with their tests are the crate
  `rust/gate/crates/plan_procedure` (4.2k lines), above `plan` (24.2k left), measured 2026-12-22 (wc -l). `land_hand_in`,
  `task_brief` and the program `l7r-gate-rest` build on it, and no other crate directly.
- **Weighed before it was built**: T90's `replay.py` run again at `7694d380ca` over the 707 commits to `rust/` since 2026-12-15 09:23
  -0500, 89 of them to `plan`: 6.26M lines a week not recompiled, a commit to either crate rebuilding 243.1k lines against 286.1k,
  16 crates built on the verbs against 35 on `plan`, measured 2026-12-22 (replay.py, its cut of `reviews` left out, as T93 built it).
- **Off the task line's size**: the line asks for crates of about 10-20k. `plan` stays at 24.2k, because parting the bundle, the
  record and the approach gate from it as well adds only 1.11M lines to the 6.26M, measured 2026-12-22 (replay.py). T90's ranking, which the line defers to, cuts here.
- **The command line**: `procedure::cli` answers its three verbs and hands every other to `plan::cli`, and the program calls it for
  `l7r-gate plan`. T90 had the whole command line go up; only the three arms did, because the rest call `plan`'s private parts and
  read none of the verbs. No verb, message or exit changed; the usage line, `plan`'s, still names all three.
- **What `plan` opens for them**: the record's file name (`RECORD`), the row's `as` word (`PROCEDURE_ROW`) and `procedure_of`, the
  procedure a task runs in the plan review's place, which `replaces_review` now reads too. What judges a task by the row
  (`procedure.rs`) stays, being read inside the knot.
- **Tests moved with their code**: the three verbs' whole. The scratch repository they are run in is written again in the new
  crate's `tests.rs`, because a `testkit` feature on `plan` would have to be named by every crate built on it
  (451 T325). One new test: a verb of the plan gate's reaches it, and a word no crate answers gets the usage naming the three.
- **What moved with them**: the declared read `scripts/take-tip.sh` and the `l7r_queue` dependency leave `plan`, neither used by what
  is left. The ledger readers' list, the ident's list, the audit entry's command and the crates' notes name the new paths.

### T96 Approach (checklist part A)

1. **The goal, in the world.** A commit to a close-out verb no longer rebuilds every crate built on `plan`.
2. **The constraints.** The task line: T90's cut, one hand-in, a directory name no other crate has, tests moved with their code.
3. **Where each comes from.** G: the GM's words of 2026-12-22. O: T90's ranking, and 499 T38's and T99's coverage reds.
4. **Do they describe the world here?** The replay was run again on this tree's base before the hand-in and names the cut still.
5. **The order.** After T90, and after 501 T89, whose sweep takes the builds a crate's added dependency leaves dead (in this base).
6. **The exits.** Green: the changed crates' tests, and those built on them compiled. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks` green over the crates changed.
10. **Before moving a constant.** `RULINGS`, `RUNS` and `CLOSE_OUT` move file, their values unchanged.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a fix: a structural change, no behavior moved.

**Found and left?** none.

**Performance work?** yes: fewer crates rebuilt a commit. No engine speed is touched.

**Decided by a measurement?** Yes: the cut built as T90 ranked it, the further parting declined.
`docs/process/audits/declined-rust-compile-levers.md` ("The `plan` cut is built") records it.

