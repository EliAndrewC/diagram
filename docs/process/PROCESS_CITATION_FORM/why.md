Someone about to change a function needs to know which rules it carries, so as not to break one, and someone about to change a rule needs
to know every place that carries it. The citation gives both, and a decision's `refs.json` lists them.

- `every_rule_site_cites`: a search by the decision's name finds only the places that already name it, so it misses the ones that owe a
  citation.
  - Tests and specs are left out by the GM's ruling, which gives no reason. Describing documents were left out by the session: the ones
    then in view were a hand-written third copy of each rule, due to be retired.
  - The root `CLAUDE.md` loads at every launch of a session, so a rule it only shortens is cited on the page that holds its full text.
  - The falling short: a citation in the root `CLAUDE.md`, in `.claude/workflows/`, or in a Python or YAML file is not read as one. It
    is missing from `refs.json`'s `citations`, and one naming no decision passes.
- `citation_bare`: a summary copied to each place costs its tokens at every reading and is too little to work from, while the command
  gives the whole rule and its reason without loading the decision's files. A copy also goes out of step when the summary changes.
  - The refusal reads the summary alone. Other words after the names, such as the reason a number is a `GUESS`, belong to that place and
    stand in no decision, so they pass and `make process-cite` leaves them.
- `owner_cited_first`: a rule recorded by two decisions was expected, since each decision is written by itself. The note lets the two be
  merged later, and the citation of both keeps the place on each one's list until then.
  - A rule that points records nothing a second time, so there is nothing to merge. Uncited, it would have no place that any check reads.
  - Why the owner comes first, and not second, is unexplained: no source gives a reason.
