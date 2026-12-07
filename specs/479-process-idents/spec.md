# Feature 479: process idents - stable, citable process decisions, and a coverage ledger for the process reviewer's notes

**Feature Branch**: none (main, in a session clone)

**Created**: 2026-12-07

**Status**: Draft - taken up: the GM, 2026-12-07, "please proceed with your 'How I'd start' work"; the plan and tasks are written
now, and each task is built as the builder pool frees (FR-016)

**Approved**: the GM, 2026-12-07, "Yes, that sounds good. Please file that feature now as per your proposal."

A feature he asked to be filed is approved by the asking (the GM 2026-10-18: "you should treat features that I have asked to be
filed as automatic approval, and therefore you should not ask in the future").

**Affects**: tooling, review process

The checker, ratchets, citation lint and ledger check are tooling. The adversarial coverage check, run as a wave, is review
process. Not research process: the research record and its claims are unchanged, and only the claims machinery's code is reused
for a new kind of claim.

**Input**: `request.md` - the GM's words of 2026-12-06 and 2026-12-07, verbatim, the session's answers between them (summarized),
and the session's three-phase proposal, which he approved; and its section "Amendment 1: enforcement and self-assessment
(2026-12-07)", the GM's two messages on checklists and reviewer briefs, verbatim, and the session's answers to them (summarized),
which FR-018 to FR-020 carry; and its section "Amendment 2: how a self-assessment is run (2026-12-07)", his two messages on
checklists, measurement and arbitration, verbatim, the session's answers to them (summarized), and his approval of both amendments,
which FR-021 to FR-028 carry; and his next message there, on the seeded-flaw calibration test and starting the work, verbatim, with
the session's record of it, which FR-029 and FR-016 carry; and its section "Amendment 3: build the seeded-flaw test now
(2026-12-07)", his message on T14, verbatim, with the session's reading of it (summarized), which FR-029 and SC-022 now carry;
and its section "Amendment 4: one measurement document (2026-12-07)", his four messages on how the measurements are documented,
verbatim, and the shape the session proposed between them (summarized), which he approved, which FR-030 to FR-038 carry.

## Why

The GM, 2026-12-06 (`request.md`), on beginning the process reviewer: "a thing that we are certainly not going to do is just say,
'Hey, let's turn this into a feature and work it.' Because really, the whole thing needs quite a lot of consideration and breakdown
and whatnot." He asked for a convention like the map code's, where "implementation details must be tied to research, and that is
annotated in the code in ways that is checked and checkable": tooling documented with "how we made the decision and why and when and
what measurements we took", the implementation citing those sections by "some kind of ident or ID", so that static checks find what
is out of date or due to be "measured again", where due "might be time, and in other cases it might be number of tasks landed or
whatever". He named it as "one of the first things that we need to add to the project guidelines, maybe, so that as we implement
the process reviewer itself, we are also implementing the means by which the process reviewer will do its job from the very
beginning", checklists included.

The GM, 2026-12-07, on what is cited: "the thing being cited is not the specific result of the decision, but rather what the
decision even is" - not "`The max number of builders is 5.`" but "`Max builder count is set based on measured capacity and
throughput.`", under an ident "like `MEASURED_MAX_BUILDERS`", which "is stable, and that ident can allow us to quickly look up where
that lives", perhaps in "a specific directory that is named for that ident, whose files are themselves standard and have predictable
file names". In his next message, the same day, he added that "deciding when something falls under an existing process
decision, when it needs its own, and when an existing process decision must be split up" is a requirement, "even if the answer for
starters is that we just don't have a process for that yet".

And the reason for the ledger, in that next message: "having spent literal weeks of time capturing many dozens of messages with detailed
findings ... there is some risk ... that much of it will simply be forgotten. And so I want some kind of rigorous procedure by which
we are able to later audit this and make sure that that didn't happen". The session proposed three phases (`request.md`, "The
session's proposal (2026-12-07)"); he approved: "Yes, that sounds good. Please file that feature now as per your proposal." This
spec is those three phases. What follows them he will discuss next (Out of scope).

## Requirements

Three voices are kept apart below: **the GM's words** (verbatim, `request.md`); **the proposal** (the session's three-phase
proposal of 2026-12-07, approved by the GM as a whole); **the session's** (its answers between his messages, which he endorsed in
direction only - "I do like your idea for reusing the existing machinery", "that seems like the right granularity to me" - and of
whose particulars he said "I have not thought through what all of those specifics are"). A requirement resting on the session's
words alone is the plan's to settle, the simpler route first. The session's answers within amendments 1 and 2 stand apart from
that: he approved them as a whole, "Go ahead and let's incorporate what we've talked about into that feature now" (2026-12-07), as
he approved the proposal; they are still not his words, and are marked as the session's where a requirement rests on them.

### Phase 1: the reviewer-notes coverage ledger

- **FR-001 Every note item has a stable id.** The proposal: "A coverage ledger for the process reviewer notes
  (`specs/449-rust-codebase/port-talk-gm-goal.md` and wherever else they are kept): every item a stable id". What one item is (a
  message, a section, a single concern within a message) and where else the notes are kept are the plan's to find and say; the
  proposal names no other file.

