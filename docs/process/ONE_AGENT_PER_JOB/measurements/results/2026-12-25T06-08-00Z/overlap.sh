# overlap.sh <out>: a line for each spec-cycle run - its session, feature, first and last times, id - sorted
# each spec-cycle transcript: session dir, feature of its first line, first and last timestamps
for m in $(grep -l '"agentType":"spec-cycle"' /home/agent/.claude/projects/*/*/subagents/agent-*.meta.json); do t=${m%.meta.json}.jsonl; [ -f "$t" ] || continue
f=$(head -n1 "$t" | jq -r '.message.content|if type=="string" then . else .[0].text end' | grep -oE 'FEATURE=[0-9]+|[Ff]eature [0-9]+|specs/(open/features/)?[0-9]+' | head -1 | grep -oE '[0-9]+$')
a=$(head -n1 "$t" | jq -r .timestamp); b=$(tail -n1 "$t" | jq -r .timestamp); echo "$(dirname $m) ${f:-none} $a $b $(basename $t .jsonl)"; done | sort -k1,1 -k2,2 -k3,3 > "$1"
