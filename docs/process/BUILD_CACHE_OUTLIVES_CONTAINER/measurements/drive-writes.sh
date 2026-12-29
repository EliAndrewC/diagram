#!/usr/bin/env bash
# The rule: `outside_by_setting`.
# drive-writes.sh [<seconds>]: what each drive was asked to write, from /proc/diskstats: MB, MB a second, the wait of a write and the time busy.
# With <seconds>, over that long from now; then what of it is in files, by place: the size of each file changed in the stretch and still there
# at its end, and the five folders with the most of it. A file of several names (hard links) counts once, by the first
# found; one written twice counts once, one removed not at all, and a log its whole size for a line added, so a place's share is read against the others', not the drive's sum. The trees are left out; reading the git folder's
# files takes minutes where nobody has read them lately.
# With none, since the machine started (for the external drive, since it was plugged in), with the TB a day the first two come to.
# The laptop's drive holds the image, so its figures hold the image's too.
set -euo pipefail
span=${1:-0}
cache=$HOME/.cache common=$(git rev-parse --path-format=absolute --git-common-dir) out=/ext/builds
declare -A drive=([image]=$cache/l7r-cargo-target [laptop]=$HOME/.claude [external]=$out)
[ -e "$out/.l7r-drive-present" ] || unset 'drive[external]'
# read_drive <name>: writes, sectors written, milliseconds waited, milliseconds busy
read_drive() { awk -v d="$(basename "$(findmnt -no SOURCE -T "${drive[$1]}" | sed 's/\[.*//')")" '$3 == d {print $8, $10, $11, $13}' /proc/diskstats; }
stamp=$(mktemp); trap 'rm -f "$stamp"' EXIT
declare -A was
for d in "${!drive[@]}"; do was[$d]="0 0 0 0"; done
secs=$(cut -d. -f1 /proc/uptime)
if [ "$span" -gt 0 ]; then
  for d in "${!drive[@]}"; do was[$d]=$(read_drive "$d"); done
  secs=$span; sleep "$span"
fi
for d in image laptop external; do
  [ -n "${drive[$d]:-}" ] || { echo "external: not there"; continue; }
  echo "${was[$d]} $(read_drive "$d")" | awk -v d=$d -v s="$secs" -v whole="$((span == 0))" '{
    mb = ($6 - $2) * 512 / 1e6; n = $5 - $1
    printf "%s\t%.0f MB written", d, mb
    if (!whole) printf ", %.1f MB/s, busy %.0f%%", mb / s, ($8 - $4) / s / 10
    else if (d != "external") printf ", %.2f TB a day over %.1f days", mb / 1e6 / (s / 86400), s / 86400
    printf ", a write waited %.1f ms\n", n ? ($7 - $3) / n : 0 }'
done
[ "$span" -gt 0 ] || exit 0
# in_files <words> <folder>...: the MB in files changed since the stamp
in_files() {
  local said=$1; shift
  { find -H "$@" -xdev -type f -newer "$stamp" -printf '%s %H/%P %i\n' 2>/dev/null || true; } | awk -v w="$said" -v at="$cache/l7r-cargo-target/" '
    seen[$NF]++ { next }
    { s += $1; n++; p = $2
      if (index(p, at) == 1) p = substr(p, length(at) + 1); else sub(/^.*\/(\.git|l7r-tools|l7r-sccache|tmp)\//, "", p)
      sub(/\/.*/, "", p); by[p] += $1 }
    END { printf "  %s\t%.0f MB in %d files", w, s / 1e6, n
      for (k = 0; k < 5; k++) { top = ""; for (p in by) if (by[p] >= 1e6 && (top == "" || by[p] > by[top])) top = p
        if (top == "") break; printf "%s %s %.0f", k ? "," : ":", top, by[top] / 1e6; delete by[top] }
      print "" }'
}
inside=() outside=()
for d in "$cache"/l7r-cargo-target/b[0-9]*; do if [ -L "$d" ]; then outside+=("$d"); else inside+=("$d"); fi; done
echo "in files, over the stretch:"
[ ${#inside[@]} -eq 0 ] || in_files "image: builders' build folders" "${inside[@]}"
mapfile -t rest < <(find "$cache/l7r-cargo-target" -mindepth 1 -maxdepth 1 -type d ! -name 'b[0-9]*')
in_files "image: every other build folder" "${rest[@]}"
in_files "image: tool builds" "$cache/l7r-tools"
[ ! -d "$out/l7r-tools" ] || in_files "external: the tools' targets" "$out/l7r-tools"
in_files "image: git and its logs" "$common"
in_files "laptop: sccache" "$cache/l7r-sccache"
in_files "laptop: /tmp" /tmp
[ ${#outside[@]} -eq 0 ] || in_files "external: builders' build folders" "${outside[@]}"
