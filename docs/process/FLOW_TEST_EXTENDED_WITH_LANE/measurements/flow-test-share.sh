#!/usr/bin/env bash
# The commits headed by a task id, no merge, that change a line of code, comments aside, outside the tests of the crates that carry the
# lane's steps, by UTC month, and how many of them change the flow test too.
# Run: bash flow-test-share.sh <since, ISO UTC> <until, ISO UTC> [<ref, develop>] [LIST=1 names those without]
set -euo pipefail
export TZ=UTC
git log "${3:-develop}" --no-merges --since="$1" --until="$2" --date=format-local:%Y-%m -p -U0 --no-renames --format='@@C %h %cd %s' -- \
  'rust/gate/crates/land*/src/*' 'rust/gate/crates/lane*/src/*' 'rust/gate/crates/task_tick/src/*' \
  | awk -v list="${LIST:-}" '
    function done_one() { if (c != "" && code) { n[m]++; if (flow) w[m]++; else if (list) print "without\t" c "\t" s } }
    /^@@C / { done_one(); c=$2; m=$3; code=0; flow=0; s=$0; sub(/^@@C [^ ]+ [^ ]+ /,"",s); if (s !~ /^[0-9][0-9][0-9] T[0-9]/) c=""; next }
    /^diff --git / { f=$NF; isflow=(f ~ /\/lane(_flow)?\/src\/flow\//); test=(f ~ /\/tests?\// || f ~ /tests\.rs$/ || f !~ /\.rs$/); if (isflow && f ~ /\.rs$/) flow=1; next }
    /^(\+\+\+|---)/ { next }
    /^[+-]/ { if (!isflow && !test) { l=substr($0,2); gsub(/^[ \t]+/,"",l); if (l != "" && l !~ /^\/\//) code=1 } }
    END { done_one(); for (k in n) print k "\t" n[k] "\t" w[k]+0 }' | sort
