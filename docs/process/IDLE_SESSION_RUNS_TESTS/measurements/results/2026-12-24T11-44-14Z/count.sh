#!/usr/bin/env bash
# The idle runs' records counted: per record its time, session, exit code, seconds, suspends and deferrals; then the totals.
store="$(git rev-parse --path-format=absolute --git-common-dir)/l7r-records/idle-log"
printf 'utc\tsession\trc\twall_s\tsuspends\tdeferrals\tskipped\taborted\n'
jq -r '[.utc, .session, .rc, .wall_s, .suspends, .deferrals, (.skipped // "-"), (.aborted // "-")] | @tsv' "$store"/*.json
jq -rs '"total\t\(length)\ngreen\t\(map(select(.rc == 0)) | length)\nred\t\(map(select(.rc > 0)) | length)\naborted\t\(map(select(.aborted)) | length)\nskipped\t\(map(select(.skipped)) | length)\nunder_10_s\t\(map(select(.wall_s < 10)) | length)\nsuspends\t\(map(.suspends) | add)\ndeferrals\t\(map(.deferrals) | add)"' "$store"/*.json
