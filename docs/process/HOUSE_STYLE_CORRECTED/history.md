## 2026-09-27: a proper name passes the delta check (feature 267, commit 2ac8a7aa6c)

- **Weighed**: a source write-up naming its compiler was reported as a British spelling; the check could Americanize every
  hit, or pass a word that stands inside a proper name.
- **Taken**: `delta_fails_quick` passes a word with a capitalized word on each side (`why.md`). No task id records it; the
  commit's message and the function's docstring then (`inside_a_name`) hold the reason.
- **Reopens**: a delta-check pass or report of a word by its neighbors' case judged wrong in over 1 of the last 100 landed
  tasks that wrote prose, each such firing in their span taken as a task of its own (a bound; a GUESS).

## 2026-10-21: a reply heredoc landing outside is a quotation (feature 405 T109)

- **Weighed**: the hook rewrote a checker's words inside REPLY files written by heredoc for `make claims-checked`; the reply
  could stay a correctable write, or be held as the quotation it is.
- **Taken**: `names_left` holds whole the body of a heredoc whose file lands outside the project (`outside_heredocs`).
- **Reopens**: a reply heredoc landing outside corrected, or a heredoc held whole that wrote a project file, in over 1 of the
  last 100 landed tasks, each such firing in their span taken as a task of its own (a bound; a GUESS).

## 2026-10-24: a source's cells dumped verbatim pass the delta check (commit e043dbc272)

- **Weighed**: a source's header cell, dumped as it stood for the quote checks of feature 412, held a British spelling and
  stopped the gate. The cell could be corrected, or the dumps passed as the quotation they are.
- **Taken**: `rule_files_exempt`: a feature's `measure/*_cells_by_address.txt` and `measure/*_rows_raw.txt` pass, by name
  (`why.md`). No task id records it; the commit's message holds the reason.
- **Rejected**: passing all of `measure/`: the commit's test keeps a script there and its output checked.
- **Reopens**: a dump of another name reported, or the project's own text passed as a dump, in over 1 of the last 100 landed
  tasks, each such firing in their span taken as a task of its own (a bound; a GUESS).

## 2026-11-16: a copied media-type table keeps its spelling (feature 449 T146, commit a88debbf4b)

- **Weighed**: the archive crate's copy of CPython's media-type table holds a registered name with a British spelling
  (`application/vnd.piaccess.application-licence`); the copy could be corrected, or the file exempted.
- **Taken**: `rule_files_exempt`: the hook and the delta check pass `mimetypes.tsv` as they pass the other quoted tables
  (`why.md`). The commit's message holds the reason; the task's line does not record the exemption.
- **Rejected**: correcting the copy: the spelling is part of a registered name, not prose.
- **Reopens**: a registered name in a copied table corrected or reported, or a prose word in `mimetypes.tsv` left
  uncorrected, in over 1 of the last 100 landed tasks, each such firing in their span taken as a task of its own (a bound; a
  GUESS).

## 2026-11-20: a named path is a file, never a directory (feature 451 T45, commit bb22df150b)

- **Weighed**: one replay of the hook's commands flipped 8 rows from rewrote to allowed and did not repeat. The task's line
  suspected timing; its commit found the name of the replay's temporary directory, `run.py8Q`, read as a file `run.py` under
  `/tmp`, so that project writes were judged outside. The file-name pattern could end a name at a plain word boundary, or
  keep the extension's letters and allow no `/` after them.
- **Taken**: `outside_left` reads a named path as a file, never as a directory on the way to one (`why.md`), so the verdict
  turns on the command alone.
