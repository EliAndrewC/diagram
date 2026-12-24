`readme_refused`: a directory's `CLAUDE.md` is loaded into a session whenever work happens there, and a README is not, so what a
README tells a session is found only by luck. The case behind it: the rule that a shared append-only log must be a directory stood in
a README. A session read that file, quoted it, and hours later made the log a single file. A README is also a person's writing for
people, so changing one is not a session's to do.

- The name is matched whole, so a file whose name only begins with the word (`readme-hooks.sh`) passes. The first pattern took any such
  name and refused edits of the guard itself.
- A removal is refused as a write is, since either changes what the GM wrote.
- It falls short in two places, both faults of the guard: a README that git itself removes, renames or puts in place (`git rm`,
  `git mv`) passes, and so does a notebook named as a README. The rule holds there too.

`knowledge_home`: those are the two places a session does read, and the refusal names both. It covers what a session needs in order to
act; what is meant for people is the GM's to put in a README or leave out. No guard asks where such knowledge went. No source says how
long is long enough for a topic document.

`wrong_readme_reported`: a wrong README is still the GM's text, so the session's part ends at saying what is wrong and what it would
put instead. Nothing checks this. A session that makes the correction unasked meets `readme_refused`.

`tree_bounds`: builders have written in work trees of the project made under `/tmp`, where a rule of paths alone sees only scratch. So a
copy is known by what the directory is and never by its path.

- A directory is a copy when its git directory is the project's own, or when its origin is this repository by any address. An origin
  that is a local repository is followed up to three times to see whether it leads here; why three is unexplained.
- The project's shared git directory lies inside the main checkout, so a README among the handoff files kept there is the tree's.
- A work tree that the command itself makes is not on disk yet, so it is judged by what it is made from. A README under its place is
  the tree's and one beside it is not. To refuse every README such a command writes would refuse correct work on scratch files.
- A README elsewhere is no part of this project, and refusing one had stopped good work in a scratch repository. A directory that
  `mktemp` makes is scratch.

`destination_judged`: a command holds the name without writing the file in many ways - a test's text, a `sed` script, a copy's source -
and refusing those had stopped good work. A program run by a shell's `-c` is read as a command of its own. In a Python program only the lines that write are read, and there a
string that itself holds a quoted string is taken as text, since no path holds one.

`unresolved_refused`: the guard cannot run the command to learn the place, so it fails closed: the GM's text is not changed on a guess.

- It covers a place named by a variable read from input, a new work tree whose place cannot be told, and a README joined onto a
  directory that a Python program computes. For such a work tree, every README the command writes is refused.
- A variable that nothing sets is empty, as the shell reads it, so its place is known and is judged by `tree_bounds`.
- It has no escape of its own. Beside `readme_refused`, `README_OK` opens it for a delegated edit and no other.

`gm_delegated_escape`: the GM may hand over one edit, and the reason carries his words so that the log shows whose authority it rests
on. A token with no reason is refused, whatever the command does. The guard checks only that a reason is there (at least two words
and eight characters, `docs/process/GUARD_ESCAPE_STATES_REASON/`); that it quotes him is the session's to keep. The guard looks for the token in a shell command alone, so a token in the text of a Write
or an Edit opens nothing; why no form was given to the file tools is unexplained.
