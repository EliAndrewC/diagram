## A guard for the rule (2026-08-24, commit 083fa70193)

- **Weighed**: the rule left to the constitution's words, or refused by a hook; and how the hook tells his text from ours.
- **Taken**: a hook, `blocks_kept`, judging the file on disk and not the call's own text, and the escape for his instruction,
  `gm_instruction_escape`; `why.md` has the reasons.
- **Rejected**: the words alone. This was the constitution's highest-stakes rule and its least enforced, and the house-style hook
  written the same day had made a wrong correction likelier.

## The escape recorded, and with a reason (168 T07, `specs/170-escapes-with-reasons/spec.md`)

- **Weighed**: an escape that passed with no trace, since the guard answered it as it answered an edit that touches no block; and
  whether a marker in the text owes a reason as a command's escape does.
- **Taken**: `gm_instruction_escape` is recorded at each use, and its marker is followed by a reason under the same floor as every
  escape's.
- **Rejected**: the silent pass: an authorized edit of the GM's own writing, the most consequential permit in the repository, left
  no trace anywhere.

## A block left open (479 T16, 479 T19)

- **Weighed**: reading an opening with no closing on to the next closing, as no block, or as its own line and the quoted lines after
  it.
- **Taken**: the last, `block_bounds`, for an opening met by another (479 T16) and for the file's last one (479 T19).
- **Rejected**: on to the next closing. Measured 2026-12-07, lines 893 to 919 of the reviewer notes read as one block, and an Edit
  of the session's own text at line 896 was refused; that refusal was ruled a fault of the guard, not a case for the escape
  (`specs/479-process-idents/plan.md`, D27).
- **Rejected**: no block. The last opening of the notes had stood with no closing twice on 2026-12-02, and his words in it could
  have been edited with no escape.

## Two routes closed (496 T27)

- **Weighed**: an Edit whose anchor begins outside a block and runs into it, and a `sed -i` on the file, both of which passed; and
  which shell writes are routine enough to let through.