- **FR-002 Every item has a status.** The proposal: "each item UNCOVERED, COVERED BY <IDENT> (partly or fully) or DECLINED with its
  reason". COVERED means what the GM said: "there is now a process decision that is documented and subject to review and part of
  the system and able to be integrated into our tooling", "even if the thing that we have captured is not fully in place or measured
  or addressed". So an item is COVERED when an ident speaks to its concern, not when the concern is solved.

- **FR-003 The completeness check.** The proposal: "a check that every item has a status and that a new note without an id is
  refused". The GM: "make sure that literally everything that is captured in them has been translated into one of these process
  decisions or something equivalent". Where the refusal fires (when a note is written, or when the ledger is checked) is the plan's.

- **FR-004 The ratchet is on items, not on a bare count.** The proposal: "the UNCOVERED count a ratchet that only falls". The GM's
  notes keep arriving, and a new note's items begin UNCOVERED (FR-002), so a bare count that only falls would refuse every new
  note; neither he nor the proposal says how the two meet. The session's ruling (2026-12-07), not his: an item, once it has an id,
  may move from UNCOVERED to COVERED or DECLINED, and its status may return to UNCOVERED only with a recorded reason; the check
  counts such recorded returns separately; the UNCOVERED count of the baseline items never rises except by recorded returns, each
  with its reason on record; a new note's items enter UNCOVERED and join the baseline as they are given ids. So the count may rise
  only by new notes and by recorded returns, never by an item losing its coverage with no reason recorded. **Named exceptions, for
  spec-fidelity to rule on:** the ratchet is read per item rather than as the proposal's bare count, and an item returns to
  UNCOVERED when a reason is recorded. Where that reason is recorded is the plan's.

- **FR-005 The adversarial coverage check.** The GM: "some informal adversarial sub-agent review process that goes back later and
  then looks at the original process reviewer notes, and then for each annotation, checks and sees whether or not it seems like we
  actually have captured and fully spoken to the concerns that were raised." The proposal: "an adversarial check that reads each
  covered item's original words beside the cited decision and rules CAPTURED, PARTIAL or MISSED, runnable as a wave." It is
  informal, his word: run when asked, not a gate on any landing. How its rulings are recorded beside the ledger is the plan's.

- **FR-006 The audit is ongoing, not one round.** The GM: "go through all of our process reviewer notes over time", "even if we
  know that at first, like tonight, we're certainly not going to have spoken to all of those individual things"; "it would be nice
  to have that question sorted out as we take our first steps so that we know that what we are doing is not fraught and likely to
  miss something later." So phase 1 lands with most items UNCOVERED, and that is its expected state.

### Phase 2: the process-ident citation convention

- **FR-007 A citation names the decision, not its outcome.** The GM, 2026-12-07: "the thing being cited is not the specific result of
  the decision, but rather what the decision even is"; his example, `MEASURED_MAX_BUILDERS` for "Max builder count is set based on
  measured capacity and throughput.", not "The max number of builders is 5." An ident stays stable while the value it governs, and
  how that value is measured, change. The session's: several settings may cite one ident; a changed rule (not a changed value) is a
  new ident, the old one retired with a pointer to it and its citers owed a check.

- **FR-008 The ident format.** The GM's example is upper snake case (`MEASURED_MAX_BUILDERS`). The proposal: "the ident format";
  the session's example of a citation in code, `// PROCESS: MEASURED_MAX_BUILDERS`. The exact syntax, and its form in each kind of
  file that cites, is the plan's.

- **FR-009 A directory per ident.** The GM: "we may even have a specific directory that is named for that ident, whose files are
  themselves standard and have predictable file names based on the kinds of things that always exist for a process decision, which
  includes things like measurements and history and motivation and so on". The session's layout, `dev/process/<IDENT>/`, holding:
  the decision and its motivation; the current value with its date and measurement; dated measurements, each with its command; an
  append-only history; its re-measure triggers; declined options with their numbers and what would reopen them. The file names are
  the plan's; the session's list is a starting point, not his. Amendment 1 adds two required declarations to every directory, its
  enforcement (FR-018) and its self-assessment (FR-019), kept apart.

- **FR-010 Labels.** The proposal: "the labels". The session's set: MEASURED, RULED, CONVENTION, GUESS, UNMEASURED. The GM named
  no labels for process decisions; describing the map code's existing convention, he said "those implementations can even be
  flagged as being unverified by research or implemented based on research". The set is the session's alone, and the final set is
  the plan's, starting from it.

- **FR-011 Re-measure triggers.** The GM: a check of "whether or not something has gone an amount of time that needs it to be measured
  again ... in some cases it might be time, and in other cases it might be number of tasks landed or whatever". Each ident's record
  names its trigger; the checker shows a due trigger as owed. The session adds a third kind, a figure crossing a line.

