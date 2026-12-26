#!/bin/bash
# usage: t579-cycle.sh <file relative to crates/> <fn line regex> <tag> : three iterations, a body edit before EACH timed call, the order rotating
S=/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/t579
F=$S/t579-copy/rust/gate/crates/$1; tag=$3
export CLIPPY_ARGS_SET="-D__CLIPPY_HACKERY__warnings__CLIPPY_HACKERY__" JOBS=6
n=${N0:-100}
edit(){ n=$((n+1)); sed -i '/t579-mark/d' $F; sed -i "0,/$2/s//&\n    std::hint::black_box($n); \/\/ t579-mark/" $F; }
orders=("plain wrap clippy" "wrap clippy plain" "clippy plain wrap")
for i in 0 1 2; do
  for m in ${orders[$i]}; do
    edit "$2" "$2"
    case $m in
      plain) ./t579-step.sh $tag-$i-plain plain;;
      wrap) ./t579-step.sh $tag-$i-wrap wrap;;
      clippy) ./t579-step.sh $tag-$i-clippy1 clippy1; ./t579-step.sh $tag-$i-clippy2 clippy2;;
    esac
  done
done
sed -i '/t579-mark/d' $F
