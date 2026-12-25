A large feature's finished records grow to megabytes, and a later session that opens or greps one whole spends its context window on
it. The parts keep every word and bound what one read costs.

- `records_cut`: the bound is on bytes, not on a count of tasks, because tasks differ too much in length. 20,000 bytes is the bar
  every Markdown file here is held to (`docs/process/MARKDOWN_SIZE_CAPPED/`). The body is packed under 512
  bytes less, a GUESS, to leave room for the part's header line. The order is the record's because a task's section can stand in
  several places, and a reader needs them as they were written. A single line longer than a part is not cut; no source explains
  why, but the longest line in a record was 11,222 bytes on 2026-12-08 (e1ba45ad51). The rule covers finished records; the
  roll-over of a feature's open files (`plan.md`, `tasks.md`, `request.md`) sits in the same code and is that decision's.
  A part written before the bound was lowered to 20,000 bytes is not cut again, so parts of up to 65,966 bytes stand: files in
  `specs/` already over the bar when its check began keep their size in `docs/settings/md-size-baseline.jsonl`, left for a later
  feature to split (`history.md`, the 2026-12-08 entry). One fault of the code: a merge that puts a section another branch
  archived into an existing part does not cut that part again, so it can pass the bound. Another: the code keeps the record's
  order and holds together only a task's adjacent sections, so a task whose sections stand apart can be in several parts, all
  named by the index.
- `review_cut`: the review record is still being written while its feature is open, so only its closed tasks' entries can leave
  it, and the flat file keeps its format for the tools that write and merge it. `BOUND` is a GUESS: about 16,000 tokens at 4 bytes
  a token, meant to sit under the Read tool's cap for one call. Its source (`history.md`, the 2026-11-27 entry on the review
  record) gives no value for that cap. An earlier feature had found (2026-10-02) that the tool returns about 60,000 characters of a
  file, so a part near `BOUND` may not come back whole. The parts are JSON, which the md-size bar does not judge, so they keep the
  larger bound. A tick does not cut the review; no source explains why.
- `cut_when`: a tick is when a record grows, so cutting there leaves no large record waiting for someone to run a command. The
  `archive/` condition keeps a small feature from being split unasked; the size condition cuts a large record with no one asking.
  Where an `archive/` stands, the flat file is only what ticks wrote since the last cut, and the cut moves it into the parts; no
  source explains why that is done at any size. Nor does any source explain why `make archive-split` has no size limit. A feature
  that is never ticked again keeps its flat records whole until `make archive-split` is run on it.
- `part_by_index`: the index is the one way to a part because the id ranges in the parts' names overlap. A tool that needs every
  task still reads every part. Tasks finished since the last cut are in the flat file beside `archive/`, which both routes read too.
- `direct_read_refused`: a direct read brings in much of a long file that the builder does not need. It is refused only where
  `make plan-section` prints a section of the builder's own task from that file, or the refusal would name a command that prints
  nothing of what is looked for. A read that shows little passes: a count, matches or headings alone, a short `head` or `tail`. So does
  one plan-section cannot stand in for: a file in conflict, and at review tier `builder` a Read with a `limit`, which the Edit needs. A
  recursive search of the whole tree is not seen.
- `note_for_reader`: a session that arrives with a grep would otherwise meet thousands of matching lines. The note has one row a
  record, so its length does not grow with the parts.
- `part_numbers`: merges and ejected tasks leave gaps in the numbers, so only the highest number held is sure to be free past it. The
  incoming side's names are kept because they are already published on main. An archive is not merged by hand:
  `docs/process/COORDINATOR_ONLY_ORCHESTRATES/`, `archive_merge`.
