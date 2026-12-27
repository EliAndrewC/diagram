## The working of a derived list comes here (2026-12-26, 503 T66)

- **Weighed**: left on the page about Rust code, against in this decision's reasons.
- **Taken**: here; `repeating_list_derived` is unchanged. The GM's direction of 2026-08-16.
- **Reopens**: a list of code that no length check meets.

## The bar becomes a refusal (2026-08-31, 173)

- **Weighed**: the report of long files `make audit` printed, against a check that fails the gate and the push (the GM, 173
  `request.md`); where the check runs; whether any file may stay long.
- **Taken**: `over_bar_refused`, in the lint step and at the push, `split_into_directory` as the remedy the refusal prints,
  `reason_in_file` and `repeating_list_derived` as its two exceptions, for `why.md`'s reasons. Answers RN-011 with `over_bar_refused`.
- **Rejected**: a unit test as the only home, since the quick run picked tests by what changed and would not have rerun it when a
  file grew; a gate step of its own, for a check of milliseconds; the escape for a map's draw script of 1,592 lines, which was
  a program with functions of its own, and whose argument, that its order of execution is a contract, nearly every module could make
  (173 D4); no escape at all, which would have deleted a clause nobody asked to delete; a new document on splitting, since the
  existing packages showed the shape.
- **Reopens**: the files taking the escape grow past a handful.

## Split, never trimmed (2026-10-21, 405 T53)

- **Weighed**: leaving the way of getting under the bar to the session, against saying it; two tasks (405 T11, T49) had each
  trimmed a file to just under it, a minute or two apiece.
- **Taken**: `split_never_trimmed`, in the refusal's words, with parts of about two thirds of the bar (405 D28); the bar and both
  exceptions unchanged.
- **Reopens**: a split forced by the bar that a reviewer finds made the code harder to read.

## Every source file, not Rust alone (2026-12-19, 496 T28 and 496 T09)

- **Weighed**: a check that read `.rs` files alone, while the `Makefile` stood at 1,892 lines and one shell suite at 1,273, against
  one that reads every language; and two rules that stood only in the constitution, which feature 496 was deleting.
- **Taken**: `every_language_read` (496 T08's ruling); the suite split. The `Makefile` took `reason_in_file`, for the reason in
  the Rejected bullet below. The index of `split_into_directory` and the limit of `reason_in_file` to ordered data were written
  into this decision.
- **Rejected**: splitting the `Makefile` by `include`, since each tool that reads its targets opens the one path and follows no
  `include`, so a target moved to a part would drop out of each unseen; splitting the suite into shards, each a suite of its own,
  since each would build the fixture's template again and the documents that cite the suite by name would point at nothing (496
  T28's plan section, `specs/496-retire-spec-kit/archive/plan-done/006-T28-T28.md`).
- **Reopens**: the tools that read the `Makefile` learn to follow an `include`.

## Where a builder meets it (2026-12-23, 516 T21)

- **Weighed**: asking a builder's own checks for the files it changed, as 462 T586 had them do after two hand-ins (461 T110, T153)
  were refused, about 1.8 minutes each; against leaving the bar to promotion.
- **Taken**: promotion alone, with `make static` refusing it, for `why.md`'s reason under `over_bar_refused`, which keeps its
  places in the gate and at the push.
- **Reopens**: hand-ins or promotions refused for a file's length in more than 5% of the last 200 landed tasks (a GUESS).

## The conversion (2026-12-24, 522 T01)

- **Weighed**: the refusal's worked example and the ceiling of 5,000 files a directory, which the same check holds, each as a rule
  here or as something to mend elsewhere; and a self-assessment left at none against a count.
- **Taken**: the decision as made, no rule changed. The worked example is the code's fault, filed as 522 T38. The ceiling has no rule
  here, since no ruling put it in this decision: 522 T39 settles its owner. The count is of the files at the bar, the ones just
  under it, and the escapes in use.
- **Reopens**: more than 3 files taking the escape at once (a GUESS, the audit entry's figure).
- **Measurements**: the tree as it stands
  - `measurements/results/2026-12-24T06-16-21Z/`: of 4,745 source files counted by extension, 1 past the bar (the `Makefile`,
    2,066 lines, with its reason), 36 at 950 to 1,000 lines and 43 at 900 to 949

## Where the code and the text disagreed at the close-out (522 T01, drift run 3)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `wanted` in `file_scale.rs` (522 T85): line 95 `!name.contains('.') && a_script(..)` reads the `#!` line only where the name has no extension, so a script with an unlisted extension is never read, and why.md itself says this "falls short of the rule".
- **Taken**: the text stands, decided before the conversion ("code in any language the tree holds, by its extension or its `#!` line"), and the code is to follow, filed as 522 T85.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: a script over 1,000 lines named with an unlisted extension clears `make quick`, the gate and the push unread.
- **Reopens**: a file with an unlisted extension and a `#!` first line turns out to be data or a document, not code, and is refused for its length (522 T85).

## The `#!` line is read whatever the extension (2026-12-24, 522 T85)

- **Weighed**: `every_language_read`: the `#!` line read of every file but a document or data, against more
  extensions on the list of languages.
- **Taken**: the `#!` line, for a name with any extension the list lacks. Ten extensions of documents and data are left out by
  name, and `#![`, which opens a Rust file's attribute, is not a `#!` line. No file in the tree is newly refused.
- **Rejected**: `.pl` and `.bash` added to the list alone: the next unlisted language would pass unread again.
- **Reopens**: a file that is data or a document, with an extension not among the ten, is refused for its length.

## The directory ceiling takes its rule here (2026-12-25, S1327)

- **Weighed**: a rule of this decision, against a decision of its own, for the ceiling the check has held since 2026-10-02
  (bdd0135b1f), which no decision stated.
- **Taken**: `crowded_directory_refused`, here: one check asks both limits in one run, and the remedy is the same, a split
  into directories. `MAX_DIR_FILES` stays 5,000, and what is refused does not change.
- **Rejected**: a decision of its own: its card would name this check, its places and its audit entry over again for one rule.
- **Reopens**: a directory is refused whose files carry no key to split it by, or a glob fails on a folder under 5,000 files.

## The Makefile split after all (2026-12-26, S1813)

- **Weighed**: the split refused under 496 T28 above, against the escape kept: its Reopens line is met, since every tool that reads
  the targets now reads the pieces through `l7r_text::makefile`.
- **Taken**: the split the GM asked for (2026-12-22): the targets stand in `scripts/make/`, and the root `Makefile`'s `FILE_SIZE_OK`
  line is gone. `reason_in_file` is unchanged, with one file fewer taking it.
- **Rejected**: the escape kept beside the split: the root file stands far under the bar.
- **Reopens**: a tool is found that reads the root `Makefile` alone and misses a target in a piece.

## A filing is asked the bar (2026-12-26, S1265)

- **Weighed**: a further attempt after 462 T586, not enough because it asked builders' checks alone and 516 T21 took it out again to
  spare them; the bar left to the promotion, against asking it of a filing, which no builder waits on; the whole tree read, against the changed files alone.
- **Taken**: `filing_asked`, by the check's `--delta` form, which now reads no file its delta does not name.
- **Rejected**: the clone's own commit judged, as the markdown bar is: two sides may each add to a file and pass the bar only merged.
  A builder's hand-in asked as well: it leaves lint to the batch's fix-up.
- **Reopens**: a filing refused for a file whose length another's work on `staging` made.
