<!--
SYNC IMPACT REPORT
==================
Version change: 2.38.0 → 2.39.0

Version 2.39.0 (amended 2026-11-25, feature 451 T236): A RESEARCH BACKLOG. Principle XII's "A GUESS IS THE LAST RESORT" is narrowed:
a new rendering decision may be drawn as a best guess labeled UNRESEARCHED (not yet searched) with no search and no absence note,
the research a backlog (`make research-backlog`) worked at each port stage's end; a search still runs first where the decision is
foundational or a guess likely visibly wrong. A GUESS still means searched and silent. The GM's words, 2026-11-25
(`specs/451-time-retro-and-efficiency/request.md`, "a research backlog"): "yes please". Dependent: the root `CLAUDE.md`,
`research/CLAUDE.md` ("Five labels", the GROUNDS rule), `docs/guidance/research/research-doctrine.md`, `scripts/container/page-session-rules.md`,
`.specify/templates/plan-template.md`'s XII entry, the check agents (`quote-check`, `record-format`, `impl-drift`) (✅ updated). MINOR (a principle's requirement narrowed; precedent
2.37.0).

Version 2.38.0 (amended 2026-11-22, feature 449 T251): THE PYTHON-ERA PASSAGES T228 LEFT, restated to today's checks or RETIRED in
place, every GM quotation kept. Versioned - enforcement mechanisms changed in VI, X and the Development Workflow, each replacement on
record in `docs/guidance/engine/rust-tooling.md`'s port table (feature 443 FR-011), the design the GM approved 2026-10-28, "Thank you. I approve the
design. Please proceed." (`specs/443-work-budget-tooling/request.md`):
- Principle X keeps its subject (measured 2026-11-22: clauses 1, 2 and 12 bind the Rust since 2.37.0, clause 13's check reads `.rs`
  and cites it, clause 5's floor is `rust cover`): its heading is "Code Discipline (NON-NEGOTIABLE)", its scope the Rust crates and the
  Python left, a clause naming one language's construct binding that language (7 and 8 the Python's, not extended). Clause 3 is the
  compiler; clause 5's gate `rust cover` over every crate, the exemption's reader `l7r-gate coverage-exempt`; clause 6 the Cargo
  workspace, its lock now tracked (`.gitignore`'s `*.lock` had kept `rust/Cargo.lock` out; `!rust/Cargo.lock` added).
- Principle VI's roll census (`tests/rolls.py`, feature 217) RETIRED in place, the GM's 216 and 217 words the aim; feature 444
  FR-020's seeds (amendment 5, the GM 2026-10-31, and 2026-11-07) govern what `make done` rolls.
- The Development Workflow's quick/gate forms: the two forms of one test (`tests/_scope.py`), the bad-map corpus and the test-roll
  cache RETIRED; the tooling marker's hash restated to `make static`'s per-crate reuse (449 T93), the three trees to each crate's own
  tests, the sweep to `rust/mode_a`'s and FR-020's.
escalation-check CUT all six items as already decided (2026-11-22); no question for the GM.
Upkeep, no version: VI's Python bullet (the gate stays `make done`), X clause 10 (`pytest.parametrize`), clause 13's
`check-file-scale.py`, Technical Standards' `@pytest.mark.rolls_map`, Governance's compliance line ("for Python" -> "for code").
Dependent: `.specify/templates/plan-template.md`'s VI and X entries (✅ updated). MINOR (a principle's requirement changes, no
principle removed or lifted from NON-NEGOTIABLE; precedents 2.33.0, 2.34.0, 2.37.0).

Version 2.37.0 (amended 2026-11-22, feature 449 T228): PASSAGES BUILT ON RETIRED TOOLS, restated to the checks that hold them
today. Versioned - enforcement mechanisms changed in three principles (VI, X, XIX), each replacement already on record:
- Principle VI's performance bookends (`make perf LABEL=<NNN>-start` / `-end`, `make perf-report`, `make perf SCALING=1`), which
  snapshotted the Python engine and went with it (feature 444 T39), are the work budgets of feature 443: `make work-budget` and
  `make budget-sheets` before and after, the push's `make work-budget-review`; the Python snapshot rules are labeled RETIRED in
  place, the GM's words kept; the history rule inside that block stands.
- Principle X clauses 1, 2 and 12 and the Technical Standards' tooling: ruff, `pyproject.toml`, the type checker, pytest and the
  pip lockfiles went with the last engine Python (T158, T213); the lint is clippy (`rust lint`), the format rustfmt
  (`rust format --check`), the function cap clippy's `too_many_lines` at 100 LINES (`clippy.toml`, feature 444 T17), the
  exception `#[expect(..., reason = "...")]`. The Python "done" checklist is `make done`'s steps today.
- Principle XIX's enforcement: `make dead-closure` (Python, deleted by T158) is the compiler's `dead_code` lint and `rust dead`.
The replacements are the design the GM approved for feature 443, which names each check that ports one for one (the clippy
function cap among them: "It counts lines where ruff counts statements"): 2026-10-28, "Thank you. I approve the design. Please
proceed." (`specs/443-work-budget-tooling/request.md`). escalation-check CUT all four versioned items as already decided
(2026-11-22).
Upkeep, no version (the obligation stands, a name retired): `make roll-audit` at VI's coverage-roll sentence, `make perf-ab` at
its time-as-evidence sentence, `pyproject` in the Development Workflow's tooling hash. NOT amended, put to the GM through
escalation-check (KEEP, 2026-11-22): VI's one self-scoping command, `make maps` (1.12.0, 1.12.1), whose tool went with the Python
engine - today's are two commands, `make map MAP=` and the pool sweep `make rust-test CRATE=rust/mode_a`, which the clause
forbids. The GM ruled (2026-11-22, "okay good, please proceed on that basis then"): the clause kept, the one command built over the
Rust sweeps - 449 T252 rebuilt `make maps` (`rust/gate/crates/pool/src/maps.rs`), and VI's tier-table sentence names it as upkeep,
no version. Left for 449 T251: VI's Python bullet and roll census, X clauses 3, 5, 6 and 10 and whether X keeps a subject, the
quick/gate test forms, the compliance line. Dependent: `.specify/templates/plan-template.md`'s X entry (✅ updated: lint, format,
function cap); its performance table was already the work budget's (✅). MINOR (a principle's requirement changes, precedents
2.33.0, 2.34.0).

Version 2.36.0 (amended 2026-11-19, feature 449 T196): A DEFECT IS A WRONG OUTCOME, NOT A DIFFERENCE. Principle XIV defines what
it fixes, and XIII's "each step's known defects" means that: a map that reads wrong (to a reader at fit zoom or on the page), a
research finding contradicted, a check that passes bad work or refuses good work, a tool that crashes, hangs, refuses valid input
or answers wrongly. NOT a defect: a difference from what was expected, from the Python, from a convention's own wording, or a gap no
reader of the map would see. A claim the code does not literally match, where the behavior is fine, is fixed by restating the claim,
not the code (the tolerance rule). The GM, 2026-11-19: "Yes that tolerance rule seems good.  And not only that: what changes can we make to our project guidelines to make this kind of thing more obvious?  Like, I feel like I keep having to come back and say, over and over again, "don't spent a lot of time 'fixing' things which are not actually wrong like things which are different than you expected but still work perfectly well and are in line with our research and produce maps which look fine"." Dependent: impl-drift's `fix:` field (`make claims-checked` refuses a DRIFTED note without one), spec-fidelity's and the arbiter's rulings, the plan template's XIV entry, the approach checklist's item 12. MINOR (a principle's meaning sharpened).

Version 2.35.1 (amended 2026-11-18, feature 449 T181): WORDING ONLY, no principle changes. 2.35.0 kept "the audit checks' verdicts" as "the one
measure kept exact"; the GM, 2026-11-18: "When you say "the audit checks pass/fail must match exactly", then surely you mean "the audit checks must pass" right?!" Restated as two things owed, neither an exactness standard: (1) a drawn output - a map,
a sheet, a page - must pass its checks and hold its research claims, and nothing about its bytes, pixels or positions must match what it
replaces; (2) a check that is ported must still do its job - its red fixtures still fail and the sheets it passed still pass, which is how
a port of a check is shown to work - and a check fixed or improved on purpose (XIV) changes as fixed. Also written in (the GM, 2026-11-18: "gotcha; yeah we want to use this port to fix broken things as we find them, so it needs to be okay to have checks pass as we make those fixes; in general we should fix all known bugs in each step before moving on to porting the next step"): a check's verdicts change as a bug is fixed - a sheet a buggy check refused now passing, or an engine bug fixed changing a map - expected, never a regression; a ported check is shown to work by catching what it is meant to catch; each step's known defects are fixed, in every copy that still lives, before the next step's port. PATCH (wording that clarifies).

Version 2.35.0 (amended 2026-11-18, feature 449 T180): NO EXACTNESS STANDARD FOR A PORT OR A CHANGE. Principle XIII says
what a regression is NOT - an output that differs from what it replaces (other bytes, pixels, wording, order) while everything
works - and Principle X clause 15's "maps may move" widens from a change made for speed to every port and every change, and from
maps to every output. The GM, 2026-11-18, after a round-arbiter ruling held a port's diagnostics to PIL's exact pixels on image
formats nobody passes: "And whyyyyy did the arbitur rule that things must match exactly when I keep saying they don't have to so
long as everything works?!?!", and "yeah we should definitely amend our project guidelines and speckit constitution and whatever
else we need to update to clarify this and remove any references to things needing to be bitwise identical or anything like
that as an exactness standard" (earlier: "the resulting maps do NOT need to be bitwise identical!  I feel like I've said this
dozens of times", 2026-11-17). Everything works means: its tests pass, it does its job for its callers, its research claims
hold (2.35.1 restates what the checks owe: a drawn output must pass them and hold its research claims, a ported check must still do
its job, a check fixed on purpose changes as fixed (XIV); no verdict is "kept exact"). A byte comparison (`make diff-run`) shows what moved, a signal, never a bar.
Reproducibility (the same code and seed give the same output), integrity hashes and verbatim quotation are not exactness
standards and stay. Dependent templates: plan-template.md's performance bookends and XIII entry, spec-template.md's speed
note, phase-checklist.md's rebuild step. MINOR (a principle's scope widens).

