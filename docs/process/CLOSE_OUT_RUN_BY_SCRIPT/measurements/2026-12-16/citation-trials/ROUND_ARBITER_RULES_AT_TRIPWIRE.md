# Citation trial: ROUND_ARBITER_RULES_AT_TRIPWIRE (485 T136, 2026-12-16)

<!-- PROCESS: NONE -->

The run's figures, as docs/process/procedures/process-decision-conversion.md's figures step names them. Read from the
builder and close-out transcripts, the source notes (`.git/l7r-handoffs/485-T136-sources.md`) and the format verdicts
(`.git/l7r-close-out/485-T136-format*.md`).

## Minutes

Wall clock from 2026-12-16T09:36:06Z to 11:29:44Z (2026-12-16): 114 min.

## Tokens

make spent totals (fresh + cache read + output) of each transcript.

| dispatch | tokens |
|---|---|
| the builder (b3, 09:37:59Z to 10:24:16Z) | 23,102,224 (127 calls) |
| the builder's fix round (b2, 11:08:26Z to 11:13:42Z) | 1,098,041 (21 calls) |
| close-out-runner (26 dispatches) | 795,108 |
| verdict-apply (2: apply1, apply2, the fix rounds' edits) | 734,858 |
| process-format (3: runs 1, 2, 3) | 350,530 |
| process-drift (1) | 209,592 |
| round-arbiter (1: the format ruling) | 201,271 |
| close-out dispatches total | 2,291,359 |

Stages that fell back to general-purpose (485 T145): none.

## Sites

Source: `.git/l7r-handoffs/485-T136-sources.md`, the Sites section.

- Cited by the builder: about 24 sites (guard `rounds.rs`, `rounds/cap.rs`, `budget.rs`, `review_round_hooks.rs`, `pair_hooks/review.rs`,
  `fixloop.rs`, `event_log_hooks.rs`, `handle.rs`, `arbiter.rs`; gate `state.rs`, `land/cheap.rs`, `arbiter.rs`, `arbiter/commands.rs`,
  `closing.rs`, `tick/refusal.rs`; the Makefile's `done:` and `arbiter-ask:`; process-format's two files).
- Left uncited, with why:
  - `.claude/agents/round-arbiter.md` (ruling_binds): at its md-size baseline, 20,757 bytes; a citation takes it to 20,820, refused.
  - `docs/process/procedures/process-decision-conversion.md` (the Close-out): left bare, 19,997 bytes; the rule form takes it to
    20,009, past make quick's 20,000-byte bar.
  - `rust/gate/crates/record/src/record/apply_edits.rs`: not a site (kind C, QUOTE_CHECK_SETTLED_BY_OTHER_FIX's); this ident's name
    dropped from its header line.
  - Not sites (descriptive): the arbiter crate's CLAUDE.md rows, the rust/guard guide rows, tests, specs, the 2026-12-07 groups.tsv.
- Sites missed, found later by a check or a review: none recorded in the source notes.
- Duplicates: REVIEW_ON_GREEN_GATE, REVIEW_OWED_ON_OCCASION, REVIEW_ONE_UNIT_PER_DISPATCH, GLYPH_CHECK_HOURLY,
  PORT_DEFERRED_REVIEWS_RECORDED carry the pair row's "at most two rounds" (round_capped): filed 485 T149, and
  `pair_hooks/review.rs`'s trip cited to this ident alone. No duplicate with QUOTE_CHECK_SETTLED_BY_OTHER_FIX.
- Other: check process-idents found 38 test files naming no rule, listed in ident.json's untested_by_design (filed 485 T148).

## The format verdicts' findings per run

| run | findings |
|---|---|
| 1 | 15 |
| 2 | 8 |
| 3 | 4 |

The round arbiter ruled the format findings once (`485-T136-ROUND_ARBITER_RULES_AT_TRIPWIRE-format-ruling.md`).

## Main-session turns

1 (the close-out workflow).
