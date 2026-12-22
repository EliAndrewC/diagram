# Feature 503 - spec, part 4: documents, rulings and guidance

Part 4 of [`spec.md`](../spec.md), which lists every part. FR-003 (what must not be lost) binds each of these.

**FR-014 - Every `CLAUDE.md` is swept, the root one first.** "it really needs, like, a thorough review to see whether it is accurately
describing in an efficient way, like, what the project is, and is it providing the information that a new Claude Code session or anything
that reads it actually needs?" (10:37). [phase 1]

- **True**: every path, command, count and statement in the file is opened or run, not judged by its look. What is false is corrected or cut.
- **Needed**: a sentence stays when a session that did not have it would do something wrong or search for it. The rest is cut, or moved to
  the document it belongs to.
- **Short**: "that kind of CLAUDE.md file probably shouldn't be very large".
- The root file's first paragraph is rewritten: it names the modes, and says "deliberately one package" of a Python package since deleted.
- What a tool reads out of a `CLAUDE.md` stays as the tool needs it: the root file's `container-mounts` line, from which the container's
  folders are mounted, and each `PROCESS:` comment.
- All 138 files are swept: "maybe that should include any other CLAUDE.md files" is taken as yes (a choice). A file in a folder that
  another requirement empties is not polished first.

**FR-015 - A folder that needs a `CLAUDE.md` gets a short one.** "figuring out which directories should get a CLAUDE.md file but don't
currently have one ... it helps to have, like, a basic understanding of what's there and, like, when you should open one file or another in
order to save tokens" (10:37). [phase 1]

- A folder gets one where its file names do not tell a session which to open. It says what is there and when to open which, and no more.
- The folders considered and passed over are listed, the reason a line each, so the choice can be judged. 51 crates have a `CLAUDE.md`
  (2026-12-22); the rest are the first to be considered, with `docs/`, `pool/` and `tests/`.

**FR-016 - The sweep is judged by an adversarial reader who did not write the text.** "this feels like the kind of thing where we probably
need some kind of adversarial subagent check for it. Because just saying, "Eh, here's what seems right. I think we did a good job," kind
of, like, doesn't work very well" (10:37). [phase 1]

- The reader is an agent that wrote none of the text it judges. It is given the files, the tree and FR-014's and FR-015's standards, and
  nothing of the writer's reasoning.
- It looks for what is wrong: a statement the tree does not bear out, a sentence no session needs, something a new session needs and is
  not told, a folder that should have a file and has none, a file that has grown a manual. It opens what the text names.
- Each finding is applied, or answered with evidence and ruled on by the reader. The files may reach staging before they are judged; the sweep
  is not done until the last reader's verdict is clean and every finding is applied or ruled on. The root file is judged first and by itself. The rounds are bounded as the project's other reviews are, the round arbiter ruling where the bound is reached.
- The check is this feature's own: its brief stands in the feature's folder and is no standing agent, since the standing process is
  RN-234's. The brief and what it caught are left where that work can use them.
- The verdict is not shown to the GM before the text lands. That is a choice: "I feel like we can make this work. Like, we can do something
  sensible" (10:37) asks for no showing, and does not rule it out.

**FR-017 - "Mode A" and "Mode B" go; the words are used instead.** "I don't think that calling things mode A or mode B is ever a good idea,
because then you just have to remember ... which mode is which" (10:37).

- Mode B is "settlement maps". Mode A is "building and compound maps": he found "building plans isn't quite right either, because a plan
  file implies a certain type of map", and called them "maps of buildings and compounds". That exact phrase for Mode A is a choice made from
  his words.
- Documents and code comments change in phase 1 (FR-004). About 300 files outside `specs/` and `docs/records/` hold a mode's name in some
  form (`git grep`, 2026-12-22).
- The code changes in phase 2, as a task of its own: the `rust/mode_a` crate, its program `l7r-mode-a`, the `mode-a` command, the strings
  they print and the tests that hold them. The new name is the plan's.
- A quotation keeps its words, and a record of the past its terms (FR-003).

**FR-018 - `docs/gm-rulings.md` and `docs/gm-rulings/` go.** "it either should just go away completely or be converted into process decision
rules"; "anything that is not already a process decision can become a process decision" (10:45). The session counted 163 entries in twelve
parts and an index.

- **His words go whole into the specs, and the rule goes where it is applied.** Of a decision's `history.md` he said "I am still being quoted,
  which I thought we had decided not to do anywhere except the specs" (2026-12-09,
  `specs/483-process-ident-format/request/02-the-gm-s-review-of-the-pilot-2026-12-09.md`). So each entry's words stand in a dated rulings file in
  this feature's folder, `rulings-YYYY-MM-DD.md` by the day he gave them, unless a `request.md` holds them already. The file's place and name are a
  choice: the attribution check accepts that form. What applies the ruling states it and names where his words stand; it does not quote them.