- **FR-012 The checker and its ratchet baseline.** The proposal: "the checker, the ratchet baseline for existing code". The session's
  checks: every cited ident exists; every setting cites an ident or says GUESS; a plain number in code matches its ident's current
  value; a due trigger shows as owed (FR-011). The GM: "allows the tooling itself to do static checks of the code to make sure that
  things are doing that or that things are up to date". The session's: the claims machinery (grammar, units, triage, impl-drift) is
  reused for a process claim. The session's 2026-12-06 answer also held that existing code sits in a baseline that only shrinks,
  after `dev/gm-attribution-baseline.jsonl`'s pattern, and that only a choice with a number, a ruling or a real alternative behind
  it cites; the GM answered it, 2026-12-07, "I do like your idea for reusing the existing machinery". The checker also requires
  each ident's two declarations, its enforcement and its self-assessment (FR-018, FR-019): the session's, approved with the rest of
  what was discussed, "Go ahead and let's incorporate what we've talked about into that feature now" (2026-12-07), and recorded in
  `request.md`'s closing paragraph of amendment 2 as "the checker requires both declarations of every decision".

  (a) **The baseline for existing code.** Existing tooling code that cites nothing sits in a baseline that only shrinks, so the
  check binds new and changed code only. This rests on the request, not on the session alone: the proposal he approved names "the
  ratchet baseline for existing code", and the GM, 2026-12-07, asked whether the first step is "taking this basic idea, which, as
  you say, we implement as a ratchet", after answering the session's baseline "I do like your idea for reusing the existing
  machinery".

  (b) **Only a decision cites.** Only a choice with a number, a ruling or a real alternative behind it cites, so a line with no
  decision behind it is not owed a citation. The session's reading of his approval of its proposals: the GM, 2026-12-07, "I do
  like your idea for reusing the existing machinery" (answering the session's 2026-12-06 answer, which holds this line) and "Yes,
  that seems like the right granularity to me" (answering its 2026-12-07 answer, one ident per decision, not per setting).
  **Named exception, for spec-fidelity to rule on:** whether those words approve this line, given that he endorsed the session's
  particulars in direction only (Requirements, above).

- **FR-013 The project-guidelines rule, and checklists.** The proposal: "the rule in the project guidelines so new tooling cites
  from day one". The GM: "this might be one of the first things that we need to add to the project guidelines, maybe"; and "each
  checklist that we write to itself be tagged in a certain way. Like, the checklist has an ident, and the checklist also Uses that
  ident to refer to the documentation for the process which that checklist encapsulates, and then other things which were
  implemented using that checklist reference that ident as the thing that implemented them, as well as having other idents that are
  relevant to their particular process or procedure or implementation". So a checklist carries the ident of the process it
  encapsulates, and work done by it cites that ident and any others relevant. Which guideline file holds the rule is the plan's.

Amendment 1 (`request.md`, "Amendment 1: enforcement and self-assessment (2026-12-07)"). The GM asked whether every process
decision should have a checklist, "a good rule of thumb? Or maybe even a hard requirement", and whether "each standard gets its own
distinct adversarial subagent brief, or whether it's more that the shared standard subagent(s) get a detailed structural brief and
then are fed additional context per process decision". The session answered with a declared enforcement per decision; the GM
answered that it was "conflating a couple of things", and that "tools declaring their enforcement and tools being themselves
evaluated are separate things". FR-018 to FR-020 are the result.

- **FR-018 Every decision declares its enforcement.** The GM, 2026-12-07: "probably every tool, or rather every process decision,
  should declare its enforcement in the way that you are saying"; "A process decision declaring its enforcement might be talking
  about how the process itself is enforced". The way the session said it (summarized in `request.md`): which of a tool (the
  mechanically detectable), a checklist step (a judgment at a known moment) and an adversarial reviewer's criterion (a judgment the
  author cannot make of their own work) carry the process, several allowed, or `none: <why>`, required by the checker. So each
  ident's directory (FR-009) declares its enforcement in that form, and the checker (FR-012) fails an ident that does not. No
  decision is owed a checklist as such: the session's answer to his "a good rule of thumb? Or maybe even a hard requirement", which
  he answered "I think that your point is valid". Where in the directory the declaration sits is the plan's.

- **FR-019 Every decision declares its self-assessment, apart from its enforcement.** The GM, 2026-12-07: "when we evaluate the
  process decision itself and consider how it is enforced and what its settings are and how we tune it, then how do we know that
  we're doing a good job? And are we measuring the correct thing? And are we looking out for the pitfalls that we know have been an
  issue in the past? ... that is a totally separate issue from the enforcement"; every process decision "should also declare its
  means of self-assessment, where that means of self-assessment is likely some combination of tooling, a checklist, and an
  adversarial reviewer criterion, or whatever"; "in many cases, a process decision might contain literally a tool and a checklist
  and an adversarial reviewer criterion where that is the process itself, and then it might separately have a tool and a checklist
  and adversarial reviewer criterion for self-evaluating". So each ident's directory declares, separately from its enforcement, the
  means by which those questions are asked when the decision is evaluated, re-measured or tuned; what is declared as its enforcement
  does not answer for its self-assessment, and the checker reads each on its own. The checker requiring this declaration is the
  session's agreement closing the amendment ("each required by the checker"); he said "should", and then approved it with the rest
  of what was discussed, "Go ahead and let's incorporate what we've talked about into that feature now" (2026-12-07, `request.md`,
  "Amendment 2"). A self-assessment may be `none: <why>`, as an enforcement may (FR-018).
  **Named exception, for spec-fidelity to rule on:** `none: <why>` for a self-assessment is the session's choice, not his, made
  symmetric with enforcement's `none: <why>` (FR-018); `request.md`'s closing paragraph of amendment 2, the session's record of
  what his approval covers, states it ("each may be `none: <why>`").
  **Named exception, for spec-fidelity to rule on:** the session's choice, not his: the kinds are the three he named, and his "or
  whatever" is met by adding a kind when one is needed, not by the checker taking any text.

