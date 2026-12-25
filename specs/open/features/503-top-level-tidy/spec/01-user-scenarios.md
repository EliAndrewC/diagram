# Feature 503 - spec, part 1: user scenarios

Part 1 of [`spec.md`](../spec.md), which lists every part.

### User Story 1 - The GM browses the repository and sees only what is used (Priority: P1)

He lists the root, `docs/` and `scripts/` and finds no leftover, each folder named for what it holds (FR-005 to FR-013, FR-022, FR-023).

**Why this priority**: it is what he asked for first, "easier for me to navigate".

**Independent Test**: list `/diagram`, hidden entries included, then `docs/` and `scripts/`, after the work is on `main`.

**Acceptance Scenarios**:

1. **Given** the work landed, **When** he lists `/diagram`, **Then** what SC-001 names is gone, and `pool/legacy/`, `map-data/` and
   `.settings/` are there.
2. **Given** no secrets file, **When** a tool needs the GitHub credential, **Then** its error alone is enough to write the file.
3. **Given** any file left under `scripts/`, **When** he asks what uses it, **Then** the review's record names the caller or the process.
4. **Given** the frozen maps in `pool/legacy/`, **When** any tool walks `pool/`, **Then** it treats each as it did before the move.

### User Story 2 - A new session is told the truth, briefly (Priority: P1)

A session that knows nothing opens the root `CLAUDE.md`, then the one of the folder it works in, and each sentence is true, needed and
short (FR-014 to FR-017).

**Why this priority**: "the very first sentence of our CLAUDE.md is just wrong" (10:37), and every session reads it.

**Independent Test**: the adversarial reader of FR-016, given the files and the tree and nothing the writer said.

**Acceptance Scenarios**:

1. **Given** the root `CLAUDE.md`, **When** its first paragraph is read, **Then** it says what the project makes - settlement maps, and
   maps of buildings and compounds - with no mode, and no claim about a package that was deleted.
2. **Given** any path, command or fact a `CLAUDE.md` names, **When** the reader opens it, **Then** it exists and is as described.
3. **Given** a folder where a session would otherwise search, **When** it edits a file there, **Then** a short `CLAUDE.md` tells it which
   file to open.

### User Story 3 - A rule stands in one place, and says where the words behind it are (Priority: P2)

A session looking for why something is done finds a process decision, which names where the GM's words stand, and not one of three
separate sets of documents (FR-018 to FR-021).

**Independent Test**: take ten entries at random from the old rulings and ten rules from the old guidance (GUESS: ten each, enough to
sample every kind), and find each from the record of the move.

**Acceptance Scenarios**:

1. **Given** a ruling that stood in `docs/gm-rulings/`, **When** its words are searched for, **Then** they are found whole in the
   specs, and the decision, the reviewer's note or the page that applies them names the file.
2. **Given** a code comment or an agent file that cited a ruling or a guidance page, **When** its pointer is followed, **Then** it leads
   to where the text now stands.
3. **Given** the rule that maps are drawn at true size, **When** it is looked up, **Then** it is a process decision marked as one about
   maps, not one about the tooling.

### User Story 4 - One place for settings, holding only what was set (Priority: P2)

He opens `.settings/` and sees a few TOML files and the status line's template, each value one that differs from the code's default (FR-023, FR-024).

**Independent Test**: in a scratch tree, take every value out of the files of `.settings/`, the files left standing: every tool still runs,
on its defaults. The files missing altogether is another case, which today's switch reader reports so that a guard can refuse a research
start (`rust/guard/shared/lane/src/switches.rs`); the plan says which behavior is wanted there.

**Acceptance Scenarios**:

1. **Given** a value equal to its default, **When** the settings are read, **Then** it is not in the file.
2. **Given** a list a check allows exceptions by, **When** it is looked for, **Then** it stands beside the tool that reads it.
3. **Given** a command that changes a setting today, **When** it is run after the move, **Then** it changes the TOML file.

### User Story 5 - The quick part is done at once (Priority: P1)

He sees documents and comments put right on `staging` soon after the feature is filed, while the rest waits behind real fixes (FR-001,
FR-002, FR-004).

**Why this priority**: "I would like for us to figure out what can be done soon so that we can knock out, like, some of this right away"
(11:10).

**Independent Test**: the lane's record: no phase 1 task held a tree that compiles, and no phase 2 task went ahead of a waiting fix but
the folder moves FR-001 excepts.

**Acceptance Scenarios**:

1. **Given** a comment in a Rust file that says "Mode A", **When** a documentation tree rewords it, **Then** its hand-in is accepted.
2. **Given** a script no code names by its path, **When** a documentation tree deletes it and its message says why that is safe, **Then** its
   hand-in is accepted; with no reason given it is turned back, and so it is where code still names the path, the naming file said.
3. **Given** a Rust source file that no `mod` line names, **When** a documentation tree deletes it with the reason it is safe, **Then** its
   hand-in is accepted and promotion confirms it; where the hand-in also adds or rewrites code, it is turned back.

### User Story 6 - A Makefile change costs less to read (Priority: P3)

An agent changing one target finds its piece by the index and reads that piece alone (FR-010).

**Independent Test**: SC-005's measure, before and after.

**Acceptance Scenarios**:

1. **Given** the split, **When** anyone runs a target that existed before it, **Then** the same name does the same thing.
2. **Given** a target's name or subject, **When** an agent reads the index, **Then** it names the file that holds the target.

### Edge Cases

- **A session is at work when `.clones` goes**: its claim is carried to the new home, and its next hook finds it (FR-008).
- **A running tool reads an old settings path**: the link at the old folder's place answers it (FR-027); where one file changes its form or its
  place after that, its readers and writers change in one landing with it (FR-003, FR-023).
- **An open feature's branch or tree still holds an old path**: the move names each open feature that touches it, and the merge puts the
  work at the new path.
- **A file is cited only by a finished spec**: that is a record, not a reader; the file may go, and the spec is not edited (FR-003).
- **A document tree refuses a file phase 1 meant to change** (`.gitignore`, an `.html` page): the change goes to the queue, and the rest of
  the task lands without it (FR-001).
