On 2026-12-09 the session's classification of a run of recent tasks found about a quarter of them came from tier-review
findings on fresh fixes: work landed, was reviewed at the batch, then filed and built again by another builder. The batch's own
falsifier had not tripped (a dependent changed in 17 of 281 findings over the baseline week, 6.0%, under its more than 1 in 5
over the develop-to-main tier's first twenty findings, the audit's GUESS), so the review's place was not shown wrong by that
measure; the trial tests a different cost, the follow-up tasks the batch's findings make, against what a builder's review costs
each task. The GM proposed it as a setting measured holistically, before the switch, after a couple of days or some tasks and
again much later, rather than a change taken on argument.

- **`set_to_builder`: one setting for the whole window.** The trial measures the knob at `builder` against the baseline at
  `develop-to-main`, so the value moves only at a check-in, on its figures: a change between them would leave a window under
  neither setting cleanly. The rule covers the value alone; what a builder, a tick and a push owe at each value is
  `PLAN_REVIEWED_BEFORE_TICK.builder_tier`'s. Putting it back is to `develop-to-main`, the setting the baseline measured;
  `staged-to-develop` asked no review when the trial began and was wired later, and whether a check-in may choose it no source
  says. No escape: a builder under it writes its plan section and has it reviewed, as `builder_tier` asks.
- **`five_figures`: what the review should lower, beside what it costs.** Figures (1) and (2) are what a builder's review should
  lower; (3), (4) and (5) are what it may cost - throughput to main and each task's builder time and tokens. How they are
  weighed is a GUESS, the check-ins' to retune: each figure is read as its change relative to the baseline's, (2) left out
  because no batch review is asked at `builder`, so it reads 0 by construction; the knob stays at `builder` where (1)'s
  relative fall is larger than each of (3)'s relative fall, (4)'s relative rise and (5)'s relative rise, and a tie or any
  larger cost puts it back to `develop-to-main`, the setting the baseline measured, the trial carrying the burden as the
  changed setting. `HOURS` 168 and `N` 60 are the baseline's two windows, so a check-in compares digit for digit; part 3 reads
  `HOURS=48`. The sample starts at `START`, the first brief at review-tier `builder`, because a task briefed before it was
  briefed under the other setting. Its limits: (1) counts the boxes a change's own diff adds and its carried findings, never
  what the session files later from a builder's report, so it is a floor; a builder's nested agents are not summed into its
  tokens; lane repairs and fix-up builders name no task and are left out of (4) and (5); and a run made while a window's
  builders still write reads (4) and (5) slightly high or low.
- **`check_ins`: early, then much later.** The GM asked for a measure after a couple of days or some number of tasks and again
  much later; 2 days or 25 landed tasks and 7 days or 100 are the session's reading of those words, GUESSes no source sizes.
  Each check-in runs `five_figures` and keeps or puts back the knob; only the second, over the longer window, moves the label,
  since a two-day sample is too thin to call the setting measured.
- **`kind_tagged`: a ratio read by category.** Some kinds of task are expected to leave little behind and others much, so the GM
  asked that follow-ups be judged by category, the overall number still read. The GM asked the tag set at filing, on every box,
  so the check sits in `make task-add`, the filing's command; why at filing and not at landing, and why no check
  reaches a box written by hand or in a change's diff, no source says. Such a box still counts as a follow-up under its
  parent's kind, and its own change lands `untagged`. The kinds are few on purpose, five crossed with two domains, the
  tooling's rates read apart from the map engine's. A `FOLD_INTO=` note has no line of its own to tag, and a carried finding
  names the change it came from and rolls up to that change's kind. Instead of a refused filing: give `make task-add ...
  KIND=<kind>/<domain>`, or write the tag in the title.
- **`follow_ups_by_kind`: a follow-up counts against the change that shook it out.** The question is what kind of change leaves
  work behind, so a box a change's diff adds and a finding on it carried as a task count under that change's kind, never their
  own; a follow-up's own tag counts its own follow-ups when it lands in turn. A change's kind is the first of its tasks carrying
  a well-formed tag. The expected rates - `structural` 1.5 high but falling fast, `mechanism` 0.8 falling as it is first used,
  `local` 0.1 and `docs` 0.1 near zero, `speed` 0.4 the next cost found - are GUESSes, `structural` and `local` from the GM's
  words, `mechanism`, `speed` and `docs` the session's, beside the baseline's 0.62 over every kind, retuned at the check-ins
  from each kind's measured mean. The run-list limits each kind sets are `BUILDER_SCHEDULING_POLICY`'s.
