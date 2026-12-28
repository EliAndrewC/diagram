#!/bin/bash
# trial.sh <prompt file> <out dir> <model> <run number>: one reading by the agent file of this tree; a line a verdict
f="$2/$3-$4.json"
claude -p --agent builder-step-check --model "$3" --output-format json --permission-mode bypassPermissions --settings '{"disableAllHooks": true}' "$(cat "$1")" < /dev/null > "$f" 2>&1
jq -r '.result' "$f" | grep -E '^[*#` ]*(ADOPT|REFUSE) ' | sed "s/^/$3 $4 /"