- **Rejected**: the plain word boundary: tried first, it turned a program's write of a `.jsonl` or `.pyc` file under `/tmp`,
  and of a transcript, from silent to corrected (451 T45's plan section).
- **Reopens**: a named path misread as a file or a directory, or a verdict on the same command that varies between runs, in
  over 1 of the last 100 landed tasks, each such firing in their span taken as a task of its own (a bound; a GUESS).

## 2026-11-27: a git search however git is spelled (feature 451 T453)

- **Weighed**: `$(git grep ...)` and `\git grep` were spellings the measurement of 451 T306 found unused; the exempting
  readers could keep their own lists or move onto the shared `spelled` reader.
- **Taken**: `names_left` holds a git search however git is spelled, through the shared reader; 0 uses of the house-style
  spelling in 71,565 Bash calls, so no verdict on a real command changed.
- **Reopens**: a git search's words corrected, or a write held as a search, in over 1 of the last 100 landed tasks, each such
  firing in their span taken as a task of its own (a bound; a GUESS).

## 2026-12-09: a split request is the GM's words too (feature 477 T294)

- **Weighed**: a feature's `request.md` split into `request/<nn>-<heading>.md` parts at the md-size bar; the parts could take
  the correction as any file, or keep the request file's standing.
- **Taken**: `gm_words_reported` and the delta check's exempt paths read the `request/` parts as `request.md`.
- **Reopens**: a `request/` part corrected, or a file outside the request read as one, in over 1 of the last 100 landed
  tasks, each such firing in their span taken as a task of its own (a bound; a GUESS).

## 2026-12-20: measured by the guard log (feature 495 T97)

- **Weighed**: the decision named no self-assessment, saying only that its guards' firings were recorded; `measured_runs` of
  `docs/process/process-format.md` refuses that. The guard log's firings could be the measure, as its trigger already read
  them. No source names another measure that was considered.
- **Taken**: `make guard-log GUARD=house-style`, the hook's firings by verdict, each blocked or warned one read for a misfire.
  Why it was chosen over any other measure is unexplained: neither the commit (dd718776d7) nor a task line gives a reason.
- **Reopens**: a wrong firing of the delta check found by another route, since that check's runs are recorded by the usage log
  (`check-house-style-delta`) and not by the guard log.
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
- **Reopens**: a tool that checks one of the style's other rules, which would give an ident of its own an enforcement to
  hold.

## 2026-12-21: the text stands where the code did otherwise (feature 500 T01, T02)

- **Weighed**: the code brought to the text, or the text to the code, where the two disagreed. The delta check passed a new
  line whose text stood only inside a longer base line, and reported a line under 12 characters the base did hold; the tools'
  helpers rewrote words inside a `SOURCE: GM NOTES` block; and a NotebookEdit cell was read by no rule.
- **Taken**: the text stands and the code was brought to it: `delta_fails_quick` compares the whole line at any length (500
  T01), `quotations_held` holds the GM's notes in every correction, and `corrected_not_refused` reads a cell as an Edit's
  text (500 T02).
- **Rejected**: the text brought to the code: it would accept a British word passing `make quick`, a correct line failing it,
  the GM's words rewritten by a tool, and a cell written uncorrected.
- **Reopens**: one of the four mended so that correct work is refused in over 1 of the last 100 landed tasks, each such
  firing in their span taken as a task of its own (a bound; a GUESS).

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
- **Reopens**: a tool's written text that turned `make quick` red, or a quotation it rewrote, in over 1 of the last 100
  landed tasks, each such firing in their span taken as a task of its own (a bound; a GUESS).

## 2026-12-25: what the rules cover, said on the card (standalone S1010)

- **Weighed**: 495 T97's close-out ruled that the card left out paths the delta check passes and the lack of an escape for
  the GM's words, and its fixes never landed. The card could name those paths, or the check could stop passing them.
- **Taken**: `rule_files_exempt` names them and `gm_words_reported` says it has no escape (`why.md`); no behavior changed.
- **Rejected**: the check reading the request files: a red there would ask for an edit of the GM's words, which
  `gm_words_reported` refuses.
- **Reopens**: a path one of the two checks passes and the card does not name, found by process-drift or by a wrong firing.

## 2026-12-25: a copied line waits for a ruling (standalone S1010)

- **Weighed**: the card had taken from the code that a line the base held passes, while the decision before the conversion
  "ignores a line merely MOVED" (236 FR-008b, D7). 500 T01 mended how the line is compared, not whether it
  should pass. The card could follow the code or keep the decision.
- **Taken**: `delta_fails_quick` names a moved line alone, and S1542 asks the GM for the ruling (`why.md`). The code is
  unchanged.
- **Rejected**: the card following the code: no ruling widened the rule.
- **Reopens**: a ruling, under S1542, that a copied line passes or that it is reported.

## 2026-12-26: four faults of the hook mended (standalone S1541, S1704)

- **Weighed**: the four places where S1010's drift run found the hook short of the text: a dash at a line's edge joined two
  lines; a searcher behind git's or `xargs`' options was not held; nor was a `sed` behind them; and a Bash command was exempt
  by the last file it named.
- **Taken**: the code follows the text. A line break stays (`hyphens_only`); a searcher and a `sed` are
  found by the reader the guards share (`l7r_base::escape::searches`, `runs`) (`names_left`,
  `fix_warned`); a command is exempt where each file it writes is exempt or outside, and one that writes
  the GM's own writing, or may, is warned on (`rule_files_exempt`, `gm_words_reported`); every kind of text file counts as a
  named file, or a Python program that reads a rule file and writes a page would pass (`outside_left`); and a quotation not
  closed on its line is held, since such a program's edit of a page was found to carry one (`names_left`).
  A heredoc into `~/.claude/projects/` typed with its `~` is held too (S1704).
- **Rejected**: the pattern that skips a leading program lengthened by git's and `xargs`' options: `spelled.rs` holds each
  wrapper's options already, and a second list would fall behind it.
- **Reopens**: a correct command corrected, or a wrong write passed, by one of the four in over 1 of the last 100 landed tasks,
  each such firing in their span taken as a task of its own (a bound; a GUESS).

## 2026-12-26: a name keeps its spelling in the hook too (standalone S1890)

- **Weighed**: in a week's replay the hook changed a hyphenated file name, a person's surname, a dash in a list of
  punctuation, and a rule file's own test whose path the program joined from two parts. The delta check alone knew a person's
  name; the hook could ask the same rule, or each such text could be quoted by its writer. For a phrase in single quotes in an argument: a quotation, or the shell's quoting.
- **Taken**: one rule for both, `names_kept`, with file names in it; the list of punctuation joins `names_left`. A
  phrase in single quotes stays corrected (`why.md`). A path joined in a program from a name and a string is read whole
  (`rule_files_exempt`). Over the week's 401 marked commands, 7 are no longer corrected and 3 no longer warned on, each
  read and each a name, that list or that test; none is newly changed.
- **Rejected**: every hyphenated word held: prose writes them (`centre-to-centre`, 21 in the frozen window), and they would
  reach the delta check as reds. Quoting by the writer: a name in a `for` list cannot be quoted, since the file is then not found.
- **Reopens**: a British word of prose passed as a name, or a name changed, in over 1 of the last 100 landed tasks, each such
  firing in their span taken as a task of its own (a bound; a GUESS).

## Where the code and the text disagreed at the close-out (standalone S1010, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `house_style_delta.rs` (S1540): `delta_lines` skips an untracked file of 2,000,000 bytes or more, with no reason stated and no message. `correct_plain` in `house_style_hooks.rs` (S1541): the dash pattern takes line breaks as well as spaces, so a dash that ends or opens a line becomes " - " and the two lines are joined. `held_ranges` in `house_style_hooks.rs` (S1541): `head` passes over `git` but not its options, so `git -C <dir> grep` is not seen as a search and its segment is not held. `held_ranges` in `house_style_hooks.rs` (S1541): `head` does not pass over the value of an `xargs` option, so `xargs -n 1 sed` reads its program as `1` and is neither held nor warned on, and a pattern of several words in it is corrected. `report` in `house_style_hooks.rs` (S1541): for a Bash call the exemption is asked of the joined names in the command, not of the file written, so a command that names a rule file last is not read whatever it writes. `outside_heredocs` in `house_style_hooks.rs` (S1704): `HEREDOC_TO` takes only a target opening with `/`, so a heredoc into `~/.claude/projects/...` typed with its `~` is not held when the same command also writes a project file.
- **Taken**: the text stands, decided before the conversion ("plus every UNTRACKED file"; "both rules are exact substitutions"; "a searcher's segment however it is reached"; "a command that is itself the fix - the sed shape, or any command carrying BOTH spellings of a word - is reported and left exactly as typed"; "the correction reaches text a Bash command writes, not only an `Edit`" and "it exempts the GM's writing and the files that must quote the rule"; "what a command only NAMES is never touched: [...] `~/.claude/projects/` and `/tmp`"), and the code is to follow, filed as S1540, S1541, S1704.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, as a British spelling in a large untracked file leaves `make quick` green until the file is tracked; an edit loses a line break its writer typed, and a Bash command with a dash at a line's end has its next line run as part of the first; when the same command also writes a listed word, a search pattern of several words is corrected with it and the search looks for the other spelling; the replacement looks for the American word and silently does nothing; a wrong write passes, as a command that names a rule file last writes its British word to any project file, and a heredoc into `house_style_delta.rs` has the words it must quote rewritten; such a command has the em-dashes of the memory index and the words of a reply recorded there rewritten.
- **Reopens**: an untracked generated dump of 2 MB or more makes the delta scan stall `make quick`, or fills its report with words nobody on the change wrote (S1540); writers are found rejoining by hand the lines a dash had split, because a hyphen left hanging at a line's end or start was read as a list marker (S1541); a `git -C <dir> grep` segment held as a search is found to have written its British word into a project file (S1541); the `sed` commands reached through `xargs -n 1` in a replayed window prove to be inserting British words rather than replacing them (S1541); a command that only reads a rule file and writes another file is shown to be copying the rule's own British examples there, and correcting it spoils them (S1541); heredocs typed to `~/.claude/projects/` beside a project write are found to hold the session's own prose, later copied into the project with its dashes (S1704).
