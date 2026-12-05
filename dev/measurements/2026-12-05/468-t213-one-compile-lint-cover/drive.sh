#!/usr/bin/env bash
S=${S:-<scratch dir>}; T=/diagram/.worktrees/b2/rust/target/468-t213; G="gate gate/crates/arbiter gate/crates/archive gate/crates/author gate/crates/bundle gate/crates/checks gate/crates/ci gate/crates/claims gate/crates/cohort gate/crates/core gate/crates/diffrun gate/crates/downloads gate/crates/land gate/crates/lane gate/crates/measure gate/crates/owed gate/crates/pages gate/crates/plan gate/crates/pool gate/crates/record gate/crates/registry gate/crates/research gate/crates/reviews gate/crates/rustc gate/crates/semantic gate/crates/task gate/crates/tree gate/crates/trials gate/crates/uncited  browser embed mode_a"
cd /diagram/.worktrees/b2
for r in 1 2 3; do vs="cover bothwarn lint rest"; [ $r = 1 ] && vs="bothwarn lint rest"; for v in $vs; do
  rm -rf $T/cost-$v
  echo "load $(cut -d' ' -f1-3 /proc/loadavg) r$r $v cold" >> $S/468-t213-out/drive.log
  bash $S/468-t213-run.sh $v $T/cost-$v $S/468-t213-out/cost-$v-cold-$r $G | tail -1 | sed "s/^/r$r cold /" >> $S/468-t213-out/drive.log
  touch /diagram/.worktrees/b2/rust/gate/crates/core/src/lib.rs
  echo "load $(cut -d' ' -f1-3 /proc/loadavg) r$r $v warm" >> $S/468-t213-out/drive.log
  bash $S/468-t213-run.sh $v $T/cost-$v $S/468-t213-out/cost-$v-warm-$r $G | tail -1 | sed "s/^/r$r warm /" >> $S/468-t213-out/drive.log
done; done
echo DONE >> $S/468-t213-out/drive.log
