# Principles I to III, VII and VIII: the rows

Load this file when: you need the ruling on a rule of constitution Principle I (viewports), II (design), III (pool data), VII (de-localized
generation) or VIII (direct voice). How a rule was ruled, and the clauses holding none: [the unit's head file](../e-writing-and-pool.md).

"gm-assistant's edition" is `/host-l7r-repo/gm-assistant/.specify/memory/constitution.md`, opened 2026-12-18: it holds each of these
principles, so a rule dropped here as gm-assistant's is still written there.

## Principle I

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| I-01 | 752-755 | UI work is verified at the GM's own viewport, at 100% and 200% browser zoom, before it is done | dropped | marked NOT APPLICABLE IN THIS REPOSITORY. The mark's reason, "not browser pages", is no longer so: see the head file's "For T08" |
| I-02 | 757-769 | no clipped text or visuals; sizes of sticky elements, click targets and text | dropped | as I-01 |
| I-03 | 771-781 | no unbalanced columns, no large empty region | dropped | as I-01 |
| I-04 | 783-789 | a UI change owes contact sheets at four viewports and a DOM audit with no issue | dropped | as I-01. No such audit was found here |
| I-05 | 790-794 | and a review pass from the user's side of the page | dropped | as I-01. `frontend-review` is gm-assistant's agent; none of that name is in `.claude/agents/` |
| I-06a | 796-798 | the author is not the only reviewer: a map or a sheet, on its occasion | enforced | `REVIEW_OWED_ON_OCCASION`: "the shipping refuses the work while the review is owed"; `scripts/gates/review-gate.sh`. Live documents cite Principle I for this alone |
| I-06b | 796-798 | the same of a page or a piece of prose that no occasion or record check names: where practical, another agent looks | wanted | Home: `docs/process/reviews/part-1.md`, which lacks it. `scripts/container/append-system-prompt.md` says it ("the author of a diagram, a page or a piece of prose is not a reliable reviewer of their own work") and cites Principle I. Unit d left this rule to this unit (its lines 2171-2176) |

## Principle II

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| II-01 | 807-810 | frontend work uses the `frontend-design` plugin, one clear direction a page, no default typeface | dropped | marked NOT APPLICABLE, with Principle I's reason, and the same doubt. `.claude/settings.json` still turns that plugin on |
| II-02 | 810-813 | Japanese-themed pages pair a display serif, a body serif and a mincho face: Fraunces, EB Garamond, Shippori Mincho | dropped | as II-01. None of the three names was found in `docs/`, `scripts/`, `rust/`, `l7r/` or `.claude/` |
| II-03 | 815-818 | one dominant tone and a sharp accent; the palette; a departure is deliberate | dropped | as II-01. Neither the paper nor the vermilion hex value was found there |

## Principle III

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| III-01 | 822-827 | recurring content is one markdown file an entry, with YAML frontmatter, under a skill's `pool/<category>/`, carrying a category and a clan | dropped | of gm-assistant's skills. The only skills here are Spec Kit's; `pool/` here holds maps, whose files `docs/guidance/engine/pool.md` describes |
| III-02 | 829-833 | a pool entry is reusable: it names no specific city, and a clan only where one is implied | dropped | as III-01, and against what this pool is: each of its maps is one named place |

## Principle VII

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| VII-01 | 1116-1121 | an instance of a pooled kind is generic by default: no city, no campaign-tied samurai, no coordinates | dropped | as III-02. Its kinds (relics, names, temples, vows) are gm-assistant's |
| VII-02 | 1123-1124 | specific scoping only when the user asks for it | dropped | as VII-01 |
| VII-03 | 1125-1127 | content scoped for a session stays out of the pool until it is de-localized | dropped | as VII-01 |

With III and VII dropped, unit d's GV-08, which follows them, stays dropped.

## Principle VIII

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| VIII-01 | 1131-1146, 1152-1153 | in-world writing states what an institution holds as fact, in its own voice, with no framing such as "the temple holds that" | wanted | Home: `docs/guidance/maps/modals-particular.md`, P5; stands there ("About states them directly, in the setting's voice"), without the barred phrases. It is for a shrine's or a magistracy's own modal; history told in an ordinary modal is hedged by its evidence (`modals.md`) and is not this rule's |
| VIII-02 | 1148-1152 | doubt about the supernatural is carried by thin evidence and soft claims, not by distance | dropped | of relics and vows, which are written in gm-assistant: its `relic` skill holds both halves ("Avoid claims that are easily falsified") |

No words of the GM's are quoted in these five principles.
