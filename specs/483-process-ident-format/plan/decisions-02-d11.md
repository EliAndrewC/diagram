<!-- Part 2 of specs/483-process-ident-format/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

**D11 - the pilot revised to the second review (spec US6, FR-020 to FR-023; T11).** Supersedes D9's run index and why.md origin
line (D9 stands elsewhere); adds to D2's new-layout refusals and D10's lists. One task: the check first, red-green, then the pilot's files and code,
then pilot.md.
The check, a new `process_idents/rules.rs`: a new-layout CLAUDE.md's rules are its list lines opening `` - `<name>`: ``, the name
matching `[a-z][a-z0-9_]*`; a name twice, a list line opening `- (<one letter>)`, or a list line opening `` - `<name>`: `` whose
name does not match `[a-z][a-z0-9_]*`, is refused.
`git grep -n -o -E '<IDENT>\.[a-z][a-z0-9_]*'` over tracked files (as `named_by`'s) gives a new-layout ident's rule references;
one naming no rule of it, or inside its own directory but refs.json, is refused. An old-layout ident's name is not scanned (US6
scenario 7's exception). refs.json gains `rules`, each reference outside the directory as its file and `DECISION.rule`, sorted, no line.
A `PROCESS: <IDENT>.<rule>` line (US6 scenario 6) is the ident's citation to `cite::read` and D5 (its "names that ident
alone" admits it) and a rule reference as above; D6 keeps the `.<rule>`.
history.md: D9's heading; the body US6 scenarios 1 and 2's bold-labeled bullets, each run nested under Measurements.
`results/2026-11-29T17-29-52Z/` goes under "Git writes: none, some, or all of them", `results/2026-12-09T15-33-17Z/` under the guard's first entry, not yet weighed (483 T10); "Measurement runs" goes.
why.md: the guard-not-note opening, each reason that would stand unchanged in another guarded ident's why.md, every
`<feature> T<n>` id and the Origin and tests lines go; a rule is named bare.
CLAUDE.md: (a) to (h) become `spec_and_plan_writes` and, the plan's names, `code_writes`, `carries`, `other_writes`,
`log_scripts`, `unbriefed_edits`, `scratchpad_reads`, `small_doc_edits`; the clone phrases name the coordinator's tree, as do
why.md and history.md's Taken and Reopens bullets. Code: `coordinator_hooks.rs` and its modules (HELD, `make guard-edit`) write
`COORDINATOR_ONLY_ORCHESTRATES.<name>` for each letter; `make process-refs` reruns.
pilot.md: "The new layout" rewritten, a section listing each 2026-12-10 note with its change, the no-ids choice as the session's
answer for his reading, and the rollout's clone-era watch.

