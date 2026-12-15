# Citation trial 1 of 5: GATE_PREFLIGHT_FIRST (485 T24, 2026-12-15)

<!-- PROCESS: NONE -->

The first of the five citation trials the GM gated the rollout on (2026-12-13, `specs/486-one-writer-one-home/request.md`):
an already converted decision run through the conversion procedure's site-list and citation step (485 T23), then its
close-out. Read from the builder's report (`.git/l7r-reports/485-T24.md`), the close-out's agent replies and this tree.

## Minutes

| part | wall clock | how measured |
|---|---|---|
| the builder: sites listed, cited, refs regenerated, checks | 25.6 min (06:05:05Z to 06:30:38Z) | its report |
| the close-out: process-format x3, two fix rounds and a third edit, two arbiter asks, the quiz x2, the claims triage | about 33 min (06:32Z to 07:05Z) | the session's dispatch and reply times |
| total | about 59 min | |

Of the builder's minutes: reading sources and searching about 12, edits about 4, `make quick` 1.5, builder-checks 8 (under
memory pressure), guard-messages 0.6.

## Tokens

| dispatch | tokens |
|---|---|
| the builder (runner `claude -p`) | not measured: the runner's log prints no total (the session reads the transcript; not done this run) |
| process-format runs 1, 2, 3 | 81.3k, 79.4k, 83.4k |
| fix rounds 1, 2 and the ruled third edit | 87.7k, 74.3k, 81.5k |
| round arbiter (ask:preflight-ok-case, ask:gpf-format-run3) | 37.9k, 34.9k |
| quiz reader and grader, first run (pre-fix text) | 27.6k, 17.7k |
| quiz reader and grader, final text | 23.0k, 20.3k |
| close-out total | about 649k |

## Sites

- Found: 8 sites of the decision's six rules (5 code files, 1 procedure doc; 13 rule lines): the Makefile's `done`,
  `preflight` and `_quick`; `preflight.rs` (7 rule lines); `derived_quick.rs` (2); `gate_write_hooks.rs` `unseen()`; the
  conversion procedure's make-quick step. `refs.json`: 1 citation before, 18 after.
- A defect found on the way: the ident's two existing rule citations were in a form no check read (words before `PROCESS:`),
  so `refs.json` held one; rewritten.
- Left uncited, with why: `tree/src/state.rs` (the reuse key, another rule), `lane/attribute.rs` (a consumer), descriptive docs.
- Missed: none found by the close-out's checks (process-format x3, the quiz x2). NOT checked: the 18 new citations owe
  `process-drift`, which the procedure's claims step (`make claims-triage KIND=process`, NONE) never reaches, and which
  `claims-bundle` cannot select by key (485 T28). So "missed: 0" is unverified.

## Duplicates

0: every ident's CLAUDE.md, decision.md and why.md searched for the rules' words. One near-duplicate surfaced in the
close-out instead: the gate-write guard's behavior, owned by no ident yet (485 T25), which the fix rounds kept writing into
this decision's text.

## The close-out's format review

process-format found 7, then 7, then 13 BROKEN. Run 1's were in the earlier conversion's text, not the citations. Run 2's
and 3's were mostly on text the fix rounds had written: 9 of run 3's 13, five of them statements of the gate-write guard's
behavior. The arbiter ruled the third run's old-text findings fixed with no fourth run (ask:gpf-format-run3). One escape's
case was missing and was ruled (ask:preflight-ok-case). The final quiz: 10 right, 1 cannot tell (Q4: `claims-index.json`
among the unseen files), 0 confidently wrong, so PASS.

## Procedure changes

Made by the builder, in this hand-in: (1) the citation form `PROCESS: <IDENT>[.<rule>] - <summary>`, one rule a line, the
summary word for word; (2) a pitfall: words before `PROCESS:` make no citation, so check `refs.json`'s `citations`, not grep;
(3) a duplicate is cited on two lines, owner first.

Shown needed by the close-out, filed, not yet made: (4) the hand-in comes after the close-out the procedure lists, but
`builder-done`'s tick refuses before it (485 T27); (5) the close-out judges the citations it adds (`process-drift` on the
ident's new claims, 485 T28); (6) a fix round states no other decision's behavior and points to its owner instead: the
churn came from fixes adding it; (7) the gate-write guard's refusal needs an owning ident (485 T25); (8) claims cite.rs
reads no .py/.yml (485 T26).

## For the GM's review

The citation step itself is cheap (about 26 min, one builder). The close-out cost about 33 min and about 649k tokens, most of
it three format runs on the earlier conversion's text and on text its own fixes added. Change (6), and running process-format
once before the citation step where the decision has not passed it since its conversion, would cut most of that.
