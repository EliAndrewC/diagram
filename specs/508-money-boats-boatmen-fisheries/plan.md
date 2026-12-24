# Implementation Plan: money research - boats and gear (diagram#40), boatmen and river passage (diagram#41), fisheries as businesses (diagram#45) (feature 508)

**Spec**: `spec.md` (FAITHFUL, round 2, bd6c2ec0f5) | **Request**: `request.md` | **Date**: 2026-12-22

## Summary

A research-record feature answering the questions of #40, #41 and #45 from a search pass an issue, copied whole into `passes/`.
One page-session queue an issue: a write session, its continuations, a check session; each queue in any free page tree. Each issue's
reply follows its own queue (FR-002). Beside them T08 and T09 each correct a standing question a pass flagged (D8, D9). No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage on its page before citing it; the passes' readings,
  arithmetic, matching of names and verdicts are theirs, tested by the session (D2 to D4 name what is tested first).
- **Read on the page image**: much of the three passes was read from National Diet Library scans by machine. The spec's edge case binds:
  such a passage is cited only once read on the image, which then goes to the checks.
- **Provisional verdicts**: an archive search still owed makes its question's SILENTs provisional (D1).
- **The day wages** (FR-008): 0250 and 0275; an Edo price of the 1800s stands beside both of Edo's, which disagree threefold
  (observed 2026-12-14, method: 0250's Mitsui laborer and 0275's tobi compared, by feature 488's plan).
- **One question for each issue question** (FR-003), each a new money question; one over 20,000 bytes splits along Japan and China, or
  along its kinds. Figures of other societies stand in a question of their own (FR-011, D4).
- **The write cap** (FR-004): a write session's questions and new registry keys stay within FR-004's bounds. The new sources each pass
  names, checked for a standing entry by address (observed 2026-12-22, method: the registries of this tree and the page trees grepped for
  each address; a GUESS where a source stands under another address). No count is given: a brief ranks its own.

| Queue | Issue | Questions | New sources (GUESS) | Held already |
|---|---|---|---|---|
| A | #40 | 4 | the hinin heads' boat files; the Hamura waterworks; the Uchiura and Awa fishery papers; the magistrates' fast boats (two volumes); Osaka's city history; the Tokugawa case book; the bonito boat of 1813; Kumai Riemon's answer; the Sakai price cuts; the schedule of 1858; for China the *Caochuan zhi*, the *Longjiang chuanchang zhi*, one juan of the encyclopedia and one of the statutes | `oumayagashi-watashi-1865-ndl` in a page tree of feature 504 |
| B | #41 | 4 | Umetsu on the Mogami; the Fushimi and Osaka histories; the Kyoto magistrates' memorandum; Tokyo's harbor history; Okayama's history; Kurashiki; Tabata; for China two juan of the statutes, one of the encyclopedia, one of the general history, the 1910 code, Chiu | `iwashimizu-monjo-4-ndl` in a page tree of feature 504 |
| C | #45 | 4, and one comparative | the essay on keeping up fishing villages; the Kujukuri owner's chronicle; the Izu papers; the handbook of 1897; the great-net outfit; the Tsuro whaling record; Shirakawabe; the magistrates' price papers; Yamagata; the Kamo shrine; Kesennuma; Uwajima; Suo; Nagato; the kelp summary; Tokuyama; the Meiji surveys | `guangdong-xinyu-22`; Howell and Koga once feature 504 or this queue reserves them |

- **Size**: each brief stays under the 20,000-byte bar with what the six share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d9.md`](plan/decisions-01-d1-to-d9.md): D1 the passes and the searches owed; D2 to D4 the three issues; D5 the
  searches' hits; D6 the queues; D7 the implementation check, the replies and the canon;
  D8 and D9 the corrections of 0357 and 0301.

## Task sections

<!-- plan-archive: T01 to T06 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
### T07 Approach (checklist part A)

1. **The goal, in the world.** n/a
2. **The constraints.** D1, D7; FR-005.
3. **Where each comes from.** The FRs named, from `request.md`; the choices as D1 to D9 give them.
4. **Do they describe the world here?** Yes.
5. **The order.** After all three queues, T08 and T09 have landed.
6. **The exits.** Green: `implementation-check.md` landed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make impl-check F=508` reports nothing missing.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: not a fix; the task closes the feature's record of what no code decides.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T08 to T10 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