Version 2.34.0 (amended 2026-11-02, feature 448): Principle X clause 5's floor EXEMPTS the engine code the Rust port replaces -
the GM: "We can relax that for the engine code at this pooint since that's going away, so long as we maintain it for our other Python code not currently slated to be removed (tools, automated checks for hand-drawn maps, etc)." The exempt files are one record, `docs/settings/coverage-exempt.json` (each stage's own files until its Rust lands, and
the modules the port leaves unreached), read by every floor through `l7r/diagram/ci/coverage_exempt.py`; their unrun lines are
reported as information; everything else, a new module included, owes 100% as before. MINOR (a principle's requirement changes).

Version 2.33.0 (amended 2026-10-26, feature 427 T03): Principle VI's performance bookends are WATCHED BY CALL COUNTS, their
timings recorded only - the GM: "keep recording the timings, but completely stop using timings as a gate on anything ... the
call counts themselves are the thing that we are gating on, because as you say, that is consistent ... something that would
need to be accepted by the arbiter and possibly raised to my attention if it is increasing by too much". Each snapshot records
each stage's Python calls per seed and size beside its seconds; a count up over the line (5% a stage on a seed, 2% the total,
GUESS), or a pair that cannot be compared, refuses the push until the round arbiter accepts; the timing band's flag of 2.30.0 is
retired, its bands printed for information. MINOR (a principle's requirement changes).

Version 2.32.2 (2026-10-26, feature 432): a round-arbiter ruling no longer reaches the GM after landing; it reaches him only
as a `for_gm` question that escalation-check keeps (the GM: *"Please file A through F as one feature"*). PATCH (where an
existing ruling goes; no principle added or removed).

Version 2.32.1 (2026-10-26): Governance's versioning policy states that upkeep takes no version, the GM's
2026-09-06 words, moved out of a session memory when project memories were retired. PATCH (a clarification).

Version 2.32.0 (amended 2026-10-25, feature 417 FR-003): a new Principle XIX, "Placed Right, Never Repaired" - every rule a
map keeps is one predicate, asked by its placer of each candidate before placing; no place-then-repair; finished-map checks
in the cohort and tests only; no admitted candidate means more room. The text is research.md R4's draft, numbered XIX
(XVII and XVIII were taken). The GM, 2026-10-25: "I also approve the new principle for the constitution." Dependent
template: the plan template's Constitution Check gains XIX. MINOR (a new principle).

Version 2.31.0 (amended 2026-10-18, feature 387 amendment 1): Principle X clause 15's "maps may move" widens from a placer,
fill or scatter to EVERY change made for speed - the GM: "anytime we are trying to make things faster, it's always okay for
maps to change, so long as the changes don't violate our research findings". A speed change may move maps, held to the rules and
the research claims rather than to identical output. MINOR (a principle's scope widens).

Version 2.30.0 (amended 2026-10-11, feature 375 amendment 5): Principle VI's performance bands become a FLAG, never a gate -
the GM: "it doesn't need to be a gate anymore". The bookends stay and record each stage's CPU seconds beside its wall seconds
and the machine's state (RAM, load, disk) at each snapshot's start and end; the band-1 line is 5% in every environment; the
scaling leg runs only when asked for; a pair over the line is flagged at the push and mentioned at landing, and no record is
owed. Measured: CPU time stretches with load on this laptop as wall time does (specs/375-enforced-wave-process/research.md
R4). MINOR (a principle's requirement changes: three bands owing records become a printed flag).

Version 2.29.0 (amended 2026-10-10, feature 370): Principle X clause 12's cap is HELD - ruff's statement count (PLR0915), 100
statements a function, by `scripts/gates/check-function-cap.py` first in `make static` and `make quick` and before every push,
over every tree but the write-once legacy pool and `specs/`. The GM: "Please go with 100. And we can document why 100 is the
number that we went with, like that it is the second most common value on GitHub from our initial survey" (131 of 1,209
repositories; specs/370-function-length-gate/research.md R1). This CLOSES clause 12's deferred expression-counting gate check,
carried as a TODO since v1.5.0. The escape is the clause's own annotation, now spelled: `# noqa: PLR0915 <why>` on the `def`
line. MINOR (a principle's requirement changes: ~1,000 logic units to 100 statements, and a check enforces it).

Version 2.28.0 (amended 2026-10-01, feature 294): map review runs on its OCCASION, not per changed map - the glyph check when
an element is new to a map, its glyph redrawn or its placement rule substantially changed; the whole-map review when a map is
new to the pool or a new form or tier; a fix check on a GM complaint's fix. What a placer or a test can make impossible is a
gate rule, not a review finding. The GM: "anything that we can make impossible through the placement algorithm or a test
should be done that way." MINOR.

Version 2.27.0 (amended 2026-09-30, feature 297): Principle X clause 15 no longer holds a PLACER to identical output - only a
CHECK that verifies a rule keeps "the index prunes, the exact test decides"; a placer, fill or scatter may decide by a faster
form and move maps, held to the rules. The GM: "if anything in our project guidelines says that maps can't change when making
optimizations then we should strike it and say the opposite." MINOR.

Version 2.26.0 (amended 2026-09-12, feature 235): the footnote forms are three - citation, absence, grounds (this entry
written 2026-09-30; the amendment bumped the footer without one). MINOR.

Version 2.25.0 (amended 2026-09-12, feature 226): Principle XVI's five-round cap is the spec's INITIAL acceptance;
an amendment made after a FAITHFUL verdict - mid-implementation or later - is re-reviewed on a counter reset to
zero, the GM's ruling when feature 226 reached eight rounds (four and a FAITHFUL fifth before implementation, three
on text amended when the implemented design changed under measurement). MINOR.

Version 2.24.0 (amended 2026-09-08, feature 218): Principle X gains clause 15, "An overlap check within a map
is performed in its efficient form" - the geometry that does not change during a scan is indexed once and each
candidate asks the index, never a per-candidate walk over every item on the map; the GM's words on the day the
windbreak went from 7.3 s to 0.5 s and the hinterland from 8.1 s to 1.3 s with byte-identical maps. The plan
template's Principle X entry asks how a new overlap check is indexed. MINOR.

Version 2.23.0 (amended 2026-09-08, feature 216): Principle VI gains "THE GATE ROLLS ONLY WHAT THE FLOOR NEEDS"
- the `make done` tests minimize the number of map rolls and roll only what is strictly necessary to reach 100%
coverage; a test that rolls more than that belongs in the tier above the gate (`tests/soak/`, the CI or AWS
tests), which is not a kind of test run today and is where such a test goes if one is ever made. The GM's words,
verbatim, on the day the roll count went from 37 to 3 (features 213-216). MINOR.

Version 2.22.0 (amended 2026-09-07, feature 211): Principle XII gains "A SOURCE IS JUDGED BEFORE IT IS
USED" - every cited work's registry entry says what it is and why it applies with its honest limitations
(two write-ups, written once, derived into the works list of every citations page that cites it); the
`source-applicability` agent judges a source when its write-ups land and BEFORE a session integrates its
numbers, claims or details into a map or a rule; a `research: physical` task carries a fifth box,
`source-applicability confirmed`. The record's notes moved to citations pages beside each research
page. GM 2026-09-07. MINOR.

Version 2.21.0 (amended 2026-09-07, feature 202): Principle XII gains "QUOTE THE TRANSLATION" - a
foreign-language passage is quoted in English translation, marked as a translation (from which language, by
whom), the original kept after the note as the verification anchor; the record's foreign-language quotations
converted. GM 2026-09-07.

Version 2.20.0 (amended 2026-09-07, feature 197): the Development Workflow gains a mandatory step - a
spec-kit feature NUMBER is claimed with `make claim SLUG=<slug>`, which hands it out under a host-wide
lock, and nothing else allocates one. The GM: *"two different sessions each end up claiming the same
spec kit feature number, and then this causes problems later when one clone needs to go back and update
their feature to use a different number ... a makefile target that selects the next feature number ...
using some file locking or other kind of multiprocess locking just to make sure that we always grab the
next available feature number."* What this replaces is the 2026-08-16 protocol - read main's `specs/`
after `sync-in`, take the highest plus one, let the push surface a collision - under which fourteen
numbers were claimed by two features, eight renumber commits landed between 2026-08-29 and 2026-09-06,
and main still carries two features numbered 195 (`specs/197-claim-feature-numbers/research.md` R2).
The tool reads every clone's UNPUSHED claims, which is the source the old rule could not see.
Dependent artifacts updated: CLAUDE.md "Concurrent sessions", `docs/session-clones.md`, the
`speckit-specify` skill, the root and skill Makefiles, `.gitignore`. A new obligation on every
session: MINOR.

Version 2.19.0 (amended 2026-09-06, feature 195): Principle XII gains "CITE ONLY WHAT CAN BE READ" - a
citation carries a passage that backs the assertion AND a link to a public page where that passage can be
read, or the source is not cited; this SUPERSEDES the 2026-08-27 clause (v2.11.1) that let a claim from a
summary of an unread source be asserted and cited labeled SUMMARY-ONLY - a summary is not a page. The record
keeps a SUMMARY-ONLY entry as the record of what was searched, never as a citation; an assertion with nothing
readable behind it carries an absence note. GM 2026-09-06.


Version 2.18.0 (amended 2026-09-06, feature 194): Principle XII gains "QUOTE WHAT YOU CITE" - a
reference supports an assertion by QUOTING the passage(s) of the source that support it, as a
footnote at the assertion (one per assertion, several in a sentence when it makes several); a
reference that is not quoted is not included; the `quote-check` agent confirms the quote is on the
page, that it supports the assertion, and that every relevant assertion carries a footnote, before
the entry lands; and the research record is HTML, its footnotes shown on hover. GM 2026-09-06.

Version 2.17.0 (amended 2026-09-05, feature 183): Principle XII's three-way classification of
every rendering decision - accurate / deliberate deviation / guess - becomes FOUR-way. The GM:
*"we should distinguish in our descriptions between 'deviations', which represent our fictional
setting being different from the actual history and historical places it is based on, and 'map
drawing conventions', which represent rendering glyphs on a map which are differently scaled or
differently colored than what the features would be in order to make the map more readable and
legible to human eyes."* What this replaces is one word doing both jobs: the deviation item named
"legibility (the well)" as its first example, and the interactive map opened the bund beans'
modal with "This is a deliberate deviation - ... the bead color is a deliberate deviation" - which
the GM ruled *"is not a 'deviation'. This is a map rendering convention."* Six of the seven
deviation-labeled classes were conventions (shrine, two bamboos, beads, stream, well); the grave
island stays a deviation. A convention's note takes the GM's form and ends with the real figure
from the record or an explicit "not found" - two research passes were run for the figures the
record lacked (the soybean plant; the well's shaft and curb). Dependent artifacts updated: this
repository's CLAUDE.md, the skill's SKILL.md, `interactive/CLAUDE.md`, `research/CLAUDE.md`,
`interactive/classes.py` (the `Label` type and `ANNOUNCED`), and every research entry, rule file,
code pointer and pool note that said "a deviation for legibility" (a measured census of 71 uses
of the word, each adjudicated - `specs/183`). `research/README.md` stated three until the GM
retired it, 2026-10-01. An existing principle materially expanded: MINOR.


Version 2.16.0 (amended 2026-09-04, feature 179): Principle VI's band-1 line becomes PER
ENVIRONMENT - 0.0% local, 2.0% CodeBuild, and 0.0% for any environment not named. The GM:
*"let's make the band one threshold per environment. with a noise floor of about two
percent"*. What this replaces is a line of `> 0` that fired on noise: feature 129's own
three snapshots of IDENTICAL code on one CodeBuild box produce six pairwise comparisons,
and BAND 1 FIRES ON FIVE OF THEM. The remote gate could therefore never go green on its
own merits, which is the residual feature 178 put to the GM rather than deciding. Bands 2
and 3 are untouched, so a real regression still escalates on the same lines; what the floor
drops is the mandatory explanation for an increase smaller than the machine's own noise,
and the increase is still printed. The number is the GM's, supported by measurement and
carrying a labeled guess: the noise was measured on the 36-vCPU box that this same feature
retires, and the 8-vCPU box's noise is unmeasured. Dependent artifacts updated: this
repository's CLAUDE.md, the skill's CLAUDE.md, `docs/guidance/engine/performance.md`,
`.claude/agents/perf-audit.md` (the agent that ADJUDICATES band 1) and
`l7r/diagram/tools/perf_bands.py`. An existing principle materially expanded: MINOR.


Version 2.15.0 (amended 2026-09-02, feature 174): Principle X clause 5 (100% line
coverage) becomes 100% ON EVERYTHING, WITH NO OPT-IN. The GM: *"a new tool absolutely
should silently owe one hundred percent coverage the day it lands. Going forward, we want
one hundred percent code coverage, period ... For tools, for our settlement generation,
for the automated checks on our hand drawn diagrams, for everything."* What this replaces
is a MEASURED SURFACE that had to be opted into - `[tool.coverage.run] source` named the
measured modules one by one, so 19 engine files and 1,843 statements carried no obligation
at all, and the config's own comment argued FOR that in the sentence the GM reversed. The
surface is now derived (`source = ["l7r"]`), the 94% `settlement/` ratchet and the
four-tree `--omit` are retired, and the floor is one `coverage report --fail-under=100`
over 22,520 statements on a plain `make done`. Templates touched: plan-template.md's
Constitution Check, which still required the floor "on pure-logic packages".


Version 2.14.0 (amended 2026-08-31, feature 173): Principle X clause 13 (Files Stay at
Human Scale) becomes GATED. It has been an ask-the-question line since v1.6.0 and the
question stopped being asked - the GM found ten files past the bar from their own laptop,
one of them at 4,369 lines, and ruled: *"one of the things that can run whenever we do a
make done can be to check the size of our files. And if any of them are too large, which
is to say over one thousand lines of code, then we fail the gate with a message that
explains that the clone responsible for this work must split up the file in the manner
prescribed in our project guidelines."* Both carve-outs survive unchanged - clause 13's
ordered data, now stated in the file as `FILE_SIZE_OK: <reason>` and enumerated by
`make audit`, and clause 14's derived roster. Enforcement, not a new rule: MINOR per the
versioning policy.

This CLOSES the v1.6.1 deferred TODO "Automated file-length check (flags source files past
the threshold lacking a justification header)", which is why the marker-with-a-reason shape
is the one specified rather than one the implementing session invented. Clause 12's
deferred expression-counting check on FUNCTIONS remains owed and untouched.

Sections updated:
  - Core Principles: Principle X clause 13's closing sentences.

Templates requiring review/update:
  ✅ CLAUDE.md - "Files stay at human scale" says GATED; the file-size row
                              moves out of "Deliberately NOT enforced" and
                              into the enforcement table.
  ✅ Makefile - `lint` runs the check; the `audit`
                              section reports the carve-outs instead of
                              saying the rule is ungated on purpose.

PRIOR (2.12.0 → 2.13.0):

Version 2.13.0 (amended 2026-08-28, feature 134): Principle XII gains "A SOURCE CARRIES ITS
LINK" - every SOURCES.md key records the URL where the source can be read (or an explicit
`URL: none - <why>`), because the interactive map links its references to them; the 228
pre-rule sources were linked in one pass.


Version 2.12.0 (amended 2026-08-27, feature 133 T46): Principle XII gains "A WORLD TASK CARRIES
ITS RESEARCH AS CHECKBOXES" - every task classified rendering/physical at creation; a physical
task's three research sub-boxes (research pass, source-reader confirmed, recorded and cited) must
be ticked before the task is; enforced by `tests/test_task_research_boxes.py`. MINOR.

Version 2.11.1 (amended 2026-08-27, feature 133 T44, the GM's clarification): a claim from a
search summary of a paper that cannot be read MAY be asserted and cited - labeled SUMMARY-ONLY;
only citing a summary as if read is forbidden. PATCH.

Version 2.13.0 (amended 2026-08-27, feature 135): the Development Workflow's "Quick runs the
unit form" gains three consequences - three test trees and no roster (the directory decides when
a test runs), a seed sweep is a different test and lives in `tests/full/`, and a rolled map nothing
changed is served from the roll cache - quoting the GM's audit request. MINOR.

Version 2.11.0 (amended 2026-08-27, feature 133 T44): Principle XII gains "READ WHAT YOU CITE" -
a source is cited only after the session has read the text itself, never from a search summary
or another page's paraphrase; an unfetchable source is not cited as read. MINOR.

Version 2.10.0 (amended 2026-08-27, feature 133 T43): Principle XII gains "EVERY RESEARCH FINDING
CITES ITS SOURCES, AND A SOURCE IS SOMETHING A READER CAN CHECK" - the GM's rule that citations are
stored, not only reported, for the interactive map's sake; the source-quality order; AI-generated
encyclopedias (Grokipedia) are never citable; a web-search summary is a pointer, not a source.
MINOR.

Version 2.9.0 (amended 2026-08-26, feature 133 T22): "Quick runs the unit form; the gate runs the
integration form" - the GM's clarification that the quick suite had been carrying integration and
end-to-end tests at unit-test size and cost. Four consequences written in: the gate is always
EXHAUSTIVE; a test with a quick form runs it in quick and its full form at the gate; tests that
exercise the tooling by running it carry `tooling` and run in quick only when the tooling changed
since the last green gate; the bad-map corpus replays at the gate, not in quick. MINOR.

Version 2.8.0 (amended 2026-08-26, feature 133 T19): the Development Workflow gains "A test's cost is a
cost, and the phase sets the standard" - the GM's ruling that, in this phase, a slow test must earn
its time: sweeps run a documented subset by default and their exhaustive form on request
(`EXHAUSTIVE=1`), with the last exhaustive green recorded in the docstring; the balance may swing
back when wrong maps become the larger problem. MINOR.

Version 2.7.0 (amended 2026-08-26, feature 133): Principle XII gains "A GUESS IS THE LAST RESORT - THE
RESEARCH PASS ALWAYS RUNS FIRST": any decision that would be labelled a guess gets the search pass
before it is recorded, whoever raised the question and however small it looks (the GM: *"that is the
kind of project that this is"*). MINOR.

Version 2.6.0 (amended 2026-08-26, feature 133): the Development Workflow gains "Reviews run at
acceptance and unlock, in the background" - under the scope lock the GM is the reviewer of the one
map on the sheet and no per-task `settlement-review` runs; a review never blocks the GM's look and is
never waited on; every pass is a ledger row. Also: linters autocorrect, never fail (ruff --fix +
format in place); the batching guard exempts image reads. MINOR.

Version 2.5.0 (amended 2026-08-26, feature 133): Principle XII gains "EVERY RENDERING DECISION IS
CAPTURED FOR THE READER WHO WILL CLICK ON IT" - the GM's statement of the long-term goal (interactive
HTML maps where a player hovers or clicks a feature and learns what it is, why it is there, and
whether it is historically accurate, a deliberate deviation, or a guess) and the three-way
classification every decision must carry from now on. The spec template gains a mandatory
"Decisions Recorded" section; the plan template's Constitution Check gains the row. MINOR.

Version 2.3.0 (amended 2026-08-25, feature 133): the Development Workflow gains "Iteration
wall-clock is the cost" - the GM's statement of the goal every guard, gate and switch in this
repository serves, recorded so every future session judges its commands, its tooling proposals and
its use of the tooling against it.

Version 2.2.0 (amended 2026-08-25): history is never rewritten - no squashing, no rebasing, no
amending of shared commits, no force pushes (GM 2026-08-25), enforced by the repo-safety hook. A
new rule in Principle VI: MINOR.

PRIOR (2.0.0 → 2.1.0):

Version 2.1.0 (amended 2026-08-25): Principle VI's performance clause becomes the GM's three-band
matrix (feature 129): any increase on the total or any seed owes an explanation confirmed by the
perf-audit subagent; >5% / >10% the subagent's escalated audit on the three criteria; >10% / >20%
the GM's personal sign-off before the push - each environment judged against its own history, a
cross-environment comparison refused. The 10% merge-blocking cap is retired (the GM: no ceiling so
long as the reviewer agrees). Records are bound to commit + numbers; the push enforces them. MINOR:
an existing principle materially expanded.

PRIOR (1.16.0 → 2.0.0):

Version 2.0.0 (amended 2026-08-25): THIS REPOSITORY'S EDITION. The constitution was copied verbatim
from gm-assistant when feature 131 split the diagram skill into its own repository, and the GM asked
for the copy to be fixed. Principles I (viewports) and II (design) govern a webapp this repository
does not contain; they are retained AS NUMBERED so the dozens of references to III-XVIII by numeral
stay true, and marked NOT APPLICABLE HERE with a pointer to gm-assistant's edition. Principle V's
canonical-sync exception is gm-assistant's; here SOURCE blocks are frozen excerpts. Principle VI's
UI bullet, Principle X's chargen references, the Technical Standards (Playwright, CherryPy, Fly,
configobj), the screenshot workflow, the memory path and the runtime-guidance path are rewritten
for /diagram. Nothing that binds the diagram engine changed in meaning. MAJOR, because two
principles are scoped out of force - the honest label for "removed", even though their numbers stay.
The version history below this entry is gm-assistant's and is kept as the shared lineage.

Templates requiring review/update:
  ✅ .specify/templates/plan-template.md - Principle I/II gate entries now say "not applicable in
                              this repository" and the VI entry names make done / the review agents.
  ✅ CLAUDE.md - the version line.

PRIOR (1.14.0 → 1.15.0):

Version 1.15.0 (amended 2026-08-24): adds Principle XVIII - a guard ships with its test companion and
that companion RUNS in the gate. Motivating measurement: the enforcement audit found eight hook
scripts, eight test companions, and nothing executing any of them. Also records the two-directions
rule (fire, and stay quiet), the mention-is-not-an-invocation failure that produced seven false
positives in one feature, and the escape-checked-first rule without which a guard cannot be repaired
through the channel it guards. Enforced by `make hooks-test` as a gate phase. New principle: MINOR.


Version 1.14.0 (amended 2026-08-24): adds Principle XVII - a session never creates or edits a
README. The reason is mechanical rather than stylistic: a README is not loaded into context, a
directory CLAUDE.md is, so knowledge parked in a README is found only by luck. Motivating case: the
"an append-only log must be a DIRECTORY, because concurrent clones conflict" rule lived in
dev/perf-log/README.md; a session read and quoted it during an audit, then created a single-file
run-log.jsonl hours later. Three such READMEs became CLAUDE.md files in the same change, and
rust/guard/src/guards/readme_hooks.rs enforces it. New principle: MINOR.


Version 1.13.1 (amended 2026-08-24): Principle XIII gains one clause - a detached
worktree baseline is a starting point, not a verdict, and each failure it reports is
checked against the clone before being called pre-existing. A fresh worktree does not
carry GITIGNORED artifacts, so tests that read them fail there for reasons unrelated to
the code. Measured during feature 127: the worktree gate reported 2 failures that both
passed in the clone at the same commit, the worktree holding 20 pool PNGs against the
clone's 28. Amendment: PATCH - it strengthens the accuracy of an existing procedure
without changing what the principle requires, the same call made for 1.12.1.


Version 1.13.0 (amended 2026-08-24): adds Principle XVI (Build What Was Asked;
Fidelity Is Not Self-Adjudicated). The default is the literal request, exceptions
are presumed wrong, and neither an exception nor a finished specification is
graded by the session that produced it - both go to an independent Opus 5
subagent, the spec reviewer receiving the GM's request VERBATIM rather than the
plan. Three review rounds, then escalate to the GM. New principle: MINOR.
Motivating case: feature 126, asked for as "farmhouses before lanes", was
specified as farmhouses before lanes EXCEPT the connector and the field spur -
an unrequested carve-out written by the implementing session and then implemented
faithfully, so the feature under-delivered while every instruction was followed.
This extends Principle I's author-is-not-reviewer rule from outputs to the
specification itself, which was the last artifact a session both wrote and graded.


Version 1.12.1 (amended 2026-08-23): replaces the two-command reference-first
workflow with ONE self-scoping command. `make maps` reads how the last run went -
passed means the whole tier with every failure reported, failed means the
reference map alone stopping at the first problem, and only widening once it is
clean. One piece of state drives both scope and verbosity. The two-command
version lasted about an hour before its own author reached for the expensive one
by habit, which is the argument: a choice is a thing that gets chosen wrong under
pressure. Applies to every settlement tier, not just hamlets. Amendment: PATCH -
it strengthens the enforcement of an existing principle without changing it.

