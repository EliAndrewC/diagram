#!/usr/bin/env bash
# The landing attempts stopped by a claims refusal, by the stop's opening, and whether a gate phase ran before it.
J="${1:?the attempts directory}"
row() { # label, fixed string
  local n=0 ran=0 f
  while read -r f; do
    n=$((n + 1))
    grep -qE '== (static|rust|hooks|done|cover)|rust-checks:' "$f" && ran=$((ran + 1))
  done < <(grep -rlF --include='*.log' "$2" "$J")
  printf '%s\t%s\t%s\n' "$1" "$n" "$ran"
}
printf 'stop\tlogs\tlogs_with_a_gate_step\n'
printf 'all logs\t%s\t-\n' "$(find "$J" -name '*.log' | wc -l)"
row 'owed, none in flight' 'a claim is owed a check and none is in flight'
row 'introduced' 'refuses on a finding no check in flight can cure'
row 'unported' 'refuses on a claim whose unit was deleted unported'
row 'after the gate, no wait can cure' 'claims round refuses and waiting cannot cure it'
row 'the wait run out' 'claims round did not finish in'
row 'refused before anything ran (any reason)' 'refused before anything ran'