- **FR-020 Reviewer criteria live with their decision and go to shared reviewer agents.** The GM asked the question above (separate
  briefs per standard, or shared agents with a structural brief "fed additional context per process decision") and said "I'm not
  sure - what do you think?" The session's answer: few shared reviewer agents, each with a structural brief, each decision's
  criteria fed to them in its bundle (impl-drift's pattern), a new agent only where the verdicts, reading or tools differ. From
  it: an adversarial reviewer criterion a decision declares (FR-018 or FR-019) is kept in that decision's
  directory, and the shared agent that judges it receives it in that decision's bundle. Both rest on the session's answer, which he
  approved with the rest of what was discussed, "Go ahead and let's incorporate what we've talked about into that feature now"
  (2026-12-07, `request.md`, "Amendment 2"); the session's record of what that covers, closing that section, states "the reviewer
  criteria live in the decision's own directory and reach the shared agents through their bundles". Which shared agents there are
  and how many is the plan's.

Amendment 2 (`request.md`, "Amendment 2: how a self-assessment is run (2026-12-07)"). The GM, 2026-12-07: "I don't want to bias us
toward using checklists for enforcement. But I think I do have an intuition that checklists are... a good tool for self-assessment";
he wondered "whether the adversarial sub-agent review should itself use a checklist". The session named one risk, rubber-stamping;
he answered "Rubber stamping is indeed a real concern", and added "the opposite, i.e. adversarial subagents always saying that
something falls short or is problematic". He approved the session's answers
with "Go ahead and let's incorporate what we've talked about into that feature now." FR-021 to FR-028 are how a self-assessment
(FR-019) is run. Enforcement (FR-018) is unchanged by them: no kind is preferred for it, a checklist no more than a tool or a
reviewer's criterion.

- **FR-021 The checklist is the reviewer's answer form.** The GM: "the checklist for self-assessment of a process decision has the
  sub-agent actually considering each of the things and then checking them off, rather than just being told to consider each of the
  things and then possibly not making a real determination on them"; "the checklists could require actual measurements rather than
  just asserting 'yeah that's fine'". The session's answer: a self-assessment checklist is the form the reviewer answers on, not its
  brief. Each item gets one verdict: MET, with its evidence (a figure, a quote or a command's output); NOT MET, with what falls
  short; N/A, with why; or NEEDS-MEASUREMENT (FR-026). "Considered" is no verdict. Each item states the evidence its MET needs
  (the session's "the checklist's evidence requirements", FR-026).

- **FR-022 A tool checks the reply's completeness, not its judgment.** The session's answer: a tool reads a filled checklist and
  fails it where an item has no verdict, a MET has no evidence, or an N/A has no why; it does not judge whether a verdict is
  right. NEEDS-MEASUREMENT counts as a verdict. What the tool is (a new make target or a
  mode of the FR-012 checker) is the plan's.

- **FR-023 The author answers first; the reviewer re-judges blind.** The session's answer: the author of a self-assessment (whoever
  evaluates, re-measures or tunes the decision) fills the checklist first; the reviewer then judges every item without seeing the
  author's answers, and an item on which the two differ is itself a finding. The reviewer here is the assessor of FR-026: the
  session's answer named one shared reviewer before the measurer was split from it, and the session's choice is that the assessor
  is the one who re-judges.

- **FR-024 Every checklist ends in one open question.** The session's answer: every self-assessment checklist ends, after its
  items, in one open question, what is wrong that no item covers; each answer to it is recorded as a proposed new item. The question
  is not an item: FR-021's verdicts, FR-022's tool and FR-025's origin do not apply to it.

- **FR-025 Every item names its origin.** The GM, amendment 1: "are we looking out for the pitfalls that we know have been an issue
  in the past?" The session's answer: each item names the incident, measurement or ledger item that taught it, a ledger item
  being an item of the coverage ledger of the process reviewer notes (FR-001); an item that names none is listed as a pruning
  candidate, not refused. The items are kept in a standard file of the decision's directory (FR-009), whose name, like the rest of
  FR-009's file names, is the plan's.

- **FR-026 A measurer and an assessor, two agents.** The GM: "one way to avoid both extremes might be to have two DIFFERENT
  subagents: one which gathers the metrics and then a different one that makes the assessment. I think we do similar things in our
  research, don't we?" The session's answer (the research already splits gathering from judging): a MEASURER runs the decision's
  recorded measurement commands and reports each figure with its method; it sees the checklist's evidence requirements but not the
  hoped-for answer. An ASSESSOR rules the checklist on those figures alone and never re-measures; where they do not settle an item,
  its verdict is NEEDS-MEASUREMENT, and that item goes back to the measurer. Whether they are new agents or existing ones (the
  session's answer cites `measure-reader`, which measures read-only, as a precedent) is the plan's. Both are shared across
  decisions, as FR-020's reviewer agents are: the session's answer has "one shared reviewer agent, the decision's directory,
  measurement and checklist in its bundle", and the session's reading is that the measurer-assessor split makes that two shared
  agents, each given what it needs of that bundle.

- **FR-027 The round arbiter resolves a dispute.** The GM: "we probably need an arbiter to resolve the back and forth". The session's
  answer: an assessor's dispute with the author that runs past its round cap goes to the round arbiter, whose ruling settles it.
  Using the existing `round-arbiter` agent, rather than a new arbiter, is the session's; the round cap is the plan's, and any
  number it sets without a measurement is a GUESS.

- **FR-028 Reviewer calibration is one shared decision.** The GM: "we should be tuning the degree of 'adversarialness' if you
  understand what I mean". The session's answer: a reviewer's adversarialness is calibrated by measurement from the review ledger
  and the round arbiter's rulings - too harsh when its findings are often overturned or fixed with no visible change; too lenient
  when its pass rate is high while problems surface later in what it passed. Calibration is itself one process decision, one ident
  shared across reviewers, not one per decision; the two measures are the session's, and every threshold on them is a GUESS until
  measured. When that ident is created is the plan's. The seeded-flaw test is FR-029's.

- **FR-029 The seeded-flaw calibration test is built in this feature.** The GM, 2026-12-07 ~08:15Z (amendment 3): "T14 should
  be built now even if we're not actively making use of it right away". This replaces his earlier word of 2026-12-07 (amendment
  2), "we should MENTION the seeded-flaw calibration test in some way that ensures it is captured and not forgotten, but we
  dont'need to IMPLEMENT it right away", under which the test was kept as an open, deferred task. The test is the session's answer
  to amendment 2: an assessment given a known seeded flaw now and then, the cleanest test of a reviewer's calibration (FR-028).
  It is built on the self-assessment run (FR-023) and its measurer and assessor (FR-026): an assessment can be given a
  flaw known to be there, the assessor never told which, and whether its verdict found the flaw is recorded. What "not actively
  making use of it right away" asks is the session's reading, not his words: the test is built and tested, and nothing has to
  run it on a schedule yet. The test's item in the coverage ledger (FR-001) stays, UNCOVERED until an ident covers it.

### Phase 3: the meta-decisions as the first idents

- **FR-014 Three meta-decisions, each an ident.** The GM: "deciding when something falls under an existing process decision, when
  it needs its own, and when an existing process decision must be split up is, I guess, a set of considerations around this whole
  thing." The proposal: "The meta-decisions as the first idents: when a concern falls under an existing decision, when it needs its
  own, when a decision must be split". Their ident names are the plan's.

- **FR-015 Each starts with no procedure.** The GM: "even if the answer for starters is that we just don't have a process for that
  yet, because we won't need one at first. But I'm sure that we eventually will". The proposal: "each starting as 'no procedure yet;
  revisit when the first case arises', with that as its trigger." So each meta-ident's record says it has no procedure yet, and its
  re-measure trigger (FR-011) is the first case that arises. The session's choice, not his: until that case, each meta-ident
  declares its enforcement and its self-assessment (FR-018, FR-019) as `none: <why>`, its why that it has no procedure yet.

### The measurement document (amendment 4)

Amendment 4 has two voices of its own: **his words**, four messages of 2026-12-07 (`request.md`, "Amendment 4"): the first
asks what is documented, the second names what is counted, the third says what he would like and why, which give the why below
and FR-032 and FR-035, and the fourth is his approval; and **the shape**, the session's proposal between them (one
document, its nine sections, the reference table, the drift check, the pointers and the verification), approved by him as a whole:
"sounds good, please do that". A requirement resting on the shape alone is marked so; its particulars are the plan's.

The why, in his words: whether "our metric gathering conventions and implementations" are documented well enough that a Claude
at his work, where "We don't use speckit", could build "the equivalent of a task time breakdown, but at the level of merge
requests"; whether "we document not only our task time breakdown but our general sensibility as well", "like the difference
between blocking and non-blocking time (since some things run in parallel)", and "also stuff like counting turns, counting
tokens, counting tool call invocation counts as well as invocation time"; and, in his third message, "if it's scattered, then
isn't that bad for us as well? ... what about future sessions where we need to interact with this?"

- **FR-030 One measurement document.** The shape: ONE canonical document, `docs/measurement.md`, opening "Load this file when:
  you measure something, read a measurement, or judge the process". It is where a session, the process reviewer's parts (FR-035)
  and a reader from outside the project learn how the project measures, in one place, against his "if it's scattered". The root
  `CLAUDE.md` index names it (FR-035).

- **FR-031 What it holds.** The shape's nine sections, in its order: why we measure, in the GM's words; the units (an actor, a
  turn, a tool call with its count and its duration, a make run and its timed phases, tokens fresh, cached, cache-written and
  output); minutes versus blocking minutes, with the GM's ruling of `docs/process-decisions.md`, "What counts as blocking time",
  quoted verbatim; categories; how the data is captured; the reports, one line each on the question each answers; what the
  measurements are used for; known limits; porting to another workflow (FR-033). Between them they answer his questions above:
  the task time breakdown, blocking against non-blocking time, turns, tokens, tool call counts and their duration, "how they are
  gathered and what we use them for". Three of the shape's particulars do not match the tree, measured by the drafter on
  2026-12-07 at c7c539c5b5, and the document follows the tree (the plan, D28): the GM's words on token cost are in
  `dev/process/reviewer-notes.md`, his fifth message (2026-11-27), the shape's `specs/449-rust-codebase/port-talk-gm-goal.md`
  being a pointer since T01; there is no make target `turn-time` (`grep -c '^turn-time:' Makefile` gives 0), only the gate's
  subcommand `measure turn-time`; and no source of the GM's words "measure before concluding 'can't'" was found, so the document
  quotes one only if its writer finds it, and otherwise states the rule in the project's words, attributing nothing to him.

- **FR-032 Where to look for the reference implementations.** The GM: "I would also like the work Claude to be able to easily
  know where to look to see our reference implementations of these concepts." The shape: a table in the document, one row a
  concept, naming the module that implements it (its path) and the test that pins it.

- **FR-033 Porting, in the same file.** The GM: "We don't use speckit at work, but we still want the equivalent of a task time
  breakdown, but at the level of merge requests." The shape: a section of the same document saying what each concept becomes in
  another workflow (a task a merge request, a landing a merge, a `Blocks:` clue a dependency between merge requests) and the
  least capture to start with. It describes; it builds nothing outside this repository (Out of scope).

- **FR-034 A drift check, as tooling.** The shape: every measurement make target and every module directly under
  `rust/gate/crates/measure/src/measure/` is named in the document, enforced by a check with a test, "never by remembering". Which
  targets count as measurement targets is the plan's, read mechanically from the Makefile (D29). Every measurement target known
  when the check is built is required by it, those whose recipe runs another gate subcommand than `measure` included: the
  shape's `review-cost`, `reviewer-calibration` and `agent-census`, and `review-census` and the others the plan's stated search
  finds (D29), so the document dropping any of them fails the check, and its test covers that case. Every Makefile target the
  check's rules do not place is recorded as ruled out, with its reason, in a list the check reads (D29); a target in neither set,
  one added later among them, fails the check, with a message saying where to record it, so a target added later is judged
  when it is added, not remembered. **Known limit** (spec-fidelity, round 2 of amendment 4): a target wrongly recorded as ruled
  out is caught by no check, since whether it reports a figure is a judgment no check can make; the document's known limits
  say so.

- **FR-035 Pointers to it.** The GM: "these measurements are a core part of our process reviewer, so shouldn't the process
  reviewer need a high-level description of these metrics and how they are gathered and what we use them for". The shape:
  pointers from the root `CLAUDE.md` index, from `docs/process-idents.md`, and "from the process reviewer's bundle and criteria,
  so the reviewer judges MEASURED values knowing how they were measured". The process reviewer itself is not built, and stays out
  of scope (Out of scope); the session's reading is that what stands for it in this feature, where measured values are judged,
  is a self-assessment run (FR-026): the measurer's and the assessor's bundles carry the document's path, and the
  `process-measurer` and `process-assessor` agents' instructions name it as how a figure was measured. The reviewer, once built,
  is held to the same by the ledger item of FR-036.

- **FR-036 His third message is a ledger item.** His third message records a concern for the process reviewer, so by the
  plan's rule for passages outside the notes (D2, with D25's row from amendment 2 the precedent) it is an item of the coverage
  ledger (FR-001), entering `UNCOVERED` (FR-006). His first, second and fourth messages name no concern for the reviewer and are
  no items. The task that appends the row is named in the plan (D30).

