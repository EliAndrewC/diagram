# The opening and Governance: the rows

Load this file when: you need the ruling on a rule of the constitution's opening, before Principle I, or of its Governance section.
How a rule was ruled, and the clauses holding none: [the unit's head file](../d-defects-and-fidelity.md).

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| OP-01 | 732-734 | every specification, plan, implementation and review complies with the constitution's principles | dropped | a rule about the constitution itself, which goes. Each principle's own rules are ruled on their rows |
| OP-02 | 737-740 | a principle's number is never reused; one that does not apply is kept in place and marked | dropped | it keeps citations by numeral true, and T12 and T13 repoint every one (spec FR-005). For the records left citing a numeral, git history holds the text |
| GV-01 | 2551-2554 | where the constitution conflicts with other guidance it wins; where it is silent, `CLAUDE.md` decides | dropped | one side of the conflict goes. What is canonical after it is the GM's own answer, below. No document was found that says which of two live documents wins; T08 may want that said |
| GV-02a | 2557 | the GM approves every amendment of the constitution | dropped | there is nothing left to amend |
| GV-02b | 2557 | a rule the GM set is changed only by the GM | wanted | Home: `docs/process/approach-checklist.md`, its opening; stands there ("a rule the research or the GM set is changed only by new research or the GM"). The half of GV-02a that outlives the file |
| GV-03 | 2558-2561 | an amendment is made through `/speckit-constitution`, with a Sync Impact Report | dropped | the command goes (spec FR-006) and the report is the change log, carried nowhere (spec FR-004) |
| GV-04 | 2562-2564 | after an amendment the files depending on it are reviewed and updated | dropped | it names the templates and guidance that depend on the constitution. For a process decision, the like is `make claims-owed KIND=process`, which names the citing code owed a check |
| GV-05 | 2566-2576 | the version: MAJOR, MINOR, PATCH, and none for upkeep (GM 2026-09-06) | dropped | no versioned document is left. The GM's words stand in no other file: see below |
| GV-06 | 2579-2581 | every plan has a Constitution Check, and one that fails is revised before its tasks | dropped | as DW-02 (unit a): no code reads that section, and each line of the plan template's check follows its own rule's ruling (spec US4 scenario 2) |
| GV-07a | 2582 | a green `make done` is what shows code complies | enforced | `PUSH_NEEDS_GREEN_GATE`: "A push carries only code a green gate has seen" |
| GV-07b | 2583 | a shipped map carries its review record | enforced | `REVIEW_OWED_ON_OCCASION`: "the shipping refuses the work while the review is owed"; `scripts/gates/review-gate.sh`, its second part. Owed on an occasion, not by every map |
| GV-08 | 2584-2586 | generated content is checked against Principles III and VII before it joins a pool | dropped | it is of the generated prose of gm-assistant's pools (relics, names, vows), which this repository does not hold. Principles III and VII are unit e's; if it rules either wanted, this follows it |
| GV-09 | 2589-2592 | `CLAUDE.md` and the folders' `CLAUDE.md` files are the day-to-day guidance | wanted | Home: `CLAUDE.md`, its opening; stands there ("This file holds what every session needs every time and an index"). That the constitution stands above them goes with GV-01 |

## The words these rows quote

**GV-01**, the GM 2026-12-18 (`specs/496-retire-spec-kit/request.md`), on the constitution's rules against the process decisions,
"which are going to be the canonical place for all of that".

**GV-05**, the GM 2026-09-06 (constitution lines 2575-2576):

> I appreciate the constitution updates but don't think it needs a new version bump just for this level of upkeep / editing.
