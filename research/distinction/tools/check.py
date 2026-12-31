#!/usr/bin/env python3
"""Replay observations and check lower bounds separately from the search."""
import csv
import json
from itertools import combinations, product
from tempfile import TemporaryDirectory
from pathlib import Path
import independent as other
from study import ROOT, O3, O4, old, ref, generate, solve

if not __debug__:
    raise RuntimeError("run without -O, checks use assertions")


def records(path):
    with path.open(encoding="utf8") as f:
        yield from csv.DictReader(f, delimiter="\t")


def verify_certificate(m):
    names, tests = m["items"], m["probes"]
    cols = [t["values"] for t in tests]
    all_ids = range(len(names))
    groups = m["quotient"]
    used = set()
    for c in cols:
        assert len(c) == len(names) and len(set(c)) > 1
        cut = frozenset((x, y) for x, y in combinations(all_ids, 2) if c[x] != c[y])
        assert cut not in used
        used.add(cut)
    basis = m["basis"]
    for i, j in combinations(all_ids, 2):
        sep = any(c[i] != c[j] for c in cols)
        assert sep == (groups[i] != groups[j]) == any(cols[k][i] != cols[k][j] for k in basis)
    n = len(set(groups))
    assert n == m["classes"]
    depths = []
    for i in all_ids:
        tree = m["tree"]
        path = []
        while "probe" in tree:
            k = tree["probe"]
            assert k not in path
            path.append(k)
            tree = tree["answers"][cols[k][i]]
        assert tree == {"class": groups[i]}
        depths.append(len(path))
    assert max(depths) == m["depth"] <= len(basis)

    # Two general short lower bounds: arity and disjoint supports.
    fan = max([len(set(c)) for c in cols] + [2])
    if m["depth"] and fan**(m["depth"]-1) >= n:
        # The two four-item reuse-name controls allow only singleton tests.
        assert all(sorted(c.count(y) for y in set(c)) == [1, n-1] for c in cols)
        assert n == len(names) and m["depth"] == n-1
    if m["packing"] is not None:
        disjoint = set()
        assert len(m["packing"]) == len(basis)
        for i, j in m["packing"]:
            support = {k for k, c in enumerate(cols) if c[i] != c[j]}
            assert support and not (disjoint & support)
            disjoint |= support
    elif len(basis) != m["depth"]:
        assert m["level"] == "protocol"  # analytic bound and separate DP below


def direct(m, space, actions, starts, read, accepts):
    # Use word replay on individual candidates, including every possible
    # cut in "then". No residual-state code is used here.
    for test in m["probes"]:
        label = test["label"]
        if m["sensor"] == "divides":
            d = int(label.split()[0])
            values = ["yes" if int(x) % d == 0 else "no" for x in m["items"]]
        elif m["level"] == "protocol":
            values = ["allow" if accepts(p, label.split()) else "reject" for p in m["items"]]
        else:
            p = m["under"]
            if p == "any":
                p, label = label.split(" · ", 1)
            if m["level"] == "transformation":
                x, label = label.split(" · ")
                assert label.count("□") == 1 and x in starts
            labels = dict(starts)
            if m["source"] == "reachable":
                for value in old["domain"](tuple(starts.values()), actions):
                    if value not in starts.values():
                        k = "".join(map(str, value)) if isinstance(value, tuple) else str(value)
                        labels[k] = value
            values = []
            for item in m["items"]:
                v = labels[item] if m["level"] == "object" else starts[x]
                word = [] if label == "ε" else label.replace("□", item).split()
                if not accepts(p, word):
                    values.append("reject")
                else:
                    for a in word:
                        v = actions[a](v)
                    values.append(str(read(v)))
        assert values == test["values"], (space, label, values)


