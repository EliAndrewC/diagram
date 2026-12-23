## 2026-08-30: corrected, not refused (feature 164 FR-004, SC-002)

- **Weighed**: the hook refusing an edit that held a dash or a British spelling, as it had, or making the substitution
  itself; and whether the GM's verbatim `specs/*/request.md` takes the correction too. The GM's question after feature 162
  (164's `request.md`) asked which refusals could instead rewrite.
- **Taken**: `corrected_not_refused`, `hyphens_only` and `american_spellings` (`why.md`), the British verb spelling of
  "practice" and the archaic territory word in the list too (164 spec-fidelity rounds 2 and 3). `gm_words_reported`: the
  request files keep the refusal (164 SC-002).
- **Rejected**: carving the verb spelling out as a judgment call (164's first draft): the project gives one spelling for noun
  and verb, so the substitution is as mechanical as the rest.
- **Rejected**: correcting the GM's request files: they are the authority for every spec, so a person decides (164
  spec-fidelity round 1).
- **Reopens**: a correction of text that was right in over 1 of the last 100 landed tasks that wrote prose (a GUESS).

## 2026-09-06: a quotation keeps its spelling (the GM 2026-09-06, `specs/503-top-level-tidy/rulings-2026-09-06.md`)

- **Weighed**: correcting every word of a written text, or holding quotations out. The GM's ruling of 2026-09-06, recorded in
  `specs/503-top-level-tidy/rulings-2026-09-06.md` ("A reference QUOTES the passage it rests on"), says the house style must not edit other
  people's quotes.
- **Taken**: `quotations_held` (`why.md`): 「」, curly quotes, `<q>`, `<blockquote>` and the code span held in every file;
  the straight-quoted span in prose files alone.

## 2026-09-13: Bash writes and the delta check (feature 236 FR-007 to FR-008c, D2, D7, D8)

- **Weighed**: the first version of 236 warned on every Bash payload that held a British word; the GM's ruling on D2 (236's
  `request.md`, 2026-09-13) asked for a warning on the sed shape and a correction of every other shape. Correcting a word a
  command only names was priced first by replaying fourteen days of real commands (236 research R10: 552 commands held a
  British spelling or a forbidden dash, 352 a spelling and 200 a dash alone).
- **Taken**: `bash_corrected`, `fix_warned`, `names_left` and `outside_left` (`why.md`), the both-spellings command read as
  the sed shape in another language (236 D9); the write's landing read by the main-tree guard's walk (236 D11).
- **Taken**: `delta_fails_quick` (`why.md`): the delta and every untracked file, the hook's own table, exemptions from the
  whole file (FR-008a), a moved line passed (FR-008b, D7), a phase of `make quick` (FR-008c). `exemption_replayed`: an
  exemption change replayed through the frozen window by `make hookbench`.
