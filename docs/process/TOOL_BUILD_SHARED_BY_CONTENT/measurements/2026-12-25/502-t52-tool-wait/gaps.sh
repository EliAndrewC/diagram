#!/bin/bash
# usage: gaps.sh <from> <to>: each promoted -> next snapshot wait split by what the log shows inside it
J=${LANE:-/diagram/.git/l7r-lane/lane.jsonl}
grep -E '"event":"(promoted|snapshot|rebuilt|run|recheck|stop|start)"' "$J" | jq -c 'select(.tier=="check")|{utc,event,id,seconds}' | jq -s -c --arg a "$1" --arg b "$2" '
 def t: fromdateiso8601;
 def med: sort | length as $n | if $n==0 then null elif $n%2==1 then .[($n/2|floor)] else (.[$n/2-1]+.[$n/2])/2 end;
 def s: {n:length, median:med, p90:(sort|if length==0 then null else .[((length*0.9|ceil)-1)] end), max:max, sum:(add//0)};
 . as $l | [range(0;length) as $i | select($l[$i].event=="promoted" and $l[$i].utc>=$a and $l[$i].utc<$b)
  | first(range($i+1;length)|select($l[.].event=="snapshot" or $l[.].event=="promoted")) as $k
  | $l[$i+1:$k] as $in
  | {p:$l[$i].utc, to:$l[$k].event, s:(($l[$k].utc|t)-($l[$i].utc|t)),
     tier_ran:($in|any(.event=="run" or .event=="recheck")),
     build:($in|map(select(.event=="rebuilt").seconds)|add//0),
     restart:([range(0;($in|length)) as $x|select($in[$x].event=="stop")|first($in[$x+1:][]|select(.event=="start")) as $st|($st.utc|t)-($in[$x].utc|t)]|add//0)}]
 | {all_snap:(map(select(.to=="snapshot").s)|s), tier_still_ran:(map(select(.to=="snapshot" and .tier_ran).s)|s),
    idle:(map(select(.to=="snapshot" and (.tier_ran|not)).s)|s),
    build_in_idle:(map(select(.to=="snapshot" and (.tier_ran|not)).build)|s), restart:(map(select(.to=="snapshot" and (.tier_ran|not)).restart)|s),
    top_idle:(map(select(.to=="snapshot" and (.tier_ran|not)))|sort_by(-.s)|.[:7]|map([.p,.s,.build,.restart]))}'
