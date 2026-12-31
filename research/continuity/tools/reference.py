#!/usr/bin/env python3
"""Independent O2 check by replaying all two-step histories on marked inputs.

Each step lists its input positions in output order. The transformation
sees only local readings. Temporary labels trace the origins of surviving
records and never participate in the choice of transformations.
"""
import argparse
import csv
from itertools import product
from pathlib import Path
import sys


def cities(path):
    with path.open(encoding='utf-8-sig', newline='') as stream:
        names = [en for _, _, _, en in csv.reader(stream)]
    if not names:
        raise ValueError('empty city list')
    result = []
    for _ in range(2):
        # Stable sort on either the forward or reversed list. After sorting,
        # the reversal affects only ties. No province or row ID is retained.
        order = range(len(names))
        a = sorted(order, key=names.__getitem__)
        b = sorted(reversed(order), key=names.__getitem__)
        result.append((a, b))
        names = sorted(names)
    return result


def divisors():
    signals = [tuple(d % p == 0 for p in (2, 4, 8, 3, 9, 5))
               for d in range(1, 361) if 360 % d == 0]
    if len(set(signals)) != len(signals):
        raise ValueError('the six columns must distinguish all local codes')
    a = list(range(len(signals)))
    b = [signals.index((*row[:-1], not row[-1])) for row in signals]
    return [(a, b), (a, b)]


def forms():
    universe = frozenset(('Hangzhou', 'Ningbo', 'Nanjing'))
    zhejiang = universe - {'Nanjing'}
    inside = frozenset(('Hangzhou',))
    outside = universe - inside
    initial = [('a', zhejiang), ('b', inside), ('c', outside)]
    changed = [('a', zhejiang), ('b', outside), ('c', inside)]
    steps = []
    for old, new in ((initial, changed), (changed, initial)):
        # A follows the role and B follows the selected region.
        roles, regions = zip(*old)
        steps.append(([roles.index(r) for r, _ in new],
                      [regions.index(s) for _, s in new]))
    return steps


def replay(steps, actions, carry):
    origins = list(range(len(steps[0][0])))
    for step, action, retain in zip(steps, actions, carry, strict=True):
        origins = [origins[i] if retain else None for i in step[action]]
        yield frozenset((origin, pos) for pos, origin in enumerate(origins)
                        if origin is not None)


def runs(places):
    for domain, steps in [('cities', cities(places)),
                          ('divisors', divisors()), ('forms', forms())]:
        for policy in ('free', 'reuse', 'alternate'):
            for bridge in ('carry', 'open', 'replace'):
                yield domain, steps, policy, bridge, ''
    for policy, bridge, log in [
            ('free','carry','restored'), ('free','carry','reversed'),
            ('free','carry','witnessed'), ('free','open','witnessed'),
            ('reuse','carry','reversed')]:
        yield 'divisors', divisors(), policy, bridge, log


def evaluate(steps, policy, bridge, log):
    choices = {'carry': [True], 'open': [True, False], 'replace': [False]}[bridge]
    for a, b in product((0, 1), repeat=2):
        if policy == 'reuse' and a != b or policy == 'alternate' and a == b:
            continue
        # Independent of the Rust transition tables. The first reading
        # starts at zero. Each inversion toggles the calibration signal.
        if log == 'restored' and a ^ b or log == 'reversed' and not (a ^ b):
            continue
        if log == 'witnessed' and (a, a ^ b) != (1, 0):
            continue
        _, origin = replay(steps, (a, b), (True, True))
        for retain in product(choices, repeat=2):
            mid, end = replay(steps, (a, b), retain)
            yield mid, end, origin


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('places', type=Path)
    parser.add_argument('--links', action='store_true')
    args = parser.parse_args()
    out = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
    out.writerow(('case question source target yes no verdict' if args.links else
                  'case n histories middle-maps end-maps forced-middle forced-end '
                  'possible-end origin-maps forced-origin').split())
    for domain, steps, policy, bridge, log in runs(args.places):
        n = len(steps[0][0])
        name = '-'.join(filter(None, (domain, policy, bridge, log)))
        histories = list(evaluate(steps, policy, bridge, log))
        total = len(histories)
        middle, end, origin = zip(*histories) if total else ((), (), ())
        if not args.links:
            def forced(ms):
                return len(frozenset.intersection(*ms)) if ms else 0
            out.writerow((name, n, total, len(set(middle)), len(set(end)),
                          forced(middle), forced(end), len(frozenset().union(*end)),
                          len(set(origin)), forced(origin)))
            continue
        for key, maps in [('middle', middle), ('end', end), ('origin', origin)]:
            for i, j in product(range(n), repeat=2):
                yes = sum((i, j) in m for m in maps)
                tag = ('conflict' if not total else 'forced' if yes == total else
                       'contingent' if yes else 'excluded')
                out.writerow((name, key, i, j, yes, total - yes, tag))


if __name__ == '__main__':
    main()
