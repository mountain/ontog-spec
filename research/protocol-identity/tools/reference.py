#!/usr/bin/env python3
"""Independent O4 checker for the published finite cases. Python stdlib only.

Read the O3 successor facts and reuse O3's independent Python data adapters.
State the O4 examples explicitly here, without reading the Rust profile.
Compute left derivatives of languages, and run a separate marked-word search
for transformation substitution. Replay each reported counterexample by the
definition of the operators on finite lists, testing all cuts directly.
"""
import argparse
import csv
import runpy
from collections import defaultdict, deque
from functools import lru_cache
from itertools import combinations, product
from pathlib import Path

# Names identify the concrete experiments, not extra rules of an interpreter.
COMPOSITIONS = {
    'one-step': ('both', 'reuse-name', 'change-name'),
    'either-name': ('either', 'reuse-name', 'change-name'),
    'reuse-then-change': ('then', 'reuse-name', 'change-name'),
    'change-then-reuse': ('then', 'change-name', 'reuse-name'),
    'two-steps': ('then', 'one-step', 'one-step'),
    'reuse-twice': ('then', 'reuse-name', 'reuse-name'),
    'change-twice': ('then', 'change-name', 'change-name'),
    'either-order': ('either', 'reuse-then-change', 'change-then-reuse'),
}


def require(test, message):
    if not test:
        raise ValueError(message)


def edges(path):
    lines = [s.strip() for s in path.read_text(encoding='utf-8').splitlines()
             if s.strip() and not s.strip().startswith('#')]
    require(lines[0] == 'successors.relation {' and lines[-1] == '}'
            and (len(lines) - 3) % 4 == 0, 'invalid O3 successor facts')
    table = defaultdict(set)
    for i in range(2, len(lines) - 1, 4):
        scope, name, left, right = lines[i:i + 4]
        table[scope, name].add((left, right))
    return table


def cases(root, o3):
    places = root.parent / 'r0/examples/places.csv'
    with places.open(encoding='utf-8-sig', newline='') as stream:
        cities = [row[2] for row in csv.reader(stream)]
    for scope, initial, read, functions in o3['scopes'](places):
        if scope.startswith('city-'):
            labels = cities
        elif scope in ('positive', 'signed'):
            labels = list(map(str, initial))
        else:
            labels = [''.join(map(str, x)) for x in initial]
        starts = dict(zip(labels, initial))
        yield scope, starts, read, functions
        if scope == 'signed':
            yield 'sign-pair', starts, read, {k: functions[k] for k in ('keep-sign', 'negate')}


def combine(op, p, q):
    # None is the empty language. Every nonempty residual accepts epsilon
    # because the languages are prefix closed. Union and intersection are
    # flattened and deduplicated to keep a finite set of derivative terms.
    if op == 'then':
        return None if p is None or q is None else (op, p, q)
    if p is None or q is None:
        return (p or q) if op == 'either' else None
    parts = set()
    for r in (p, q):
        parts.update(r[1] if r[0] == op else (r,))
    return parts.pop() if len(parts) == 1 else (op, frozenset(parts))


def languages(scope, actions, names, facts):
    rules = {}
    for name in names:
        if scope == 'sign-pair':
            # All four bases separate keep-sign and negate at the first call.
            rules[name] = {(x, y) for x, y in product(actions, repeat=2)
                           if name == 'free' or (x == y) == name.startswith('reuse-')}
        else:
            rules[name] = facts[scope, name]

    terms = {name: ('base', name, None) for name in names}
    for name, (op, p, q) in COMPOSITIONS.items():
        terms[name] = combine(op, terms[p], terms[q])

    @lru_cache(maxsize=None)
    def derivative(r, action):
        if r is None:
            return None
        op = r[0]
        if op == 'base':
            _, name, prev = r
            if prev is None or (prev, action) in rules[name]:
                return ('base', name, action)
            return None
        if op == 'then':
            _, p, q = r
            # D_a(P Q) = (D_a P) Q | D_a Q, as epsilon belongs to P.
            return combine('either', combine('then', derivative(p, action), q),
                           derivative(q, action))
        it = iter(r[1])
        out = derivative(next(it), action)
        for part in it:
            out = combine(op, out, derivative(part, action))
        return out

    def accepts(name, word):
        if name in rules:
            return all(edge in rules[name] for edge in zip(word, word[1:]))
        op, p, q = COMPOSITIONS[name]
        if op == 'both':
            return accepts(p, word) and accepts(q, word)
        if op == 'either':
            return accepts(p, word) or accepts(q, word)
        return any(accepts(p, word[:i]) and accepts(q, word[i:])
                   for i in range(len(word) + 1))

    return terms, derivative, accepts