- **Taken**: the Edit judged by what it leaves, `blocks_kept`; the shell's writes refused but an append or a git discard,
  `shell_write_refused`; an opening asked at a line's start, `block_bounds`. Measured 2026-12-18 by replaying 59,988 Bash calls of
  7 days (`specs/496-retire-spec-kit/archive/plan-done/007-T27-T27.md`, the Approach's item 4): 46 writes reached a file read as
  holding a block, the routine ones appends and discards, and others met the marker only in prose or a string.
- **Rejected**: asking whether a block holds the whole anchor, which let the first route through.

## Where a session's own text stands (496 T11)

- **Weighed**: a rule that stood in the constitution's Principle V alone, which feature 496 retired: dropped with it, or given a home.
- **Taken**: kept here as `own_text_outside`, for the reason `why.md` gives under that rule; what the guard refuses is
  unchanged.
- **Reopens**: a block found changed with no instruction of the GM's, or more than 10% of the last 50 landed tasks refused a write
  that changes no block (each refusal counted as a task of its own, so an upper bound; `make guard-log GUARD=source-block`). The
  share and the window are a GUESS.
- **Measurements**:
  - `measurements/results/2026-12-24T08-24-05Z/` - of the 186 block texts standing at 496 T27's commit, 185 stand unchanged;
    the other's words stand in `F503/rulings-2026-12-07.md`, its copy made a pointer by 496 T33. The guard fired 12 times from
    2026-11-23: 4 refusals of a write to a block's file, 5 of the token with no reason and 3 escapes. Of the 7 files those 8
    token firings name, the 6 but `specs/479-process-idents/plan.md`, read as they stand now, hold no block, so the token is
    read where it opens nothing (filed as 522 T95).

## Where the code and the text disagreed at the close-out (522 T09, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `shell` in `source_block_hooks.rs` (523 T37): `text_of(p)` is None for a directory, so a git write that written.rs deliberately reports as a directory is dropped.
- **Taken**: the text of `shell_write_refused` stands as decided before the conversion, and the code is to follow, filed as
  523 T37; `why.md` says under that rule where the code falls short.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: `git checkout <old rev> -- <dir>`, or a `git stash pop` reported as where git runs, rewrites a block in a file under that directory unrefused.
- **Reopens**: more than 10% of the last 50 landed tasks refused a git write naming only a directory under which no block would
  have changed (each refusal counted as a task of its own, so an upper bound; `make guard-log GUARD=source-block`). The share and
  the window are a GUESS.

## 2026-12-24: a marker that already stood opens nothing (519 T63)

- **Weighed**: mending the guard-file guard alone, where the fault was found, against this guard too, which read its token the same way.
- **Taken**: both, by one shared reader (`edit_reason`): under `gm_instruction_escape`, a `SOURCE_EDIT_OK` the replaced text held word
  for word is the instruction for an earlier change, and a new change to the block states its own.
- **Reopens**: one instruction of the GM's covering several edits of a block, the second refused for repeating the same words.

## 2026-12-24: a git write that names no file is judged by the files it takes (523 T37)

- **Weighed**: refusing by the directory a git write names or runs in, against asking git which files the write takes; and, where git
  cannot say, letting it pass against holding it by every file it can reach.
- **Taken**: git is asked, and held by what it can reach where git cannot say, under `shell_write_refused`; the code now follows the
  text the close-out let stand. `restore --ours` and its like are read as the conflict's side they take, no discard.
- **Rejected**: the directory alone, which would refuse every `git stash pop` at the repository's top; and letting an unread patch pass,
  since the rule is of what a command may change.
- **Reopens**: as under "Where the code and the text disagreed at the close-out", counting a refused stash or patch too.

## 2026-12-26: the token is read only where a block would change (S1349)

- **Weighed**: reading an Edit's or a Write's token first, against first asking whether the call changes a block, as for a command.
- **Taken**: the second, under `gm_instruction_escape`. Of the 8 token firings to 2026-12-24, on 7 files, 6 of the files held no
  block: reports and the guard's own code, refused or recorded as escapes for naming the token.
- **Rejected**: the token first: it asked for an instruction of the GM's where his words were not touched, and put false escapes in the log.
- **Reopens**: a recorded escape of an Edit or a Write that changed no block (`make guard-log GUARD=source-block`).

## 2026-12-28: a directory is judged by what lies in it (S2089)

- **Weighed**: a further attempt after 496 T27 and 523 T37, not enough because the first judged the paths a command names and the second
  asked git of `checkout`, `restore`, a stash and a patch alone. `rm -r`, `mv`, `git rm` and `git mv` of a directory, and a copy into
  one, passed. The disk walked, or git asked.
- **Taken**: git asked, under `shell_write_refused`; a `git rm` or a `git mv` of a named file is refused with them, as `rm` and `mv` of it
  are. A whole checkout and a scratch directory pass, since a session clears its own.
- **Rejected**: the disk walked: it would hold copies in a build directory, which are none of the project's.
- **Reopens**: a block lost by a command that named its directory, or a removal refused where no file of the project held a block.

## 2026-12-28: a patch is judged by what it names, and scratch is scratch (S2430)

- **Weighed**: a further attempt after S1349, 523 T37 and S2089, not enough because S1349 mended the Edit path alone, the next read every patch it could not open as able to
  change any file, and the last judged a `/tmp` file as the project's where a command named or globbed it. Of the 20 latest
  refusals of a shell write in a work tree, 19 changed no block (**measured** 2026-12-28, the guard log read whole).
- **Taken**: git asked what the command's own `git diff` names, a loop's patch names read from the walk's git commands, and a file
  under `/tmp` in no repository passed, under `shell_write_refused`. Replayed on the 20 on the trees as they
  stood after, the 2 loop commands with stand-in patches: 19 pass, and the one that rewrote trial trees' bundles holding
  blocks is still refused.
- **Rejected**: asking the writer to split the command, which the old message did and builders did not; leaving `/tmp` files held,
  where a session could not remove its own fixtures.
- **Reopens**: a block changed by a patch or a `/tmp` command that passed, or more than 5 of 20 such refusals changing no block.