Version 1.12.0 (amended 2026-08-23): makes the reference-settlement rule
STRUCTURAL rather than advisory. Every step of a generator feature is now two
steps - working on the reference settlement, then working across the pool - and
both are tasks with their own verification. The tooling defaults to the cheap
thing on purpose (SUPERSEDED BY 1.12.1 - that version's two commands, `make
map` and `make full-hamlet-sweep`, are gone; use `make maps`), because a wide
sweep that is cheap to invoke is what lets a session drift onto it unnoticed.
`make done` remains the backstop, which is what makes narrow defaults safe: the
gate re-checks the whole pool, so forgetting the sweep costs time, never
correctness. Amendment: MINOR. Motivating measurement: feature 126 spent five
10-12 minute four-map cycles chasing one connectivity defect that the reference
hamlet answered in 67 seconds - and the slow loop was itself the cause, because
waiting ten minutes for an answer is what tempts a session into guessing another
fix instead of measuring again.

Version 1.11.0 (amended 2026-08-23): adds Principle XV (Keep Going) and
rewrites Principle XIII's exits. The GM starts work and leaves the computer
for hours, so a session that stops to ask which option to take costs that
entire span, not a few seconds - and when one of the options is "fix it and
make it work", that is always the answer. XIII's three exits are no longer a
menu: FIX is the expected outcome, REVERT requires a written impossibility
investigation rather than a preference, and a WAIVER is the GM's to grant
after a fix has genuinely been attempted. Also adds the performance bookends
to Principle VI and the single-artifact rule for generators. New principle:
MINOR per the versioning policy. Motivating case: feature 126 (2026-08-23),
which produced four successive wrong diagnoses without measuring between
them and then stopped to ask the GM to choose among three options, one of
which was simply to fix the defect.
MINOR: Principle XIV (Fix Defects Where You Find Them) ADDED (GM-directed,
2026-08-17): "anytime we are working on the diagram skill and you in the
course of implementing a feature come across some new defect - even if it is
a defect that did not have anything to do with what you were working on - I
would like you to fix it as part of that work ... in general, we should fix
bugs before writing new code." A defect found during a piece of work is
fixed in that work; the ONLY exception is one whose fix would be a complete
overhaul or a giant architectural change, which is deferred with the
measurement and the sketch. This deliberately NARROWS Principle XIII's
"ledgered, not fixed under someone else's feature": that clause governs the
MERGE BAR (a pre-existing failure does not block your push) and no longer
licenses ledgering a defect you found and could have fixed. New principle:
MINOR per the versioning policy. Motivating case: the /diagram paddy
size-floor work (2026-08-17), where three `settlement-review` findings -
lane frontage regressed past the engine's own recorded 94 ft threshold, the
three shared byres collapsing onto three farmsteads, and a windbreak clipped
with 23 clumps drawn wholly off-canvas - had nothing to do with paddy basin
size, and the GM directed that all three be fixed before the feature landed
rather than ledgered. The rationale in his words: keep the foundation rock
solid, then hold that level of functionality as the skill expands into new
settlement types.

Sections updated:
  - Core Principles: Principle XIV added; Principle XIII's "ledgered, not
    fixed" sentence now cross-references XIV so the two do not read as
    contradicting each other.

Templates requiring review/update:
  ✅ .specify/templates/plan-template.md - Constitution Check gains a
                              Principle XIV entry.
  ✅ CLAUDE.md - "Verification before reporting done" gains the
                              fix-what-you-find rule.
  ✅ CLAUDE.md - the always-on list gains it, since
                              /diagram is where it bites hardest.
  ✅ docs/guidance/process/reviews.md - states that a review finding
                              outside the delta is still yours to fix.

PRIOR (1.7.0 → 1.8.0):

PRIOR (1.8.0 → 1.9.0):
MINOR: Principle XII (Historical Grounding Bookends) gains two GM-directed
rules, 2026-08-18. (a) RESEARCH PRECEDES A RULING: a question about how a
place was actually built, farmed or lived in is answered by a research pass
BEFORE it reaches the GM, and an ask that does reach them must state what was
searched and why the finding does not settle it. Binds the review loop above
all, since a reviewer's "wants a one-line ruling" describes a question, not a
delegation. (b) TWO SUPPORTABLE ANSWERS BECOME A KNOB, NOT A CHOICE: where
research shows a thing was genuinely done more than one way, the variation
becomes a tunable per-settlement knob rather than a pick, because a project
goal is settlements within historical norms that differ from one another as
far as the research justifies - players must tell two maps apart at a glance.
This AMENDS the existing calibrated-liberty clause and takes precedence where
they differ; liberty survives only for a DEGREE along a continuum, never for a
choice between distinct FORMS. Motivating cases: the byre-beside-a-well and
back-rank-access questions, both of which had been queued as GM rulings and
were answered by a single research pass.

PRIOR (1.7.0 → 1.8.0):
MINOR: Principle XIII (No Known Regressions) ADDED (GM-directed,
2026-08-17): "never count our work as being done when there are known
regressions. Nothing should EVER be merged back into main if even one
single new regression was added." Two independently-binding halves - work
is not done while a known regression exists, AND nothing merges to main
carrying one. A regression is defined against a MEASURED baseline (taken on
unmodified code, in a detached worktree, never a stash); pre-existing
failures are explicitly NOT regressions and stay ledgered. The principle
enumerates what does NOT excuse one - smallness, "it is only a cohort
seed", having documented it, being net-positive, and the residue having
"rotated" under a re-roll - and names the only three exits: fix, revert, or
an explicit GM waiver for that specific regression. New principle: MINOR
per the versioning policy. Motivating case: the /diagram fan-toe needle fix
(2026-08-17), which resolved the GM-ruled sunburst on all four shipped
hamlets and 22 of 24 cohort seeds while regressing seeds 9 and 11 on
paddy_plot_seams_shared - net-positive, fully diagnosed, ledgered with an
implementation sketch, and under this principle still NOT mergeable.

Sections updated:
  - Core Principles: Principle XIII added.
  - Governance/Compliance: the stop-work procedure may commit in-clone but
    MUST NOT push a regressed state.

Templates requiring review/update:
  ✅ .specify/templates/plan-template.md - Constitution Check gains a
                              Principle XIII entry (baseline measured,
                              zero new regressions at merge).
  ✅ CLAUDE.md - "Verification before reporting done" gains the
                              no-regressions merge gate; the session-clone
                              stop-work procedure now states the push bar.
  ✅ CLAUDE.md - the cohort-baseline rule now says
                              a rotated residue is not a defense.

PRIOR (1.6.1 → 1.7.0):
MINOR: Principle X clause 14 (Rosters That Restate Code Are Derived, Not
Maintained) added (GM-directed, 2026-08-16). Clause 13 says a large file
prompts the split question; clause 14 says a roster-shaped file - one whose
bulk restates declarations the code already carries - takes a different
fix entirely: census the consumed surface, move the roster's safety
property into a guard test proven to fire, then DERIVE the surface (star
imports for re-export __init__s, introspection/generation for derivable
registry rows) instead of maintaining or splitting the roster. Drawn from
feature 027 (check_village/__init__.py, 3,148 -> 63 lines, zero consumer
changes), the named exemplar. New rule: MINOR per the versioning policy.

Sections updated:
  - Core Principles: Principle X clause 14 added.

Templates requiring review/update:
  ✅ .specify/templates/plan-template.md - Principle X gate entry extended
                              with the clause-14 derive-don't-maintain
                              commitment.
  ✅ CLAUDE.md - "Files stay at human scale" operational mirror extended
                              with the clause-14 short form + the 027
                              exemplar pointer.

Deferred TODOs:
  - (carried) automated file-length check; clause 12's deferred
    expression-counting gate check.

PRIOR (1.6.0 → 1.6.1):
PATCH: Principle X clause 13 (Files Stay at Human Scale) clarified
(GM-directed, 2026-08-16): unit TEST files are covered exactly as source
files. The managed cost is context-window tokens, and a test file is loaded
under the same conditions as source - a session loads test_settlement.py to
modify one test the same way it loads settlement.py to use one function - so
nothing about being a test changes the economics, and tests get no
exemption. The ordered-data justification (a registry whose row order is the
execution contract) remains the only carve-out. Clarification of existing
reach, no new rule: PATCH per the versioning policy. Motivating case:
test_checks.py (11,475 lines) and test_settlement.py (7,123 lines), split by
feature 025 alongside settlement.py itself.

Sections updated:
  - Core Principles: Principle X clause 13 wording extended (tests
    included).

Templates requiring review/update:
  ✅ .specify/templates/plan-template.md - Principle X gate entry says
                              "source or test file".
  ✅ CLAUDE.md - "Files stay at human scale" operational mirror says tests
                              are covered.

Deferred TODOs:
  - Automated file-length check (flags source files past the threshold
    lacking a justification header) - recorded alongside clause 12's
    deferred expression-counting gate check.

PRIOR (1.4.2 → 1.5.0):
MINOR: Principle X (Python Discipline) materially expanded - clause 12
(Functions Stay at Human Scale) added (GM-directed, 2026-08-15). A function
past a few hundred logical statements is suspect; past ~1,000 it is a defect
unless an inline annotation justifies why it must remain one body. Measured
in logic units (statements/expressions), never raw lines, so wrapped strings
and long call signatures never force a split. The 10-line-function dogma is
explicitly rejected. Motivating case: check_village.py's gate() reached
12,944 lines one check at a time, and the cost surfaced as an architecture
problem (nothing inside it could be invoked separately) before anyone chose
it.

Sections updated:
  - Core Principles: Principle X clause 12 added.

Templates requiring review/update:
  ✅ .specify/templates/plan-template.md - Principle X gate entry now names
                              the function-scale clause.
  ✅ CLAUDE.md - spec-kit working-style + single-constitution notes land in
                              Development Workflow the same day.

Deferred TODOs:
  - Automated expression-counting gate check (fails past threshold unless
    the function carries the justification annotation) - recorded in
    Principle X clause 12 as future work, deliberately not implemented as
    part of the 2026-08-15 gate-registry feature.

PRIOR (1.4.1 → 1.4.2):
PATCH: Technical Standards runtime bump - Python 3.13 -> 3.14 (GM, 2026-07-20),
matching the new standard dev container; the Fly prod image, both lockfiles,
both pyproject.toml pins (webapp + diagram skill), and CLAUDE.md move together.
Also drops the stale note that the chargen webapp pinned 3.10 (it no longer
does). No principle changes.

PRIOR (1.4.0 → 1.4.1):
PATCH: Principle XII gains a "calibrated liberty" clause (GM, 2026-07-19) -
where research shows a thing is plausible but the DEGREE is genuinely unclear,
a favorable reading within the plausible range may be chosen deliberately, on
condition that the choice and its range are disclosed in research.md and beside
the rule in code. Conjunctive conditions; does not license inventing a range or
overriding a finding that is actually clear. Also CORRECTS a factual claim in
XII's own motivating example: the 桑基魚塘 dike-pond system did NOT replace
rice across whole districts as the norm - the mixed scatter was normal, and the
principle's opening gate caught the error on its first outing (feature 010).

PRIOR (1.3.0 → 1.4.0):
MINOR: Principle XII (Historical Grounding Bookends) ADDED - any feature that
changes what a generator asserts about the world must open with a historical-
grounding analysis and close with a verification of the RENDERED ARTIFACT.
Motivated by the /diagram `rape` land-use overlay, which passed every
automated check and its tests while depicting two seasons of one crop
rotation standing simultaneously; only looking at the picture caught it.

PRIOR (1.2.0 → 1.3.0):
Principle I (Accessibility-First Viewports) materially expanded
to require scroll-through verification and to forbid column-height
asymmetry past 2.5× ratio. The added requirements were already implicit
in the principle's intent but had been missed in practice because no
artifact captured them - the new dom_audit layout-balance rule + the
multi-scroll contact sheets in screenshot.py now enforce them.

Principles (12) - Principle XII added; Principle I previously expanded:
  I.   Accessibility-First Viewports (NON-NEGOTIABLE)        [EXPANDED]
  II.  Bold, Intentional Design                              [unchanged]
  III. Pool Data Conventions                                 [unchanged]
  IV.  One Canonical Home for GM Source                      [unchanged]
  V.   Protecting the GM's Writing (NON-NEGOTIABLE)          [unchanged]
  VI.  Verify Before Reporting Done                          [unchanged]
  VII. De-Localized Generation by Default                    [unchanged]
  VIII.Direct Voice Over Framing Distance                    [unchanged]
  IX.  Setting Integration                                   [unchanged]
  X.   Python Discipline (NON-NEGOTIABLE)                    [unchanged]
  XI.  Japanese Authenticity (NON-NEGOTIABLE)                [unchanged]
  XII. Historical Grounding Bookends (NON-NEGOTIABLE)        [ADDED]

Sections updated:
  - Core Principles: Principle I expanded with layout-balance + scroll-
    through-review rules.
  - Development Workflow (operational mirror in CLAUDE.md): contact-sheet
    artifact + persona-based review now required for UI changes.

Templates requiring review/update:
  ✅ webapp/tests/screenshot.py - produces multi-scroll contact sheets.
  ✅ webapp/tests/dom_audit.py - adds layout-balance rule (sibling-height
                              ratio cap inside flex/grid containers).
  ✅ /gm-assistant/.claude/agents/frontend-review.md - new independent
                              reviewer agent (Constitution mirror).
  ⚠  .specify/templates/plan-template.md - Constitution Check entry
                              for Principle I should now mention "no
                              dead-space; contact sheet attached".
                              Deferred until next /speckit-specify run.

Deferred TODOs: none.

------------------------------------------------------------
Version 1.2.0 history (amended 2026-05-27):
  Principle XI (Japanese Authenticity) added covering kanji ↔ romaji ↔
  meaning alignment.

Version 1.1.0 history (amended 2026-05-27):
  Principle X (Python Discipline) added; Technical Standards / Workflow
  expanded with concrete tooling (ruff, mypy, pytest-cov, uv pip compile,
  configobj, pydantic-settings).

Version 1.0.0 history (initial ratification on 2026-05-27):
  Introduced Principles I-IX, the Technical Standards / Development
  Workflow / Governance sections, and the Constitution Check gate in the
  plan template.
-->

# L7R Diagram Constitution

This constitution governs the L7R Diagram project - the settlement and building
map generator (`/diagram`) for a custom Legend of the Five Rings tabletop RPG
setting, split out of the GM's `gm-assistant` toolkit on 2026-08-25 (feature
131). It is the highest-level guide for how Claude Code agents and human
contributors collaborate on this codebase. All specifications, plans,
implementations, and reviews MUST comply with the principles below.

It began as a verbatim copy of gm-assistant's constitution and the two diverge
from 2.0.0. The principle NUMBERS are shared lineage and are never reused: every
spec, plan, hook message and code comment in this repository cites principles by
numeral, so a principle that does not apply here is kept in place and marked
rather than deleted.

## Core Principles

### I. Accessibility-First Viewports (NON-NEGOTIABLE)

**NOT APPLICABLE IN THIS REPOSITORY.** This principle governs the webapp and
generated HTML pages, which live in gm-assistant. The diagram repository ships
SVG/PNG maps reviewed by `settlement-review`, `building-review` and
`size-audit` (Principle VI), not browser pages. The text is retained unchanged
for the shared numbering; gm-assistant's edition is the one in force for it.

The GM uses Chrome at 200% browser zoom on a 1850×1173 outer window
(effective CSS viewport ≈ 925×525). All UI work - webapp pages, generated
HTML, embedded previews - MUST be verified at the GM's actual viewport at
**both 100% and 200% zoom** before being declared done.

The following are **clipping** violations:
- Text truncated by `text-overflow: ellipsis` where the truncated portion
  carries information (clan names, named entities, type descriptors, etc.).
- Text or visuals clipped by `overflow: hidden` because a child exceeded
  its container's width or height.
- Elements whose `scrollWidth` or `scrollHeight` exceeds their corresponding
  `offsetWidth` or `offsetHeight` (excluding intentional internally-scrollable
  regions).
- Sticky / fixed elements that occupy more than ~25% of the 200%-zoom viewport
  height without strong justification.
- Tap/click targets smaller than 32×32 CSS pixels.
- Body / paragraph text smaller than 1rem; small-caps labels smaller than
  0.7rem.

The following are **balance** violations (added in v1.3.0):
- Inside a horizontal flex or grid container ≥600px wide with two or more
  visible children, sibling-element heights MUST NOT differ by more than
  **2.5×** when the taller sibling exceeds 200px. (The original failure
  mode: a short hero column beside a tall card stack produces a column of
  dead space below the hero when the user scrolls. Either bring the
  short column up in height or stack the layout vertically.)
- A vertical region larger than **30% of the viewport height** that is
  empty of content, decoration, or intentional negative space (no
  watermark, no rule, no whitespace clearly serving the composition) is
  itself a violation. Empty space is allowed only as a designed element.

A UI change is not complete until the verification workflow has produced:
  (a) **screenshots at the four standard viewports** (GM-100 1850×1050,
      GM-200 925×525, tablet 800×1100, mobile 390×844), captured as
      **multi-scroll contact sheets** for any page taller than 1.3× the
      viewport so mid-scroll layout is visible;
  (b) a **zero-issue DOM-audit report** covering both clipping and
      layout-balance rules above;
  (c) a **persona-driven review pass**: the reviewer (whether the same
      agent, the GM, or the frontend-review subagent at
      `.claude/agents/frontend-review.md`) MUST consider the page from
      the user's perspective ("Eli is opening this page; what is he
      trying to do here?") rather than as a static visual artifact.

The author of a UI change SHOULD NOT also be the sole reviewer. Where
practical, route the contact sheet to the frontend-review subagent for an
independent pass. The author rationalizes choices the reviewer would not.

### II. Bold, Intentional Design

**NOT APPLICABLE IN THIS REPOSITORY** - same reason as Principle I: it governs
frontend pages, which this repository has none of. Map style is governed by the
skill's own style library and design doctrine (`SKILL.md`,
`settlements/`, `buildings/`). Text retained for the shared numbering.

Frontend work uses the official `frontend-design` Claude Code plugin and
follows its discipline: commit to a clear aesthetic direction per page,
avoid timid neutrals and generic AI aesthetics, and reject default typefaces
that no longer carry character (Inter, Roboto, Arial, system sans). Where the
content is Japanese-themed, the typographic system MUST pair a distinctive
display serif with a refined body serif and a Japanese mincho face; the
current canonical pairing is **Fraunces + EB Garamond + Shippori Mincho**.

A coherent palette is preferred to a balanced one: dominant tone, sharp
accent, intentional negative space. The current canonical palette is warm
washi paper, sumi ink, and vermillion accent (`#F4E8CC` / `#14110E` /
`#B8332A`). Deviations are permitted but MUST be deliberate, not accidental.

### III. Pool Data Conventions

Generated content of a kind that recurs (relics, names, vows, swords, etc.)
lives as individual markdown files with YAML frontmatter, organized into
per-category directories under `/.claude/skills/<skill>/pool/<category>/`.
Each entry's frontmatter MUST carry the fields needed for scriptable
filtering - at minimum a category slug (e.g. `fortune`) and a clan
designator (`clan: any | crab | crane | ...`).

Pool entries MUST be reusable across campaigns. They MUST NOT bake in
specific cities (`Kyuden X`, `Shiro X`, `Shinden X`) either in frontmatter
or prose. Where a clan-level designation is appropriate, use that (e.g.
"a temple of Ebisu in Crab lands"); where no clan is implied by the named
entity, use `clan: any`.

### IV. One Canonical Home for GM Source

Each piece of GM source content - text inside `<!-- SOURCE: GM NOTES - DO
NOT MODIFY -->` markers - has exactly **one** canonical home file. Other
files that need that content reference it by path and section rather than
duplicating the SOURCE block. This keeps canonical-source syncs surgical:
when the GM updates their notes, only one downstream file must change per
concept, and drift between duplicate copies is impossible.

When deciding where a source block belongs:
- Generation guidance (how to write a kind of thing, with worked examples)
  belongs in the relevant skill's `SKILL.md`.
- Setting reference (demographics, geography, hierarchies, fixed facts)
  belongs in a file under the relevant reference directory.
- If both, place it where the content leans heavier and have the other
  side reference.

**Exception:** `/notes/canonical-source.txt` is a sync diff baseline; it
intentionally mirrors the GitHub canonical source and is the one duplicate
the system requires.

### V. Protecting the GM's Writing (NON-NEGOTIABLE)

Content between `<!-- SOURCE: GM NOTES - DO NOT MODIFY -->` and
`<!-- END SOURCE -->` markers is the GM's original writing. It MUST NEVER
be modified, rephrased, summarized, reworded, or "improved" by any agent.
Only the GM may edit those sections, and only when they explicitly
instruct an agent to do so.

There is no automated exception in this repository. (gm-assistant's edition
carries one - its canonical-source sync workflow.) Here a SOURCE block is a
frozen point-in-time excerpt of the GM's notes; drift from the canonical
`/host-l7r-repo/setting/l7r.md` is expected and is never "corrected".

AI-generated content (preferences, generation instructions, examples of
liked/disliked output, scaffolding, layout text) lives outside SOURCE
markers and MAY be updated freely.

### VI. Verify Before Reporting Done

No agent or skill may report a task complete without verifying the actual
artifacts. Specifically:

- **Code**: the gate is `make done` at the repository root (the hook
  suites, `make static`'s lint, format, and each crate's tests under its
  100% coverage floor - nothing runs outside make, per feature 127).
  (v2.38.0, feature 449 T251, upkeep: the Python's type check and pytest
  went with it, T158 and T213.) **100% line coverage on
  everything** - not a target and not opt-in (GM 2026-09-02). External boundaries are tested via saved fixtures, not via
  transport-layer mocks.
