#!/bin/sh
# The approval guard's refusals kept in the guard log, by day, then the specs numbered 377 or above by the approval line they carry.
# Run from the repository's root: sh count.sh
make -s guard-log GUARD=feature-approval | grep 'blocked/unapproved-feature' | cut -c1-10 | sort | uniq -c | awk -v OFS='\t' '{print "refused", $2, $1}'
for d in specs/[0-9]*-*/; do
  n=${d#specs/}; n=${n%%-*}
  [ "$n" -ge 377 ] && [ -f "$d/spec.md" ] || continue
  if grep -qE '^\*\*Approved\*\*: overflow of [0-9]{3,} ' "$d/spec.md"; then echo overflow
  elif grep -qE '^\*\*Approved\*\*: the GM, [0-9-]{10}, ".+"' "$d/spec.md"; then echo quoted
  else echo no-line; fi
done | sort | uniq -c | awk -v OFS='\t' '{print "specs", $2, $1}'
