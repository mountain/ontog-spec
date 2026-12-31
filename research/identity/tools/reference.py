#!/usr/bin/env python3
"""O1 independent reference. Pass a four-column, headerless places.csv.

Each matching is a bijection from the earlier records (rows) to the later
records (columns). Each bit names a potential edge in row-major order.
An inconsistent instance has no supported or forced identifications.
The last column is the number of input graphs with the reported counts.
"""
import argparse
from collections import Counter
import csv
from itertools import permutations
from math import factorial, prod
from pathlib import Path
import sys


def bijections(n):
    for perm in permutations(range(n)):
        yield sum(1 << (i * n + j) for i, j in enumerate(perm))


def relation(before, after, attributes):
    return sum(1 << (i * len(after) + j)
               for i, x in enumerate(before) for j, y in enumerate(after)
               if attributes(x) == attributes(y))


def enumerate_cases(n, cases):
    """Test the named filters against every permutation, even for n=9."""
    count = [0] * len(cases)
    union = [0] * len(cases)
    common = [-1] * len(cases)
    for matching in bijections(n):
        for k, (_, allowed, pinned) in enumerate(cases):
            if matching & allowed == matching and matching & pinned == pinned:
                count[k] += 1
                union[k] |= matching
                common[k] &= matching
    for k, (name, _, _) in enumerate(cases):
        forced = common[k].bit_count() if count[k] else 0
        yield name, n, count[k], forced, union[k].bit_count(), 1


def cities(path):
    with path.open(encoding='utf-8-sig', newline='') as stream:
        old = list(csv.reader(stream))
    if len(old) != 9 or any(len(row) != 4 for row in old):
        raise ValueError("expected nine rows of province, city key, Chinese, English")
    new = old[::-1]
    n = len(old)
    equal_name = relation(old, new, lambda row: row[3])
    within_province = relation(old, new, lambda row: (row[3], row[0]))

    def anchor(target):
        earlier, = (i for i, row in enumerate(old) if row[1] == 'jiangsu-suzhou')
        later, = (j for j, row in enumerate(new) if row[1] == target)
        return 1 << (n * earlier + later)

    same = anchor('jiangsu-suzhou')
    cross = anchor('anhui-suzhou')
    yield from enumerate_cases(n, [
        ('cities-none', -1, 0),
        ('cities-english', equal_name, 0),
        ('cities-english-province', within_province, 0),
        ('cities-english-same', equal_name, same),
        ('cities-english-cross', equal_name, cross),
        ('cities-english-cross-province', within_province, cross),
        ('cities-same', -1, same),
    ])


def divisors():
    # Both snapshots contain every divisor exactly once. Each observation
    # cell of size k admits k! bijections and supports k^2 potential edges.
    # Only singleton cells contribute forced edges.
    values = [x for x in range(1, 361) if 360 % x == 0]
    for name, probes in [('none', ()), ('235', (2, 3, 5)),
                         ('powers', (2, 4, 8, 3, 9, 5)), ('value', None)]:
        sizes = list(Counter(x if probes is None else tuple(x % p == 0 for p in probes)
                             for x in values).values())
        yield ('divisors-' + name, len(values), prod(map(factorial, sizes)),
               sizes.count(1), sum(k*k for k in sizes), 1)


def forms():
    # All three extensions are distinct. Use the three F0 cities
    # to realize the two sides of the Hangzhou distinction.
    universe = frozenset(['Hangzhou', 'Ningbo', 'Nanjing'])
    inside = frozenset(['Hangzhou'])
    outside = universe - inside
    zhejiang = universe - {'Nanjing'}
    old = [('a', zhejiang), ('b', inside), ('c', outside)]
    new = [('a', zhejiang), ('b', outside), ('c', inside)]
    by_role = relation(old, new, lambda row: row[0])
    by_extension = relation(old, new, lambda row: row[1])
    yield from enumerate_cases(3, [
        ('forms-none', -1, 0),
        ('forms-role', by_role, 0),
        ('forms-extension', by_extension, 0),
        ('forms-role-extension', by_role & by_extension, 0),
    ])


def small_graphs():
    # Rather than searching each graph, enumerate its spanning permutation
    # masks once per size, then test inclusion among all 2^(n^2) graphs.
    for n in range(1, 4):
        candidates = list(bijections(n))
        frequencies = Counter()
        for edges in range(1 << (n*n)):
            accepted = [m for m in candidates if (m & edges) == m]
            forced = possible = 0
            if accepted:
                forced = accepted[0]
                for m in accepted:
                    forced &= m
                    possible |= m
            frequencies[len(accepted), forced.bit_count(), possible.bit_count()] += 1
        for summary, frequency in sorted(frequencies.items()):
            yield 'graphs', n, *summary, frequency


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('places', type=Path)
    args = parser.parse_args()
    out = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
    out.writerow('case n matchings forced possible graphs'.split())
    for batch in (cities(args.places), divisors(), forms(), small_graphs()):
        out.writerows(batch)


if __name__ == '__main__':
    main()
