No source file stands past 1,000 raw lines and no directory past 5,000 files of its own: either is split

- `over_bar_refused`: a source file of more than 1,000 raw lines fails `karo-gate check file-scale`, in `make quick`, in the gate's
  `make static` and at every push to main. 1,000 passes, 1,001 fails. The refusal names each file and prints how to split it.
  It caps a file; a function's length is `FUNCTION_SPLIT_BY_STEPS.hundred_line_cap`.
- `filing_asked`: `make file-staged` refuses a filing that would leave a source file it changes past the bar, `staging` unmoved. It reads
  the changed files alone, as merged onto `staging`, and compiles nothing.
- `every_language_read`: a source file is code in any language the tree holds, tests too, known by its extension or
  its `#!` line, and a Makefile. A document and data are not read, nor are `specs/`, the frozen hand-made
  maps or another tree's files.
- `split_into_directory`: the file becomes a directory of modules whose `CLAUDE.md` gives each part a "look here when" line. The
  callers' names stay. No check reads the index.
- `split_never_trimmed`: split it, into parts of about 666 lines (a guideline); never fold or cut lines to land just under the bar.
- `reason_in_file`: the one escape, for one ordered dataset such as a registry whose row order is the order of execution:
  `FILE_SIZE_OK: <reason>` in the file's first 40 lines, the reason 40 characters or more. `make audit` lists each file that takes it.
- `repeating_list_derived`: a list that only repeats what the code declares is neither split nor excused. Derive it,
  as `why.md` says.
- `crowded_directory_refused`: a directory with more than 5,000 files of its own fails the same check; a subdirectory's files count
  as its own, and `specs/` and data count here. Split it by a key its files carry, a month or a kind, and make each reader search
  recursively. It has no escape.
