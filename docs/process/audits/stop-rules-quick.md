---
kind: adopted
title: the Stop's promise rules go by readings kept beside the session and ask git of the files they can name alone
for: the GM no longer waits seconds for the promise check at the end of each answer (S1818)
measured: 2026-12-26
measurement: 691 Stops of the coordinating session in the day to 2026-12-26T02:40Z: the rows `escalation-hooks/promise` at a median of 1.57 s, p90 3.66, longest 27.45, 23.2 minutes in all
command: awk -F'\t' '$2=="Stop" && $5!="" && $3 ~ /^escalation-hooks\/(turn|detect|owed|standing|defer|estimate|underway|landing|unfiled)$/ {s[$1" "$5]+=$4} END {for (k in s) print s[k]}' ~/.claude/guard-log/stop-timing*.tsv | sort -n | awk '{a[NR]=$1} END {print NR, a[int((NR+1)/2)], a[int(NR*.9)], a[NR]}'
falsifier: the rules together at a median over 0.5 s or a tenth of the Stops over 1 s; or an owed item whose condition held and that neither a Stop nor a wake named
threshold: either figure over a week, or one such item (GUESS)
cost: a condition come true within a turn is named at the next Stop, or by the watchdog's wake, and not at that turn's end; no reading is added, since the one each prompt and Stop starts was made already
last-audited: never
cadence-days: 30
---

S1818. Code: `rust/guard/questions/src/guards/escalation_hooks/promise.rs`, `promise/unfiled.rs` and `owed/reads.rs` beside it, and
`rust/guard/shared/paths/src/coordinator.rs` (`PATHSPECS`). The rule is `stop_reads_kept` of STOP_HOOKS_TIME_BUDGET. The rest of a Stop's
time, its other guards and the other parts of `escalation-hooks`, is S1475's.
