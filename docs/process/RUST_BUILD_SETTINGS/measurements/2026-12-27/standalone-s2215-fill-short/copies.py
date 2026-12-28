# The libraries in each builder tree's test builds that were compiled past the shared compiler cache, by whether promotion leaves notes of
# that library, without which the tree never gives its copy up (S2215): python3 copies.py [<targets dir>] [<notes dir>]. Reads only.
import glob, os, re, sys
targets = sys.argv[1] if len(sys.argv) > 1 else os.path.expanduser('~/.cache/l7r-cargo-target')
notes = sys.argv[2] if len(sys.argv) > 2 else os.path.expanduser('~/.cache/l7r-sccache/stands')
name = lambda path: re.sub('^lib', '', os.path.basename(path)).split('-')[0]
noted = {name(n) for n in glob.glob(notes + '/*')}
when = lambda p: os.stat(p).st_mtime if os.path.exists(p) else 0
total = [0, 0]
print('libraries promotion leaves notes of:', len(noted))
for d in sorted(glob.glob(targets + '/b[0-9]*/debug')):
    n = [0, 0]
    for a in glob.glob(d + '/deps/libl7r*.rlib'):
        p = d + '/.fingerprint/' + os.path.basename(a)[3:-5]
        begun = when(p + '/invoked.timestamp')
        if begun and max(when(p + '/l7r-asked'), when(p + '/l7r-served')) < begun:
            n[name(a) in noted] += 1
    total = [total[0] + n[0], total[1] + n[1]]
    print(d.split('/')[-2], 'own copies of a library never noted', n[0], '| of a noted one', n[1])
print('all trees: never noted', total[0], '| noted', total[1])