- Each entry is applied in one place, by its kind:
  - **His words behind a reviewer's note**: the note points at them, or the decision that note became names them.
  - **A ruling on how we work** joins the decision that applies it, whose `history.md` names where the words stand, or becomes a new decision.
  - **How maps are drawn** is a process decision too (FR-019).
  - **A fact about the setting** (a provincial city's 3,000, Ryusei's lineages) goes to the research page or the document that applies it:
    "some of what is there probably does not belong as process decision rules, and that can go into other places, such as, uh, research"
    (10:42).
- The sorting is written first, a line an entry: its heading, its kind, where its words are to stand and what is to apply it. That is phase 1. The same list
  records each move as it is made, and the folder is deleted when every entry's words stand in their new place and each passage has been
  compared (FR-003).
- What names the folder is pointed at the new places: the check on GM attributions (`rust/gate/crates/checks/src/checks/gm_attributions.rs`),
  which takes a dated rulings file already and is to stop taking the folder; the reviewer notes' pointers and the coverage tools that follow them; the agent
  files; and the guidance and process documents. A later ruling of his that no `request.md` holds is entered in
  a dated rulings file of the feature then at work (a choice), and the decision it bears on names it.
- **Most of it waits for nothing.** Words that go with an uncovered reviewer's note, facts about the setting, and rulings that become a new
  decision (made in an ordinary task, not by the conversion procedure) move as soon as they are sorted, each in the phase its change
  belongs to.
- **One kind waits: an entry that joins a decision the rollout has still to convert.** It moves once that decision's conversion has landed on
  `develop`, which can be checked decision by decision. The ground is that the conversion rewrites the decision's directory, so a rule or a
  source added meanwhile would collide with it or be missed by it. This wait is a choice of this spec, not his ruling. An entry that waits stays in the
  folder until it moves.

**FR-019 - How maps are drawn is a process decision, in a category for maps.** "maps being drawn at true size does sound like a process
decision to me"; it should be one "that gets cited in the actual code"; and "in the long run we want that to be its own kind of category, so
that when we extract the software factory stuff that we're doing into its own separate repo, that we kind of leave behind stuff that is
map-specific" (10:42).

- True size is the first: a decision, enforced by a check or, failing one, by a checklist question, and cited in the code that applies it.
- Each decision about maps is marked as one, so the extraction can tell it from those about the tooling. The mark's form is the plan's.

**FR-020 - `docs/guidance/` is dissolved, on the session's judgment.** "I agree that not every paragraph should be a decision. Um, I don't
want you to show me the result before anything moves. Like, I want you to proceed, but can you just proceed and be smart about it?" (10:47).
The session counted 71 files, about 732 KB.

- Every rule and passage is sorted by the standard the session told him it would use, he having left it to apply "a sensible standard":
  - **A decision** is a choice that could have gone otherwise, that makes a wrong result when broken, and that something can hold: a check,
    a citation in the code, or a checklist question. All three are needed. Rules serving one choice share one decision.
  - **Reference** is what a reader needs and is no decision, such as drawing measurements and building programs. It moves beside what it
    describes.
  - **Dead** is what describes something gone, such as the Python trees `engine/gate.md` still names. It is deleted.
- The sorting is written first, a line a rule or passage, with its kind, its new place and, for a decision, the three parts answered. It is
  judged (FR-021), and only then does anything move. The sorting and the judging are phase 1.
- A passage at odds with a ruling of his is corrected as it moves: `usage/part-1.md` is headed "roughly to scale" over the true-size ruling.
- Once the sorting is passed, reference moves and new decisions are written without waiting, each in the phase its change belongs to. Only a
  rule that joins a decision still to be converted waits, as in FR-018 and by the same choice. The folder is deleted when it is empty.

**FR-021 - The sorting is judged by a reader who did not do it.** "overhaul features can include their own types of adversarial subagent
checks" (10:47).

- The reader is given the guidance itself, the sorting and the three-part standard. It looks for a rule filed as reference, a fact dressed
  as a decision, two decisions that are one, and anything lost: a passage of the source with no line in the sorting.
- Nothing moves before its verdict is clean; findings and rounds go as in FR-016.
- Its result is not shown to the GM before things move, which is his ruling (10:47).
- He offered to help develop the check if the session thought it could not judge well alone. The session took the other course he offered,
  "just apply a sensible standard".
