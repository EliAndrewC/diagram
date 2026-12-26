#!/bin/bash
a=$EPOCHREALTIME; TIMEFORMAT='%U %S'; { time /usr/bin/git "$@" 2>&3; } 3>&2 2>/tmp/511-t56-gt.$$; r=$?; b=$EPOCHREALTIME
echo "$a $b $(tr ' ' '+' < /tmp/511-t56-gt.$$) $*" >> /tmp/511-t56-git.log; rm -f /tmp/511-t56-gt.$$; exit $r
