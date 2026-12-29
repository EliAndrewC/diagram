#!/bin/bash
# trial.sh <dir of the cases> <effort> [case...]: each past repair mended once by Sonnet with files alone, one at a time; reply and price in <effort>-<case>.json
d="$1"; e="$2"; shift 2
for c in "$@"; do rm -rf "$d/$e/$c"; mkdir -p "$d/$e"; cp -r "$d/$c" "$d/$e/$c"; done
printf '%s\n' "$@" | xargs -P 1 -I{} sh -c '
  cd "'"$d/$e"'/{}" && timeout 2400 claude -p "You are a builder that mends a red. The checks of this copy of our code are red: their output is in RED.txt. This directory is all you may read, and you cannot run anything: work by reading and editing files.
Find why each named test fails, and mend it at its cause. Where the test, its fixture or its list is out of date with what the code is now meant to do, mend that. Where the red shows broken behavior, so that code outside tests and fixtures must change what it does, change NOTHING: another builder takes it. Never make a test pass by asking less of it.
Your last message: first line MENDED or BROKEN BEHAVIOR; then the cause and what you changed, in at most 8 lines." \
    --model sonnet --effort '"$e"' --tools "Read,Grep,Glob,Edit,Write" --setting-sources user --output-format json --permission-mode bypassPermissions --strict-mcp-config < /dev/null > "'"$d"'/'"$e"'-{}.json" 2> "'"$d"'/'"$e"'-{}.err"'
