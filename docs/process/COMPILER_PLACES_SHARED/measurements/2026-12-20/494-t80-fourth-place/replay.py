"""The builds of a window replayed with two, three and four wide places over the same arrivals (494 T80), read-only.

    python3 -I docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/494-t22-slots-or-tokens/extract.py <jobs.json> <from> <to>
    python3 -I replay.py <jobs.json> <most rustc a build uses>

The model is 494 T22's policies.py, its own loop left out. The tokens are as they stood at 489 T81: two kept for the critical path, six
shared, none lent, one waiter stopping every build's growth. Three places are `L7R_BUILD_SLOTS_ROOM=1`, four are 2.
"""
import os, sys

MODEL = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '494-t22-slots-or-tokens', 'policies.py')
jobs, most = sys.argv[1], int(sys.argv[2])
sys.argv = [MODEL, jobs]
head, loop = open(MODEL).read().split('\nfor k in (2,4,6):')
g = {'__name__': 'model'}
exec(compile(head, MODEL, 'exec'), g)
print('a build uses at most', most, 'rustc at once')
for places in (2, 3, 4):
    print(f'  {places} places', g['run'](most, places=places, common=6, own=0, reserve=2, freeze=True))
