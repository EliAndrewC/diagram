## 2026-09-07: a page the container cannot fetch is asked of the GM

- **Weighed**: what becomes of a source whose site refuses the container while the paper is open to a person: its claims left with no
  source, or the paper fetched by the GM.
- **Taken**: the GM tries the download and saves it where the sessions can read it. The GM offered it:
  `specs/503-top-level-tidy/rulings-2026-09-07.md`. It is `blocked_page_asked_for`, on the card since 516 T74. Six papers were read
  so that day, and six of the ten footnotes that had cited them were restored (195 T07).
- **Rejected**: leaving those claims with no source, because the papers could be read, only not from here (195 T07).
- **Reopens**: the GM no longer wants to fetch by hand, or the container can open the pages that refuse it.

## 2026-09-14: new entries go at the end of the GM's list

- **Weighed**: where the rule for handing the GM a source to fetch is written, once they had asked that every later one be kept in
  the form they already worked from: in one feature's spec, in the root `CLAUDE.md` alone, or in the research guidelines.
- **Taken**: the research guidelines, where a session reading how to handle a page it cannot open meets it, with the entry
  appended at the end of the list and never put in its middle (242 D6, 242 T23; the GM's words are in 242's `request.md`). It is
  `list_appended`, held at first by the text alone.
- **Rejected**: the spec alone, because it binds one feature and the GM asked for every later one; the root `CLAUDE.md` alone,
  because the place that is read when the case comes up is the paragraph on pages the container cannot fetch.
- **Reopens**: the GM stops working down the list in order.

## 2026-10-02: the list is kept in the repository, and the GM marks a copy

- **Weighed**: how the GM marks their work as they go while sessions keep adding to the list: one file both write, or a canonical
  list and a copy, with a command each way between them.
- **Taken**: the canonical list in the repository and the GM's copy written by sync alone (313 D1, 313 D10: `sync_alone_writes`;
  the GM's words are in 313's `request.md`). The push now checks the list against main's, which its place in the repository allows
  (313 D11: `list_appended`), and the next number is taken under a lock every tree shares (313 D6). A sync refuses a copy that is
  not as the last import, sync or ingest left it (313 D5: `marks_ingested_first`), and a list with uncommitted changes (313 D5:
  `list_committed_first`). The reasons are in `why.md` under each rule.
- **Rejected**: sessions appending to the GM's own file by hand, as they had until then: nothing held the rule and the file was
  in no repository (the Context of 313's `spec.md`), and the GM wanted the list in source control (313's `request.md`); the
  private archive repository for the list, which the GM had suggested, because the list holds no copyrighted text, sessions
  write to it like the rest of the record, and the pointer check can read it in the main repository (the first row of
  "Decisions Recorded" in 313's `spec.md`, the session's answer, which the GM accepted).
- **Reopens**: a mark of the GM's is lost although both commands were used as the card says.

## 2026-12-08: the canonical list is a folder of parts

- **Weighed**: the list as one file, 400,672 bytes by then, against the 20,000-byte bar on every tracked document.
- **Taken**: the folder `research/to-download/`, its `part-NNN.md` files joined by whatever reads the list (477 T202).
  `list_appended` now names the folder, an entry going at the end of the last part or into a new one. The GM's copy stays one
  file.
- **Rejected**: leaving the list one file past the bar, because the bar holds for every tracked document.
- **Reopens**: the bar on a tracked document changes.

## 2026-12-24: the decision's rules are named, and the hook's reach is measured

- **Weighed**: whether the card says what the hook does or what was decided, the hook letting through forms of shell write that
  the decision refuses.
- **Taken**: what was decided, every shell write (519 T92: `sync_alone_writes`), with the forms let through named in `why.md` as a
  fault of the code.
- **Rejected**: narrowing the rule to the forms the hook knows, because no ruling or task ever weighed letting the others by.
- **Reopens**: the hook refuses a command that only reads the copy, once it is taught more forms.
- **Measurements**: one run.
  - `measurements/results/2026-12-24T06-00-42Z/`: 9 of the 10 forms of shell write tried on the hook passed; its log held no
    firing from 2026-11-23 to 2026-12-24, and the copy stood as the last ingest recorded it.

## Where the code and the text disagreed at the close-out (519 T92, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found in
  `download_copy_hooks.rs`: the hook lets through the forms of shell write `why.md` names under `sync_alone_writes` (522 T89).
- **Taken**: the text stands, decided before the conversion ("is written only by `make downloads-sync`"), and the code is to follow, filed as 522 T89.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, by any of those shell forms aimed at the GM's copy, and can lose his marks or be ingested as his edit.
- **Reopens**: the GM has sessions clear or patch his copy with rm, truncate or perl as routine, unquoted, and wants those forms let through while redirects and sed -i stay refused (522 T89).

## 2026-12-24: both links on an entry is a rule of this card

- **Weighed**: which decision holds that every entry carries a direct link and a search link, ruled in September (242 D6) and checked
  by `make download-add` since October (313 D6), but on no card: this one, or one of its own (522 T42).
- **Taken**: this one, as `both_links`, because the same ruling and the same command hold it with `list_appended`. What the
  command refuses is unchanged.
- **Rejected**: a decision of its own, because `list_appended` already sends a session to this card for how an entry is added; a
  clause inside `list_appended`, because the push holds that rule and does not look for the links; and one link or the other,
  weighed in 242 D6, because a dead address alone leaves nothing to click and a search alone makes the GM read results for a work
  whose address was known.
- **Reopens**: the GM asks for an entry in another form.

## 2026-12-24: the hook asks where a write lands, not how it is spelled

- **Weighed**: how the hook comes to refuse every shell write of the copy (`sync_alone_writes`): the reader of commands the other
  guards share, or more spellings in the hook's own pattern (522 T89).
- **Taken**: the shared reader, with the old pattern kept for a Python program's text, and rules of its own for a script handed to a
  shell, a glob the copy matches, and a write that names only the copy's folder. A backup written beside the copy, refused before by mistake,
  passes.
- **Rejected**: more spellings, because the pattern could not follow a `cd` or a variable, and the next spelling would pass again;
  refusing any command that names the copy and is not a known reader, because sessions read it with whatever tool serves.
- **Reopens**: the copy is changed by a shell command the hook let through, or a command that only reads it is refused.