def verify_catalogue(cases):
    lookup = {m["id"]:m for m in cases}
    assert len(lookup) == len(cases) == 260
    def same(key, row, column):
        m = lookup[key]
        answer = m["quotient"]
        a, b = [m["items"].index(row[k]) for k in ("left", "right")]
        assert (answer[a] == answer[b]) == (row[column] == "true")
    count = 0
    for r in records(O4/"results/compare.tsv"):
        same(f"protocol/{r['scope']}/initial/-/admission", r, "trace")
        count += 1
    assert count == 952
    count = 0
    for r in records(O4/"results/transformations.tsv"):
        same(f"transformation/{r['scope']}/initial/{r['protocol']}/reading", r, "context")
        count += 1
    assert count == 391

    facts = ref["edges"](O3/"results/successors.ontog")
    reference = {s:(menu, rules) for s, menu, rules in other.inputs(O4)}
    for space, starts, read, actions in ref["cases"](O4, old):
        ts, _, accept = ref["languages"](space, actions, old["PROTOCOLS"], facts)
        for m in cases:
            if m["scope"] == space:
                direct(m, space, actions, starts, read, accept)
        p = lookup[f"protocol/{space}/initial/-/admission"]
        assert tuple(p["items"]) == other.NAMES == tuple(ts)
        columns = other.columns(*reference[space])
        assert set(columns) == {sum(1 << k for k,v in enumerate(t["values"]) if v=="allow")
                                for t in p["probes"]}
        classes, cols, fixed, count, depth, _ = other.optimize(columns)
        assert (classes, cols, fixed, depth) == (p["classes"],len(columns),len(p["basis"]),p["depth"])
        assert fixed == other.lower_bounds(space,columns)
        for k in range(6):
            for w in product(actions, repeat=k):
                sig = sum(1<<i for i, name in enumerate(p["items"]) if accept(name, w))
                assert sig == other.ALL or sig in columns

        # An explicit short upper bound, independently of both optimizers.
        a,b = list(actions)[:2]
        if space in ("signed","valuations"):
            b = list(actions)[2]
        pairs = [(a,a)] if classes == 11 else [(a, list(actions)[2 if space.startswith("city") else 1])]
        if space == "city-service":
            pairs.append((a,"capital"))
        suite = [(a,a,a), (a,a,b), (a,b,a), (a,b,b), (a,a,b,b)] + pairs
        assert len(suite) == fixed
        assert len({tuple(accept(name,w) for w in suite) for name in p["items"]}) == classes
        unrestricted = lookup[f"transformation/{space}/initial/any/reading"]
        assert unrestricted["classes"] == len(actions)
    print("260 certificates and probes replayed. All 391 transformation and 952 protocol comparisons match O4.")


def controls():
    # Construct every nonempty subset of the 7 binary cuts of 4 items.
    # Test all 128 observation families, including the empty family.
    cols = [[0]+list(bits) for bits in product((0,1),repeat=3) if any(bits)]
    def optimum(group, tests):
        if len(group) <= 1:
            return 0
        choices = []
        for col in tests:
            a = [p for p in group if col[p]]
            b = [p for p in group if not col[p]]
            if a and b:
                choices.append(1+max(optimum(a,tests),optimum(b,tests)))
        return min(choices)
    for flags in product((0,1),repeat=len(cols)):
        tests = [c for c, k in zip(cols,flags) if k]
        m = solve(dict(items=list(range(4)), probes=[dict(values=c) for c in tests]))
        def reps(selected):
            return {tuple(col[i] for col in selected):i for i in range(4)}
        group = reps(tests)
        minimum = next(k for k in range(len(tests)+1)
                       if any(len(reps(sub)) == len(group) for sub in combinations(tests,k)))
        assert len(m["basis"]) == minimum and m["depth"] == optimum(group.values(),tests)
        flip = solve(dict(items=list(range(4)), probes=[dict(values=[1-v for v in c]) for c in tests]))
        assert flip["quotient"] == m["quotient"] and flip["depth"] == m["depth"]
    print("128 binary observation families match exhaustive subsets and strategy trees.")



def context_control():
    # Any one-hole context of the three O4 operations at a fixed word
    # yields a constant or a test on a contiguous subword of that word.
    # Check the inductive step for every ordered pair of O4 protocols
    # over two symbols, on all lengths 0..5, with all possible cuts.
    facts = ref["edges"](O3/"results/successors.ontog")
    scope, _, _, actions = next(c for c in ref["cases"](O4, old) if c[0] == "sign-pair")
    ts, _, accepts = ref["languages"](scope, actions, old["PROTOCOLS"], facts)
    for n in range(6):
        for word in product(actions, repeat=n):
            prefixes = {p:[accepts(p,word[:i]) for i in range(n+1)] for p in ts}
            suffixes = {p:[accepts(p,word[i:]) for i in range(n+1)] for p in ts}
            for const, unknown in product(ts, repeat=2):
                end = max(i for i in range(n+1) if prefixes[const][i])
                start = min(i for i in range(n+1) if suffixes[const][i])
                def split(a,b):
                    return any(u and v for u,v in zip(prefixes[a],suffixes[b]))
                assert split(const,unknown) == suffixes[unknown][end]
                assert split(unknown,const) == prefixes[unknown][start]
    # Regenerating adjacency from a putative substitution can preserve
    # two contradictory choices even when both operations are identical.
    for diagonal in (False,True):
        def accepts_word(word):
            return not diagonal or len(set(word)) <= 1
        equivalent = all(accepts_word(prefix+("b",)+suffix) == accepts_word(prefix+("bb",)+suffix)
                         for prefix in [(),("b",),("bb",)] for suffix in [(),("b",),("bb",)])
        assert equivalent != diagonal
    print("Both orders of a handoff agree with the contiguous subword criterion. Two feedback solutions checked.")


if __name__ == "__main__":
    with TemporaryDirectory() as tmp:
        out = Path(tmp)
        generate(out, ROOT/"profile/observations.ontog")
        for f in out.iterdir():
            assert f.read_bytes() == (ROOT/"results"/f.name).read_bytes()
    data = json.loads((ROOT/"results/cases.json").read_text(encoding="utf8"))
    for case in data:
        verify_certificate(case)
    verify_catalogue(data)
    controls()
    context_control()
