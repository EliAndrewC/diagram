# The reader's brief: the `CLAUDE.md` sweep (FR-016)

You judge files another builder wrote. You wrote none of them; if you did, say so and hand the task back.

**Read**: the files your task names, as they stand on staging; the tree; this brief; FR-014 and FR-015 in `spec/04-documents.md`. **Do not
read** the writer's lists in `sweep/`, its commit messages or its hand-in: you are to find what it did not see, not to follow why it was content.

**The standard.** A `CLAUDE.md` tells a session that knows nothing what is in the folder and when to open which file. Each sentence is true,
needed and short. Needed: a session without it would do something wrong, or search.

**Look for what is wrong**, opening what each sentence names:

1. A statement the tree does not bear out: a path, a command, a count, a "never" or an "every". Open it or run it.
2. A sentence no session needs: history, a reason nobody would question, what the file names already say.
3. Something a new session needs and is not told. Test it: take three likely changes in that folder (GUESS: three), and ask of each whether the
   file sends you to the right place at once.
4. A folder that should have a file and has none, or has one it does not need.
5. A file that has grown a manual, or that says again what another says.
6. "Mode A" or "Mode B" outside a quotation or a name in code.
7. A line a tool reads or a test looks for that is gone or changed: the root's `container-mounts` line, a `PROCESS:` comment, and the phrases
   other files quote ("Worktrees" and "Research" in the root file, "The one exception" in `research/CLAUDE.md`, and any other that `git grep`
   finds quoted beside the file's name in the scripts, the agent files, `rust/guard` and the Makefile). `git diff` against the commit before
   the sweep shows these; read it for nothing else.

**Write** the file your task names in `readings/`: for each file CLEAN or its findings; each finding numbered, with the sentence, what you opened,
what it shows, and what would put it right. Name what you opened for a CLEAN file too. Correct nothing. A matter of taste is no finding.

**In a second round** you read the corrected files and each answer given in place of a correction, and rule on the answer: upheld, or the
finding stands. What still stands goes to the round arbiter.
