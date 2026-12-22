#!/usr/bin/env bash
# <worker> of 6: the store key of each program at each staging tip that moved rust/
n=$1; W=/tmp/501-t73-co$n; L=/diagram/.worktrees/b7/scripts/hooks/lib
mkdir -p $W; . $L/tool-source.sh; . $L/tool-store.sh; STORE_PLAIN=1
while read -r sha _; do
  GIT_INDEX_FILE=/tmp/501-t73-co$n.index git -C /diagram --work-tree=$W read-tree --reset -u $sha || continue
  for b in l7r-guard l7r-gate l7r-rust l7r-mode-a hamlet l7r-browser l7r-embed l7r-gate-{checks,rest,reviews,lane,land,task,measure}; do
    tool_store_hash $W $b && printf '%s\t%s\t%s\n' $sha $b $STORE_HASH
  done
done < <(awk "NR%6==$n" /tmp/501-t73-moved.txt) > /tmp/501-t73-keys.$n
rm -rf $W /tmp/501-t73-co$n.index
