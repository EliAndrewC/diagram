A pointer to the research names the file it is kept in, never a page built from it, and every pointer resolves

- `source_named`: a pointer to the research - in a code comment, a doc, a spec or a modal's `Entry:` - names a question's file,
  `research/questions/NNNN-<heading id>.html` (or its `.drawing.html`), a section, `research/contents.json#<section>`, or a source's own
  file under `research/sources/`; never a built page, save in the build's own code, its tests and the documents that say where the site
  is built.
- `pointer_resolves`: `karo-gate check research-pointers` refuses a pointer whose question file, section or source file is not
  there. No escape.
- `retired_refused`: a form the record has left - a page directory, an old page's name, a page and its number, `PAGE=`/`SECTION=` - is
  refused, its replacement named.
- `root_read`: only a path from the repository's root is read as a pointer.
- `test_record_apart`: a test that builds a record of its own may name question files that are not here; its retired forms are
  refused.
- `records_not_asked`: not asked are words kept as they were said or run, `research/source-attempts.jsonl` among them, READMEs, and what
  a feature's sessions write as they work, `specs/open/features/*/briefs/`, `specs/open/features/*/rulings/` and its `arbiter.jsonl`. A feature's spec, plan and tasks are asked.
- `anchor_stable`: a question's heading id is its file's name. To change either, or its number, run `make fragment-move FROM=<file>
  TO=<file>`, which rewrites every pointer to it; never by hand.
- `asked_before_main`: the check runs in the gate's preflight and at every push, its self-test first at both, and on what a filing
  of specs alone brings.