def trace_distance(p, q, derivative, actions):
    queue = deque([(p, q, 0)])
    seen = set()
    while queue:
        a, b, n = queue.popleft()
        if a == b or (a, b) in seen:
            continue
        if a is None or b is None:
            return n
        seen.add((a, b))
        for x in actions:
            queue.append((derivative(a, x), derivative(b, x), n + 1))
    return None


def substitutions(term, derivative, initial, read, actions):
    # A word with exactly one marked position runs left and right there.
    # Before it, both paths are identical. Afterwards they consume the same
    # letters. Track the complete vector of results on initial inputs.
    @lru_cache(maxsize=None)
    def step(state, action):
        r, xs = state
        nxt = derivative(r, action)
        if nxt is None:
            return None, None
        return nxt, tuple(map(actions[action], xs))

    def equivalent(left, right):
        start = (term, tuple(initial))
        pending = [(start, start, False)]
        seen = set()
        while pending:
            a, b, marked = pending.pop()
            if (a, b, marked) in seen or (marked and a == b):
                continue
            seen.add((a, b, marked))
            if a[0] is None or b[0] is None:
                if a != b:
                    return False
                continue
            if not marked:
                pending.append((step(a, left), step(b, right), True))
            elif any(read(x) != read(y) for x, y in zip(a[1], b[1])):
                return False
            for x in actions:
                pending.append((step(a, x), step(b, x), marked))
        return True

    return {(a, b): equivalent(a, b) for a, b in combinations(actions, 2)}


def records(path, header):
    with path.open(encoding='utf-8', newline='') as stream:
        rows = csv.reader(stream, delimiter='\t')
        cols = header.split()
        require(next(rows, None) == cols, f'{path}: wrong header')
        for i, row in enumerate(rows, 2):
            require(len(row) == len(cols), f'{path}:{i}: wrong width')
            yield row


def boolean(x):
    return str(x).lower()


def check(root):
    old = root.parent / 'transformation'
    o3 = runpy.run_path(str(old / 'tools/reference.py'))
    facts = edges(old / 'results/successors.ontog')
    results = root / 'results'
    expected = {}
    decisions = {}
    witnesses = {}
    replay = {}
    for scope, starts, read, actions in cases(root, o3):
        terms, derive, accepts = languages(scope, actions, o3['PROTOCOLS'], facts)
        replay[scope] = starts, read, actions, accepts
        subs = {}
        pairs = {}
        for name, term in terms.items():
            subs[name] = substitutions(term, derive, starts.values(), read, actions)
            pairs[name] = {w for w in product(actions, repeat=2) if accepts(name, w)}
            for (a, b), same in subs[name].items():
                expected[scope, name, a, b] = boolean(same)
        for p, q in combinations(terms, 2):
            n = trace_distance(terms[p], terms[q], derive, actions)
            answers = subs[p] == subs[q], pairs[p] == pairs[q], n is None
            decisions[scope, p, q] = list(map(boolean, answers))
            if n is not None:
                witnesses[scope, p, q] = n

    totals = len(expected), len(decisions), len(witnesses)
    for scope, name, a, b, result in records(
            results / 'transformations.tsv', 'scope protocol left right context'):
        key = (scope, name, a, b)
        if key not in expected:
            key = scope, name, b, a
        require(expected.pop(key, None) == result, f'{key}: bad transformation verdict')
    for scope, p, q, *answers in records(
            results / 'compare.tsv', 'scope left right substitution pairs trace'):
        key = scope, p, q
        if key not in decisions:
            key = scope, q, p
        require(decisions.pop(key, None) == answers, f'{key}: bad protocol verdict')
    for scope, p, q, label, steps, l_result, r_result in records(
            results / 'witnesses.tsv', 'scope left right input steps left-result right-result'):
        key = scope, p, q
        if key not in witnesses:
            key = scope, q, p
        word = steps.split()
        require(witnesses.pop(key, None) == len(word), f'{key}: unexpected or nonminimal witness')
        starts, read, actions, accepts = replay[scope]
        value = starts[label]
        for x in word:
            value = actions[x](value)
        out = f'ok({read(value)})'
        actual = [out if accepts(side, word) else 'rejected' for side in (p, q)]
        require(actual == [l_result, r_result] and l_result != r_result,
                f'{key}: replay mismatch {word} {actual}')

    for table in (expected, decisions, witnesses):
        require(not table, f'missing entries: {list(table)[:3]}')
    print('O4 verified: %d transformation pairs, %d protocol pairs, '
          '%d shortest witnesses' % totals)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('root', type=Path, nargs='?', default=Path(__file__).resolve().parents[1],
                        help='path to research/protocol-identity')
    check(parser.parse_args().root.resolve())