- **FR-037 Its author is not its reviewer.** The shape: "an independent check reads every factual claim against the code",
  planned as a task with its own agent dispatch, a Sonnet reading, or an existing check type if one fits. Every factual claim of
  the document (a path, a make target, a field, a default, a test name, a behavior) gets a verdict from a reader that did not write
  it, recorded, and each claim found wrong is fixed in the document before that task is done. Which reader is the plan's (D31).

- **FR-038 When these are built.** The order of FR-017 places phases 1 to 3; amendment 4's tasks belong to none of them, and
  each waits only on what it reads (the plan's waits, D24), built as the pool frees under FR-016.

### Scheduling

- **FR-016 Plan and tasks now; each task built as the builder pool frees.** The GM, 2026-12-07: "please proceed with your 'How
  I'd start' work". So the feature is taken up: its `plan.md` and `tasks.md` are written now, in the phase order of FR-017. This
  replaces the proposal's "Nothing of it is worked until 477's tooling fixes and the lane drain", for the plan and tasks and for
  building alike. When its tasks are built rests on the session's record of his message, not his words (`request.md`, its last
  paragraph): "each built as the builder pool frees behind the open tooling bugs". The session's ruling on this spec (2026-12-07) is
  that this record gives the build condition in full. So each task of this feature is built as the pool frees, by the scheduling
  policy's pick (`dev/builder-policy.txt`, 461 FR-011), behind the open tooling bugs, which that policy ranks above it as class
  `bugfix` work. No task waits for the lane to drain: the proposal's lane-drain condition no longer holds. The scheduling policy is
  the session's naming, not his.

