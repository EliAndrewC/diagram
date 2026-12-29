# The conversion's rule sites: found, cited, noted

Load this file when: you run the `process-decision-conversion` procedure and are about to list and cite the sites of the
decision's rules (its Working checklist's site step), or you judge whether a site was rightly left uncited.

Moved out of `docs/process/procedures/process-decision-conversion.md` (495 T24, T25), which stood 16 bytes under the 20,000-byte
bar. It stands here and not in `procedures/`, where every page is read as a procedure of three parts.

<!-- PROCESS: PROCESS_CITATION_FORM.every_rule_site_cites -->
<!-- PROCESS: PROCESS_CITATION_FORM.citation_bare -->
- List every SITE of the decision's rules and cite each (485 T23; the GM, `F486/request.md`, "The GM's words, 2026-12-13"). A site
  is code that enforces or decides a rule, or a doc that instructs - an agent file, the builder rules, a skill, a procedure; a
  descriptive doc, a test and a spec are no site (the GM: "tests and specs should be excluded"). Search by the ident, by each rule's
  own words and by the commands and paths the decision names, never by the ident alone - file names and counts first (`git grep
  -c`), then the lines of the files chosen (495 T61) - and write the list into the source notes, each site with its path and line,
  the rule it carries and whether it was cited before. A site that lacks one gets its citation in a comment, the bare `PROCESS:
  <IDENT>[.<rule>]` (`//` in `.rs`, `#` in a shell, Makefile, Python, TOML or YAML file, a shell or Python script with no extension
  known by its `#!` line, `<!--` in `.md`), its comment lines alone changed; the file then cites the ident, so the close-out's scope
  holds it. `PROCESS:` opens the comment (`# PROCESS:`, `/// PROCESS:`), several names on one line separated by commas, and no
  summary follows it (485 T54, the GM 2026-12-15: "it's the wrong level of detail"): `check process-idents` (`summary.rs`) refuses
  a citation carrying its ident's summary, `make process-cite` strips every copy, and `make process-rule RULES="<IDENT>.<rule>"`
  prints what a bare citation names.

- Pitfall: a comment with words before `PROCESS:` is no citation (`cite.rs` reads the marker, then `PROCESS:`): 485 T24 found
  the two rule citations `GATE_PREFLIGHT_FIRST` had, `(477 T409; PROCESS: ...)` in the Makefile and `derived_quick.rs`,
  read by no check and absent from its `refs.json`; a site already cited is checked in `refs.json`'s `citations`, not by grep.
- Pitfall: a site in a file with no comment form (`.json`) cannot be cited: list it in the notes as uncited and say why,
  and count it in the run's figures. A file of a kind `procedure/close/scope.rs`'s `opener` does not read is refused at the
  close-out: mend its table (485 T23 added TOML and YAML), never leave the site uncited.
<!-- PROCESS: GUARD_EDIT_STATES_REASON.reason_stated -->
- Pitfall: a site in a GUARD FILE (`karo_paths::guard_files::named`: the `src/` of every crate under `rust/guard/`
  but its tests, and each crate's `Cargo.toml`; any `Makefile` and `scripts/make/*.mk`; a `-hooks.sh` under `scripts/`; `karo-guard.sh`, `karo-kept.sh` and
  `karo-hook` in `scripts/hooks/`; `.claude/settings.json`; `tests/rolls.py`; `.settings/switches.toml` and
  `rust/gate/crates/trials/work-budget.json`) is refused a plain write. From a shell, end the command with a trailing comment,
  `<command>  # GUARD_EDIT_OK: PROCESS: <IDENT> citation comment lines only` (a marker inside the text written does
  not count); with the Edit tool, run `make guard-edit FILE=<the file> WHY="<the same reason>"` first (the root `Makefile` and
  `scripts/make/*.mk` take only this). The hand-in then carries `GUARD="<the same reason>"` on `make builder-done`, which refuses a changed guard
  file without it. 485 T33's writes to `rust/guard/` and the `Makefile` were refused twice before it took the marker (485 T37).
<!-- PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule -->
- Pitfall: a TEST is no site: it names the rule it asserts on a comment line of its own, `// Asserts <IDENT>.<rule>.` (`#` in a guard
  suite, under its section's heading). `check process-idents` refuses a bare `<IDENT>.<rule>` there, since the hand-in reads that
  form alone and refused such a file as out of scope (495 T77, T80). A test that only mentions a rule names the decision without it.
<!-- PROCESS: PROCESS_CITATION_FORM.owner_cited_first -->
- Note each DUPLICATE - a rule another decision also records - in the source notes with both idents, and cite its site to
  both, the owner's first, on one line or a line each: the close-out's scope holds a file that cites this ident. Where the
  owner is converted, name the duplicate for the GM's deduplication; where it is unconverted, file the note against the
  owner's conversion, `make task-add` naming both idents and the site, since the owner's directory is outside this task's
  scope (the GM expected such duplicates, `F486/request.md`, "The GM's words, 2026-12-13").
<!-- PROCESS: PROCESS_CITATION_FORM.owner_cited_first -->
- A POINTER RULE - a rule saying a behavior is another ident's (`NO_POLLING.producer_elsewhere` names
  `WAIT_BOUNDED_BY_PRODUCER`'s proof of life, ceiling and self-match refusal) - is cited at each site of what it points to,
  the owner first and the pointer rule after, as a duplicate is. It records nothing a second time, so no
  duplicate note or task is filed for it. Uncited, it has no site any check reads. 485 T33 cited 5 such sites this way.
<!-- PROCESS: CONCERN_FITS_EXISTING_IDENT.placed_by_checklist -->
<!-- PROCESS: CONCERN_NEEDS_OWN_IDENT.own_ident_given -->
- A BEHAVIOR NO CARD RULE NAMES, found at a site in the decision's own code (`no_poll_hooks/waiter.rs`, 477 T397), is cited to
  the ident alone, the bare `PROCESS: <IDENT>`, and filed (`make task-add`) to name its rule or rule it another ident's, by
  `docs/process/placement-checklist.md`. No rule is written for it in the conversion: its owner is a
  ruling of its own (477 T399 proposed T397's waiter for a new ident, while 485 T34 named it on `NO_POLLING`'s card), and the
  conversion captures recorded rules. A behavior a `history.md` entry of the ident weighs IS recorded, so it takes its rule and
  its citation (495 T34). One found outside the decision's code, its owner unsettled, is not cited to this ident: it is filed
  alone (`sleep.rs`, 485 T36).
- The ROOT `CLAUDE.md`, with the two files of `docs/instructions/` it imports, loads on every session launch; each of its sections keeps one line a rule and names its full text
  (383 D44). Where that full text carries the instruction, cite the full-text page, not the root, and list the root's line
  in the notes as carried there. Cite the root only for an instruction no full-text page holds. 485 T33's citation of its
  line 87 added 136 bytes to every launch, although `efficiency-tooling/part-4.md` line 46 says the same ("never poll").
- Not done here: the `rust/*/guide/` table rows the decision's sites replace retire per cluster, and only once the file index
  built from the module headers exists (the GM 2026-12-13 on the guides: "what the heck is it even for?!?!"); list each such
  row in the source notes for that retirement.
