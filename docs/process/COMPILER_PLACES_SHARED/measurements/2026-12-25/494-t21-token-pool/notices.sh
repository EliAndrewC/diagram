#!/bin/bash
# memguard's own notices to the session it killed, one line a kill, from memwatch's folder (kept from 2026-12-19T20:58Z on 2026-12-25)
cd ~/.claude/memwatch || exit 1
for f in $(ls -tr events/*.mine.txt); do
  s=$(tr '\n' ' ' < "$f")
  case "$s" in *KILLED*) echo "$(date -u -d "@$(stat -c %Y "$f")" +%FT%RZ) ${s:0:330}";; esac
done
