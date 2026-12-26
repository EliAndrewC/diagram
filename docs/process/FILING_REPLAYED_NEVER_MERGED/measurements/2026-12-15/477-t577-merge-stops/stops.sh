#!/usr/bin/env bash
# 477 T577: every merge stop over a window, read-only - the method of results.md beside this file. It reads every session
# transcript under ~/.claude/projects/-diagram* (the coordinator's, its sub-agents', the pool trees' builders, the runner's
# headless builders) and prints each tool result holding a stop - file-staged's STOPPED line, a hand-in's conflict STOPPED line, a
# hand-in's NOT VERIFIED line, git's own CONFLICT line, the conflict-marker guard's refusal - with its time, its transcript and
# the command that met it; then the lane log's merge stops (take-main conflicts, the runner's handout refusals on a sync merge,
# the repairs an eject's revert or a take-main opened). Each transcript line is parsed alone (jq -R, try fromjson), as one
# unparsable line ended a whole-file jq read of the coordinator's transcript and dropped all but 18 of its 792 tool calls.
# Source reads that print the messages' own text (a grep of file_staged.rs, a guard-test listing) are left in: results.md drops
# them by hand, by their command.
# Run: A=<ISO UTC> B=<ISO UTC> bash stops.sh   (from any tree of the repo; minutes on a day's ~380 transcripts)
set -euo pipefail
A=${A:?start, ISO UTC}; B=${B:?end, ISO UTC}
TOP=$(git rev-parse --show-toplevel)
LANE=$(cd "$TOP" && cd "$(git rev-parse --git-common-dir)" && pwd)/l7r-lane
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
find "$HOME"/.claude/projects/-diagram* -name '*.jsonl' -newermt "${A%%T*}" > "$TMP/files"
while read -r f; do
  jq -R -r --arg f "$f" --arg a "$A" --arg b "$B" 'try fromjson catch empty
    | select((.timestamp // "") >= $a and .timestamp < $b) | .timestamp as $t
    | (.message.content? // empty) | if type == "array" then .[] else empty end
    | if .type == "tool_use" then [$f, $t, "USE", .id, ((.input.command // .input.prompt // "") | tostring | gsub("\n"; " "))] | @tsv
      elif .type == "tool_result" then [$f, $t, "RES", .tool_use_id, ((.content | if type == "array" then map(.text? // "") | join(" ")
        else tostring end) | gsub("\n"; " "))] | @tsv
      else empty end' "$f"
done < "$TMP/files" > "$TMP/events"
echo "-- transcripts: $(wc -l < "$TMP/files") read, the stops in their tool results"
awk -F'\t' '$3 == "USE" { cmd[$4] = substr($5, 1, 100) }
  $3 == "RES" { s = $5; out = ""
    while (match(s, /(file-staged|hand-in): STOPPED[^\\]{0,240}|NOT VERIFIED - nothing committed[^\\]{0,200}|CONFLICT \([^)]*\): Merge conflict in [^ \\]*|would stage a file that still carries a merge conflict/) > 0) {
      out = out "\n    " substr(s, RSTART, RLENGTH); s = substr(s, RSTART + RLENGTH) }
    if (out != "") { n = split($1, p, "/"); print $2 "  " p[n - 1] "/" p[n] "\n    $ " cmd[$4] out } }' "$TMP/events" | sort
echo "-- the lane log: take-main conflicts and the runner's refusals on a merge"
jq -r --arg a "$A" --arg b "$B" 'select(.utc >= $a and .utc < $b)
  | select((.event == "take-main" and .conflict != null)
      or (.move == "run-refused" and ((.said // "") | test("sync merge|stops on|NOT VERIFIED"))))
  | [.utc, .event, (.move // ""), (.task // ""), ((.conflict // .said) | tostring | .[0:300])] | @tsv' "$LANE/lane.jsonl"
echo "-- the lane's integrate repairs (a take-main's merge or an eject's revert that stopped)"
jq -r --arg a "$A" --arg b "$B" 'select(.utc >= $a and .utc < $b and .kind == "integrate")
  | [.utc, .repair, .why, (.units | join("; ") | .[0:200])] | @tsv' "$LANE/repairs.jsonl"
