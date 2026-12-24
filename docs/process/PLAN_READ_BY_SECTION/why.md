A large feature's finished records grow to megabytes, and a later session that opens or greps one whole spends its context window on
it. The parts keep every word and bound what one read costs.

- `records_cut`: the bound is on bytes, not on a count of tasks, because tasks differ too much in length: ranges of ten ids ran to
  152 KB against a median of 60 KB. 20,000 bytes is the bar every Markdown file here is held to (`l7r-gate check md-size`; no
  decision owns that bar yet). The body is packed under 512 bytes less, a GUESS, to leave room for the part's header line. The order
  is the record's because a task's section can stand in several places, and sorting by id would print them in another order. A
  single line longer than a part is not cut. The rule covers finished records; the roll-over of a feature's open files (`plan.md`,
  `tasks.md`, `request.md`) sits in the same code and has no owning decision yet. A part written before the bound was lowered to
  20,000 bytes is not cut again, so parts of up to 65,966 bytes stand. One fault of the code: a merge that puts a section another
  branch archived into an existing part does not cut that part again, so it can pass the bound.
- `review_cut`: the review record is still being written while its feature is open, so only its closed tasks' entries can leave it,
  and the flat file keeps its format for the tools that write and merge it. `BOUND` is a GUESS: about 16,000 tokens at 4 bytes a
  token, meant to sit under the Read tool's cap for one call. The parts are JSON, which the md-size bar does not judge, so they keep
  the larger bound. A tick does not cut the review; no source explains why.
- `cut_when`: a tick is when a record grows, so cutting there leaves no large record waiting for someone to run a command. A
  feature that is never ticked again keeps its flat records whole until `make archive-split` is run on it.
- `part_by_index`: the index is the one way to a part because the id ranges in the parts' names overlap. A tool that needs every
  task still reads every part. Tasks finished since the last cut are in the flat file beside `archive/`, which both routes read too.
- `note_for_reader`: a session that arrives with a grep would otherwise meet thousands of matching lines. The note has one row a
  record and not one a part, so it stays short however many parts there are.
- `part_numbers`: merges and ejected tasks leave gaps in the numbers, so a count of the parts could give a number already taken. The
  incoming side's names are kept because they are already published on main. An archive is not merged by hand:
  `docs/process/COORDINATOR_ONLY_ORCHESTRATES/`, `archive_merge`.
