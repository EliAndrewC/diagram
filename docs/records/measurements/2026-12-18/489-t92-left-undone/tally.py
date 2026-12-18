"""489 T92: the rates from rulings.tsv. "plan-only" and "unsaid" are both silent in the report and the commit, the task line's test; "unsaid" is said nowhere. usage: tally.py <rulings.tsv> <sample.json>"""
import sys,json,collections as C
def wilson(k,n,z=1.96):
    p=k/n; d=1+z*z/n; m=(p+z*z/2/n)/d; h=z*((p*(1-p)/n+z*z/4/n/n)**.5)/d
    return f"{k} of {n} = {100*p:.1f}% (95% {100*max(0,m-h):.1f} to {100*(m+h):.1f})"
rows=[l.rstrip("\n").split("\t") for l in open(sys.argv[1])]; kind={e["key"]:e["kind"] for e in json.load(open(sys.argv[2]))}
assert {r[0] for r in rows}==set(kind) and len(kind)==40,set(kind)^{r[0] for r in rows}
V=["built","filed","dropped","plan-only","unsaid"]; by=C.defaultdict(C.Counter); tk=C.defaultdict(lambda:C.defaultdict(set))
for k,v,_ in rows: assert v in V,v; by[kind[k]][v]+=1; by["all"][v]+=1; tk[kind[k]][v].add(k); tk["all"][v].add(k)
nt=C.Counter(kind.values()); nt["all"]=40
print("kind\ttasks\tparts\t"+"\t".join(V)+"\tsilent parts\ttasks with one")
for k in [x for x in by if x!="all"]+["all"]: print(k,nt[k],sum(by[k].values()),*[by[k][v] for v in V],by[k]["unsaid"]+by[k]["plan-only"],len(tk[k]["unsaid"]|tk[k]["plan-only"]),sep="\t")
n=len(rows); u,p=by["all"]["unsaid"],by["all"]["plan-only"]
print("of them said nowhere at all, a part:",wilson(u,n)); print("of them said nowhere at all, a task:",wilson(len(tk["all"]["unsaid"]),40))
print("silent in report and commit, a part:",wilson(u+p,n)); print("silent in report and commit, a task:",wilson(len(tk["all"]["unsaid"]|tk["all"]["plan-only"]),40))
print("not built here, a part:",wilson(n-by["all"]["built"],n))