- **THE GATE ROLLS ONLY WHAT THE FLOOR NEEDS** (v2.23.0, GM 2026-09-08, feature 216): *"the make done tests
  are trying to minimize the number of map rolls and are doing only what is strictly necessary in order to
  reach one hundred percent code coverage. the correct place for the kind of test in which we make more map
  rolls than are strictly necessary is in the AWS tests. or the CI tests if we want to speak of it
  generically. Currently, that is not a type of test that we actually run, but that is the correct place for
  that type of test if we ever decide to create it."* So a gate roll exists for engine lines nothing else
  reaches - `make roll-audit` measured that per roll off the gate's own coverage baseline, and the roll
  census (feature 213) enforced the roster it produced (both gone with the Python engine, feature 444 T39); a behavior asserted on a real map that no coverage
  line requires is a unit test of the placer that decides it, or a test in `tests/soak/`, the tier above
  the gate, which no ordinary run collects. The count on the day this was written: 37 rolls of 14 hamlets at
  the start of feature 213, 3 of 3 after 216, 2 of 2 after 217, NONE of its own after 219 (the five shipped maps are
  rolled cold when their key moved and served warm; the GM retired the immune requirement on 2026-09-08). AND THE GATE MEASURES IT (feature 217, GM
  2026-09-08: *"if it is literally ever possible for us to achieve one hundred percent code coverage in our make
  done tests, Without adding a new map roll to the unit tests. then we should always do that"*): the census
  verdict computes, for every rostered roll, the engine lines its coverage context reaches that no other context
  of the run reaches, prints the count and the lines on every gate, and FAILS a roll with none - zero means the
  roll can be removed with 100% kept. The roster (`tests/rolls.py`) is a guard file: a row is added with a stated
  reason in the diff and points at the research section recording the audit that justified it; the next gate
  runs FULL. A shipped map's roll (the pool sweep) is printed and never failed - the pool's membership is the
  GM's exhibit decision. RETIRED (v2.38.0, feature 449 T251): the census verdict and its roster went with
  pytest (T213) and no check replaces them; the GM's two rulings above stand as the aim. Beside it stands
  the later rule of feature 444 amendment 5 (FR-020, the GM 2026-10-31: *"Yes, I agree with your proposals
  and refinements. Please write up that amendment and then implemente it."*; and 2026-11-07: *"We should
  probably avoid fixed seeds because of overfitting"*): at the port switch's `rust-only`, `make done` runs
  `make seeds`, the failing-seed list and fresh seeds of each field form. That later, specific approval
  governs what `make done` rolls; the 216 rule governs every other roll a test would add.
- **Maps**: a map's change is reviewed by the check its OCCASION owes
  (v2.28.0, feature 294: an element new to a map or re-drawn or re-placed
  -> `glyph-check`; a Mode B map new to the pool -> `settlement-review`; a
  GM complaint's fix -> `fix-check`; a Mode A plan new or revised ->
  `building-review` + `size-audit`) before it ships (the author is not a
  reliable reviewer of their own visual output); `review-gate.sh` enforces
  it at push time.
- **Delegated work**: When a subagent or skill reports completion, the
  caller MUST spot-check the artifacts (read a sample of changed files,
  run a verification query) before relaying the result to the user.
  "The agent said it was done" is not sufficient.

- **Generators: ONE ARTIFACT UNTIL IT WORKS, then the sweep** (GM 2026-08-23).
  A change to a generator is proven on a SINGLE named artifact first. The full
  cohort / pool sweep runs once, AFTER that artifact is fully working - never as
  the loop you iterate inside. Feature 126 is the case that produced this clause:
  a 48-map cohort was launched while the approach was still being tried out, one
  seed near-hung, and thirty minutes bought no result at all. A single hamlet
  rebuilds in well under a minute, so the same thirty minutes is thirty
  experiments instead of nothing.
  - The canonical hamlet is **Inashiro**, unless the feature names a better one
    and says why.
  - **EVERY STEP OF A FEATURE IS TWO STEPS** (GM 2026-08-23): get it working on
    the reference settlement, THEN get it working everywhere. A plan or task list
    that says only "make X work" is incomplete - it must say "make X work on the
    reference settlement" and, separately, "make X work across the pool". The
    second half is a distinct task with its own verification, not a footnote to
    the first.
  - **THERE IS ONE COMMAND, AND IT PICKS ITS OWN SCOPE** (GM 2026-08-23).
    `make maps` reads how the LAST run went and decides:

        last run PASSED -> the whole tier, reporting EVERY failure together
        last run FAILED -> the REFERENCE map alone, stopping at the FIRST
                           problem; only if it passes does it go on to the rest
        no last run     -> treated as FAILED

    **One piece of state drives both the scope and the verbosity**, and for the
    same reason: a failed previous run means you are mid-fix and want the fastest
    signal, so the run is narrow and stops early; a passed previous run means you
    are verifying breadth, so it is wide and collects everything - which is what
    `make done` already does. `SCOPE=reference` / `SCOPE=all` says what you mean
    when you know better; an adaptive default is right, but a tool that cannot be
    told the truth gets worked around instead of used.

    **There is deliberately NO second command.** An earlier version of this rule
    offered `make map` and `make full-hamlet-sweep` and relied on the session
    choosing correctly. A choice is a thing that gets chosen wrong under
    pressure: the reference-first rule was written into this constitution and
    violated by its own author six hours later, at a cost of five 10-12 minute
    four-map cycles chasing a defect the reference hamlet answered in 67 seconds.
    *"Just remembering to do the right thing always is much worse than having
    good tooling."*

    **Sequential is cheaper than it looks.** A reference run that passes costs
    about a minute before the wide run starts; a reference run that FAILS saves
    the wide run entirely. The apparent loss of parallelism is bought back many
    times over across a feature.

    **This is the general pattern for every settlement tier**, not a hamlet
    special case - `make maps`' tier table (`rust/gate/crates/pool/src/maps.rs`)
    names a row and a reference map per tier, and villages, towns and cities
    each get a row and a named reference map as they gain live scripted gens.
  - **BYPASSING THE GATE COSTS A WRITTEN, AUDITED JUSTIFICATION** (GM 2026-08-24).
    `REF_OK=1` does not merely permit the expensive run: it demands a reason in
    prose and appends it to the bypass log (`<git common dir>/l7r-records/bypass-log/`,
    `docs/records/bypass-log.md`) with the date, target and
    commit. A flag you can type is a speed bump; a reason someone will READ is a
    decision you have to defend.

    **Every diagram feature MUST audit that log as a closing step** - read the
    entries added during the feature and state, in the feature's own artifacts,
    whether each bypass was justified in retrospect. Legitimate reasons: the
    reference map is itself under surgery; bisecting a knowingly-red tree; the
    subject is a check that only fires on a non-reference map. Not legitimate:
    wanting to see everything, or impatience.

    The rule exists because three separate guards were added during feature 126
    and each was walked around by reaching for a command the guard did not cover
    - `cohort_audit` when `make maps` was gated, `make done` and `make test` when
    both of those were. The measured cost inside that one feature: six 20-25
    minute cohorts, most launched over a tree already known to be broken. A guard
    on one command out of four is not a guard, and a guard with no audit trail
    cannot tell you it is being evaded.

  - **`make done` IS THE BACKSTOP, and it is why narrow defaults are safe.** The
    gate re-checks the whole pool, so a session that forgets the sweep entirely
    still cannot ship a map it broke. Cheap defaults trade no correctness - only
    the moment you find out.
  - The final sweep stays MANDATORY whenever shared code changed - this clause
    changes WHEN it runs, never WHETHER.
  - A feature that adds a KNOB owes one artifact per knob VALUE, not one per
    artifact in the pool: three maps, not forty-eight.

- **Generators: PERFORMANCE IS BOOKENDED, not remembered** (GM 2026-08-23;
  restated v2.37.0, feature 449 T228). A spec-kit feature that touches the
  diagram generators records the counted work of each stage it changes BEFORE
  it changes anything and again BEFORE it ships - the plan template's
  performance table:

      make work-budget                 # a hamlet stage, at 10/20/40/80 households
      make budget-sheets PHASE= COUNTS=   # a Mode A stage, per pool sheet

  Each stage's counted operations are held against a budget derived on paper
  (feature 443, `docs/settings/work-budget.json`): a first budget needs the `work-budget`
  agent's SOUND, a raise a SOUND re-derivation naming the work its first missed,
  a change the GM's words (`make budget-change`; feature 444 FR-022). On a push
  carrying engine code, `make work-budget-review` holds every accepted stage to
  its accepted figure and twice its budget. The snapshots this clause first
  required - `make perf LABEL=<NNN>-start` and `-end`, `make perf-report
  AGAINST=<NNN>-start`, the scaling leg `make perf SCALING=1` - snapshotted the
  Python engine and went with it (feature 444 T39), their names with 449 T223.

  **TIME IS THE GOAL; CALLS ARE THE MEASURE** (the GM 2026-10-27, feature 435: "timings are not a gate, but improving timings is the goal of any performance improvement ticket").
  A performance change aims at less time; the call count, deterministic where a
  timing is not, finds where work multiplies and is never itself the goal - a
  change that only moves work (a helper inlined, functions merged, a builtin
  written out) lowers the count, not the time. Each performance task answers
  `docs/guidance/process/performance-checklist.md` (prompts, never a gate); time is read as
  evidence (alternated, best of N, the spread shown - what `make perf-ab` did for the Python engine, gone with it,
  feature 444 T39), and no
  timing gates anything.

  RETIRED with the Python engine (feature 444 T39; v2.37.0, feature 449 T228):
  the snapshot rules from here to the `dev/perf-log/` bullet governed the Python
  bookends and are kept as the record of what the GM ruled and why. What stands
  of them: counted work is the measure, and no timing gates anything.

  **WATCHED BY CALL COUNTS; TIMINGS RECORDED ONLY** (GM 2026-10-26, feature
  427 T03: *"keep recording the timings, but completely stop using timings as a
  gate on anything ... the call counts themselves are the thing that we are
  gating on, because as you say, that is consistent"*). Each snapshot also
  records each stage's Python calls per seed and size, counted in a separate
  untimed pass, with the interpreter and library versions. A feature's
  `-start` / `-end` counts up over the line - 5% in a stage on a seed, 2% in
  the total, GUESS lines to be tuned - or a pair that cannot be compared
  (other versions, a `-start` with no counts) REFUSE the push until the round
  arbiter accepts (`make arbiter-ask SUBJECT=<NNN>-calls-<commit>`); the
  arbiter raises to the GM an increase it judges too large. A decrease needs
  nothing. The timing rules below are kept for information only: no timing
  refuses or flags anything.

  **RECORDED, NEVER A GATE** (GM 2026-10-11, feature 375 amendment
  5: *"we don't actually do the perf review as part of our normal process for
  landing on main. We flag it if it looks like it is getting slower with the
  usual caveats about maybe it's just under load ... it doesn't need to be a
  gate anymore"*). The bookends are taken and kept; nothing waits on them.

  - Each snapshot records each stage's wall and CPU seconds, after an untimed
    warm-up roll, and the machine's state at its START and END - available and
    total RAM, the load averages, free and total disk (never during the run).
    The scaling leg (10, 20, 40 households) runs only when asked for, for an
    investigation (`make perf SCALING=1`).
  - A pair is compared in CPU seconds where both snapshots have them, wall
    seconds otherwise, local against local and CodeBuild against CodeBuild (a
    cross-environment pair is refused, never displayed). Over the band-1 line -
    5% in every environment, the GM's *"from 2% to 5% for the jitter"* - on the
    total or any seed, the push prints it with both snapshots' machine state,
    for information (a FLAG to mention at landing until feature 427). Bands 2 (>5% total, >10% a seed) and 3 (>10%, >20%) label how
    much slower a pair looks; they owe nothing.
  - WHY NOT A GATE (measured 2026-10-11, specs/375-enforced-wave-process/
    research.md R4): on this laptop CPU time stretches with load as wall time
    does - about 2.2 times with six cores busy, four to six times with all -
    and the sessions share it, so a gate on either clock refused ordinary work
    and cost feature 374 about 40 minutes of re-measurement. The trend
    (`make perf-report`, each snapshot's load and free RAM beside its totals)
    places a real slowdown between two snapshots, two commits, after the fact.
  - The records of feature 129 - explanation, the `perf-audit` agent's
    confirmation and audit, the round arbiter's band-3 ruling, a sign-off the
    GM gives unprompted - stay available for an investigation of a flagged
    slowdown; none is owed.

  Calibration: feature 126, the incident that created these bookends, was +51%
  total and +146% on its worst seed - the flag says so at landing, and the
  trend says when.

  - **Seeds, not one map.** The reference hamlet is rolled across a fixed seed
    set, because a single seed can be pathologically good as easily as bad.
  - **The start snapshot is also a health check.** Read the trend before
    beginning: if performance has drifted since the last feature, the first work
    is finding out why, not adding to it.
  - Snapshots live one-file-per-run in `dev/perf-log/` (since 462 T595
    `<git common dir>/l7r-records/perf-log/`), so
    concurrent clones never conflict. Never edit or delete one.
  - **History is never rewritten** (this rule STANDS): **no squashing, no rebasing, no amending of
    shared commits, no force pushes** (GM 2026-08-25). Every landing is a real
    merge commit with its parents. Two reasons: the commit history is the
    project's record of decisions; and the verified-tree records, the review
    records and the bookends are keyed by the content and commits that were
    tested - a rewrite would silently invalidate a paid verification. The
    `main` ruleset refuses force pushes and deletions to every credential;
    `rust/guard/src/guards/repo_safety_hooks.rs` refuses `git rebase`, `pull --rebase`,
    `merge --squash` and `commit --amend` in a session.

  - (RETIRED with the Python engine, feature 444 T39.) This does not replace `GEN_TIME_BUDGETS`, which is a per-gen ceiling. This is
    a trend, and it answers the other question: is it getting slower, and when.

  Feature 126 is why this exists: it moved a stage and took one seed from 65s to
  160s, and nothing noticed until a 48-map cohort stalled a 20-worker pool for
  thirty minutes and was killed twice with no result.

Trust-but-verify is the working mode. Reporting a thing as done without
verification is a constitutional violation, not just a quality issue.

### VII. De-Localized Generation by Default

When generating an instance of a kind that the pool already organizes
(relics, names, temples, vows, etc.), the default framing is generic and
reusable: no specific city, no campaign-tied named samurai, no fixed
geographic coordinates. Use clan-level designators in temple / location
fields; let named entities sit at the family or peasant level rather than
the household level when no specific household is requested.

Specific scoping (Kyuden X, the Reiji domain, named PCs/NPCs, specific
campaign hooks) is permitted only when the user explicitly requests it.
When the user gives a specific scoping for in-session use, the resulting
content is for that session - it does not enter the pool until it has
been de-localized.

### VIII. Direct Voice Over Framing Distance

When writing in-world content - especially relic descriptions, vows, temple
material, and other quasi-religious or institutional writing - the
institution's own voice is used as direct statement of fact. Avoid
meta-narrational framings that hold the supernatural at distance:

- ❌ "The temple holds that the staff glows when Bishamon's favor is upon
  the inquirer."
- ✓ "The staff glows when Bishamon's favor is upon the inquirer."

- ❌ "Tradition says that a bandit who waylays a traveler within sight of
  the cord is tagged."
- ✓ "A bandit who waylays a traveler within sight of the cord is tagged."

Phrases to avoid: *"the temple holds that…," "tradition says that…,"
"the monks understand that…," "skeptics report no effect," "the temple
acknowledges privately that…"*

The supernatural ambiguity that the GM's setting cultivates lives in the
**layered evidence** (each piece of "proof" individually thin) and the
**unfalsifiability of soft claims** ("may," "are graced with," "some
pilgrims find"), NOT in distancing language about belief vs. skepticism.
Failure modes range from comfortable to harmful proof; the institution's
voice asserts what its own theology says, not what it "thinks."

### IX. Setting Integration

When generating content, draw on the GM's source notes under `/setting/`,
`/cosmology/`, `/campaigns/`, etc. for tone, style, and setting details.
Setting facts that are established in those notes MUST NOT be contradicted.

Skills SHOULD cross-reference reference directories rather than duplicate
their content. The CLAUDE.md files inside reference directories serve as
indexes - consult them before writing new content of an indexed kind, and
update them when adding new files.

When a relic, vow, or temple references a Fortune, clan family, lineage,
or setting figure, the reference MUST match the canonical setting as
established in `/cosmology/`, `/setting/`, and `/campaigns/`. New named
figures invented during generation MUST NOT collide with names already
in the campaign-names cache (see `/.claude/skills/name/campaign-names.txt`)
or with established figures in the GM's notes.

### X. Code Discipline (NON-NEGOTIABLE)

Code in this project - the Rust crates under `rust/` (the engine's phases,
the gate, the guards) and the Python left (`scripts/gates/codeid.py`, until
449 T247 deletes it) - MUST meet the following standards; a clause that
names one language's construct binds that language (clauses 7 and 8 the
Python). (v2.38.0, feature 449 T251: "Python Discipline" until feature 449
T158 deleted the last Python under `l7r/diagram/`; its checks had moved to
the Rust one for one, feature 443's design.) Failing Failing
any single rule is reason enough to refuse "done" status.

1. **Lint passes**: the lint MUST pass on all production paths, one
   canonical lint tool with its configuration versioned; do not run
   alternatives alongside it. Since feature 449 T158 deleted the last
   Python under `l7r/diagram/` - and ruff and `pyproject.toml` with it -
   that tool is clippy, `make static`'s `rust lint`, configured in
   `rust/Cargo.toml`'s `[workspace.lints]` and `clippy.toml` (v2.37.0,
   T228; ruff held it before).

2. **Format is canonical**: the format check MUST pass, one formatter,
   no alternatives alongside it - rustfmt, `make static`'s
   `rust format --check` (v2.37.0, T228; `ruff format --check` before).

3. **Type checking is strict**: strict static typing on production modules - it MUST pass on production
   modules. Public functions and methods carry full type annotations. On the Rust it is the compiler,
   which type-checks every crate `make static` builds and types every signature by the language
   (v2.38.0, feature 449 T251; `docs/guidance/engine/rust-tooling.md`'s types row: "dropped, replaced by the compiler").
   The Python's was pyrefly with the mypy-strict rule set (feature 142; `mypy --strict` before it, GM
   2026-08-28).
   The per-module ratchet that once relaxed the legacy engine modules is
   fully retired (all of `settlement/`, `check_village/`, `waterfields/`
   are strict); new code is strict from the start.

4. **Red-green TDD**:
   - New non-trivial behavior is introduced **test-first**: the test
     exists and fails (red) before the implementation lands (green).
   - Bug fixes begin with a failing test that reproduces the bug.
   - Trivial code (one-line accessors, dataclass declarations, plain
     data transforms with no logic) is exempt.
   - In the commit history, where practical, a `test:` commit precedes
     or accompanies the `feat:` / `fix:` commit. Solo iteration may
     squash these; the principle is the order of work, not the shape of
     the history.

5. **100% line coverage, ON EVERYTHING, WITH NO OPT-IN** (GM 2026-09-02,
   NON-NEGOTIABLE): *"a new tool absolutely should silently owe one
   hundred percent coverage the day it lands. Going forward, we want one
   hundred percent code coverage, period. That was not previously the
   case. We now want that to be the case always. For tools, for our
   settlement generation, for the automated checks on our hand drawn
   diagrams, for everything."* The enforcement gate is
   `make static`'s `rust cover` (`cargo llvm-cov --fail-under-lines 100`,
   each crate's lines by its own tests), over every crate (v2.38.0,
   feature 449 T251; `docs/guidance/engine/rust-tooling.md`'s coverage row, "one for one").
   It is enforced **in the standard manner** - a floor on the gate, the
   measured surface DERIVED (every package `l7r-gate rust` finds under
   `rust/`), no per-module ratchet and no hand-maintained roster of what
   is measured. The Python's was `coverage report --fail-under=100` over
   `source = ["l7r"]`, run after pytest-cov's table (T158, T213).

   **The failure this replaces was a MEASURED SURFACE that had to be
   opted into.** `[tool.coverage.run] source` used to name the measured
   modules one by one, so 19 engine files and 1,843 statements carried
   no obligation at all, and its own comment defended that: a new tool
   should not "silently owe 100% coverage the day it lands". The GM
   reversed that sentence in as many words. A module's coverage duty now
   follows from it being engine code, never from someone remembering to
   add it to a list.

   **The engine code the Rust port replaces is EXEMPT** (amended 2026-11-02,
   feature 448): "We can relax that for the engine code at this pooint since that's going away, so long as we maintain it for our other Python code not currently slated to be removed (tools, automated checks for hand-drawn maps, etc)." The exempt files are
   listed once, in `docs/settings/coverage-exempt.json`, each with its reason, and
   every floor reads that record (`l7r-gate coverage-exempt`,
   `rust/gate/crates/tree/src/exempt.rs`; it holds no entry since the
   Python engine went, measured 2026-11-22):
   their unrun lines are printed as information, an entry goes stale -
   and refuses until `make coverage-exempt PRUNE=1` - once its file is
   gone or its stage's Rust has landed, and a file the record does not
   name owes 100% as above. The record is opt-out of the floor, never an
   opt-in to it.

   External-boundary modules (HTTP clients, browser sessions, Claude API
   calls, DB sessions, file I/O against external services) test against
   **saved fixtures** of real responses, not transport-layer mocks.
   Fixtures live in a `fixtures/` directory alongside the tests; where a
   boundary genuinely cannot be reached, the exclusion is stated at the
   point of change and is not a licence to leave the module unmeasured.

6. **Pinned dependencies**: the source of truth is `rust/Cargo.toml`'s
   `[workspace.dependencies]`, a gate crate naming one only as
   `{ workspace = true }` (feature 449 T92), and cargo resolves them into
   `rust/Cargo.lock`. Using a crate no manifest declares is a violation
   (cargo refuses it). The lock is tracked: `.gitignore`'s `*.lock` had
   kept it out of git, so a fresh clone resolved every requirement afresh,
   until `!rust/Cargo.lock` (v2.38.0, feature 449 T251, measured
   2026-11-22). The Python's was `requirements.txt` generated from
   `requirements.in`, gone with T158.
   `development-secrets.ini` and similar secret-bearing files MUST stay
   gitignored.

7. **No swallowed exceptions in production code**: bare `except:` or
   `except Exception: pass` are forbidden. Always re-raise, log
   specifically, or handle a known exception type explicitly.

8. **No `print` in production code**: use `logging.getLogger(__name__)`.
   `print` is permitted in scripts and one-off dev tools; banned in
   library and service code that other modules import.

9. **Test names describe behavior, not implementation**: prefer
   `test_picks_random_name_when_no_filters_given` over
   `test_pick_name_1`. The intent of the test should read off the name.

10. **One test for variant inputs**: prefer a single test over a
    table of its variant inputs to a family of near-identical tests. The
    table documents the variation surface explicitly. (v2.38.0, T251,
    upkeep: the Python's form was `pytest.parametrize`.)

11. **Configuration over hardcoding**: Magic strings and
    environment-dependent constants MUST NOT be hardcoded in production
    paths - the repository root, in particular, is derived from git
    (`gate-stamp`, the hooks, the procedure all do), never written as a
    literal, because it was `/gm-assistant` and is now `/diagram`.

12. **Functions stay at human scale** (added v1.5.0, GM-directed
    2026-08-15): a function that has grown past a few hundred logical
    statements is suspect and rarely the right shape in Python; past
    roughly 1,000 it is a defect unless an inline annotation at the
    definition explains why it must remain one body. Size is measured
    in LOGIC UNITS (statements/expressions), never raw lines: a call
    or string literal wrapped across lines counts once, so formatting
    never forces a split (the Python's measure; the Rust cap below counts
    lines). The 10-line-function dogma is explicitly
    REJECTED - over-fragmentation damages design more than length
    does, and a deep-but-cohesive engine function is legitimate at a
    scale a utility function never is. The failure mode is GROWTH: no
    single edit crosses the line, so the line must be checked rather
    than felt. HELD SINCE v2.29.0 (feature 370, the GM 2026-10-10: *"Please
    go with 100"*): the cap is 100 a function. On the Rust code (v2.37.0,
    feature 449 T228; feature 444 T17 set it, `docs/guidance/engine/rust-tooling.md`'s
    function-cap rows) it is clippy's `too_many_lines` at 100 in the root
    `clippy.toml`, denied in every crate, so `make static`'s `rust lint`
    refuses a longer function. It counts LINES, not logic units: a call
    rustfmt wraps counts each line. The justification is `#[expect(clippy::too_many_lines,
    reason = "<why the body must remain one>")]`; an attribute without a
    reason is refused (`allow_attributes_without_reason`). The Python's
    measure - ruff's statement count (`PLR0915`), 100 statements, held by
    `scripts/gates/check-function-cap.py` - went with the Python (T158). Why 100
    and not the default 50: in a survey of 1,209 public repositories that set
    the value (GitHub code search, 2026-10-10), 100 was the second most
    common value - 131 of 1,209 - and the most common one chosen over the
    default (`specs/370-function-length-gate/research.md` R1). On the Python,
    a nested function's statements counted in its parent, and the
    justification was `# noqa: PLR0915 <why the body must remain one>` on
    the `def` line, three words or more; a bare `# noqa` on a `def` line, a
    file-level suppression and a config ignore of the rule were refused.
    Motivating case: `check_village.py`'s `gate()` reached 12,944
    lines one check at a time, and the cost surfaced as an
    architecture problem - nothing inside it could be invoked
    separately - long before anyone would have chosen that shape.

13. **Files stay at human scale** (added v1.6.0, GM-directed 2026-08-15):
    a source file that has grown past roughly 1,000 lines prompts a
    question that MUST actually be asked: should this become a package
    of subfiles? The unit here is RAW LINES - deliberately unlike
    clause 12's logic units - because the motivating cost is token
    economy: a session that needs one function from a file pays
    context-window tokens for the whole file, and that cost scales with
    text, not logic. Unit TEST files are covered exactly as source files
    (clarified v1.6.1, GM-directed 2026-08-16): a test file is loaded
    under the same conditions as source - you load test_settlement.py to
    modify one test the same way you load settlement.py to use one
    function - so nothing about being a test changes the economics, and
    tests get no exemption. The target shape is a directory-module whose
    CLAUDE.md indexes the subfiles with a "look here when" line each,
    per the project's slim-index / load-on-demand doc pattern, so a
    future session loads only the part it needs. The failure mode is
    the same GROWTH pattern as clause 12: no single edit crosses the
    line, so the line must be checked rather than felt - and since
    v2.14.0 (GM-directed, 2026-08-31, feature 173) it IS.
    `l7r-gate check file-scale` (`rust/gate/crates/checks/src/checks/file_scale.rs`;
    `scripts/gates/check-file-scale.py` before it, v2.38.0 upkeep) runs in
    `make static` and `make quick` and in the push's checks, so a source file past
    1,000 RAW lines fails the gate and both routes to main. Unlike
    clause 12 this is therefore no longer an ask-the-question line: the
    question was not in fact being asked, and ten files had drifted past
    the bar - one to 4,369 lines - before the GM found them from their
    own laptop.
    THE CARVE-OUT SURVIVES, because over-fragmentation damages design
    more than length does: a file that is one cohesive ordered dataset
    (a registry whose row order IS the execution contract) may stay
    large. It says so in its own first 40 lines, as
    `FILE_SIZE_OK: <reason>`, the reason being at least 40 characters
    because a whole-file exemption is argued rather than tokenized; and
    `make audit` lists every file that takes it, because a carve-out
    nobody can enumerate is a carve-out nobody revisits. What the check
    canNOT do is judge whether a file really IS ordered data. What holds
    that line is that the reason stands in the file, in the history and
    in the audit. Motivating case: `check_village.py` reached 35,603
    lines one check at a time and cost a full context window to
    consult; feature 024 split it into the `check_village/` package,
    the exemplar of the practice - and feature 173 split the ten that
    had drifted since, `hamletgen/ways.py` into eleven layers.

14. **Rosters that restate code are derived, not maintained** (added
    v1.7.0, GM-directed 2026-08-16): when a file's bulk is a
    hand-maintained roster whose rows restate what the code already
    declares elsewhere - a package `__init__` explicitly importing
    thousands of names its submodules define, an `__all__` list
    duplicating the import block above it, registry rows a machine
    could regenerate by introspecting the functions they point at -
    splitting it per clause 13 is the WRONG fix: duplicated
    information does not shrink by being divided. The right fix
    DERIVES the surface from the single source of truth (star imports
    for a re-export surface; introspection or generation for
    derivable rows) and moves any safety property the explicit roster
    was providing into a test that fails loudly (e.g. a guard against
    silent star-import shadowing), proven to fire on a synthetic case
    before it is trusted. Method, in order: CENSUS the consumed
    surface first - grep who actually reads each name, because most
    of a grown roster has zero consumers and simply drops; write the
    guard/surface test against the CURRENT file so the rewrite must
    preserve what is actually used; then derive; then run the full
    gate. The line against clause 13's ordered-data carve-out is
    INFORMATION: a roster stating real decisions (execution order,
    curation, hand-written per-row metadata that exists nowhere else)
    is data and may stay; rows reproducible from the code they
    reference are duplication and must go - and when one file mixes
    both, derive the derivable facts and keep the decided ones. The
    question is per-fact, not per-file. Motivating case:
    `check_village/__init__.py`, 3,148 lines of import rosters plus a
    duplicate `__all__` restating what 18 submodules already
    declared, reduced to 63 derived lines by feature 027 with zero
    consumer changes - the exemplar; full method in
    `specs/027-init-star-imports/`.

15. **An overlap check within a map is performed in its efficient form**
    (added v2.24.0, GM-directed 2026-09-08, feature 218). Every feature
    that involves overlapping or overlap checking within a map or diagram
    - any test of a candidate against the features already on the map: a
    tree against the crops, a scatter mark against the treads and the
    water, a parcel against the houses - performs the efficient version
    of that check, so that tens of seconds are not spent on what a
    fraction of a second can do. The efficient form is the engine's
    prefilter pattern (`settlement/_geom/indexes.py`): the geometry that
    does not change during the scan is built into an index ONCE - a
    bounding-box prefilter, a grid, a ring index, an outline of the
    blocked ground - and each candidate asks the index. In a CHECK that
    verifies a rule (a gate test) the index PRUNES and the exact test
    still DECIDES, so no check is coarsened. A PLACER, fill or scatter is
    not held to that: it may decide by a faster form - a conservative
    raster of the blocked ground, candidates proposed from a region, a
    coarser lattice - and maps may move, held to the rules the gate
    enforces, never to identical output (v2.27.0, GM 2026-09-30, feature
    297: *"it is perfectly acceptable for maps to change as a result of
    these optimizations. They do NOT need to remain identical in
    output"*; *"if anything in our project guidelines says that maps
    can't change when making optimizations then we should strike it and
    say the opposite"*). And for EVERY change made for speed, not a
    placer's alone (v2.31.0, GM 2026-10-18, feature 387): *"anytime we
    are trying to make things faster, it's always okay for maps to
    change, so long as the changes don't violate our research
    findings"* - a speed change MAY move maps, held to the rules and the
    research claims (the cohort, the gate, impl-drift) rather than to
    identical output; an old-against-new equivalence test is needed only
    where an answer is kept on purpose. And for EVERY port and every
    change, not speed work alone and not maps alone (v2.35.0, GM
    2026-11-18, feature 449 T180): an output may differ from what it
    replaces so long as everything works - Principle XIII, "A differing
    output is not a regression". The GM's
    words: *"We will need to take care to make sure that We do not have
    literally every item on the map checking for overlap with literally
    every other item. or anything silly like that"* - a rule that matters
    more as the maps get larger, because a per-candidate walk over every
    item on the map is multiplied by the map's size twice. It governs new
    code and code a profile shows costing time; a plan that adds an
    overlap check says how it is indexed (the Constitution Check in the
    plan template asks). Not mechanically enforced and not reviewed by a
    subagent today - the GM declined both for now and named the shape of
    a possible later one (*"any code which involves overlaps or overlap
    checking gets reviewed by a subagent"*). Motivating case: the
    reference hamlet's windbreak tested each of 37,490 candidate clump
    positions against every edge of every crop polygon - 7.2 million
    segment distances, 77% of a 7.3 s stage, beside an `Indexed` registry
    the farmhouse placer already queried - and the marsh scatter rebuilt
    its whole watercourse list per point; indexing both took the two
    stages from 15.4 s to under 2 s with byte-identical maps
    (`specs/218-efficient-overlap-checks/`).

### XI. Japanese Authenticity (NON-NEGOTIABLE)

Any content this project generates or surfaces in Japanese script - relic
names, sword names, given names, place names, temple titles, vow refrains,
filter labels, decorative kanji - MUST satisfy a three-way alignment:

1. **The kanji are real Japanese characters.** Not Chinese-only characters
   absent from Japanese use, not invented glyphs, not mojibake. Each
   character must be one a Japanese reader could parse.

2. **The romaji is a plausible reading of the kanji.** A native speaker
   reading the kanji aloud could arrive at the romaji. On-yomi vs kun-yomi
   compounds are both acceptable; sokuon / rendaku contractions (e.g.,
   `鉄 + 旋 → tessen`) are acceptable; truly non-existent readings are not.
   The project's romaji convention strips long-vowel macrons (`ō` → `ou`,
   `ū` → `uu`); follow that style for consistency.

3. **The English name connects to the kanji's meaning.** Not necessarily a
   literal gloss - poetic translation is welcome - but a reader who knew
   what the kanji meant should be able to see the connection. "The Half-
   Mirror" rendered as `別れ鏡 / Wakare-Kagami` ("Parting Mirror") works:
   the English name takes the kanji's image and renders it idiomatically.
   `五代 / Goshu` would not work: the romaji simply does not match.

**Compound nouns** SHOULD be real Japanese words where possible. Constructed
compounds are permitted when the constituent characters carry meanings that
combine sensibly *and* the construction is explained in surrounding prose
(see `鉄旋 / Tessen` in `ebisu/sandals-of-the-walking-monk-tessen.md`, where
the prose names the character `旋 'circuit, turning'` as part of the monk's
identity). A constructed compound with no in-fiction explanation is a
violation.

**Stylized name readings** (a kun-yomi reading where Sino-Japanese would be
expected, an obscure kanji choice for a personal name) are permitted but
should be deliberate - preferably explained in prose if they would surprise
a reader. `業道 / Narimichi` is borderline-acceptable as a Buddhist-themed
monastic name; the same reading without monastic framing would not be.

**Hiragana-only words** (e.g., `お露 / Otsuyu` mixing honorific お with the
kanji 露) are acceptable when they reflect real Japanese naming or naming-
adjacent conventions. Avoid katakana except for explicitly foreign elements.

**Enforcement**: every kanji-bearing entry - every relic, every sword, every
generated name - MUST pass the kanji ↔ romaji ↔ meaning triangle. When
generating new content, the skill MUST verify each entry against the triangle
before adding it to a pool. When reviewing an existing pool (e.g., after
this constitution was amended), entries that fail are content bugs to be
fixed, not stylistic preferences to be argued.

This principle is NON-NEGOTIABLE because the project's stated aesthetic
(Principle II) is built on Japanese cultural authenticity; a relic catalog
that says one thing in kanji, another in romaji, and a third in English
undermines the whole reading experience for any player who knows Japanese.

### XII. Historical Grounding Bookends (NON-NEGOTIABLE)

Any feature that changes what a **generator asserts about the world** - the
`/diagram` settlement and compound engines above all, but equally any future
generator that draws or states how a place was farmed, built, or lived in -
MUST be bookended by historical-grounding work: an analysis BEFORE it is
built, and a verification of the ARTIFACT after.

**Opening gate (Phase 0, before any design).** For every element the feature
adds or changes, the plan MUST state, in `research.md`:

1. **What the historical reality was** (China-first, Japan corroborating, per
   the `/diagram` doctrine), in enough detail to be checkable - not "terraces
   existed" but what determined their placement, extent, and season.
2. **Whether the proposed design matches it**, explicitly. A design that does
   not match MUST be changed or dropped at this point, not implemented and
   revisited.
3. **What determines the element in reality** - topography, season, tenure,
   economy. This matters because a generator usually gets the *existence* of
   a thing right and its *governing variable* wrong.

**Closing gate (final phase, before "done").** The feature MUST re-examine
the **rendered artifact** - the PNG, not the code and not the intent - and
confirm each element still matches the Phase 0 findings. This is a separate
step from the automated gate: `check_village` proves internal consistency,
never historical truth. A map can pass every check and still depict something
that never existed.

**Why the artifact and not the code (the motivating failure).** The
`land_use_overlay` knob shipped a `rape` value that recolored a random ~32%
of paddy plots yellow. It passed every automated check, was covered by tests,
and carried a grounded-sounding docstring citing the real 油菜 winter
rotation. It was still wrong: rice and rape are the two halves of ONE
rotation in the SAME plot (rice May-Oct; rape sown into the drained stubble
Oct-Nov, flowering Mar-Apr), so they are never both standing - the map
depicted two seasons at once. Nothing in the code could reveal that; only
looking at the picture and asking "what season is this?" could. The same pass
also showed the second failure mode: the overlay scattered plots at random
when the real governing variable was topography - deep-water lotus goes on the
wettest ground, and the 桑基魚塘 dike-ponds were dug out of the low
flood-prone hollows.

**A correction this principle caught on its own first outing (feature 010),
worth keeping as a warning.** The original wording here claimed the dike-pond
system "replaced rice across whole districts rather than dotting among it,"
and a feature was specified to DELETE the overlay on that basis. Phase 0
research refuted it: a scatter of dike-ponds among rice was the system's
NORMAL state (Shunde county was ~4.6% dike-pond in 1581; at Lake Tai mulberry
sat on the *tang* banks with rice remaining the polder's main crop
permanently), and the wall-to-wall landscape is the rare end state. The lesson
is not merely that the claim was wrong - it is that a **confident, plausible,
kanji-citing sentence written into a governing document was wrong**, and only
the opening gate caught it. Grounding claims already recorded here are inputs
to research, never substitutes for it.

**Calibrated liberty where the record is genuinely unclear (GM, 2026-07-19).**
The bookends demand honesty about the evidence, NOT paralysis when the
evidence is thin. Where all three of the following hold:

1. the research shows the thing is **plausibly true**,
2. the **degree** to which it was true is genuinely unclear or
   region-dependent, and
3. a particular reading within that plausible range **serves the project's
   goals** (legibility, visual variation, playability),

then the favorable reading MAY be chosen deliberately. The conditions are
conjunctive and the obligation is disclosure: the choice, its plausible range,
and the fact that we picked from within it for a stated non-historical reason
MUST be written into `research.md` and alongside the rule in the code. What
this clause does NOT license is inventing a range that the research does not
support, or using "the record is unclear" to dodge a finding that is actually
clear - the `rape` rotation was not a matter of degree, and no amount of
project convenience makes rice and rape stand in the same field at once.

**RESEARCH PRECEDES A RULING - the GM is the last resort, not the first
(GM, 2026-08-18).** A question about how a place was actually built, farmed or
lived in is a RESEARCH question, and it is answered by a research pass before
it is ever put to the GM. *"This is a category of question which should ALWAYS
be based on historical research when possible, so I should only be asked for a
ruling on this kind of question when a research pass has already been done and
has turned out to be inconclusive."*

This binds the review loop in particular, because that is where such questions
surface: a reviewer writing "this wants a one-line ruling" is describing a
QUESTION, not delegating it. Run the search first. Only if the record is
genuinely silent or contradictory does the question reach the GM - and when it
does, the ask MUST state what was searched, what was found, and why the finding
does not settle it. An unresearched question presented as a ruling spends the
GM's attention on work the project could have done, and it launders "I did not
look" into "the evidence is unclear".

**TWO SUPPORTABLE ANSWERS BECOME A KNOB, NOT A CHOICE (GM, 2026-08-18).** This
AMENDS the calibrated-liberty clause above, and takes precedence over it where
the two differ. When research shows a thing was genuinely done more than one
way, the project does NOT pick the reading it likes and write the other off.
It makes the variation a **tunable knob with per-settlement variance**, so a
map can be rolled either way and two maps can honestly differ.

The reason is a project goal, not a historical one: these maps exist for
players who must tell one settlement from another at a glance. *"One of our
goals in this map generation project is to be able to produce settlements which
are within historical norms while being as different from one another as is
justifiable by our historical research."* Every place where the record permits
two forms is therefore a place the generator can differ WITHOUT leaving those
norms - which is exactly the variation worth having, and picking one form
throws it away permanently.

So the ladder for any such question is:

1. **Research it.** If the record is decisive, implement what it says - there
   is no knob and no ruling (the `rape` rotation was decisive; so was the
   threshing yard's sun).
2. **If the record supports two or more forms, add the knob**, rolled per
   settlement like every other knob (`_knobs.py`, seeded from the map's own
   seed so a value depends only on (seed, knob name)). Record the range and
   its evidence where the knob lives.
3. **Only if the record is silent or self-contradictory** does the GM rule -
   and the ask carries the research that failed to settle it.

Calibrated liberty survives for the case a knob cannot express: a single
element whose DEGREE is uncertain along a continuum (how large, how dense, how
often) where the project needs one figure to draw. Where the uncertainty is
between DISTINCT FORMS, it is a knob.

**A GUESS IS THE LAST RESORT - THE RESEARCH PASS ALWAYS RUNS FIRST (GM 2026-08-26).**
The rule above ("research precedes a ruling") binds when a question is about
to be put to the GM. This one binds EARLIER and WIDER: whenever a session is
about to make any decision about how a place was built, farmed, planted or
lived in and does not know what the record would show - whether the question
came from the GM, a reviewer, a test, or the session's own uncertainty, and
however small it looks - it runs the search pass FIRST, before choosing and
before writing the decision down. The "guess" label of the three-way
classification below is reserved for a record that was searched and found
silent; an unsearched decision may not wear it. The GM: *"if a question came
up where we had to make this kind of a decision and we didn't know what the
research would show, we should just always do the research. because that is
the kind of project that this is."* Motivating case: the marsh-margin form
(feature 133 T12) was chosen on ecological reasoning and recorded as a guess;
the research pass, run the same day on the GM's instruction, found the reed ->
sedge -> alder/willow hydrosere in the Japanese and Chinese record, confirmed
the form as accurate, and surfaced a second supportable form (an alder-willow
carr) that became a knob candidate - none of which a guess could have given.

**A RESEARCH BACKLOG: UNRESEARCHED (GM 2026-11-25, feature 451 T236).** The rule above is narrowed for a
NEW rendering decision: it may be drawn as a best guess labeled UNRESEARCHED - not yet searched, distinct
from a guess, which was searched and found silent - with no search and no absence note, and the research
becomes a backlog (`make research-backlog`) that each port stage's end works for the items it touched. The
GM: *"maybe the procedural change here is to not stop and kick off research. In all of these situations
right away, but rather to have some kind of research backlog. Where we make a best guess about what to
render, and then note it as being something that is unresearched ... unresearched would mean that we know
we have not yet checked"*; offered the rule, *"yes please"*. The search still runs FIRST where other code
builds on the decision (it is foundational) or a guess is likely visibly wrong, and before the GM is asked.

**EVERY RENDERING DECISION IS CAPTURED FOR THE READER WHO WILL CLICK ON IT (GM
2026-08-26).** The record-the-why rules (`CLAUDE.md`: the why of every
research-driven rule; the alternatives declined when a limitation is
accepted) have a purpose beyond protecting the next session from redoing the
research, and the purpose decides what must be captured. The GM's long-term
goal, in their words: *"one of my goals is to be able to create HTML versions
of these maps. After all, the maps themselves begin as coordinates, which get
rendered into SVG, which get converted to png image files, but that could
easily also be extended to render an HTML version ... a player might hover
over a brush land and then see it highlighted and then be able to click on it
to learn more about it. This would allow us to do things like explain why is
there a brush land here, what is meant by these glyphs that are being
rendered, and so forth. And then, of course, this would be most useful when
rendering city maps where players might highlight a type of building and then
see every building of that type highlighted and then be able to click on it
to learn more about that type of building ... a tannery or a dojo or a Samurai
country estate ... Why are they placed where they are on the map? What are
some interesting historical facts about them?"* Their examples of what that
reader is told: a tannery stands by water because hides are soaked, so it is
always beside a stream, a drainage ditch or a river on our maps; wells are
drawn larger than true size because a well matters to a premodern settlement
and must be visible; a few samurai country estates stand nearer the city than
the attested distance so that the feature is visible without zooming out, and
so the GM has one to point to when players visit one.

So every decision about how a map is rendered - a glyph, a size, a placement
rule, a distance, a density, a color convention - MUST be recorded in a form
that reader can be shown, and MUST say which of FOUR things it is (three
until v2.17.0, when the GM split the second into two - see below):

1. **Historically accurate** - what the record says, with the finding that
   grounds it (Principle XII's research bookends already require this).
2. **A deliberate deviation** - *"our fictional setting being different from
   the actual history and historical places it is based on"* (GM
   2026-09-05): consistency with Legend of the Five Rings canon (a hamlet
   keeps no headman), a ruling of the GM's about their world (the in-field
   grave, at a rate they approved; the 30 ft trunk road), showing a feature
   type on the sheet (the near estate), or a priced trade-off
   (`CLAUDE.md`: record the accepted limitation and the alternatives
   declined).
3. **A map drawing convention** - *"rendering glyphs on a map which are
   differently scaled or differently colored than what the features would be
   in order to make the map more readable and legible to human eyes"* (GM
   2026-09-05): the oversized well, the 6 ft hokora for a 1.3 ft stone, the
   stand-level bamboo glyph, the dark bund beads, a stream drawn by rank.
   Its note is written in the GM's form - *"Note: we have rendered the bund
   beans as larger and darker in color than they actually are, in order to
   make them visible on the map at this scale"* - and ends with the real size
   or color from the record, or says in so many words that it was searched
   for and not found. Before v2.17.0 these wore the word "deviation", and
   the GM ruled: *"this is not a 'deviation', This is a map rendering
   convention, and we should distinguish in our write up between these."*
4. **A guess** - the record is silent or gives no firm number, and this is
   what we chose and on what reasoning. Unsourced reasoning is not a fault,
   but an unlabelled guess is: the reader must never be told a guess is a
   finding. (Today's example: "a bog's margin is sedge grading into reed, and
   woody cover stands on the dry ground above it" was the reasoning behind
   letting grass alone grade into the marsh - it is plausible and it is
   unsourced, and `research/contents.json#vegetation` says so.)

Where it lives: the finding and its classification in the skill's `research/`
file for that feature family (the interactive map will read from there); the
operative rule in the `settlements/` or `docs/guidance/maps/buildings.md` doc; the pointer at the
point of change in the code. A feature's `spec.md` lists, in its "Decisions
Recorded" section, every rendering decision it made and where each landed -
the spec review (Principle XVI) checks that section against the diff. This
will be built long after the decisions are made; the record is kept now
because a decision unrecorded at the time it is made is unrecoverable later,
and because *"it is very important that all decisions that we make about how
maps are rendered be captured so that we can communicate both what is
historically accurate and what deviates as well as the things that we had to
make guesses about because there simply are not firm numbers about such
things."*

**Enforcement.** `/speckit-plan` MUST record both gates in its Constitution
Check. A feature that cannot state its grounding is not ready to build. The
findings MUST be written where the rule lives (per the "record the why" rule
in CLAUDE.md) - including grounding that led to *rejecting* a design, so a
future pass does not reinvent it.

This principle is NON-NEGOTIABLE because the failure it guards against is
SILENT: historically impossible output looks perfectly fine, passes the gate,
and is only caught if a human happens to ask about it.

**EVERY RESEARCH FINDING CITES ITS SOURCES, AND A SOURCE IS SOMETHING A READER CAN CHECK**
(GM 2026-08-27, feature 133 T43). A research entry - in `research/`, a feature's `research.md`,
or wherever a finding is first written down - ends with a `**Sources:**` line naming what was
consulted, registered by key in `research/sources/` with what each source was used FOR. This
is not for the session that wrote it; it is for the interactive map the project is building
toward, where a reader clicks a feature and is owed the source behind the claim - and it is what
lets a later reader tell an over-stretched citation from a finding. Source quality, in order:
primary and scholarly work first; a serious reference (a museum, a ministry, a university, a
standards body, an established encyclopedia such as Wikipedia, and always its underlying
references over the article itself); never an AI-generated encyclopedia or summary as a citable
source (Grokipedia included): its content is machine-rewritten from other sources with no
editorial community and no provenance a reader can follow, so citing it hands the reader a dead
end. A web-search summary is a pointer to sources, never a source. Findings recorded before this
rule without sources are re-sourced when next revisited (`research/sources/` keeps the queue),
not rewritten wholesale.

**A SOURCE CARRIES ITS LINK** (GM 2026-08-28, feature 134). Every key in `research/sources/`
records the URL at which the source can be read - by a later session or by a human - alongside
the citation: the DOI or J-STAGE landing page for a paper, the article URL for an encyclopedia,
the institution's own page for a museum, ministry or prefecture document. The interactive map's
references modal links each source to it; a citation without a link hands the reader a name and
no way to check it, which is the failure the sources rule exists to prevent. A source that
genuinely has no stable URL (a print-only book, a page that has gone) records `URL: none - <why>`
in its entry, so the absence is a statement rather than an omission. The 228 sources registered
before this rule were linked in one pass on 2026-08-28 (feature 134 T47); a key added after it
without a URL fails `tests/interactive/test_page.py`.

**QUOTE WHAT YOU CITE** (v2.18.0, GM 2026-09-06, feature 194): *"Anytime we add a new reference in order to
support something, then in our references section, we quote the passage or passages from the reference which
support the assertion that we are making. There is no point in including a reference if it is not being
quoted."* A citation is a footnote at the assertion that carries the source's key, its link and the quoted
passage(s) verbatim - one footnote per assertion, *"even if this means multiple footnote links per paragraph or
even multiple per sentence in sentences which make multiple assertions"*; a source whose text cannot be read on a public page is not cited at all (v2.19.0, below). The `quote-check` agent confirms, before the entry lands, that the
quote is on the page, that it supports the assertion it is attached to, and that every relevant assertion has a
footnote; a `research: physical` task carries `quote-check confirmed` beside `source-reader confirmed`. The
\g<0>
**CITE ONLY WHAT CAN BE READ** (v2.19.0, GM 2026-09-06, feature 195): *"If we are linking to online sources whose content which is quotable from public sources does not support our claims then we should not cite it. For example, even if a given source is "known" to support a point we are making, if we are not able to simultaneously quote a relevant passage with a quote which actually backs up our assertion and then link to a page on the public internet where that quote can be read, then we should NOT be claiming that the source supports us."* So a citation has two halves that must both
hold - a quoted passage that backs the assertion, and a link to a page on the public internet where that passage
can be read - or the source is not cited. A summary, an abstract that does not carry the passage, a library
landing page, a paywalled or login-walled text, a page in another language that does not contain the quoted words:
none of these is such a page. This supersedes the 2026-08-27 ruling below that let a claim from a search summary be
asserted and cited labeled SUMMARY-ONLY: the claim MAY still be asserted, labeled as resting on no readable source
(an ABSENCE note in the footnote's place: no key, no link, what was searched and when), and the registry entry
stays as the record of the search - but nothing is cited. The one exception is the GM's own campaign notes
(`l7r.md`, `budgets.md`), which are the setting's canon rather than a source claimed to support a historical
point, quoted in full in their footnote and linked to their registry entry (`URL: none`) - the GM's ruling, 2026-09-07:
*"it is correct to make L7R setting notes an exception to the citation rule, so that should indeed be a documented exception"*. The `quote-check` agent
returns READABLE / NOT-READABLE per footnote and a NOT-READABLE footnote does not land as a citation;
`tests/interactive/test_footnotes.py` holds the footnote forms. **There are THREE** (GM 2026-09-12, feature 235: *"what can we do in the future to not label things like decisions that we have made as 'absent'? ... something being 'absent' implies that there is a action that we need to take ... if we're counting things that are not actually problems in a category that is meant to denote problems, then we're just gonna keep getting confused"*). A CITATION quotes a passage and links a page where it can be read. An ABSENCE note says no readable source was found, and it means WORK IS OWED - it is the backlog, and only it. A **GROUNDS note** (`no source is owed: <reason>`) is for a sentence with nothing to find: a number measured off this project's own drawings, a choice it made, a drawing convention, a necessity of definition or physics, or a statement that the record is silent. Its reason comes from a closed list, and it may **never** carry a claim about how a place was built, farmed, planted, governed or lived in, nor a sentence the record labels a guess about the physical world - those owe a citation or an absence note however they are dressed. An absence note searched to exhaustion by two dated passes may be marked `settled` and leave the backlog, and re-opens on anything that changes what can be read.

**QUOTE THE TRANSLATION** (v2.21.0, GM 2026-09-07, feature 202): *"for foreign language things we want to quote the English translation rather than the original text but we also want to note that it is a translation"* A passage in another language is quoted in
English translation - 「English translation」 (translated from the Japanese by this project; original: 「原文」) - the note naming the language and the
translator (this project; the GM's browser, a machine translation saved on a date; the source's own English
elsewhere on the page); the original passage follows the note as the anchor a checker finds on the page, never
as a second quote. A translation is the project's own English and follows house style. A source's own English
(an abstract, an English page) is quoted as the source's words with no note. The `quote-check` agent verifies the
original on the page and the translation against it (`TRANSLATION-FAITHFUL` / `TRANSLATION-DIFFERS`);
`tests/interactive/test_footnotes.py` fails a non-ASCII quote that carries no translation note.

**READ WHAT YOU CITE** (GM 2026-08-27, feature 133 T44). A source is cited only after the session
has read it - the page or paper itself, fetched and read, not a search engine's summary of it and
not another page's paraphrase - and the finding written down is what THAT text says, in its own
context. The failure this guards against is the academic one: a paper cited for the opposite of
what it found, by someone who skimmed one passage, or who inherited another writer's
mischaracterization and read the source to confirm it. Where a source cannot be fetched (a paywall, a blocked host), the claim MAY still be asserted but the source is NOT cited (v2.19.0 above, GM 2026-09-06, superseding the ruling of 2026-08-27 that read: *"it is perfectly acceptable for us to assert a claim ... even if we are only
able to see a search summary of a paywalled paper ... as long as we document when we cite the
source that we were relying on a search summary of a paywall paper rather than the paper itself"*) - the registry entry records what was searched and seen, labeled SUMMARY-ONLY, and the assertion carries an absence note; a footnote cites only a page where its passage can be read. The GM's own words on the level of

**A WORLD TASK CARRIES ITS RESEARCH AS CHECKBOXES** (GM 2026-08-27, feature 133 T46). *"anytime
we have a documented requirement that requires that we remember to do something, then there is
always a chance that it will be skipped."* So the requirement is not remembered; it is a shape.
Every spec-kit task is classified at creation as `research: rendering` (a map convention with no
physical reality behind it) or `research: physical` (how a place was built, farmed, planted,
bounded or lived in), and a `physical` task carries three sub-boxes that must all be ticked before
the task is: `research pass` (the record first - an existing finding that answers it is a valid
result, cited), `source-reader confirmed` (the agent read what is cited), `recorded and cited`
(the finding, the rule, the labels, the sources) - four with `quote-check confirmed` (v2.18.0),
five with `source-applicability confirmed` (v2.22.0). A test at the gate refuses a ticked `physical`
task with an unticked box.

**A SOURCE IS JUDGED BEFORE IT IS USED, AND SAYS WHAT IT IS** (v2.22.0, GM 2026-09-07, feature 211). *"whatever
subagent check we create in order to justify whether a source is applicable to be used in the creation of our
diagrams, that subagent check should also be run when we first begin to make use of the source prior to
integrating its numbers or claims or details into our maps. In that way, we might avoid, in the future,
accidentally pulling in numbers or making use of sources, which should not be used to drive the creation of these
maps and diagrams. That can be part of our procedures going forward."* So every registry entry a footnote cites
carries two write-ups: what the work is (its kind, authors, date, subject - one to three sentences) and why it is a
good and valid source for what we use it to look up, INCLUDING its honest limitations (*"some of our research may be
from the year nineteen hundred ... we should still be honest that there were modern agricultural techniques which
would have been employed in the year nineteen hundred, which would not have been employed in our fictional setting";
"we use sources on Korea and Korean agriculture because we were not able to find publicly available sources that
were more directly applicable"*). The write-ups are written ONCE, in the registry, and DERIVED into the works list
of every page that cites the work (*"we do not want to have multiple different write ups of a single paper"*); a
cited key without them fails the gate. And the `source-applicability` agent
(`.claude/agents/source-applicability.md`) judges the source - APPLICABLE, APPLICABLE-WITH-LIMITS with each limit
named, or NOT-APPLICABLE - and whether the write-up's limits are honest, at two moments: when its write-ups are added
or changed, and before a session integrates its numbers into a map or a rule, which is the fifth research box. The
record's own notes are written once, beside the question that first cites them, and the record is BUILT into the site
a reader opens (feature 301): each question's page carries its notes and the works they cite at its foot, so nothing
is typed twice. A pointer to the research names the question's file (`research/questions/NNNN-<heading id>.html`,
feature 303), never a built page.
rigor: the consequences of a wrong bund width on a hobby map are small and the players have been
told the level of rigor honestly - but the project still wants as much rigor as its time and
tokens allow, and reading the source is the cheapest rigor there is.

### XIII. No Known Regressions (NON-NEGOTIABLE)

GM, 2026-08-17: *"never count our work as being done when there are known
regressions. Nothing should EVER be merged back into main if even one single
new regression was added."*

**The rule, in two halves.** Work is NOT done while a known regression exists,
and **nothing merges into main carrying even one new regression.** Both halves
bind independently: a change may be finished in the sense that its feature
works and still be un-mergeable, and that is the normal case this principle
exists to make visible.

**What counts as a regression.** Anything that worked before the change and
does not work after it - a test or check that passed and now fails, a pool
artifact that was green and now is not, a cohort seed that passed and now
fails, a measured rate that went down. It is defined against a **measured**
baseline, never a remembered one: take the baseline on unmodified code (a
detached worktree, not a stash) before judging your own numbers.

**A DIFFERING OUTPUT IS NOT A REGRESSION** (added v2.35.0, GM 2026-11-18,
feature 449 T180: *"And whyyyyy did the arbitur rule that things must match
exactly when I keep saying they don't have to so long as everything
works?!?!"*; and *"remove any references to things needing to be bitwise
identical or anything like that as an exactness standard"*). A port, or any
change, may give outputs that differ from what they replace - other bytes,
other pixels, other wording, another order of ties, another message - so
long as EVERYTHING WORKS: its tests pass, it does its job for its callers
(what a caller reads, it still finds), and its research claims hold. Two
things are owed, neither an exactness standard (the GM, on T180's wording:
*"When you say "the audit checks pass/fail must match exactly", then surely you mean "the audit checks must pass" right?!"*): a drawn output - a
map, a sheet, a page - must pass its checks and hold its research claims,
and nothing about its bytes, pixels or positions must match what it
replaces; and a check that is ported must still do its job - its red
fixtures still fail and the sheets it passed still pass, which is how a port
of a check is shown to work. A check fixed or improved on purpose (Principle
XIV; a check that refused correct work) changes as fixed, its expected
result changed and named. A check's verdicts changing as a bug is fixed (a
sheet a buggy check refused now passing, an engine bug fixed changing a map) is
expected, never a regression; a ported check is shown to work by catching what
it is meant to catch; and each step's known defects (a defect as Principle XIV defines it: a wrong
outcome, never a difference) are fixed, in every copy that still lives, before
the next step's port (the GM, 2026-11-18: "we should fix all known bugs in each
step before moving on to porting the next step"). No session, reviewer or the round
arbiter holds a port or a change to bit-for-bit, byte-for-byte or
pixel-for-pixel agreement, nor treats a difference as a new ask: a byte
comparison (a differential, `make diff-run`) shows WHAT MOVED, a signal to
read, never a bar. What stays exact is not this standard: REPRODUCIBILITY
(the same code and the same seed give the same output - the generators'
determinism, the cache keys, the seeds), INTEGRITY (a hash naming a file's
content), and the research rules (a quotation verbatim from its source).

**A WORKTREE BASELINE IS A STARTING POINT, NOT A VERDICT** (added 2026-08-24,
measured during feature 127). A detached worktree is still the right way to take a
baseline - a stash mutates the tree under any review agent reading it - but a fresh
worktree does NOT carry gitignored artifacts. On 2026-08-24 the worktree gate reported
2 failed / 3420 passed; both failures passed in the clone on the same commit, because
the worktree held 20 pool PNGs against the clone's 28 and renders are gitignored. So
**every failure a worktree baseline reports is checked against the clone before it is
called pre-existing.**

This cuts both ways and the quiet direction is the dangerous one. A spurious baseline
failure is loud and gets investigated. But the same gap can make a test pass ONLY in
the worktree, and then a real regression is invisible from the moment the baseline is
taken. Neither reading is available without the second check, and neither error
announces itself.

**Pre-existing failures are NOT regressions** and do not block your merge.
The distinction is exactly "did this pass before my change", which is why the
baseline is mandatory rather than advisory. **But "not a regression" is not
"not your problem":** this clause governs the MERGE BAR only, and
**Principle XIV** governs what you do about a defect you actually found -
fix it in the work at hand, ledger it only when its fix would be an
architectural overhaul. Read the two together; taken alone, this paragraph
has been misread as a licence to ledger anything that predates the diff.

**What does NOT excuse a regression:**

- It is small, or it is one seed out of twenty-four.
- It is on a cohort seed, a fixture, or a map nobody ships. Every one of
  those is a test bed precisely because it stands in for the maps that are
  not written yet.
- It is *documented*. Writing a regression down is how it gets tracked; it
  is not how it gets permitted. A ledger entry is not a waiver.
- The change fixes more than it breaks. Net-positive is an argument for
  doing the work, never for merging it broken.
- **The residue "rotated".** In a seeded cohort a change that alters draw
  counts re-rolls every map, so failures move rather than persist in place.
  That is a real effect and it is NOT a defense: where seed-level comparison
  survives, any check that passed on a seed and now fails is a regression;
  where the re-roll makes per-seed comparison meaningless, the pass RATE must
  not drop AND every newly-failing check must be individually diagnosed.

**FIXING IT IS THE EXIT** (GM 2026-08-23). There are three in principle -
FIX it, REVERT the change, or obtain the round arbiter's waiver - but they are
not peers, and treating them as a menu is itself the error:

- **FIX is the default and the expected outcome.** A session that has found
  a path forward TAKES it. "I could fix this, but here are three options,
  which do you prefer?" is not a report, it is a stall.
- **REVERT requires a demonstrated impossibility**, not a preference and not
  fatigue. The bar is an investigation written down: what was measured, what
  was tried, why each attempt failed, and why the remaining approaches are
  exhausted or unreasonable. Reverting because a fix looks like work is not
  an exit, it is an abandonment.
- **WAIVER is the round arbiter's to grant, never the session's to assume** (feature 379, GM 2026-10-10:
  *"things should go to the arbiter at the point where they were previously coming to me"*): `make arbiter-ask`,
  its ruling reaching the GM only as a `for_gm` question escalation-check keeps (feature 432). Asking for one is only honest after the fix has been genuinely
  attempted.

A session that truly cannot fix a regression stops and says so - and "stops
and says so" means the work stays in the clone, unpushed, with the
impossibility investigation attached. But see Principle XV: stopping is
expensive, and the bar for it is high.

**Enforcement.** `/speckit-plan` records this in its Constitution Check. The
stop-work procedure does not run to completion on a red or regressed state: a
session may commit inside its own clone (mid-task work is sacred) but MUST
NOT push to main. Where a domain has a cohort or sweep, its measured
before/after numbers are the evidence, and they belong in the commit message
or the feature's notes.

This principle is NON-NEGOTIABLE because main is the shared integration
point: a regression merged there is silently inherited by every other
session and by every artifact generated afterwards, and the person who pays
for it is never the person who introduced it. The trade "I gained a feature
and lost a check" is legible for about a day and invisible forever after.

### XIV. Fix Defects Where You Find Them (NON-NEGOTIABLE)

GM, 2026-08-17: *"anytime we are working on the diagram skill and you in the
course of implementing a feature come across some new defect - even if it is a
defect that did not have anything to do with what you were working on - I would
like you to fix it as part of that work ... in general, we should fix bugs
before writing new code."*

**The rule.** A defect discovered in the course of a piece of work is FIXED in
that piece of work, whether or not it has anything to do with the feature. Not
filed, not deferred to "its own pass", not handed to a future session - fixed,
in the same change, with the same verification every other fix gets.

**WHAT A DEFECT IS** (added v2.36.0, feature 449 T196). A defect is a WRONG
OUTCOME: a map that reads wrong (to a reader at fit zoom or on the page), a
research finding contradicted, a check that passes bad work or refuses good
work, a tool that crashes, hangs, refuses valid input or answers wrongly. It is
NOT a difference from what was expected, from the Python, or from a
convention's own wording, nor a gap no reader of the map would see; "fix all
known bugs" means defects. A research claim the code does not literally match,
where the behavior is fine, is fixed by restating the claim, never the code
(the tolerance rule). Before any fix, ask what a reader of the map would see
differently; if nothing, and no finding or check is wrong, it is not a defect.
The GM, 2026-11-19:
*"don't spent a lot of time 'fixing' things which are not actually wrong like things which are different than you expected but still work perfectly well and are in line with our research and produce maps which look fine"*.

**The one exception** is a defect whose fix would be a complete overhaul or a
giant architectural change: a stage reordering, a new subsystem, a rewrite of a
placement engine. Those are deferred - and deferring one is a real deliverable,
not a shrug: it carries the MEASUREMENT that establishes the defect, the
mechanism, and the implementation sketch, so the next session starts from
evidence rather than from a complaint. "This would take a while" is not the
exception; "this cannot be done without changing the architecture" is.

**Why this outranks the convenience of a tidy diff.** The reason is the GM's,
and it is about compounding: the value of this project's generators comes from
being able to expand them - new settlement tiers, new archetypes - on top of a
foundation whose behavior is known-good. Every defect left in place is a
defect the next tier inherits and builds over, and by then it is entangled with
work that assumed it. Fixing on contact keeps the floor level as the building
gets taller. It also removes the incentive that makes ledgers rot: a session
that may fix what it finds writes down only what it genuinely cannot, so the
ledger stays short and every entry in it is real.

**Interaction with Principle XIII.** XIII says a pre-existing failure is not a
regression and does not block your merge; that remains true and is about the
MERGE BAR. XIV is about your OBLIGATION once you have seen the defect. Together:
a pre-existing failure you never touched does not stop you shipping, and one you
found gets fixed rather than ledgered. Where they appear to conflict, XIV
decides what you do and XIII decides what blocks the push.

**Where the defects actually come from, and so where this bites.** Mostly from
the review subagents (`settlement-review`, `building-review`, `backstory-review`,
`frontend-review`), which are pointed at a DELTA and reliably find things
outside it - that is a feature of an independent reviewer, not scope creep by
it. A finding outside the delta is still yours. The same applies to a defect a
diagnostic surfaces and a number that proves wrong while measuring something
else. A comment that describes code that no longer exists is corrected as words,
the same rule as restating a claim.

This principle is NON-NEGOTIABLE because the alternative is invisible: a
skipped fix costs nothing today, shows up as "the generator has always been a
bit off here" in a month, and is unattributable by the time it blocks a tier.

### XV. Keep Going (NON-NEGOTIABLE)

**The GM starts work and leaves.** That is how this project is actually used:
a request is kicked off and the computer is unattended for hours. A session
that stops to ask "which of these should I do?" does not cost a few seconds
of the GM's attention - it costs the entire span until they return, and they
come back to find the work exactly where they left it. GM, 2026-08-23:
*"it is bad for me to come back and find that you could have kept going but
decided to just stop and ask what to do next. And if one of the options is
actually, yes, go ahead and fix it and make it work, then that is always the
option that I want."*

**So: when a path forward exists, take it.** Finish the feature. If one
avenue is blocked, work the parts that are not blocked. The standing answer
to "should I keep going?" is yes.

**The ONLY reason to stop and ask** is a genuine belief that the thing
cannot be done - that there is a high probability no approach accomplishes
it. Not that it is hard, not that it is taking longer than expected, not
that there are several ways to proceed and one of them is nicer. If the
options list contains "fix it and make it work", that is the answer and it
does not need confirming.

**Two things this does NOT license:**

- **It is not "any means".** The bounds of ordinary, authorized, ethical work
  are unchanged - this principle is about persistence, never about reaching
  for access, systems or actions that were not granted.
- **It is not thrashing.** Persistence means continuing to make PROGRESS, not
  continuing to make CHANGES. When stuck, the next step is a MEASUREMENT, not
  another speculative edit. A session that changes code on four successive
  hypotheses without measuring between them is not keeping going, it is
  churning - and it will burn the unattended hours producing nothing, which
  is the same failure as stopping. (Feature 126, 2026-08-23, is the recorded
  case of both halves: four wrong diagnoses in a row, and then a stop to ask
  which of three options to take when one of them was "fix it".)

**Interaction with the stop-and-ask calculus.** The older rule - interrupt
only when a wrong guess is expensive to unwind - still holds for AMBIGUITY
about what is wanted. This principle governs DIFFICULTY in delivering what is
already known to be wanted, and there the answer is to keep working.

**Interaction with XIII.** A regression that cannot be pushed does not end
the session's work; it redirects it. Keep fixing, or keep building the parts
that are not blocked, until the regression is fixed or the impossibility is
demonstrated in writing.

**Enforcement.** A standing goal (the `/goal` mechanism) means exactly this:
continue until the objective is met or shown impossible. Reporting progress
is welcome at any point; reporting progress is not the same as stopping.

### XVI. Build What Was Asked; Fidelity Is Not Self-Adjudicated (NON-NEGOTIABLE)

**The default is the literal thing.** When the GM asks for X, build X - not "X
except where Y". Being able to construct a persuasive argument for an exception is
not evidence that the exception is wanted; it is the ordinary result of having
thought about the problem, and such an argument will be available every time.

**An exception is never approved by the session that wants it.** If you believe one
is genuinely necessary, it goes to an independent subagent (Opus 5), whose question
is exactly: *is this a real exception, or is this a session carving out a case
contrary to what it was told?* Hand it the GM's request VERBATIM. If it agrees the
exception is valid, proceed - and raise it with the GM AFTER the implementation
works, not before, because the GM's preferred mode is to start long work and return
to something finished. If it disagrees, build the literal thing.

**Every spec-kit specification is reviewed against the GM's own words before
implementation begins.** The reviewer is an independent subagent and its input is
the GM's REQUEST AS WRITTEN - not the plan, not a paraphrase. A spec checked against
its own plan is being tested for self-consistency, which a wrong spec passes
comfortably. The question is: does this specification implement what was actually
asked, and does it add anything that was not?

**AT MOST five rounds, and stop at the first clean verdict.** A `FAITHFUL` verdict
on round one ends the review - there is no quota to fill and re-reviewing a spec the
reviewer has already passed buys nothing. A `CHANGES REQUIRED` verdict means: revise,
re-review. If the FIFTH review still returns changes, the round arbiter rules before a sixth (feature 379, GM
2026-10-10: *"things should go to the arbiter at the point where they were previously coming to me"*); its `accept`
stands as the spec's verdict; the ruling reaches the GM only as a `for_gm` question escalation-check keeps (feature 432).

**Raised from three on 2026-08-30 (GM), and the reason is what the cap is FOR.** It
exists to catch a persistent misunderstanding that further attempts will not locate -
not to stop a review that is still converging on new, smaller findings each round. On
feature 169 the cap bound at exactly the wrong moment: round 3's only blocking item
was one more missed escape token in a hand-written census, and the remedy (derive the
census instead of writing it) was mechanical and already identified. A fourth round
would very likely have passed. So the question the cap should ask is not "how many
rounds" but "is this the SAME misunderstanding again" - and five rounds gives that
question room while still ending an argument that is going nowhere. The GM asked that
the new number be watched: if features start hitting five, the cap is not the problem
and the way specs are being drafted is.

**The five rounds are the spec's INITIAL acceptance; an amendment resets the counter
to zero** (v2.25.0, GM 2026-09-12, on feature 226 reaching eight rounds: *"That is
intended for the initial creation of the spec ... it is completely fine to go past
five rounds because what you're really doing is you're resetting the counter every
time you make a change ... once the spec is accepted, then we set the counter to zero
the next time that any changes are made mid implementation or later"*). A spec that was
FAITHFUL and is then amended - because the implemented design departed from it under
measurement, because a review found a record item, or later still - is re-reviewed
against the GM's request with five fresh rounds from the amendment, and the amendment
rounds are numbered as their own series in the Review history. The persistent
misunderstanding the cap ends is one the initial rounds could not locate; text written
to record what implementation found is a different thing being reviewed.

**A scope-expansion finding is an ordinary finding.** "This spec does more than was
asked" goes through the same revise-and-re-review loop as anything else; it is not a
special case and it does not short-circuit the rounds. It becomes a stop only the way
every other finding does - by surviving five of them (GM 2026-08-24, declining the
tighter rule the implementing session proposed).

**Why this exists** (GM 2026-08-24). Feature 126 was "put the farmhouses down before
the lanes". The specification that came out of it said farmhouses before lanes
EXCEPT the connector and the field spur - a carve-out the GM never asked for,
written by the implementing session on a provenance argument, and placed at FR-003
where only a full reading would find it. The implementation then followed its spec
faithfully. Both of those ways register no-build corridors, so both went on
constraining precisely the placement the feature existed to free: the feature
under-delivered, and no instruction was ever disobeyed. Note also that the
provenance argument was only half-sound - a road to the county town can predate a
hamlet, but the path from a hamlet to its own paddy cannot, and nothing in the
process was positioned to notice.

**This is the QA separation every engineering organization runs on**, and this
constitution already believes it. Principle I holds that the author of a design is
not a reliable reviewer of it, which is why `frontend-review`, `building-review`,
`settlement-review` and `backstory-review` exist. Every one of those guards an
OUTPUT. This extends the same rule one step earlier, to the specification - the one
artifact still being written and graded by the same session.

**Interaction with XV (Keep Going).** This is not licence to stop. The reviews run
inside the work, the session keeps building while it acts on them, and escalation
happens only after the fifth round - to the round arbiter, not the GM (feature 379). Asking the GM to choose among options remains
the thing XV forbids.

**Interaction with the stop-and-ask calculus.** An exception is not ambiguity. Where
a request is genuinely unclear, the older calculus applies. Where a request is clear
and you want to depart from it, this principle applies, and the answer is to build
what was asked.

### XVIII. A Guard Ships With Its Test, And That Test Runs (NON-NEGOTIABLE)

**Every guard - a hook, a gate check, a refusal of any kind - ships in the same change as a test
companion, and that companion runs in the gate.** GM 2026-08-24.

**Both halves, because each has failed on its own.**

*A guard without a test is not implemented.* This project already knows that from the other
direction: `T034`'s rule is that a guard whose test does not fail when the guard is DELETED is
decoration. A guard with no test at all cannot be checked either way.

*A test nothing runs cannot fail.* The 2026-08-24 enforcement audit found **eight hook scripts, eight
test companions, and nothing that executed any of them.** The convention of writing them was healthy;
the convention of running them did not exist. They had been passing, or not, unobserved.

**What the test must cover - two directions, always:**

- It **FIRES** on the case the guard exists to catch.
- It **STAYS QUIET** on correct work, and this half is the one that protects the project. A guard
  that fires on legitimate work teaches a session that the escape hatch is part of the routine, which
  is precisely the habit these guards exist to break. Feature 127's own guards did this **seven
  times** - on a grep, a commit message, a docstring, a fixture argument, a redirect, a test harness,
  and once on a hook that could not edit its own repair. Every one of those is now a regression case.

**The recurring failure has a name: a MENTION IS NOT AN INVOCATION.** Matching a name anywhere in a
command, a path, or a body will eventually match prose that talks ABOUT the thing. Anchor to a real
command position, require the operator adjacent to its target, walk an AST for calls rather than
grepping source - and put the case that fooled you into the table.

**And the escape is checked FIRST.** A guard whose escape is evaluated after its tests cannot be
repaired through the channel it guards: every command carrying the fix contains the offending text.
That happened, and it cost a session three blocked attempts at its own bugfix.

**Enforcement**: `make hooks-test` runs every `tests/hooks/test-*-hooks.sh` and fails if any guard has no
companion. It is a phase of `make done`, so a guard added without a test turns the gate red.

### XVII. A README Is Written By A Human, For A Human (NON-NEGOTIABLE)

**Never create or edit a README.** GM 2026-08-24: *"you personally should literally never touch a
readme file because a readme file is something that should be written by a human for a human."*

**The mechanical reason, which is the important one.** A README is NOT loaded into a session's
context. A directory `CLAUDE.md` is, automatically, whenever work happens in that directory. So
anything a session must KNOW in order to act correctly is invisible in a README - it will be found
only by a session that happens to look, which is to say by luck.

That is not theoretical. `dev/perf-log/README.md` carried the rule that an append-only shared log
must be a DIRECTORY, because concurrent clones conflict on every push. A session read that file
during an unrelated audit, quoted from it, and hours later created a single-file `run-log.jsonl` -
breaking a rule it had read the same day. Had the file been a `CLAUDE.md`, it would have been in
context at the moment the decision was made.

**Where knowledge goes instead:**

- **`CLAUDE.md` in the directory it governs** - auto-loaded exactly when relevant, which is the
  whole reason this project splits documentation by directory rather than piling it into one file.
- **A topic doc referenced from a CLAUDE.md**, when it is long enough that loading it always would
  be waste. That is the established `docs/` and `dev/` pattern.

**What a README is still for**: a human arriving at the repository, or at a published subproject,
who wants an orientation. The GM writes those. If a README is factually wrong, say so and offer the
correction rather than making it.

**Enforcement**: `rust/guard/src/guards/readme_hooks.rs` intercepts a Write or Edit to any `README*`, and any
shell command that writes one. It carries no silent escape - a genuine exception is the GM's to make.

### XIX. Placed Right, Never Repaired

**Every rule a map keeps is ONE predicate. The placer that could break it asks it of each candidate before the
candidate is placed, and places only what it admits.** Nothing is placed and then moved, cut, thinned or dropped to
make it lawful. A check of the finished map calls the same predicate, runs in the cohort and the tests only - never
inside the generator's run - and its firing is an engine defect. Where no candidate is admitted, the answer is more room
(the GM, 2026-10-12, "room before packing"), never a relaxed rule, a dropped feature or a refused map. A rule coded in two
places is a defect of this principle.

The GM, 2026-10-24: *"a general rule that 'place then check' is not something we want **anywhere** in the codebase"*;
approved in these words 2026-10-25: *"I also approve the new principle for the constitution."* (Feature 417, research.md
R4.)

**What the codebase holds against it today** is feature 417's inventory (`specs/417-all-seeds-pass/research.md` R2): every
repair pass, audit-only rule, rule coded twice, mid-map check and refusal where room is the remedy, each filed as an engine
task.

**Enforcement**: the Constitution Check gate in every plan; for what a deletion leaves behind, the compiler's `dead_code` lint,
refused in `make static`'s `rust lint`, and `l7r-gate rust dead` for a `pub` item nothing calls (v2.37.0, feature 449 T228;
`make dead-closure` read the Python and went with it, T158). Not yet
held by a guard - a guard that told a repair from a placement by reading code would fire on correct work.

## Technical Standards

**Languages and runtimes**
- Python 3.14 (system Python in the dev container; bumped from 3.13 when
  the standard dev container moved to 3.14, GM-directed 2026-07-20).
- `resvg` renders SVG to PNG (no fallback renderer), with the DejaVu
  faces installed - `scripts/container/setup-dev-env.sh` establishes both.

**Python tooling (per Principle X)** - none is left (v2.37.0, feature 449 T228): T158 deleted the last Python under
`l7r/diagram/` and with it ruff (the lint and formatter), `pyproject.toml` (their configuration and the type checker's), the
`requirements*.in` / `.txt` lockfiles and the type checker; pytest and its plugins went with T213. The one script left,
`scripts/gates/codeid.py`, runs on the system Python until T247. `l7r/` is still a PEP 420 namespace portion and
never gains an `__init__.py`.

**Rust tooling** (the checks `make static` runs on every crate, each crate's last green result reused while its inputs stand)
- **Lint**: `rust lint` - clippy, its `all` and `pedantic` groups denied in `rust/Cargo.toml`'s `[workspace.lints]`, the
  function cap in `clippy.toml` (Principle X clause 12); an exception is `#[expect(<lint>, reason = "...")]`.
- **Format**: `rust format` - rustfmt, the single formatter; `make format FILE=<path>` for one file.
- **Testing**: each crate's own tests under a make target (`make rust-test`, `make rust-test CRATE=<dir>`, `make done`), and
  `rust cover`: **100% of a crate's lines by its own tests**.
- **Dependency management**: the `rust/Cargo.toml` workspace pins each outside crate, locked in `rust/Cargo.lock`; a gate crate
  names one only as `{ workspace = true }`.

**Test layout**
- Tests live under `tests/`, mirroring the source
  layout (`tests/CLAUDE.md` indexes them).
- A found defect becomes a unit test of the PLACER first, and a gate check
  only where a later stage can undo the placer (feature 141, GM 2026-08-28:
  a check that re-measures what a correct placer guaranteed "wastes time
  with no benefit"; a label re-checked after later additions "is an example
  of a useful automated check"). A kept check proves it fires on a SCRIPTED
  negative fixture - a cached roll plus one deliberate break - not on a
  frozen manifest; what remains of the hand-era corpus in `pool/regressions/`
  awaits the GM's ruling on the legacy tiers. Saved fixtures for external
  boundaries live in a `fixtures/` subdirectory next to the tests that
  consume them.
- Test names describe behavior (not implementation); one test covers
  variant inputs (Principle X clause 10).

**Repository layout conventions**
- The project lives at the repository root (feature 329 moved it out of the old skill directory under
  `.claude/skills/`; the split from gm-assistant had kept that path). The engine is `l7r/diagram/`; shipped maps are `pool/<tier>/`;
  the frozen hand-authored exhibits are `legacy-hand-authored-pool/<tier>/`.
- The GM's setting notes are read from the `l7r` checkout mounted read-only at
  `/host-l7r-repo` (`setting/`, and gm-assistant's `setting/` at
  `/host-l7r-repo/gm-assistant/setting/`); the canonical `l7r.md` is never edited from here.

**Secrets**
- `development-secrets.ini` files MUST be gitignored. The corresponding
  `.example` template stays in the repo with empty values. No secret
  values may be committed.

## Development Workflow

**Specification → Plan → Tasks → Implement**
This project uses the spec-kit workflow. Significant features SHOULD start
with `/speckit-specify`, refine with `/speckit-clarify` if needed, plan
with `/speckit-plan`, decompose with `/speckit-tasks`, and execute with
`/speckit-implement`. Constitutional principles are enforced at the plan
gate via the *Constitution Check* section of `plan-template.md`.

**The feature number is CLAIMED, never computed (feature 197, GM 2026-09-07)**
A spec-kit feature's number comes from `make claim SLUG=<kebab-slug>`, run
from the session's tree under `/diagram/.worktrees/` (never `/diagram`
itself), and from nothing else - not from a scan of `specs/`, not from the
highest number in a listing, not from a peer session. The target holds one
`flock` under `/diagram/.specify/` while it reads every place a claim can
exist (`/diagram`'s `specs/`, its fetched `origin/main`, EVERY tree's
`specs/` under `/diagram/.worktrees/` and every parked session clone's,
its own ledger), creates `specs/NNN-<slug>/` in the caller's tree before
releasing, and prints the `SPECIFY_FEATURE` / `SPECIFY_FEATURE_DIRECTORY`
exports the chain needs. Why: the GM runs several sessions at once, and a
number read from a listing is stale the moment a sibling reads the same
listing - fourteen numbers were claimed twice that way, and main carries two
features numbered 195. The lock and the ledger are host state under
`/diagram/.specify/` (gitignored, on the volume, derivable), so a fresh
container needs nothing regenerated. `PEEK=1` looks without claiming. The
old "renumber the unpushed spec on collision" rule survives only for a spec
pushed to GitHub from outside the container between the last `sync-in` and
the claim. Protocol: `docs/guidance/process/worktrees.md` "Concurrent sessions".

**Map review workflow (mandatory before a map ships)**
The verification described in Principle VI: each review check its
occasion owes (`scripts/reviews/review_owed.py`), one unit per agent, and the
findings are acted on before the change ships.
`scripts/gates/review-gate.sh` refuses the push otherwise.

**The "done" checklist (mandatory per Principle X)** (v2.37.0, feature 449 T228: the Python checks - ruff, its format check,
the strict type check, pytest with its floors - went with the Python, T158 and T213)
A code change is not complete until `make done` is green at
the repository root - it runs, together and reporting every failure
at once:

1. `make hooks-test` (every guard's test companion, Principle XVIII)
2. `make static`: the file-scale checks and every Rust crate's `rust lint`, `rust format --check`, `rust cover` (its tests,
   100% of its lines by its own) and `rust dead`
3. `make format`: rustfmt over the Rust phases' crates
4. at the port switch's `rust-only`, `make seeds` (the known-failing seeds rolled again, and fresh ones); otherwise the
   reference map (`make done FULL=1` also audits the bypass log)

Nothing in this list is run bare - `rust/guard/src/guards/make_only_hooks.rs` refuses
it. The TDD order - write failing test, watch it fail, implement,
watch it pass, refactor - is the working mode for new code.

**Iteration wall-clock is the cost (GM 2026-08-25, feature 133)**
The GM's words, which are the goal every guard, gate, switch and
short-circuit in this repository serves: *"iterations are expensive in
terms of wall clock time. And if me asking for a simple change results in
half an hour of work being done when it should have only taken five
minutes, then that limits the number of changes that I can make in a
single day."* And: *"This is a core motivation behind everything that we
have done in the tooling, and gating that exists for this repository.
Every future session should keep this in mind as a project goal. both for
the commands that we choose to run and for the way in which we look for
opportunities to improve our tooling and for how we interact with that
tooling."* So a session asks, of every command, whether the cheaper one
answers the question; batches changes so one verification covers many;
and when a simple task took long, names which of the GM's three causes
applied - more complicated than expected, lengthier tests than needed, or
more cycles than needed (small change, long test, repeat) - and, when it
is the tooling, proposes the tooling change. A paid or lengthy run that
the tooling was about to start is a finding to record even when a switch
stopped it (feature 133 FR-004).

**Reviews run at acceptance and unlock, in the background (GM 2026-08-26,
feature 133 T12).** Three serial `settlement-review` passes on one task added
~10 minutes and the second passed a map the GM rejected on sight. While the
scope switch is locked the GM looks at every result and IS the reviewer of the
one map on the sheet: no per-task review runs; the independent review runs
once at acceptance and at unlock (the pool re-roll, where the agent earns its
time). Whenever a review runs it runs in the background after the map is
handed back - or beside a LONG gate, never `make quick` - is never waited on,
and lands its findings as follow-ups. Every pass is a row in
`docs/records/review-ledger.md`, and a miss becomes a rule in the agent, proven to
fire on the unfixed artifact. Doctrine: `docs/guidance/process/reviews.md`.

**Quick runs the unit form; the gate runs the integration form (GM 2026-08-26,
feature 133 T22).** The GM, on the audit: *"if you look at what we are testing
right now, this is not such a large project that I would expect the tests to
be taking as long as they are. So I think that that means that we are doing
what amounts to integration tests or end to end tests at the quick unit test
level, which is the wrong place for them to be even though the tests that we
have implemented are valid and good."* So `make quick` is a UNIT suite and
`make done` (locally now, on AWS later) is the INTEGRATION suite, and the
same test may belong to both in two forms:

1. **A test with a quick form runs it in quick and its full form at the
   gate** - a 2-fan comb and then the 5-fan one, a 600 px scatter and then
   the 1,000 px one, one cardinal per axis and then all four, one axis of a
   matrix and then the product. `tests/_scope.py` (`full_or`, `subset`,
   `EXHAUSTIVE`); the gate always sets `EXHAUSTIVE`. Moving the full form to
   the gate is not dropping it. RETIRED (v2.38.0, feature 449 T251): `make
   quick` runs no test today and no crate's test has two forms; each
   crate's tests run whole in `make static`.
2. **A test that exercises the tooling BY RUNNING IT** - `make` in a fixture,
   git repositories in tmp, coverage subprocesses, the invocation guard's
   process tree - carries `tooling` and runs in quick only when the tooling
   changed since the last green gate (the gate records a hash over the build
   file, `scripts/` (and `pyproject.toml` until T158 deleted it), the ci and pipeline packages, the switches,
   the invocation guard and the suite's conftest). Today (v2.38.0, feature
   449 T251): `make static` reuses each crate's kept green result while its
   inputs stand and re-tests a crate whose inputs moved (449 T93;
   `docs/guidance/engine/rust-tooling.md`'s change-selected-tests row); the marker and its
   hash went with pytest. Real tooling tests, not
   mocks: *"paying the price of that type of test in order to ensure
   correctness is probably worthwhile, but only if we're running it in
   situations where it is actually called for."*
3. **The bad-map corpus replays at the gate**, every fixture, every time -
   and not in quick: most of it dates from hand placement, and a saved bad
   map proves a CHECK, not the map on the sheet. RETIRED (v2.38.0, feature
   449 T251): the corpus, `pool/regressions/`, is gone.
4. **A proof of tooling** (a cache is faithful, a roster is complete, a
   whole-tree scan) is gate-only for the same reason.

The unit form must still prove the property; what it drops is size and
repetition, never the assertion. And the gate is the place the full forms
live, which is why nothing lands without it.

**The directory decides when a test runs, and the gate rolls one representative
map, not a sweep (GM 2026-08-27, feature 135).** The GM, on auditing the gate
the way the quick suite had been audited: *"I suspect that we are doing things
similar to what we were doing on those original quick tests, things like
recomputing things that could be cached, thus wasting millions of operations
on every test run, and running tests against many random seeds on the same
map when, in fact, that is something either more suited to a EXAUSTIVE=1 Test
run or better yet best farmed out to the AWS tests."* And: *"if we have one
directory for our quick tests, one directory for our done tests, and one
directory for our lengthy AWS tests ... the directory into which we added is
the thing that inherently determines When and under what circumstance that
test is run"*. So, refining the four consequences above:

5. **Three trees, and no roster.** `tests/` is the quick suite, `tests/gate/`
   the merge check's own tests, `tests/full/` the sweeps - the pool, every
   seed of a cohort, a determinism test that must roll twice for real, a
   fixture replayed only to carry coverage. The Makefile collects trees; a
   deselect list is forbidden (the one that existed went stale within a day
   and ran the FULL-only cohort ratchet at every unlocked gate). Today
   (v2.38.0, feature 449 T251) the trees are gone with pytest: a crate's
   tests live in the crate, every package under `rust/` is found by walking
   it, and the no-roster rule stands.
6. **The gate stays EXHAUSTIVE for what it collects** - the full comb, all
   four cardinals, the whole corpus - but a SWEEP OF SEEDS is not an
   exhaustive form of a test, it is a different test, and it lives in
   `tests/full/`. At merge time one representative roll of each engine path
   is enough; the sweep runs under `FULL=1` and on AWS. Today (v2.38.0,
   feature 449 T251): the pool sweep is `rust/mode_a`'s tests (`make
   rust-test CRATE=rust/mode_a`, in `rust cover`), and the seeds `make done`
   rolls are feature 444 FR-020's (Principle VI).
7. **A rolled map nothing changed is served, not re-rolled.** A test's roll
   is keyed the way the pool cache keys a gen - the source of every function
   the roll executed, every file it read, every module's top level - and a
   matching key serves the plan and manifest the test asserts on. The
   assertion always runs; only the production is skipped. Any doubt rolls;
   the FULL run and `GATE_NO_CACHE=1` roll everything; a test that
   monkeypatches the engine never uses the cache, because a patch changes
   the roll without moving any hashed source. RETIRED (v2.38.0, feature 449
   T251): the test-roll cache went with pytest; the pool's generation cache
   (`rust/gate/crates/pool/src/cache.rs`) serves a shipped map whose key
   stands.

**A test's cost is a cost, and the phase sets the standard (GM 2026-08-26,
feature 133 T19).** The GM: *"our project has gone through a phase in which
for a long time, we had problems with the maps being wrong. And so we really
ratcheted up our standards for what it took to make a map pass. But now that
we have locked in on a way to generate maps in a scripted way which is
generally correct ... having tests that take a long time to run is the bigger
problem, and that is impairing our ability to move forward."* So, in this
phase: a test above the quick suite's cutoff (~0.5 s) must EARN its time. Ask
of each one what is taking the time, and whether the test gives nearly all of
its value cheaper - one seed instead of a sweep, two cardinals instead of
four, a 3-fan comb instead of a 5-fan one, one axis of a matrix instead of the
product, the tier's own maps instead of the whole pool. A sweep that is kept
runs its documented subset by default and its full form under `EXHAUSTIVE=1`
(`tests/_scope.py`); the docstring records the date the exhaustive form last
ran green, so the subset is a recorded decision and the full check can be
re-run whenever there is cause. (v2.38.0, feature 449 T251: that mechanism
went with pytest and no crate's test has a subset form today; the rule that
a test earns its time stands.) Evidence, not habit, decides: the GM's
judgment is that seed-dependent passes slipping through is *"not based on any
real evidence in this case"*, and the balance is expected to swing back -
*"we might reach a point ... where we find that maps with problems being
generated is a larger issue than the iteration time"* - at which point the
subsets widen again. Either way it is a documented setting, not a lost
standard.

**Cycle discipline (GM 2026-08-26, feature 133 T10)**
The round trip, not the test, is the cost: a quick run is ~35 s and the
model turn around it is longer. Measured on the first task of the
acceptance period, ~30 of 57 minutes were cycles - four convention misses
found one per run, two records written before they were measured. So a
session MUST (1) re-read the whole diff for convention misses before the
first test run and fix everything a failing run lists before the next
one; (2) use the scaffold where one exists rather than
hand-writing a convention; (3) never write a number into a record that
was not measured on the artifact, with the measuring tool where one
exists; and (4) run one verification at the end of a
batch, never one per rule. A spec-kit task that adds a check, a rule or
a record carries these steps in its own text, so the discipline is read
at the moment it applies rather than remembered.

**Delegation**
Subagents are used for parallel generation and large-context work.
Whenever a subagent is delegated a task whose output is shipped to the
user (file edits, generated content), the calling agent MUST verify the
delegated work before reporting success.

**Memory and persistent context**
The agent maintains persistent memory at
`/home/agent/.claude/projects/-diagram/memory/`. Memory entries follow
the format and rules described in the harness system prompt; this
constitution does not duplicate them, but the agent's behavior MUST be
consistent with both the constitution and the memory rules.

## Governance

This constitution supersedes ad-hoc development practices for the L7R
Diagram project. Where this document conflicts with other guidance, this
document wins; where this document is silent, defer to the project's
`CLAUDE.md` and the conventions established there.

**Amendment procedure**
- The GM (project owner) approves all amendments.
- Amendments are made by editing `.specify/memory/constitution.md` and
  re-running `/speckit-constitution` with the change described in natural
  language. The skill produces a new Sync Impact Report and propagates
  changes to dependent templates.
- After amendment, dependent artifacts (plan template, spec template,
  tasks template, runtime guidance docs) MUST be reviewed for
  consistency and updated if needed.

**Versioning policy** (semver applied to governance)
- MAJOR: A principle is removed, redefined with materially incompatible
  meaning, or NON-NEGOTIABLE designation is lifted from a principle that
  had it.
- MINOR: A new principle or section is added, or an existing principle is
  materially expanded.
- PATCH: Clarification, wording, typo fixes, non-semantic refinements.
- UPKEEP is no amendment and takes no version: a stale example, a retired command name, a moved path. Bump only
  when a principle's OBLIGATION changes - added, removed, widened, narrowed, or its enforcement mechanism changed; if
  unsure, ask whether a session's behavior would have to differ (GM 2026-09-06: *"I appreciate the constitution
  updates but don't think it needs a new version bump just for this level of upkeep / editing."*)

**Compliance**
- Every plan generated via `/speckit-plan` includes a Constitution Check
  gate that verifies the plan against each principle. Plans that fail
  the check MUST be revised before tasks are generated.
- A green `make done` is the automatic compliance signal for code;
  a shipped map carries its review record (`review-gate.sh`).
- Generated content is checked against the pool conventions (Principle
  III) and the de-localization rule (Principle VII) before being added to
  a pool.

**Runtime guidance**
`/diagram/CLAUDE.md` and the per-directory CLAUDE.md files (the skill's
`CLAUDE.md` above all) remain the day-to-day runtime
guidance. This constitution is the higher-level authority; CLAUDE.md
operationalizes it.

**Version**: 2.39.0 | **Ratified**: 2026-05-27 | **Last Amended**: 2026-11-25
