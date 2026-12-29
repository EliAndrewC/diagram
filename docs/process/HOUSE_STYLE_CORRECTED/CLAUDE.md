A dash or a British spelling is corrected where written; `make quick` fails on a British word in the delta.

- `hyphens_only`: an em-dash or en-dash in the text of an Edit, Write or NotebookEdit, or in a Bash command, becomes a hyphen
  with one space each side; at a line's edge the line break and the indentation stay.
- `american_spellings`: a British spelling of `house_style_words.tsv` becomes its American form, its case kept.
- `names_kept`: a British spelling that is part of a name keeps it, in an edit, a command, a tool's text and the delta check: a
  capitalized word with a capitalized word on each side, or a part of a hyphenated file name (four parts or more, or a part after
  the word that opens on a digit).
- `corrected_not_refused`: the corrected call runs and a notice names what changed. An edit still holding a hit after the
  correction is refused. No escape: write the house form, or quote the words (`quotations_held`).
- `quotations_held`: a code span, 「」, 『』, curly quotes, `<q>`, `<blockquote>` and a `SOURCE: GM NOTES` block keep their
  words, and in a `.md`, `.html` or `.txt` file a straight-quoted span on one line.
- `gm_words_reported`: a feature's `request.md` and its `request/` parts, open or closed, are never corrected: an edit with a hit
  there is refused, a Bash write warned and run as typed, one
  that only may land there (a Python program naming it) among them. No escape: record the GM's words as written by a Bash write.
- `rule_files_exempt`: the files that state or quote the rule (the hook's `EXEMPT` list), `tests/hooks/fixtures/`,
  `/host-l7r-repo`, `l7r.md` and `gm-request.md` are not read, a Bash command being judged by the files it writes (a Python
  program by the files the command names, a path it joins from a name and a string read whole); the delta check also passes a feature's `request.md` and its
  `request/` parts, its `measure/` dumps (`*_cells_by_address.txt`, `*_rows_raw.txt`), and any path under a `.worktrees` directory.
- `outside_left`: a write whose every resolved target is under `/tmp/` or `~/.claude/projects/` is not read; a command with no
  resolved target is judged by the text files it names: the kinds of the hook's `NAMED_PATH`, a `Makefile` among
  them, never a `.log` or an `.out`.
- `bash_corrected`: a Bash command is corrected where it writes.
- `names_left`: what a command only names is left as typed: a search segment, whatever wrapper or option stands before its searcher (`git -C <dir> grep`), a regex
  alternation, a dash in a character class or in a list of punctuation, a one-word string, a path token, a Python `re` pattern, a heredoc landing outside, a
  quotation (「, 『, “) not closed on its line.
- `fix_warned`: a command that is the sed shape (`sed`, or one run by `xargs`, `find -exec` or another wrapper, its options with it) or carries both spellings of a word runs
  as typed, a notice naming the words.
- `tool_writes_corrected`: text a tool writes from an agent's reply or into a record takes `hyphens_only` and
  `american_spellings`, the spans of `quotations_held` kept; in a row of the review ledger (`.tooling/logs/review-ledger/`)
  written from an agent's reply, the verdict cell is written as it is; a JSON record's strings, at any depth and keys as
  written, lose the straight-quoted span's hold where the writer uses `americanize_record` or `americanize_json`, and `record
  americanize` keeps it; a range written into a file is corrected alone, its quotations read over the whole file.
- `spec_commit_read`: a `spec-amend` or `spec-cycle` commit is refused for a British spelling on a line it adds outside the spans
  of `quotations_held`, each word named with its house form; the request files are not read; `SPEC_COMMIT_OK="<reason>"` escapes,
  for a proper name that keeps its British spelling unquoted; any other word is put in its house form or quoted.
- `delta_fails_quick`: `make quick`, through its `_doc-checks` target, runs `karo-gate check house-style-delta`, red with
  `path:line: word` for a British spelling on a line the change adds or in an untracked file. It passes a moved line, a
  name (`names_kept`), the spans of `quotations_held` read over the whole file and the exempt paths; it reads the hook's
  table and checks no dash.
  No escape: fix or quote the word.
- `exemption_replayed`: a change to what the hook exempts owes the verdict diff of `make hookbench GUARD=house-style
  AGAINST=<ref>` over the frozen command window.
