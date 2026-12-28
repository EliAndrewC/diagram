# every spec-fidelity run since <SINCE>, priced by S2536's split.py, one line a run. usage: reviews.py <SINCE> <UNTIL> <out>
import sys,json,glob,os,re
from multiprocessing import Pool
sys.path.insert(0,os.path.abspath(__file__).split('docs/process/')[0]+'docs/process/TASK_USAGE_LOGGED/measurements/2026-12-28/s2536-tokens')
import split
if __name__ == '__main__':
    fs=[]
    for m in glob.glob(split.P+'/*/**/*.meta.json',recursive=True):
        try:
            if str(json.load(open(m)).get('agentType')).startswith('spec-fidelity'): fs.append(m[:-10]+'.jsonl')
        except (OSError,ValueError): pass
    with Pool(4) as p, open(sys.argv[3],'w') as h:
        n=0
        for r in p.imap_unordered(split.run,fs,4):
            if r: h.write(json.dumps(r)+'\n'); n+=1
    print(n,'runs')
