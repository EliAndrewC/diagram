## Dead links repointed, and a check for the next (2026-12-08, 484 T24)

- **Weighed**: the dead links found by hand in 484 T13 repointed alone, or with a check that flags the next one.
- **Rejected**: the repointing alone: the reason is in no source; the task asked for both.
- **Taken**: `relative_link_checked`, over `docs/` and `pool/`; six links were repointed (commit 1daf3a2d01).
- **Reopens**: a dead link found by hand where the scan does not look.

## Asked once a landing (2026-12-24, 491 T30)

- **Weighed**: the rule kept as a unit test of its crate, or run as a scan of `make static`.
- **Rejected**: the unit test: it read every page, in an unoptimized build, at each builder's run of the crate (491 T30's plan section).
  All the tests that read the whole repository were put at 132 minutes a day (491 T30's line, an estimate).
- **Taken**: a scan, once a landing, in the optimized build.
- **Reopens**: more than 5% of the last 200 landed tasks refused at the landing for a dead link (a GUESS). A refusal names no task, so
  the share is a bound: each refusal in the window's span is taken as a task of its own.

## An ident of its own (2026-12-25, 528 T88)

- **Weighed**: which decision owns the rule: `DOCS_IN_ONE_TREE_BY_KIND`, `RESEARCH_POINTER_NAMES_FRAGMENT`, or an ident of its own.
- **Rejected**: `DOCS_IN_ONE_TREE_BY_KIND`: it says where a document stands. A link must resolve wherever its page stands.
- **Rejected**: `RESEARCH_POINTER_NAMES_FRAGMENT`: it says which file a pointer to the research names, in every kind of file, and its
  check looks up that record's questions and sections, not a link's path.
- **Taken**: this ident, its rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-31-32Z/` - 623 relative links under `docs/` and `pool/`, none dead; 134 dead of 1,577 under
    `specs/`, and none in the other folders.
- **Reopens**: a rule on a document's links that this card does not hold.
