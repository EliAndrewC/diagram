#!/usr/bin/env bash
# One edit's builds, crate by crate and joined, each arm under a wide slot and the machine's token pool, timed once the slot is held:
# ab.sh <out file>   (from the tree's root). The edit is a touch: cargo rebuilds the crate and what is built on it, no content moved.
out=$1; export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$HOME/.cache/l7r-cargo-target/${PWD##*/}"
. scripts/hooks/lib/build-slot.sh
G=rust/gate/crates
closure() { python3 -I - "$1" <<'PY'
import sys,glob,re
d={p.split('/')[-2]:set(re.findall(r'path = "\.\./(\w+)"',open(p).read())) for p in glob.glob('rust/gate/crates/*/Cargo.toml')}
got={sys.argv[1]}
while True:
    n=got|{c for c,x in d.items() if x&got}
    if n==got: break
    got=n
def depth(c,s=()): return 1+max((depth(x,s+(c,)) for x in d[c] if x in got and x!=c and x not in s),default=0)
print(*sorted(got,key=lambda c:(c!=sys.argv[1],c)))
PY
}
count() { python3 -I -c '
import sys,json
n=set()
for l in sys.stdin:
    try: v=json.loads(l)
    except ValueError: continue
    if v.get("reason")=="compiler-artifact" and v.get("fresh") is False: n.add((v["package_id"],v["target"]["name"],str(v["profile"])))
print(len(n))'; }
sampler() { local p=0 r=0 m n; while :; do m=$(awk '/^anon /{print $2}' /sys/fs/cgroup/memory.stat); n=$(pgrep -cx rustc); [ "$m" -gt "$p" ] && p=$m; [ "$n" -gt "$r" ] && r=$n; echo "$((p/1048576)) $r" > "$1"; sleep 2; done; }
arm() { # <each|joined> <test|check> <case> <touch> <crates...>
  local mode=$1 cmd=$2 name=$3 touch=$4 rc=0 t0 t1 c n=0 args=(); shift 4
  [ "$cmd" = test ] && args=(test --no-run --quiet --message-format=json) || args=(check --all-targets --quiet --message-format=json)
  [ "$touch" = - ] || touch $G/$touch/src/lib.rs
  : > "$out.json"; sampler "$out.mem" & local sp=$!
  local c0 c1 l0; l0=$(cut -d' ' -f1 /proc/loadavg); c0=$(cut -d' ' -f16,17 /proc/$$/stat); t0=$EPOCHREALTIME
  if [ $mode = each ]; then for c in "$@"; do cargo "${args[@]}" --manifest-path $G/$c/Cargo.toml >>"$out.json" 2>>"$out.err" || rc=1; done
  else for c in "$@"; do args+=(-p l7r_gate_$c); done; cargo "${args[@]}" --manifest-path $G/$1/Cargo.toml >>"$out.json" 2>>"$out.err" || rc=1; fi
  t1=$EPOCHREALTIME; kill $sp; wait $sp 2>/dev/null
  c1=$(cut -d' ' -f16,17 /proc/$$/stat)
  printf '%s %-6s %-5s %-6s crates %2d  %6.1f s  units %3s  rc %s  machine: MiB, rustc at peak %s  load %s cpu %s s\n' "$(date -u +%T)" $name $cmd $mode $# "$(python3 -c "print($t1-$t0)")" "$(count < "$out.json")" $rc "$(cat "$out.mem")" "$l0-$(cut -d' ' -f1 /proc/loadavg)" "$(python3 -c "a='$c0 $c1'.split();print(round((int(a[2])+int(a[3])-int(a[0])-int(a[1]))/100))")" | tee -a "$out"
}
pair() { # <case> <first> <second>: both arms under one hold, so they meet the same machine
  build_slot_take "${PWD##*/} (pid $$): 497 T67 measurement, a pair" "" "$PWD" t67-pair build 2>>"$out.err"
  for m in $2 $3; do arm $m test $1 $1 $(closure $1); done; build_slot_drop; }
build_slot_take "${PWD##*/} (pid $$): 497 T67 measurement, the warm-up" "" "$PWD" t67-warm build 2>>"$out.err"; arm joined test warm - $(closure plan) ; arm joined test warm - $(closure task); build_slot_drop
pair task each joined; pair plan joined each; pair task joined each; pair plan each joined
echo done >> "$out"
