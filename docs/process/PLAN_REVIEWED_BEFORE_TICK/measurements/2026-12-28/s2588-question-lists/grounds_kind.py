# S2588: which part of a section a refused decision is of, by its id: s2583's grounds.py, whose module runs its count when it is imported
import re
def kind(i):
    j = str(i).lower()
    if re.search(r'attempt|reasons|no rule|process rule|process change|^process \d', j): return 'rule'
    if re.match(r'aim\W*\d', j): return 'aim'
    if re.match(r'(measurement|speed-up|lane|hook|check|task handling|review|rule text|move|token\S*|map|research)\W*\d', j): return 'list'
    if re.search(r'found and left|decided by|performance|approach (1|3|9|12)|filing', j): return 'section'
    return 'design'
