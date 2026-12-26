#!/bin/bash
# Does the cache keep a library that is read, or drop it for its age? Run: last-use-trial.sh <sccache> <rustc> <empty scratch dir>
# Three libraries stored, the first read again, a fourth stored at a limit that holds three. With MOVE=1 an entry read since it was
# written is first given the time of that read, as promotion does. The last line's hits say whether the first library stood.
S=$1 R=$2 D=$3
mkdir -p "$D/o" && cd "$D" || exit 1
export SCCACHE_DIR=$D/c SCCACHE_SERVER_UDS=$D/s SCCACHE_CLIENT_SIDE=1 SCCACHE_CACHE_SIZE=10G
for n in aa bb cc dd; do awk -v s="$n" 'BEGIN{srand(length(s) + index("abcd", substr(s, 1, 1))); printf "pub static X:[u8;60000]=["; for (i = 0; i < 60000; i++) printf "%d,", rand() * 256; print "];"}' > $n.rs; done
store() { "$S" "$R" --crate-name "$1" --crate-type lib --emit=dep-info,metadata,link --out-dir o "$1.rs"; sleep 1.1; }
start() { "$S" --start-server > /dev/null 2>&1; }
stop() { "$S" --show-stats | grep -E "^Cache (hits|misses) +[0-9]"; "$S" --stop-server > /dev/null 2>&1; }
start; store aa; store bb; store cc; store aa; stop
[ -z "$MOVE" ] || for f in c/?/?/*; do [ "$(stat -c %X "$f")" -le "$(stat -c %Y "$f")" ] || touch -m -d "@$(stat -c %X "$f")" "$f"; done
SCCACHE_CACHE_SIZE=$(($(cat c/?/?/* | wc -c) + 20000)); export SCCACHE_CACHE_SIZE
start; store dd; stop
start; store aa; stop
