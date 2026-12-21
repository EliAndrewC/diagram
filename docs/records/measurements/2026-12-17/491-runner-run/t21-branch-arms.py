# 491 T21: each decider file's branch arms from a cargo llvm-cov --branch --json report (argv[1]), merged over instantiations by
# (line, column): an arm is reached where any instantiation reached it. Prints file, arms reached of all, lines, and each missed arm.
import json,collections,sys
d=json.load(open(sys.argv[1]))
want=['fixup_carry/onto.rs','fixup_carry/conflicts.rs','fixup_carry/stands.rs','run/snapshot/red/onto.rs','run/snapshot/red/candidate/step.rs','run/snapshot/red/bisect/gate.rs','run/snapshot/red/hunks.rs','run/snapshot/recheck/step.rs','run/snapshot/recheck.rs','run/fixup/head/step.rs','run/repeat.rs','run/snapshot/out.rs','eject_ask.rs']
for f in d['data'][0]['files']:
    n=f['filename']; k=n.split('lane_batch/src/')[-1]
    if k not in want: continue
    m=collections.defaultdict(lambda:[0,0])
    for b in f['branches']:
        m[(b[0],b[1])][0]+=b[4]; m[(b[0],b[1])][1]+=b[5]
    arms=2*len(m); hit=sum((t>0)+(fa>0) for t,fa in m.values())
    s=f['summary']
    miss=['%d:%d %s'%(l,c,'true' if t==0 else 'false') for (l,c),(t,fa) in sorted(m.items()) if t==0 or fa==0]
    print('%s\tarms %d/%d\tlines %d/%d\t%s'%(k,hit,arms,s['lines']['covered'],s['lines']['count'],'; '.join(miss)))
