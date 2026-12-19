# Principles IV, V, IX, XI and XVII: the rows

Load this file when: you need the ruling on a rule of constitution Principle IV (one home for GM source), V (the GM's writing), IX
(setting integration), XI (Japanese authenticity) or XVII (READMEs). How a rule was ruled, and the clauses holding none:
[the unit's head file](../e-writing-and-pool.md). `usage/part-1.md` is `docs/guidance/maps/usage/part-1.md`.

## Principle IV

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| IV-01 | 837-842 | each piece of the GM's source text has one home file; another file that needs it points there | wanted | Home: `docs/gm-rulings.md`, its opening; stands there ("his words live in a feature's `request.md` or here, and a doc or guard that applies a ruling points to them"). No check found. One passage is copied today: the same block stands in the `decision.md` of `CONCERN_FITS_EXISTING_IDENT`, `CONCERN_NEEDS_OWN_IDENT` and `IDENT_SPLIT_WHEN_OVERGROWN`. T11, 2026-12-19: stands in the home named, unchanged. T33, 2026-12-19: the three copies are now pointers to `docs/gm-rulings/part-12.md` (RN-096), which held the passage too. |
| IV-02 | 844-850 | which home: guidance in the skill's `SKILL.md`, setting reference in its directory, else where the content leans | dropped | those skills and directories are gm-assistant's. Which home his words take here is IV-01's. T08, 2026-12-19: stays dropped, on this ground. |
| IV-03 | 852-854 | `/notes/canonical-source.txt` is the one duplicate allowed | dropped | no such file is in this repository. T08, 2026-12-19: stays dropped, on this ground. |

## Principle V

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| V-01a | 858-862 | text between the SOURCE markers is never changed by an agent: an Edit whose anchor lies wholly inside a block, or a Write that drops or alters one | enforced | `GM_SOURCE_BLOCKS_UNEDITABLE`: "a session never edits it"; `rust/guard/src/guards/source_block_hooks.rs` |
| V-01b | 858-862 | the same by any other route: a Bash write, or an Edit whose anchor begins outside a block and runs into it | wanted | Home: `GM_SOURCE_BLOCKS_UNEDITABLE`, whose words cover it. The guard does not: its matcher is `Edit\|Write\|NotebookEdit`, and it asks only whether a block contains the whole anchor. Run by hand 2026-12-18 on `docs/gm-rulings/part-10.md`, it refused an Edit inside a block and let through both one whose anchor began on the line before it and a `sed -i` on the file. T11, 2026-12-19: stands in the home named, unchanged. |
| V-02 | 861-862 | only the GM changes such a block, or an agent he has told to | enforced | the same guard's escape, `SOURCE_EDIT_OK`, refused with no reason: "Say what they told you"; recorded, by `GUARD_ESCAPE_STATES_REASON`. That the reason is his is not checked |
| V-03 | 864-867 | a block is a frozen excerpt: one that differs from `l7r.md` today is not corrected, and no sync is excepted | enforced | V-01a's guard refuses it like any other edit, and its message says so: "Drift is EXPECTED". `decision.md` does not say it, so T11 may carry the sentence there |
| V-04 | 869-871 | our own text stands outside the markers | wanted | Home: `GM_SOURCE_BLOCKS_UNEDITABLE`, which lacks it. No check found. T11, 2026-12-19: stands in `docs/process/GM_SOURCE_BLOCKS_UNEDITABLE/decision.md`. |

## Principle IX

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| IX-01 | 1157-1158 | generated content draws on the GM's setting notes for tone, style and detail | wanted | Home: `CLAUDE.md`, its opening, which says where the notes are and that `make canon` searches them, and lacks that they are drawn on. T11, 2026-12-19: stands in `CLAUDE.md`, its opening. |
| IX-02a | 1159, 1166-1168 | nothing contradicts the setting the notes establish, a named Fortune, clan or figure included: a particular modal | enforced | `modal-research`: "nothing contradicts the GM's canon the bundle carries"; its answer is owed at the push (`RECORD_CHECKS_OWED_BY_WORDS`, `scripts/gates/entry-gate.sh`) |
| IX-02b | 1159, 1166-1168 | the same of everything else written here | wanted | Home: `CLAUDE.md`, "House style"; stands there ("Never invent setting details that contradict the GM's notes"). T11, 2026-12-19: stands in the home named, unchanged. |
| IX-03 | 1161-1162 | a reference is pointed to, not copied | wanted | Home: `docs/CLAUDE.md`, which lacks it. Written of skills; the thought holds of any document here, and IV-01 is its case for the GM's words. T11, 2026-12-19: stands in `docs/CLAUDE.md`, its opening. |
| IX-04 | 1162-1164 | a folder's `CLAUDE.md` is its index: read before writing there, and updated when a file is added | wanted | Home: `docs/CLAUDE.md`; stands there in part ("Each folder has its own index"), without the duty to update it. No check found. T11, 2026-12-19: stands in `docs/CLAUDE.md`, its opening, the duty to update added. |
| IX-05 | 1168-1171 | a newly invented name collides with none in the campaign or the GM's notes | wanted | Home: `CLAUDE.md`, "House style", beside IX-02b, which lacks it. The GM's rule of July 2026 is in gm-assistant's `docs/l7r-style.md`, "No name collisions between documents". The cache file this text names was not found there. T11, 2026-12-19: stands in `CLAUDE.md`, "House style". |

## Principle XI

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XI-01 | 1463-1465, 1503-1506 | whatever is written here in Japanese script passes the triangle of kanji, romaji and meaning before it is kept | wanted | Home: `CLAUDE.md`, "House style"; stands there, as it does in `usage/part-1.md`, in `docs/guidance/maps/buildings/part-9.md` and in `scripts/container/page-session-rules.md`. Deliberately held by no guard (`rust/guard/guide/04-writing-a-guard.md`). T11, 2026-12-19: stands in the home named, unchanged. |
| XI-02a | 1467-1469 | the kanji are real ones, in Japanese use | wanted | Home: `usage/part-1.md`, "Labeling rule", which names the triangle and not its three sides. `page-session-rules.md` has them in a line. T11, 2026-12-19: stands in `docs/guidance/maps/usage/part-1.md`, "Labeling rule". |
| XI-02b | 1471-1475 | the romaji is a reading a Japanese reader could reach | wanted | Home: XI-02a's, which lacks it. T11, 2026-12-19: stands in `docs/guidance/maps/usage/part-1.md`, "Labeling rule". |
| XI-02c | 1478-1483 | the English connects to what the kanji mean; a poetic rendering is welcome | wanted | Home: XI-02a's, which lacks it. For a gloss in the research record, `translation-check` judges the English against the original. T11, 2026-12-19: stands in `docs/guidance/maps/usage/part-1.md`, "Labeling rule". |
| XI-03 | 1475-1476 | long vowels are written out, `ou` and `uu`, with no macron | dropped | not how this repository writes: 209 files of the modals and the research questions hold a macron vowel (measured 2026-12-18, `grep -rlP '[ōū]'` over `l7r/diagram/interactive/assets/modals` and `research/questions`). It is the convention of gm-assistant's relics, and stands in its `relic` skill. T08, 2026-12-19: stays dropped: the record and the modals write macrons in 209 files; the other form is a convention of gm-assistant's relics. |
| XI-04 | 1485-1491 | a compound is a real Japanese word, or a sensible construction the prose explains | wanted | Home: XI-02a's, which lacks it. T11, 2026-12-19: stands in `docs/guidance/maps/usage/part-1.md`, "Labeling rule". |
| XI-05 | 1493-1497 | an unusual reading of a name is deliberate, and explained where it would surprise | wanted | Home: XI-02a's, which lacks it. T11, 2026-12-19: stands in `docs/guidance/maps/usage/part-1.md`, "Labeling rule". |
| XI-06 | 1499-1501 | kana alone only where real Japanese naming has it; katakana only for what is foreign | wanted | Home: XI-02a's, which lacks it. T11, 2026-12-19: stands in `docs/guidance/maps/usage/part-1.md`, "Labeling rule". |
| XI-07 | 1506-1508 | an entry already kept that fails is a bug to fix, not a matter of taste | wanted | Home: XI-02a's, which lacks it. A case of Principle XIV (unit d, XIV-01). T11, 2026-12-19: stands in `docs/guidance/maps/usage/part-1.md`, "Labeling rule". |

## Principle XVII

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XVII-01 | 2226-2227, 2251-2252 | no session creates or edits a README (GM 2026-08-24) | enforced | `README_WRITTEN_BY_GM`: "A session writes no README in the project's tree"; `rust/guard/src/guards/readme_hooks.rs`. The GM's words stand whole in no live file but the constitution: see below. T11, 2026-12-19: his words stand in `docs/gm-rulings/part-12.md`, "A README is written by a human, for a human (2026-08-24)". |
| XVII-02 | 2252 | the one exception is the GM's to make, and is never silent | enforced | the same decision: "The escape is `README_OK` with a reason quoting the GM", recorded by `GUARD_ESCAPE_STATES_REASON`. That the reason is his is not checked |
| XVII-03 | 2240-2245 | what a session must know goes in the `CLAUDE.md` of the directory it governs, or in a topic document one names | wanted | Home: `README_WRITTEN_BY_GM`, whose decision gives the reason and not where the knowledge goes. The guard's message says both, to a session it refuses. T11, 2026-12-19: stands in `docs/process/README_WRITTEN_BY_GM/decision.md`. |
| XVII-04 | 2248-2249 | a README found wrong is reported and the correction offered, not made | wanted | Home: `README_WRITTEN_BY_GM`, which lacks it. T11, 2026-12-19: stands in `docs/process/README_WRITTEN_BY_GM/decision.md`. |

## The words these rows quote

**XVII-01**, the GM 2026-08-24 (constitution lines 2226-2227):

> you personally should literally never touch a readme file because a readme file is something that should be written by a human for a human.