- **Taken**: `rule_files_exempt` widened to the fixtures, in the hook and the check alike (236 D8, the GM's ruling on it in
  236's `request.md`; `why.md`).
- **Rejected**: warning on every Bash payload: the GM ruled for correcting the shapes that are not a fix.
- **Rejected**: scanning the whole tree in the delta check: the pre-existing lines (192 in 83 files then, 236 research R4)
  are other changes' text; the scan reads what this change wrote.
- **Rejected**: a pytest test for the scan (FR-008c): selected by changed code, a scan whose own code never changes would
  sit unexecuted through the edits it exists to catch.
- **Measurements**: house-style firings 2026-08-30 to 2026-12-02 (`docs/process/audits/guards-text-and-commit-form.md`,
  `make audit`): rewrote 377, warned 217, blocked 1.

## 2026-09-27: a proper name passes the delta check (feature 267, commit 2ac8a7aa6c)

- **Weighed**: a source write-up naming its compiler was reported as a British spelling; the check could Americanize every
  hit, or pass a word that stands inside a proper name.
- **Taken**: `delta_fails_quick` passes a word with a capitalized word on each side (`why.md`); both neighbors are asked,
  so a sentence opening on a British word is still reported. No task id records it; the commit's message and the function's
  docstring then (`inside_a_name`) hold the reason.

## 2026-10-21: a reply heredoc landing outside is a quotation (feature 405 T109)

- **Weighed**: the hook rewrote a checker's words inside REPLY files written by heredoc for `make claims-checked`; the reply
  could stay a correctable write, or be held as the quotation it is.
- **Taken**: `names_left` holds whole the body of a heredoc whose file lands outside the project (`outside_heredocs`), with a
  test.

## 2026-11-16: a copied media-type table keeps its spelling (feature 449 T146)

- **Weighed**: the archive crate's copy of CPython's media-type table holds registered names with British spellings.
- **Taken**: `rule_files_exempt`: the delta check passes `mimetypes.tsv`, a quotation of another's table.

## 2026-11-20: a named path is a file, never a directory (feature 451 T45)

- **Weighed**: the hook's verdict on the same command varied between runs: a temporary directory whose random letters ran
  past `.py`, `.sh` or `.md` was read as a named file under `/tmp`, so 11 project writes were judged outside.
- **Taken**: `outside_left` reads a named path's extension as ending the name only where no path character follows, so the
  verdict turns on the command, not on random letters.

## 2026-11-27: a git search however git is spelled (feature 451 T453)

- **Weighed**: `$(git grep ...)` and `\git grep` were spellings the measurement of 451 T306 found unused; the exempting
  readers could keep their own lists or move onto the shared `spelled` reader.
- **Taken**: `names_left` holds a git search however git is spelled, through the shared reader; 0 uses of the house-style
  spelling in 71,565 Bash calls, so no verdict on a real command changed.

## 2026-12-07: moved into its own directory (feature 481 T06, T13, T16)

- **Weighed**: the guard table's rows for the decision (`docs/process/guards/01-guard-table.md`, `07-guard-table.md` and the
  root `CLAUDE.md`'s old table) moved verbatim into `decision.md`, or left in the table.
- **Taken**: the rows moved verbatim, label `CONVENTION`; no rule changed.

## 2026-12-09: a split request is the GM's words too (feature 477 T294)

- **Weighed**: a feature's `request.md` split into `request/<nn>-<heading>.md` parts at the md-size bar; the parts could take
  the correction as any file, or keep the request file's standing.
- **Taken**: `gm_words_reported` and the delta check's exempt paths read the `request/` parts as `request.md`.

## 2026-12-20: converted to the new layout (feature 495 T97)

- **Weighed**: the conversion of `decision.md` into a card, `why.md` and this history, and the self-assessment it lacked.
- **Taken**: the rules named on the card; `delta_fails_quick` states the line the base held and the proper name (`why.md`),
  where `decision.md` still named the 192-line ledger the base-line test replaced. The self-assessment is the guard log's
  firings, a tool.
- **Measurements**:
  - `measurements/results/2026-12-20T21-31-02Z/`: `make guard-log GUARD=house-style`, 2 firings (rewrote 2), the log holding
    2026-12-20 alone.

## 2026-12-20: the instructions that tell a writer the style left uncited (feature 495 T99)

- **Weighed**: the twelve instructions that tell a writer to keep hyphens and American spellings (the root `CLAUDE.md`, the
  builders' `common.md`, `page-session-rules.md` and nine `.claude/agents/` files, 495 T97's filing) cited at each to this
  decision, given an ident of their own, or left uncited.
- **Taken**: left uncited. They tell a writer the house style; the card holds what the hook and the delta check do to what was
  written. Each also carries rules the card leaves out (what "people" means, "domain", they/their), so a citation would claim
  more of the line than this decision holds.
- **Rejected**: citing each: a citation line read at every launch of the file that holds it, and `common.md`, read at every
  builder launch, stood at 19,996 bytes of `md-size`'s 20,000 cap (`wc -c`, 2026-12-20), so one line there turns it red.
- **Rejected**: an ident of its own: the two mechanical rules are this one's, and no tool checks the rest of the style, so its
  card would hold no enforcement or trigger.

## 2026-12-21: the tools' writers and the spec commit named (feature 495 T98)

- **Weighed**: the five helpers tools write through (`americanize`, `americanize_within`, `americanize_record`,
  `americanize_json`, `british_outside_quotes`; built by 385 T78, 449 T81, T242, 477 T69 and T512) and their nine callers,
  cited to the decision bare by 495 T97 as a behavior no card rule named: name it here, or rule it another ident's
  (`WHO_MAY_WRITE_WHERE` owns the spec-commit guard's paths).
- **Taken**: `tool_writes_corrected` and `spec_commit_read` (`why.md`), each helper and caller cited to its rule; the JSON
  walk's test, held untested by design while no rule named it, now asserts `tool_writes_corrected`. The callers' tests
  that check the house-style step assert its rule; their 19 test files' other tests are listed untested by design.
- **Rejected**: the spec commit's spelling refusal under `WHO_MAY_WRITE_WHERE`: that ident's rules judge which paths a spec
  agent commits, while this refusal judges spelling by this decision's table and spans.
