A potentially large file a process edits is read and written through a tool, never by hand

- `edited_by_tool`: a file that can grow large and that a process edits gets a make target that reads and writes it and prints
  only what is asked, as `make tick` does for a task list; a new process brings its target with it. Only the research claims sheet
  (`/diagram/.worktrees/RESEARCH-CLAIMS.md`) is guarded; for any other file this is an instruction, with nothing to escape.
- `sheet_hand_refused`: a Read, Edit or Write of the sheet, or a shell command acting on it, is refused, naming the targets below.
  No escape.
- `mention_passes`: a command that only names the sheet passes: a search for its name, a git command, a task's title.
- `live_claims_printed`: `make research-claims Q="<questions>"` prints the live claims on those questions, a line each, and a
  summary line.
- `claimed_under_lock`: `make research-claim Q= FEATURE=` records a claim under the sheet's lock, refused while another tree holds
  one of the questions. `STATUS=done` releases your own, `RELEASE=<owner> WHY="<reason>"` another's stale one.
- `latest_line_live`: a claim is live while it is its owner's latest line on the question and holds no done-like word.
- `forgotten_swept`: `scripts/gates/l7r-gate.sh research-claims sweep` releases the live claims of a feature closed, or done
  with a review pending: one written line for each owner's claims of a feature, naming every question released.
- `moved_under_lock`: the sheet moves only by `make research-claims-move TO=<dir> THEN="<switch>"`.
- `owner_moved`: `REOWN=<from>=<to>` on that move hands one tree's live claims to another.
