#!/bin/bash
# TASK_TICK_BRANCH's measurement: of the last N task hand-ins on develop's first parent, those whose own commit ticks
# their own task's box; and in the same span, the tick commits of their own (make tick's, the promotion's, main's).
set -u
N=${N:-50}
R=${R:-develop}
log=$(git log "$R" --first-parent --no-merges --format='%H %cI %s' | grep -E '^[0-9a-f]+ [^ ]+ [0-9]+ T[0-9]+[a-z]?: ' | head -n "$N")
first=$(printf '%s\n' "$log" | tail -1 | cut -d' ' -f2)
carried=0; not=0; open=0
while read -r h t f task rest; do
  task=${task%:}
  if git show --format= -U0 "$h" -- "specs/${f}-*" | grep -qE "^\+ *- \[[xX]\] ${task}( |$)"; then
    carried=$((carried+1))
  else
    if git show -s --format=%b "$h" | grep -qE "^Leaves open: .*\b${task}\b"; then
      open=$((open+1)); echo "left open by its message: ${h:0:10} $t $f $task"
    else
      not=$((not+1)); echo "not carried: ${h:0:10} $t $f $task"
    fi
  fi
done <<<"$log"
echo "window: the last $N task hand-ins on $R, since $first"
echo "hand-ins carrying their own tick: $carried"
echo "hand-ins left open by their message (Leaves open:): $open"
echo "hand-ins completing a task and not carrying its tick: $not"
span() { git log "$R" --first-parent --since="$first" --format='%s' | grep -cE "$1"; }
echo "make tick commits in the span: $(span 'ticked \(make tick\)')"
echo "promotion tick commits in the span: $(span 'ticked \(promoted onto develop')"
echo "main tick commits in the span: $(git log main --first-parent --since="$first" --format='%s' | grep -cE '^[0-9]+ T[0-9]+[a-z]? ticked \(')"
