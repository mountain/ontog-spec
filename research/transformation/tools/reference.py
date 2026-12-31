#!/usr/bin/env python3
"""O3 cross-check by closure of finite word transformations.

Each nonempty legal word is summarized by its first and last declaration
and its complete map on the scope. These three fields suffice to concatenate
legal words, even under name-sensitive protocols. The empty word has no
boundary. Illegal prefixes or suffixes reject both substitutions and can be
omitted. Enumeration stops when appending any declaration adds no summary.
No Rust output, profile parser, length bound or partition refinement is used.
"""

import argparse
import csv
import sys
from collections import defaultdict
from itertools import combinations
from operator import neg

PROTOCOLS = ('free', 'reuse-name', 'change-name', 'reuse-effect',
             'change-effect', 'reuse-observation', 'change-observation',
             'reuse-context', 'change-context')


def identity(x):
    return x


def scopes(path):
    with open(path, encoding='utf-8-sig', newline='') as stream:
        rows = list(csv.reader(stream))
    cities = tuple(range(len(rows)))
    groups = defaultdict(list)
    capitals = {'zhejiang': 'Hangzhou', 'jiangsu': 'Nanjing', 'anhui': 'Hefei'}
    for i, (_, _, _, spelling) in enumerate(rows):
        groups[spelling].append(i)
    reverse = {i: j for group in groups.values()
               for i, j in zip(group, reversed(group))}
    seats = {province: i for i, (province, _, _, spelling) in enumerate(rows)
             if capitals[province] == spelling}
    entries = {'preserve-order': identity,
               'reverse-ties': reverse.__getitem__,
               'reverse-twice': lambda x: reverse[reverse[x]]}
    city_name = lambda i: rows[i][3]
    yield 'city-names', cities, city_name, entries
    yield 'city-service', cities, city_name, {
        **entries, 'capital': lambda i: seats[rows[i][0]]}

    divisors = tuple(n for n in range(1, 361) if 360 % n == 0)
    signed = {'keep-sign': identity, 'magnitude': abs}
    yield 'positive', divisors, identity, signed
    yield 'signed', divisors, identity, {**signed, 'negate': neg}

    readings = ((1, 0), (0, 1))
    b = lambda x: x[0]
    forms = {'read-b': identity,
             'repeat-b': lambda x: (x[0] | x[0], x[1]),
             'opposite-c': lambda x: (1 - x[1], x[1])}
    yield 'indications', readings, b, forms
    yield 'valuations', readings, b, {
        **forms, 'copy-b-to-c': lambda x: (x[0], x[0])}


def domain(initial, declarations):
    # The ambient state set is determined before applying any protocol.
    seen = dict.fromkeys(initial)
    pending = list(seen)
    while pending:
        x = pending.pop()
        for apply in declarations.values():
            y = apply(x)
            if y not in seen:
                seen[y] = None
                pending.append(y)
    return tuple(seen)


def summaries(effects, permits, size):
    # A tuple maps each local position to its final position.
    empty = (None, None, tuple(range(size)))
    seen, pending = {empty}, [empty]
    while pending:
        first, last, image = pending.pop()
        for op, step in effects.items():
            if not permits(last, op):
                continue
            nxt = (op if first is None else first, op,
                   tuple(step[i] for i in image))
            if nxt not in seen:
                seen.add(nxt)
                pending.append(nxt)
    return seen


def compatible(protocol, effect, observation, free_classes):
    if protocol == 'free':
        return lambda a, b: True
    policy, relation = protocol.split('-')
    key = {'name': identity, 'observation': observation.__getitem__,
           'effect': effect.__getitem__, 'context': free_classes.__getitem__}[relation]
    return lambda a, b: (a is None or b is None or
                         ((key(a) == key(b)) == (policy == 'reuse')))


def equivalent(left, right, words, permits, effect, inputs, readings):
    # Both copies of the hole share precisely the same prefix and suffix.
    for _, last, prefix in words:
        for first, _, suffix in words:
            l_ok = permits(last, left) and permits(left, first)
            r_ok = permits(last, right) and permits(right, first)
            if l_ok != r_ok:
                return False
            if l_ok:
                for x in inputs:
                    i = prefix[x]
                    if (readings[suffix[effect[left][i]]] !=
                            readings[suffix[effect[right][i]]]):
                        return False
    return True


def compare(scope, initial, read, declarations):
    states = domain(initial, declarations)
    idx = {x: i for i, x in enumerate(states)}
    inputs = tuple(idx[x] for x in initial)
    readings = tuple(map(read, states))
    effect = {f: tuple(idx[apply(x)] for x in states)
              for f, apply in declarations.items()}
    observation = {f: tuple(readings[image[i]] for i in inputs)
                   for f, image in effect.items()}
    # Compute the free equivalence classes before using them as adjacency
    # keys. Recompute word closure under each restricted protocol.
    free_classes = {f: {f} for f in declarations}
    for protocol in PROTOCOLS:
        permits = compatible(protocol, effect, observation, free_classes)
        words = summaries(effect, permits, len(states))
        for left, right in combinations(declarations, 2):
            same = equivalent(left, right, words, permits, effect, inputs, readings)
            if protocol == 'free' and same:
                free_classes[left].add(right)
                free_classes[right].add(left)
            decisions = (observation[left] == observation[right],
                         effect[left] == effect[right], same)
            yield (scope, protocol, left, right,
                   *(str(answer).lower() for answer in decisions))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('places', help='R0 places.csv')
    args = parser.parse_args()
    out = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
    out.writerow('scope protocol left right observation effect context'.split())
    for case in scopes(args.places):
        out.writerows(compare(*case))


if __name__ == '__main__':
    main()
