#!/bin/bash
# usage: t575-prof.sh <exe> <runs> <burners> <outdir>
exe=$1; runs=$2; burners=$3; out=$4
PD=$(ls ~/.rustup/toolchains/1.87.0-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-profdata)
pids=()
for i in $(seq 1 $burners); do ( while :; do :; done ) & pids+=($!); done
trap 'kill "${pids[@]}" 2>/dev/null' EXIT
cat /proc/loadavg
red=0; corruptruns=0
for r in $(seq 1 $runs); do
  d=$out/run$r; rm -rf $d; mkdir -p $d/tmp
  ( cd /diagram/.clones/diagram-backlog-t269/rust/browser && TMPDIR=$d/tmp CARGO_MANIFEST_DIR=$PWD CARGO_PKG_NAME=l7r-browser LLVM_PROFILE_FILE="$d/rust-%p-%22m.profraw" timeout 300 $exe -q > $d/out.txt 2>&1 ); code=$?
  [ $code -ne 0 ] && red=$((red+1))
  bad=0; n=0
  for f in $d/*.profraw; do n=$((n+1)); $PD show "$f" >/dev/null 2>$d/err.txt || { bad=$((bad+1)); echo "  bad: $(basename $f) size=$(stat -c %s $f) $(head -c 200 $d/err.txt | tr '\n' ' ')"; }; done
  [ $bad -gt 0 ] && corruptruns=$((corruptruns+1))
  echo "run $r: code=$code profraws=$n corrupt=$bad $(tail -1 $d/out.txt)"
done
cat /proc/loadavg
echo "TOTAL runs=$runs test-red=$red runs-with-corrupt-profraw=$corruptruns burners=$burners"
