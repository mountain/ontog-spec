#!/usr/bin/env python3
"""Independent exact tests for the 17 O4 protocols.

Run with Python 3.10+ and a path to research/protocol-identity.
A state keeps the previous call and a bit for each live protocol. The
right operands of all O4 handoffs are adjacency protocols. The left
part can consume as much of the word as possible because any suffix of
an admitted right part is admitted. On the first failed left edge, pass
the current call as the right part's first call, without testing that
edge. After that, one bit suffices to tell if the right part is alive.
The decomposition below is specific to this catalogue.
"""
from collections import defaultdict, deque
from csv import DictReader
from functools import cache
from itertools import combinations
from pathlib import Path
import sys


ATOMS = ('free', 'reuse-name', 'change-name', 'reuse-effect', 'change-effect',
         'reuse-observation', 'change-observation', 'reuse-context', 'change-context')
NAMES = ATOMS + ('one-step', 'either-name', 'reuse-then-change', 'change-then-reuse',
                 'two-steps', 'reuse-twice', 'change-twice', 'either-order')
ALL = (1 << len(NAMES)) - 1


def inputs(root):
    edges = defaultdict(dict)
    path = root.parent/'transformation/results/successors.ontog'
    data = [s.strip() for s in path.read_text(encoding='utf8').splitlines() if s.strip()][2:-1]
    assert len(data) % 4 == 0
    for i in range(0, len(data), 4):
        scope, protocol, a, b = data[i:i+4]
        edges[scope][a, b] = edges[scope].get((a, b), 0) | (1 << ATOMS.index(protocol))
    # On this menu every atomic comparison separates the two actions.
    edges['sign-pair'] = {k:v for k,v in edges['signed'].items() if 'magnitude' not in k}
    for scope, rules in edges.items():
        menu = list(dict.fromkeys(a for a, _ in rules))
        assert len(rules) == len(menu)**2
        yield scope, menu, rules


def advance(live, edge):
    nxt = live & edge
    # reuse-name and change-name are complementary on a single edge
    # so one-step always rejects on reaching the second call.
    if nxt & 6:
        nxt |= 1 << 10                     # either-name
    for target, left, right in ((11,1,2), (12,2,1), (13,9,9), (14,1,1), (15,2,2)):
        if live & (1 << target) and (live & (1 << left) or edge & (1 << right)):
            nxt |= 1 << target
    if nxt & ((1 << 11) | (1 << 12)):
        nxt |= 1 << 16                     # either-order
    return nxt


def columns(menu, rules):
    # Breadth first, so each stored word is a shortest representative.
    seen = set()
    queue = deque([(None, ALL, ())])
    words = {}
    while queue:
        prev, mask, word = queue.popleft()
        if (prev, mask) in seen:
            continue
        seen.add((prev, mask))
        words.setdefault(mask, word)
        for a in menu:
            new = ALL if prev is None else advance(mask, rules[prev, a])
            queue.append((a, new, word + (a,)))
    # "free" always accepts, so no two columns are complements.
    del words[ALL]
    return words


def bits(mask):
    while mask:
        b = mask & -mask
        yield b
        mask ^= b


def optimize(words):
    tests = list(words)
    # Keep exactly one protocol for each distinguishable answer vector.
    reps = {}
    for p in bits(ALL):
        reps.setdefault(tuple(bool(t & p) for t in tests), p)
    domain = sum(reps.values())
    pairs = list(combinations(reps.values(), 2))
    cut = {t:sum(1 << i for i,(p,q) in enumerate(pairs) if bool(t & p) != bool(t & q))
           for t in tests}

    @cache
    def fixed(index, need):
        # Include/exclude in a fixed order. Each test subset is counted once.
        if not need:
            return 0, 1, ()
        if index == len(tests):
            return len(tests)+1, 0, ()
        t = tests[index]
        a, count, basis = fixed(index+1, need)
        b, number, chosen = fixed(index+1, need & ~cut[t])
        if b+1 < a:
            return b+1, number, (t,)+chosen
        return a, count+(number if b+1 == a else 0), basis

    @cache
    def adaptive(remaining):
        if remaining.bit_count() < 2:
            return 0
        masks = {remaining & t for t in tests} - {remaining, 0}
        return 1 + min(max(adaptive(yes), adaptive(remaining ^ yes)) for yes in masks)

    size, count, basis = fixed(0, (1 << len(pairs))-1)
    return len(reps), len(tests), size, count, adaptive(domain), tuple(words[t] for t in basis)


def lower_bounds(scope, words):
    """Independent counting bounds. Classify the edges of a word by whether
    the two adjacent declarations repeat or differ. Three mixed patterns
    must each be probed. Five distinct rules reject every mixed pattern,
    so they require at least three further tests. In city-service there is
    also a strict chain of five rules requiring four distinct thresholds.
    """
    columns = list(words)
    responses = {p: {j for j, mask in enumerate(columns) if mask & (1 << i)}
                 for i, p in enumerate(NAMES)}
    mixed = [
        responses['either-order'] ^ responses['change-then-reuse'],
        responses['either-order'] ^ responses['reuse-then-change'],
        responses['either-order'] ^ responses['free'],
    ]
    assert all(mixed) and all(not (x & y) for x, y in combinations(mixed, 2))
    homogeneous = responses['either-name']
    assert all(not (x & homogeneous) for x in mixed)
    assert homogeneous | set.union(*mixed) == set(range(len(words)))
    family = ('one-step','two-steps','reuse-name','change-name','either-name')
    assert all(responses[p] <= homogeneous for p in family)
    assert len({frozenset(responses[p]) for p in family}) == len(family)
    bound = (len(family)-1).bit_length()
    if scope == 'city-service':
        chain = ('one-step','change-observation','change-context',
                 'change-name','either-name')
        assert all(responses[p] < responses[q] for p, q in zip(chain, chain[1:]))
        bound = max(bound, len(chain)-1)
    return len(mixed) + bound


def check(root):
    shortest = {}
    for scope, menu, rules in inputs(root):
        words = columns(menu, rules)
        answers = optimize(words)
        assert lower_bounds(scope, words) == answers[2]
        assert (answers[0]-1).bit_length() == answers[4]
        for i, j in combinations(range(len(NAMES)), 2):
            lengths = (len(w) for mask, w in words.items() if ((mask>>i) ^ (mask>>j)) & 1)
            shortest[scope,NAMES[i],NAMES[j]] = min(lengths, default=0)
        print(scope, *answers[:-1], ' / '.join(' '.join(w) for w in answers[-1]), sep='\t')
    with (root/'results/compare.tsv').open(encoding='utf8') as f:
        actual = {(r['scope'],r['left'],r['right']): r['trace']=='true'
                  for r in DictReader(f, delimiter='\t')}
    assert actual == {k: v == 0 for k, v in shortest.items()}
    with (root/'results/witnesses.tsv').open(encoding='utf8') as f:
        actual = {(r['scope'],r['left'],r['right']): len(r['steps'].split())
                  for r in DictReader(f, delimiter='\t')}
    assert actual == {k:v for k,v in shortest.items() if v}


if __name__ == '__main__':
    print('scope\tclasses\tcolumns\tfixed\toptimal-subsets\tadaptive\tword-examples')
    check(Path(sys.argv[1]))
