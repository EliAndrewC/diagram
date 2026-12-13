# `rust/gate/crates/plan/` - the `plan` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `plan` | `l7r-gate plan <verb>`: sections and blocks, what a plan owes, a verdict, the review bundle (the `ask:` rulings it cites `bundle/rulings.rs`, T169; what its blocks cite and where each id is read - a task's decision from that task's section - `bundle/cited.rs`, 461 T68), the approach gate (its `withdraw`, `make approach-withdraw`: a part B owing a misfiled ruling charged removed by feature, task and trigger, `APPROACH_WHY` recorded, refused where the ruling's `tasks` name the task or it is the feature's hour ruling, `approach.rs`'s `stands`, 461 T87), the engine-edit question (T066); | core, tree |
|  | `tick_gate`, `approach_refusal`, `archive_finished` and `section_wording_only`, which the tick asks in process (T131; `scripts/plan_door.py`, Python's door, left with it, the door's two verbs left `bypass-record`, `plan-gate.sh`'s, and `active-task`, the review-round guard's). `plan::cli` takes the claims tool as a `&dyn Fn` the binary hands in (the claims read the plan's); |  |
|  | `template` (`make task-add`'s section and red exit, which the approach gate and the lint read in process, T135; `without_stub`, the one stub test, 451 T307 part 2); |  |
|  | `inside` (451 T307 part 2: a task built inside another's section - the `Built here:` line, its host found in plan.md or plan-done.md, `built_inside_box` the box's form, which `status/scope.rs`'s `scope_of` exempts as a withdrawal's, and `make decide`'s `BuiltHere` finding); |  |
|  | `lint/deferral.rs` and `defer.rs` (451 T17: a found-and-left deferral without its reason, filed task and order, or naming no open task, refused at `make decide` and `make plan-delta`, escape `DEFER_FORM_OK` recorded by the tool) |  |
|  | `split.rs`'s `request` (`plan request-split`, `make request-split`, 477 T294): a request.md past the bar cut into `request/` parts by `l7r_shared::speckit::archive::request`, each part named with its bytes; the GM-quote lint rules read the whole request, parts too |  |
|  | `status/scope.rs`'s `cited_scope` and `status.rs`'s `tick_held` (477 T311): a tick asks its own section, the ticked sections it cites and the shared blocks holding a `D<n>` it cites; the rest of 451 T84's scope is named on the passing tick, unasked |  |
|  | `status/scope.rs`'s `push_scope` and `task.rs`'s `range_base` (477 T317): a push asks what it lands (each task it ticks, as a tick's scope) and what it changes or removes (a ticked task's section, a block outside every task's section), read against its range's base; no base read, 451 T84's whole scope |  |
|  | `bundle/other_requests.rs` (477 T414): another feature's request a reviewed block or task line cites (`483 request.md`, `483's request.md`, `specs/483-<name>/request.md`) carried whole in the plan review's bundle as `request-<n>.md`, named in its MANIFEST |  |
|  | `history.rs` and `lint.rs`'s `place` (477 T331): History reads each version as the whole plan at its commit, its `plan/` parts too (`plan_parts::full_with`), over the commits that changed plan.md or a part (the index format 2); a lint finding is placed by its own file and line (`plan_parts::place_with`), a part's `plan/<part>.md:<line>` |  |
|  | `procedure.rs` and `procedure/close.rs` (485 T04, plan D5, D6): a task whose `[procedure: <name>]` file says `replaces: plan review` is judged on its close-out row (`"as": "procedure"`) - `status.rs`'s `finish` holds it in a tick's or push's scope (`procedure-close-owed`) and owes none of its own blocks, `delta_keys` bundles none, `plan decided` and `make decide` answer it by the row; `make procedure-close` checks its evidence and writes the row |  |
|  | `procedure/close/scope.rs` (485 T04, plan D6): the close-out's diff held to the opening check's scope - the task's hand-in refs' commits, each file in the ident's directory or a make target's record by path, else declared or citing and changing comment lines alone |  |
