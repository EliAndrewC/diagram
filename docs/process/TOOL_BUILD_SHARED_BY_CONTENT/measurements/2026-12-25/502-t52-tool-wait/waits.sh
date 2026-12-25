#!/bin/bash
# usage: measure.sh <from> <to>   (UTC, half-open window on the promoted / rebuilt / lock line's own time)
J=${LANE:-/diagram/.git/l7r-lane/lane.jsonl}
grep -E '"event":"(promoted|snapshot|rebuilt|lock-wait|lock-waited)"' "$J" | jq -c 'select(.tier=="check")' | jq -s --arg a "$1" --arg b "$2" '
 def t: fromdateiso8601;
 def pct(p): sort | if length==0 then null else .[((length*p|ceil)-1)] end;
 def med: sort | length as $n | if $n==0 then null elif $n%2==1 then .[($n/2|floor)] else (.[$n/2-1]+.[$n/2])/2 end;
 def s: {n:length, median:med, p90:pct(0.9), max:max, over60:(map(select(.>60))|length), over300:(map(select(.>300))|length), sum:(add)};
 . as $all
 | [range(0;length) as $i | $all[$i] | select(.event=="promoted" and .utc>=$a and .utc<$b)
    | (first($all[$i+1:][]|select(.event=="snapshot" or .event=="promoted"))) as $n
    | {p:.utc,id:.id,n:$n.event,nutc:$n.utc,s:(if $n then ($n.utc|t)-(.utc|t) else null end)}] as $w
 | [ $all[]|select(.event=="rebuilt" and .utc>=$a and .utc<$b)] as $r
 | {waits:($w|map(select(.n=="snapshot").s)|s), unpaired:($w|map(select(.n!="snapshot"))|length),
    top:($w|sort_by(-(.s//0))|.[:8]),
    rebuilt:($r|map(.seconds)|s), rebuilt_failed:($r|map(select(.ok|not))|length), rebuilt_top:($r|sort_by(-.seconds)|.[:6]|map([.utc,.seconds,.ok])),
    lockwait:([$all[]|select(.event=="lock-wait" and .utc>=$a and .utc<$b)]|{n:length, by:(group_by(.lock)|map([.[0].lock,length]))}),
    lockwaited:([$all[]|select(.event=="lock-waited" and .utc>=$a and .utc<$b)]|{all:(map(.seconds)|s), tools:(map(select(.lock|test("l7r-tools"))|[.utc,.lock,.seconds]))})}'
