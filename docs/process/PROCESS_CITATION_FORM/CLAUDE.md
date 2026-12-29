Each place that carries out a process decision's rule names that rule in a comment, without copying the decision's words

- `every_rule_site_cites`: each place that enforces or decides a decision's rule, or instructs someone to follow it, cites the rule. The
  places are found by the rule's own words, commands and paths, never by the decision's name alone.
  - A place is code, or a document that instructs: an agent file, the builders' rules, a skill, a procedure. A test, a spec and a
    document that only describes are none.
  - A place in a file that takes no comment, such as JSON, is listed as uncited, with why, in the source notes of the decision's conversion.
- `citation_bare`: a citation is a comment that opens `PROCESS: <IDENT>` or `PROCESS: <IDENT>.<rule>`, several names separated by commas.
  One that carries the decision's summary word for word is refused by `karo-gate check process-idents`, in `make quick` and at the
  push. Instead: write the bare line the refusal prints, or run `make process-cite`, which strips every copy.
  - To read what a citation names, run `make process-rule RULES="<IDENT>.<rule> ..."`: it prints the decision's title, the rule's
    bullet on the card and its bullet in `why.md`.
- `owner_cited_first`: where two decisions record one rule, or a decision's rule only points to another's, the place cites both, the
  owner's first. A rule recorded twice is also noted, in the source notes of the decision's conversion, and by `make task-add` where the
  owner is not yet converted. One that only points is noted nowhere.

No rule has an escape. Only the copied summary is refused by a tool: a place left uncited, or two names in the wrong order, is found by a
reader.
