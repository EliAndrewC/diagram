#!/usr/bin/env bash
# 494 T40: every timed pass, one after another, two samples each; stops at the first that fails
W=$1
for p in clean1 clean2 sharedt1 sharedt2 guardt1 guardt2 settle1 sharedws1 sharedws2; do { [ "$(( $(date +%s) - ${L7R_WAIT_T0:=$(date +%s)} ))" -ge 5400 ] && { echo "WAIT TIMED OUT after 90 min (no-poll ceiling): what this waited for never came - look at the producer, and wait again if it is still working"; exit 4; }; }; "$W/run.sh" "$W" $p || { echo "FAILED $p" >> "$W/runs.txt"; exit 1; }; done
echo ALL-DONE >> "$W/runs.txt"