- **FR-017 Phase order.** The proposal numbers the phases 1, 2, 3, and the session takes them in that order; the order is the
  proposal's, not a ruling of his. The ledger (phase 1) is useful before any ident exists, since its items begin UNCOVERED (FR-006).

## Out of scope

The reviewer's own work: the notes sorted into themes, the themes into idents, coverage marked as each lands. The proposal: "Then
the reviewer's own work ..., in this feature's later phases or later features." The GM: "we can talk more about what the later
phases of that feature look like, or I guess maybe they will be the later phases of this work, whether or not they are part of that
same feature or not." So whether they join this feature or another is his to discuss next, and this spec holds none of them.
The process reviewer itself. Taking `docs/process-decisions.md`'s sections or the audit register as the first inventory of idents
(the session's suggestion, 2026-12-07): part of the reviewer's own work above, beyond the three meta-idents. Any change to the
research record or its claims: the claims machinery's code is reused, its records untouched.
Running the seeded-flaw calibration test on a schedule, or making use of what it records (FR-029): the GM, "even if we're not
actively making use of it right away", read by the session as nothing having to run it on a schedule yet. Building and testing
it is not out of scope (FR-029).
Building any measurement in another repository, his work's included: FR-033's section describes the port, and he asked for the
description ("point my work Claude at this repo"), not the port. Changing a measurement, a report or a definition to fit the
measurement document: it describes the measurement as built (FR-031), and a defect found while checking it (FR-037) is filed as a
task of its own. The process reviewer itself stays out of scope though FR-035 names it: its pointer goes, for now, into the
self-assessment run's bundles and agents.

## Success criteria

- **SC-001** (FR-001, FR-002, FR-003): every item of the process reviewer notes has an id and a status in the ledger; a note added
  without an id, or an item without a status, fails the completeness check.

- **SC-002** (FR-004): the baseline items' UNCOVERED count never rises except by recorded returns, each with its reason on record,
  and the check reports those returns as a count of their own; a change that returns an item with an id to UNCOVERED with no
  recorded reason, and so raises that count, fails the ratchet; a new note whose items enter UNCOVERED and join the baseline with
  their ids passes it.

- **SC-003** (FR-005): the adversarial check, run as a wave over the COVERED items, records CAPTURED, PARTIAL or MISSED for each, and
  no landing waits on it.

- **SC-004** (FR-007, FR-008, FR-009, FR-010, FR-011): an ident's directory exists with its standard files; a citation of an ident
  with no directory, or with an unknown label, fails the checker; an ident whose trigger is due is listed as owed.

- **SC-005** (FR-012): in new or changed tooling code outside the baseline, a setting with a number, a ruling or a real
  alternative behind it that neither cites an ident nor says GUESS fails the checker; the baseline never grows.

- **SC-006** (FR-013): the project guidelines state the citation rule; a checklist carries the ident of the process it
  encapsulates.

- **SC-007** (FR-014, FR-015): three meta-idents exist, each recorded as having no procedure yet, its trigger the first case, and
  each passes the checker's FR-018 and FR-019 checks.

- **SC-008** (FR-016): `plan.md` and `tasks.md` exist for this feature before any of its tasks is built; each of its tasks is
  dispatched to a builder as the scheduling policy's pick, after the open `bugfix`-class work that policy ranks above it, and no task
  waits for the lane to drain.

- **SC-009** (FR-006): phase 1 lands with its completeness check and its ratchet passing while items stand UNCOVERED; neither
  check fails because an item with an id is UNCOVERED, so a later round of the audit changes statuses, not the checks.

- **SC-010** (FR-017): no phase 2 task lands before phase 1's ledger and completeness check have landed, and no phase 3 task before
  phase 2's checker has landed. Taking FR-017's order as a landing order is the session's choice.

- **SC-011** (FR-018): every ident's directory declares its enforcement as one or more of a tool, a checklist step and an
  adversarial reviewer criterion, or `none: <why>`; an ident with no enforcement declared, or with `none` and no reason, or naming a
  kind other than those three, fails the checker.

- **SC-012** (FR-019): every ident's directory declares its self-assessment apart from its enforcement, as one or more of a tool, a
  checklist and an adversarial reviewer criterion, or `none: <why>`; an ident with an enforcement and no self-assessment declared,
  or with `none` and no reason, or naming a kind other than those three, fails the checker.

- **SC-013** (FR-020): each adversarial reviewer criterion an ident declares is kept in that ident's directory, and the bundle
  given to the shared reviewer agent that judges that ident carries it.

- **SC-014** (FR-021): every self-assessment checklist states, for each item, the evidence its MET needs, and a filled checklist
  gives each item exactly one of MET, NOT MET, N/A and NEEDS-MEASUREMENT; an item answered "considered", or with no verdict, is no
  answer.

- **SC-015** (FR-022): the completeness tool fails a filled checklist with an item lacking a verdict, a MET lacking evidence, or
  an N/A lacking its why, and passes one complete in those terms, NEEDS-MEASUREMENT verdicts included, whatever its verdicts are.

- **SC-016** (FR-023): in every self-assessment run, the author's filled checklist is recorded before the assessor's, the assessor's
  input carries none of the author's answers, and each item on which their verdicts differ is recorded as a finding.

- **SC-017** (FR-024): every self-assessment checklist ends, after its items, in the open question of what is wrong that no item
  covers, which needs no verdict, evidence or origin; each answer given to it is recorded as a proposed new item.

- **SC-018** (FR-025): every checklist item names its origin, an incident, a measurement or an item of the coverage ledger
  (FR-001); the checklist sits in a standard file of its ident's directory (FR-009); an item naming none is listed as a pruning
  candidate and does not fail the checker.

- **SC-019** (FR-026): in every self-assessment run, the figures come from the measurer, each with its method, and the assessor's
  verdicts cite only those figures; the measurer's input carries the evidence requirements and no expected answer; every
  NEEDS-MEASUREMENT item is returned to the measurer before the run closes.

- **SC-020** (FR-027): an assessor-author dispute past its round cap is ruled by the round arbiter, the ruling recorded, and the run
  goes on from that ruling.

- **SC-021** (FR-028): exactly one ident records reviewer calibration, and no other ident records a reviewer's; its record measures each
  reviewer's overturned or no-change findings and its pass rate against problems found later in what it passed, from the review
  ledger and the round arbiter's rulings.

- **SC-022** (FR-029): the seeded-flaw calibration test is built and its tests pass: an assessment given a known seeded flaw has
  the assessor's verdict recorded as having found the flaw or not, and nothing the assessor is given says which item holds it;
  nothing to run it on a schedule is required of this feature (the session's reading, FR-029). Once the coverage ledger exists, it holds an item for the test, UNCOVERED or COVERED BY an ident,
  never absent.

- **SC-023** (FR-030, FR-031): `docs/measurement.md` exists, its first line after the title the "Load this file when:" line of
  FR-030, its nine sections in FR-031's order; the blocking-time section quotes the GM's ruling as `docs/process-decisions.md`
  records it, word for word; no words are attributed to the GM that no file of the repository records as his.

- **SC-024** (FR-032): the document's reference table has, for each concept of its units, blocking time, categories and capture
  sections, a row naming a module path that exists and a test that exists in that module.

- **SC-025** (FR-033): the porting section maps a task, a landing and a `Blocks:` clue to their merge-request counterparts and
  names the least capture to start with; no file outside this repository is written.

- **SC-026** (FR-034): the drift check fails when the document lacks a measurement make target the Makefile has, or a module
  directly under `rust/gate/crates/measure/src/measure/`, and passes when it names them all; every measurement target the plan's
  stated search found at drafting (D29), `review-cost`, `reviewer-calibration`, `agent-census` and `review-census` among them,
  is one the check requires; every other Makefile target is in the check's ruled-out list with a reason; its test pins a
  missing target of each of the check's rules, a missing module, a document lacking `make review-census`, and a new target
  neither placed by the rules nor recorded as ruled out failing; the document's known limits state FR-034's known limit.

- **SC-027** (FR-035): the root `CLAUDE.md` index and `docs/process-idents.md` name `docs/measurement.md`; a self-assessment
  run's measurer and assessor bundles carry its path, and the `process-measurer` and `process-assessor` agents' files name it.

- **SC-028** (FR-036): the coverage ledger holds one row for his third message of amendment 4, its source `request.md`, and the
  completeness check passes with it, once the task the plan names for the row (D30) is done.

- **SC-029** (FR-037): a recorded verdict exists for every factual claim of the document, from a reader that is not its author;
  every claim found wrong is fixed in the document, and checked again, before the verification task is ticked.

- **SC-030** (FR-038): each amendment 4 task's queue line waits only on the tasks it reads, as the plan's waits name them.

## Review history

- 2026-12-06, round 1: FAITHFUL.
- 2026-12-07, round 2: CHANGES REQUIRED, 2 items (status and FR-016 cite proceed; seeded-flaw test kept open task), applied.
- 2026-12-07, round 3: FAITHFUL.
- 2026-12-07, round 1 (amendment 3, on 78a84b8636): FAITHFUL.
- 2026-12-07, round 1 (amendment 4, on d0f9d01afa): CHANGES REQUIRED, 4 items (check requires every known target; stated search adds review-census; task appends ledger row; quote ONE canonical document), applied.
- 2026-12-07, round 2 (amendment 4, on b94db3372c): CHANGES REQUIRED, 1 item (unplaced targets recorded ruled out), applied.
- 2026-12-07, round 3 (amendment 4, on d723b669e3): CHANGES REQUIRED, 1 item (rule 2 entry kinds, staleness), applied.
- 2026-12-07, round 4 (amendment 4, on 53d60f7d71): FAITHFUL.
