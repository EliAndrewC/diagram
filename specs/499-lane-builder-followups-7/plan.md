# Implementation Plan: feature 499

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/02-t05-to-t03.md`
- `plan/03-t07-to-t11.md`
- `plan/04-t12-to-t16.md`
- `plan/05-t17-to-t14.md`
- `plan/06-t18-to-t19.md`
- `plan/07-t21-to-t23.md`
- `plan/08-t24-to-t25.md`
- `plan/09-t26-to-t29.md`
- `plan/23-t62-to-t64.md`
- `plan/24-t55.md`
- `plan/25-t65-to-t69.md`
- `plan/26-t68.md`
- `plan/27-t73-to-t75.md`
- `plan/28-t79-to-t76.md`
- `plan/29-t80-to-t81.md`
- `plan/30-t82-to-t84.md`
- `plan/32-t87-to-t89.md`
- `plan/33-t93-to-t90.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T82 repair r711 (snapshot check-3863 red in rust/gate/crates/checks test: a dead link in the reviewer notes)

- **Approach**: `every_relative_md_link_under_docs_and_pool_resolves` failed on `docs/process/reviewer-notes.md:41`, which links
  `reviewer-notes/part-21.md`. 97a933c358, an arbiter ruling's own filing (T82's), carried that index line and not the part.
  **The cause**, two faults together. On 2026-12-24 at 14:26:15Z the session's script had written the new part and then the index line,
  and had not yet committed. (1) The ruling's filing went by `make file-staged`'s `MSG=` and `FILES=` door, which commits every kept file standing changed, so it took the session's edits in the middle of their writing. (2) That door lists
  tracked changes, and of the untracked files takes only a report's and a review ledger month's, so it left `part-21.md`. Fault 2 alone
  gives the same red whenever a filing with no `FILES=` follows a newly opened part. The part itself reached `staging` a minute later
  (9296b8daf6), so the line put back resolves now.
  **The fix**: the ejected index line stands again. `arbiter/filed.rs` commits the ruling's row alone (`git commit --only`, under the
  tree's commit lock) and files with `COMMITTED=1`, as `make task-add`'s at-once filing does. `file_staged.rs`'s `committed` also takes an
  untracked file under `docs/` that `l7r_paths::coordinator` lists as kept (`new_kept`).
  **Every other site**: observed 2026-12-24, method: `git grep '"--file-staged"' -- rust` read for the tools that run the filing. There
  are two, this one and `lane_dispatch`'s `review/at_once.rs`, which commits its own text alone already. Of the kept list's
  directories under `docs/`, the notes' parts, the trials' paragraphs and the trials' run figures are the ones a new file opens in, and one rule takes all three.

### T82 Approach (checklist part A)

1. **The goal, in the world.** A filing onto `staging` holds a new notes part together with the line that links it, and a tool's filing holds only what the tool wrote.
2. **The constraints.** `COORDINATOR_ONLY_ORCHESTRATES.filings_own_files`: an agent's draft is never swept in. T82's own goal: a ruling's row is filed at once.
3. **Where each comes from.** O: the gate's output (`check-3863.log`), the file lists of 97a933c358 and 9296b8daf6 and the session's script in its transcript.
4. **Do they describe the world here?** Yes: 97a933c358 holds the index line, the request's section and the ruling's row; 9296b8daf6 holds the part and the ledger row.
5. **The order.** At once: the ejected line is off `staging` until this lands.
6. **The exits.** Green: the new tests and the crates' tests pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/checks rust/gate/crates/arbiter rust/gate/crates/land_filing"` green, with `a_ruling_s_commit_leaves_the_session_s_half_made_edits`, `a_row_not_committed_is_said_and_not_filed` and `a_filing_takes_a_new_kept_file_under_docs_with_the_page_that_links_it`.
10. **Before moving a constant.** N/A.
11. **Before fitting things into room.** N/A.
12. **Before any fix.** It breaks a check: the correctness tier's test of the `checks` crate.

- Decision: this replaces T82's decision that a ruling files through the `MSG=` and `FILES=` door and so commits the session's other kept files too. It was taken because the arbiter crate reaches no commit-alone helper; `git commit --only` of one whole file needs none.
- Decision: a ruling whose commit fails names the `MSG=` and `FILES=` command, and one committed but not filed names `COMMITTED=1`, since each is what then works.
- Decision: a new kept file under `specs/` (a `request.md`, a `tasks.md`) is still left for `FILES=`, because it may be the draft of a feature an agent is writing.
- Decision: a hand `make file-staged MSG=` still commits every tracked kept file standing changed. That is its purpose, and the session that runs it knows what it is writing.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T91 to T43 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
