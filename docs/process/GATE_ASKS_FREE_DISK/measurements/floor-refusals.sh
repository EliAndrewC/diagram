#!/bin/sh
# How often the disk floor stopped a gate of the lane, how often a gate ran out of space all the same, how often the floor's escape
# was taken, and the space free now.
# Run in the container from the repository's root: sh floor-refusals.sh <YYYY-MM-DD, the day the escapes are counted from>
logs="$(git rev-parse --path-format=absolute --git-common-dir)/l7r-lane/attempts"
said="REFUSED: .* free on the build cache's disk, below the"
find "$logs" -name '*.log' | awk 'END { print "attempt logs kept\t" NR }'
find "$logs" -name '*.log' -printf '%TY-%Tm-%Td\n' | sort | awk 'NR == 1 { print "oldest of them\t" $0 }'
find "$logs" -name '*.log' -exec grep -l "$said" {} + | awk 'END { print "refused at the floor\t" NR }'
find "$logs" -name '*.log' -exec grep -l "$said" {} + | sed 's|.*/||; s|-[0-9]*\.log$||' | sort | uniq -c |
  awk '{ print "refused in " $2 "\t" $1 }'
find "$logs" -name '*.log' -exec grep -l 'No space left on device' {} + | awk 'END { print "ran out of space\t" NR }'
make -s guard-log EVENT=escaped SINCE="$1" | grep -c 'escaped/disk-ok' | awk '{ print "DISK_OK taken\t" $1 }'
df -B1 --output=avail "$HOME/.cache/l7r-cargo-target" | awk 'NR == 2 { printf "GB free now\t%.1f\n", $1 / 1e9 }'
