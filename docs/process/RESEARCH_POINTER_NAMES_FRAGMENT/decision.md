# RESEARCH_POINTER_NAMES_FRAGMENT: a pointer to the research names its source fragment, never a built page

## The decision

A pointer to the research - in a code comment, a doc, a spec or a modal's `Entry:` - names the source the record's pages are built from (a question's file, or a section of `research/contents.json`), never a built page, which is not committed and so names nothing in the repository; every such pointer resolves, and a retired form is refused with its replacement named. The GM, 2026-10-01. The record of his words: `specs/301-record-site/request.md`.

Not asked: the records a feature's sessions write as they work, `specs/*/briefs/` and `specs/*/arbiter.jsonl`. They truly name a page still in its checks, which lands later (511 T63). A feature's spec, plan and tasks are asked.

## Its guards

| rule | mechanism |
|---|---|
| **A POINTER TO THE RESEARCH NAMES ITS FRAGMENT** (GM 2026-10-01, feature 301: *"not link to the generated HTML page, but to link to the source which is fed into and used to generate that HTML page"*). The record's pages are built and never committed, so a pointer of the old form - `research/<page>.html "Heading"` - names nothing in the repository; a code comment, a doc, a spec or a modal's `Entry:` names `research/questions/NNNN-<heading id>.html`, or `research/contents.json#<section>` for a section (feature 303, which also refuses every retired form - a page directory, an old page name and number, `PAGE=`/`SECTION=` - naming its replacement from `research/moved-303.json`). A question renamed by hand strands every pointer to it, which is what this catches | [`l7r-gate check research-pointers`](../../../scripts/gates/l7r-gate.sh) at the gate (`tests/tooling/test_research_pointers.py`) and the push (a docs-only delta takes the DIRECT route), with `--selftest` first: every fragment-form pointer resolves, and no tracked file outside the build's own code, its tests and the records of what happened names a built page. `make fragment-move FROM= TO=` ([`scripts/gates/l7r-gate.sh record fragment-move`](../../../scripts/gates/l7r-gate.sh)) moves a fragment with its notes and originals and rewrites every pointer, the record's own links, `about:` declarations and `confusables.json` among them. The one-time conversion was `_pointer_sweep.py` (since removed), its hand resolutions in `specs/301-record-site/pointer-review.md` |
