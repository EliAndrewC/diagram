# S157: base cut by its users, below what they name; and the one-name dependencies; alone and together
import sys,os
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import replay as R; from replay import *
from search import knots, close
sys.setrecursionlimit(9999); g0=R.graph
def main():
    w=World(sys.argv[1],sys.argv[2],sys.argv[3],sys.argv[4]); base=replay(w,{}); B='l7r_base'; ks,down=knots(w,B)
    of={f:i for i,k in enumerate(ks) for f in k}
    tot=sum(b['min'] for b in w.B); print(len(w.B),'builds',round(tot),'min')
    def need(us):
        s={g for (c,f),r in w.refs.items() if c in us and not is_test(f) for a,g,i in r if a==B and g in of}
        return {f for i in close({of[f] for f in s},down) for f in ks[i]},s
    def go(name,cut,drop=(),show=()):
        def g(w_,c):
            x=g0(w_,c)
            for a,b in drop: x[1][a]=x[1][a]-{b}
            return x
        R.graph=g; r=replay(w,cut); R.graph=g0; v,d=saved(w,base,r)
        mv=sum(w.lib[c,f] for c,p in cut.items() for fs in p.values() for f in fs)
        print(f"{name}: {v:.0f} min ({100*v/tot:.2f}%), crate builds {sum(x[1] for x in base)-sum(x[1] for x in r)}, lines moved {mv}, by day",{k:round(z) for k,z in sorted(d.items())},flush=True)
    N={}
    for us in (['l7r_tree_walk'],['l7r_tree_walk','l7r_lane_facts'],['l7r_tree_walk','l7r_records'],['l7r_records','l7r_tree_walk','l7r_lane_facts','l7r_check_rounds']):
        fs,named=need(us); k='+'.join(us).replace('l7r_',''); N[k]=fs
        print(k,'names',len(named),'needs',len(fs),'of',len(of),sum(w.lib[B,f] for f in fs),'lines:',' '.join(sorted(fs)) if len(fs)<40 else '')
        go(f'base: what {k} needs, below',{B:{B+'_low':fs}})
    a,b=N['tree_walk'],N['tree_walk+records']
    go('base in three: tree_walk, records',{B:{B+'_low':a,B+'_mid':b-a}})
    ed=[('l7r_check_rounds','l7r_lane_facts'),('l7r_check_rounds','l7r_tree_walk')]
    go('the one-name dependency on lane_facts gone',{},ed[:1]); go('both one-name dependencies gone',{},ed)
    go('both, and base: what tree_walk needs below',{B:{B+'_low':a}},ed)
    go('both, and event_log off queue, gate_pool',{},ed+[('l7r_queue','l7r_event_log'),('l7r_gate_pool','l7r_event_log')])
    three={B:{B+'_low':a,B+'_mid':b-a}}; c=N['tree_walk+lane_facts']
    go('base in three, and the name of lane_facts gone',three,ed[:1])
    go('base in four: tree_walk, lane_facts, records',{B:{B+'_low':a,B+'_mid1':c-a,B+'_mid2':(b|c)-c}})
    # the ident's own replay: each commit to rust/ since 2026-12-20 charged everything above what it edits
    out=subprocess.run(['git','-C',sys.argv[1],'log','--no-merges','--since','2026-12-20','--format=@%h','--name-only','HEAD','--','rust'],capture_output=True,text=True).stdout
    C=[{x for x in map(w.home,b.split()[1:]) if x and not is_test(x[1])} for b in out.split('@')[1:]]
    def commits(name,cut):
        piece,dep,_,size,_=g0(w,cut); rev=collections.defaultdict(set)
        for x,d in dep.items():
            for y in d: rev[y].add(x)
        s=n=0
        for fs in C:
            seen={piece(*f) for f in fs}; st=list(seen)
            while st:
                for y in rev[st.pop()]:
                    if y not in seen: seen.add(y); st.append(y)
            n+=len(seen); s+=sum(sec(c_of(x,cut),size[x]) for x in seen)
        print(f'commit replay, {len(C)} commits, {name}: {s:.0f} modeled s, {n} crate builds; above:',{x:len(up(rev,x)) for x in [B]+list(cut.get(B,{}))},flush=True)
    def up(rev,x):
        seen={x}; st=[x]
        while st:
            for y in rev[st.pop()]:
                if y not in seen: seen.add(y); st.append(y)
        return seen-{x}
    commits('as it stands',{}); commits('base in two, tree_walk',{B:{B+'_low':a}}); commits('base in three',three)
    # why the eight went stale: edits below them, by how many of the eight the build's new code edits itself
    piece,dep,_,_,_=g0(w,{}); cnt=collections.Counter(); last={}
    for b_,row in zip(w.B,base):
        hit=row[2]&set(EIGHT); t=b_['tree']
        if len(hit)>=4 and t in last:
            e={c for c,f in w.diff(last[t],b_['head'])+b_['own'] if c in EIGHT and not is_test(f)}; cnt[len(e)]+=1; cnt['base' if B in e else 'no base']+=1
        last[t]=b_['head']
    print('builds with four or more of the eight stale, by how many of the eight were edited since the tree\'s last build:',dict(cnt))
if __name__=='__main__': main()
