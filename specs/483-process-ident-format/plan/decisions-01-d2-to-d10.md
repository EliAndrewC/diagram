<!-- Part 1 of specs/483-process-ident-format/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

**D2 - the layout, read from the files (US3 scenarios 1-3).** In `ident.rs`, a directory holding `decision.md` and neither `CLAUDE.md` nor `why.md` is old (`decision.md`, `ident.json`, `history.md` required); one holding `CLAUDE.md` and `why.md` and no `decision.md` is new (`CLAUDE.md`, `ident.json`, `why.md`, `history.md` required); any other set is refused, the message naming both layouts' files. The optional files are unchanged; the refusal of an unknown file name admits `CLAUDE.md` and `why.md` only in the new layout. The plan's choice: the layout is read from the files present, no field in ident.json, so no old ident's files change.
Amended 2026-12-09 (spec FR-018, US5 scenario 10): the new layout requires `measurements/` too, holding at least one run, a
directory under `measurements/results/` (US5 scenario 11), and its
ident.json's `self_assessment` a list, a `{"none": ...}` refused; the old layout's rules are unchanged.

**D5 - the summary and its check (US2 scenarios 1, 2 and 5).** `cite.rs`'s `Citation` gains the words after its names (`summary`, none where the line ends at the names), the text after ` - `, trimmed, and for HTML the text before `-->`. In `checks`, a new file `process_idents/summary.rs`: ident.json's `summary`, where present, is a string of one line, not empty, at most 120 characters (the spec's GUESS) and holding no `-->` (FR-006); every citation naming an ident with a summary names that ident alone and carries the summary word for word, or is refused with the line to paste (the citation's own comment marker, the ident, ` - `, the summary) and `make process-cite IDENT=<IDENT>` (D6); a new-layout ident with a summary has it in CLAUDE.md's first line, which the pilot writes as `# <IDENT> - <summary>` (the plan's choice: the card's heading, in the citation's form). Amended
2026-12-09 (spec US5 scenario 3, FR-018): the first line is the summary alone, a plain line with no `#` and no ident (the plan's
choice, the simpler form), and the refusal's line to paste is the summary. An ident with no summary passes as today (US2's named exception). A known risk, not a new rule: clippy's `doc_markdown` fix quotes a snake_case or CamelCase word in a Rust doc comment, so a summary holding one is broken by `make lint-fix`; the pilot's summary holds none (T03).

**D6 - the rewrite target (FR-008; the spec leaves its name to the plan).** `make process-cite IDENT=<IDENT>`, running `l7r-gate.sh check process-idents --cite <IDENT> <root>`, a mode beside `--view` and `--owed` (the plan's choice, the simpler route: the reader and the check are already there). For each citation of the ident, from `cite::read`: a line naming it alone has its words after `PROCESS:` replaced by the ident, kept bare or backticked as found, ` - ` and the summary (for HTML, then ` -->`); a line naming several has a new line inserted above it, same indent and marker, carrying the ident and its summary, and the ident taken out of the old line's list (US2 scenario 4: the first line carries the summary, the second the rest, bare). A line already right is left, so a second run changes nothing. An ident with no summary exits 2 naming the field. The root `Makefile` is HELD.

**D9 - the pilot revised (spec US5, FR-012 to FR-016, FR-019).** After D10's task, in `docs/process/COORDINATOR_ONLY_ORCHESTRATES/`
and `specs/483-process-ident-format/pilot.md`, from the 2026-12-08 pilot's files. CLAUDE.md: the summary as its first line, then
the rule, enforced by, (h), escape and trigger as now, less "A promise to do better ..." and the "Files here" index. why.md:
rewritten, not trimmed, opening with why the rule exists and why it is built as a guard of these parts; each part's reason in a
line or two, an incident named only as the reason for a choice; one origin line naming 461 T129 and the other tasks that shaped a
part (461 T148, T255, T260, 464 T84, 477 T273 among them), and 461 T148's build and 461 T92's open watch from results.md's
"Where the open parts live" named there or in history.md (US5 scenario 11); no title, preface, "Where the GM's words are", per-incident sections or
"Kept elsewhere". history.md: rewritten, its changelog entries dropped; one heading per decision, `## <the decision> (<date>,
<feature> T<n>)`, then what was weighed, the choice and why with its figures (for example 461 T129's replay, 817 calls with 110
refused, observed 2026-11-28, method: why.md; 461 T148's 4 single-file git writes and 37 merges, observed 2026-11-29, method: why.md; the GUESS values `PERMIT_SECONDS`, `ONE_LINE_COMMANDS`, `SMALL_LINES`
and `SMALL_BYTES`, each a choice taken with no figure, said so), and what would reopen it; no title and no "Append-only" line.
ident.json, done in T06 so the tree passes D2's amended refusal: `self_assessment` becomes `[{"kind": "tool", "what": "make guard-log GUARD=coordinator counts each event since
2026-11-28, recorded under measurements/results/"}]`, and its first run is written in `measurements/results/<YYYY-MM-DDTHH-MM-SSZ>/`
(US5 scenario 11, UTC), the commands as run and the counts by event, data only.
measurements/ (US5 scenarios 11 and 12), in T07: `measurements/2026-11-29/461-t92-t148/` moved by `git mv` to
`measurements/results/2026-11-29T17-29-52Z/`, its `git-writes.py` to `measurements/`; its results.md cut to the run's data, each
other block placed as scenario 11 says; history.md's run index, after its entries, a line a run with its conclusion in a clause, in place of
a `measurements.jsonl` (the pilot has none; the rollout moves the others' rows, US5 scenario 11); `measurements/CLAUDE.md`, a line
or two (the spec's GUESS, a knob) each for `git-writes.py` and `make guard-log`: what it is, the command as run, the command to run again.
pilot.md: its "The new layout" section rewritten to the revised files, and a section listing each block of the 2026-12-08 files
as kept, rewritten or cut, with a cut one's note of the GM and its place (FR-019), results.md's blocks among them, and the
measurements layout of US5 scenario 11 written once; the five "Kept elsewhere" items (observed 2026-12-09, method: why.md counted) and their
reasons stay in its outside-items section. The citation in `rust/guard/src/guards/coordinator_hooks.rs` does not change (the
summary does not). CLAUDE.md's, why.md's and history.md's byte counts before and after are given in pilot.md, as a report, not a bar.

**D10 - the references file (spec FR-017, US5 scenario 8).** `docs/process/<IDENT>/refs.json` (its name the plan's choice),
written by `make process-refs IDENT=<IDENT>`, running `l7r-gate.sh check process-idents --refs <IDENT> <root>`, a mode beside
`--view`, `--owed` and `--cite` (as D6's). It holds `citations`, from `cite::read`, each its file and citation with no line
number (the plan's choice: an edit above a citation leaves it fresh); `named_by`, each tracked file outside the directory naming
the ident (`git grep -l -w`); and `names`, each tracked path its own files name, kept where `git ls-files` holds it, and each
feature and task id, matched as `<three digits> T<digits>` (the plan's choice), each with the file naming it. Each list sorted,
no date or sha, refs.json left out of its own scan, so a second run writes the same bytes. check-process-idents assembles it so
on each run and refuses a new-layout ident whose refs.json is missing or differs, naming the make command (as `derived_quick.rs`
does). An old-layout ident needs none and the target exits 2 on one (US5 scenario 8's EXCEPTION, FR-001), or on no directory.
The root `Makefile` is HELD.

