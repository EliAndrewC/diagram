import glob,re,statistics as st,os,time,sys
# tests that reach the change, a run: the lines builder-checks printed, read from the transcripts of the day, each tool result once
pat=re.compile(r'rust-checks: test on (\S+): (?:(\d+) of (\d+) test\(s\) reach|(whole) - |none of its (\d+))')
seen=set(); runs=[]
for f in glob.glob('/home/agent/.claude/projects/**/*.jsonl',recursive=True):
    if os.path.getmtime(f)<time.time()-float(sys.argv[1])*3600: continue
    for l in open(f,errors='replace'):
        if 'rust-checks: test on ' not in l or '"tool_result"' not in l: continue
        got=tuple(sorted(set(m for m in pat.findall(l))))
        if not got or (f,got) in seen: continue
        seen.add((f,got)); runs.append(got)
q=lambda v:(len(v),'p10 %.0f median %.0f p90 %.0f'%(st.quantiles(v,n=10)[0],st.median(v),st.quantiles(v,n=10)[8]))
print('runs',len(runs),'crates a run',q([len(r) for r in runs]))
print('tests picked a run (no whole crate)',q([sum(int(x[1] or 0) for x in r) for r in runs if not any(x[3] for x in r)]))
print('picked a crate',q([int(x[1]) for r in runs for x in r if x[1]]),'of',q([int(x[2]) for r in runs for x in r if x[1]]))
print('whole crates',sum(1 for r in runs for x in r if x[3]),'compiled alone',sum(1 for r in runs for x in r if x[4]))
