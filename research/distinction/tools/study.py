#!/usr/bin/env python3
"""One observation mechanism for a finite O4 catalogue. Python 3.10+."""
import argparse
import csv
import json
import runpy
from collections import deque
from functools import cache
from itertools import combinations
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
O4 = ROOT.parent / "protocol-identity"
O3 = ROOT.parent / "transformation"
ref = runpy.run_path(str(O4 / "tools/reference.py"))
old = runpy.run_path(str(O3 / "tools/reference.py"))


def rows(path, table, header):
    """Read only a local table of literal rows with the stated header."""
    lines = [s.strip() for s in path.read_text(encoding="utf8").splitlines()
             if s.strip() and not s.strip().startswith("#")]
    start = table + " {"
    if lines.count(start) != 1:
        raise ValueError(table)
    i = lines.index(start) + 1
    if lines[i] != header:
        raise ValueError(lines[i])
    data = lines[i+1:lines.index("}", i)]
    n = header.count("｜") + 1
    if not data or len(data) % n:
        raise ValueError("bad record width")
    return [tuple(data[j:j+n]) for j in range(0, len(data), n)]


def plan(path):
    [(ex, costs)] = rows(path, "distinction.schema", "{relation:experiments}｜{relation:costs}")
    experiments = rows(path, ex, "{kind:unknown}｜{scope:within}｜{input:from}｜{protocol:under}｜{observation:read}")
    objectives = rows(path, costs, "{strategy:name}｜{quantity:minimize}")
    if set(objectives) != {("fixed", "count"), ("adaptive", "worst-depth")}:
        raise ValueError("this study compares both costs")
    return experiments


def closure(seeds, alphabet, step):
    """Breadth first over sufficient continuation states, with no word cutoff."""
    queue = deque()
    seen = set()

    def push(state, trace):
        if state not in seen:
            seen.add(state)
            queue.append((state, trace))
    for seed, tag in seeds:
        push(seed, tag)
    while queue:
        state, trace = queue.popleft()
        yield state, trace
        for a in alphabet:
            push(step(state, a), trace + (a,))


def phrase(word):
    return " ".join(word) if word else "ε"


def canonical(values):
    # Indications stay attached to the chosen representative for decoding.
    ids = {}
    return tuple(ids.setdefault(v, len(ids)) for v in values)


def compact(stream):
    columns = {}
    for label, values in stream:
        values = list(map(str, values))
        key = canonical(values)
        if max(key) and key not in columns:
            columns[key] = dict(label=label, values=values)
    return list(columns.values())


class Scope:
    def __init__(self, case, facts):
        self.name, self.starts, self.read, self.actions = case
        self.ts, self.delta, self.accepts = ref['languages'](
            self.name, self.actions, old['PROTOCOLS'], facts)

    def objects(self, p, xs):
        # A fixed word transforms a vector with one entry per possible input.
        def step(state, a):
            q, data = state
            t = self.delta(q, a)
            return t, tuple(map(self.actions[a], data)) if t is not None else ()
        for (q, data), w in closure([((self.ts[p], xs), ())], self.actions, step):
            if q is not None:
                yield phrase(w), map(self.read, data)

    def transformations(self, p):
        # Prefix and suffix must be the same for ALL candidates. Compare one
        # possible declaration in a hole, including its effect on permission.
        def step(state, a):
            if state is None:
                return None
            q, x = state
            nxt = self.delta(q, a)
            return None if nxt is None else (nxt, self.actions[a](x))

        def after(state, a):
            return tuple(step(s, a) for s in state)

        starts = [((self.ts[p], x), (label, "·")) for label, x in self.starts.items()]
        seeds = [(tuple(step(state, a) for a in self.actions), path + ("□",))
                 for state, path in closure(starts, self.actions, step) if state is not None]
        # Seed costs differ. A representative suffices for a unit per experiment.
        for states, w in closure(seeds, self.actions, after):
            vals = ["reject" if s is None else self.read(s[1]) for s in states]
            yield phrase(w), vals

    def protocols(self):
        def step(state, a):
            return tuple(self.delta(q, a) for q in state)
        for state, w in closure([(tuple(self.ts.values()), ())], self.actions, step):
            yield phrase(w), ["reject" if q is None else "allow" for q in state]

    def matrix(self, level, source, p, sensor):
        if (level, source, p, sensor) == ("object", "initial", "free", "divides"):
            xs = tuple(self.starts.values())
            if self.name != "positive":
                raise ValueError("divisibility requires the positive divisor domain")
            return list(self.starts), compact((f"{d} ∣ x", ["yes" if x % d == 0 else "no"
                                             for x in xs]) for d in xs)
        if level == "object" and sensor == "reading":
            xs = tuple(self.starts.values())
            if source == "reachable":
                xs = old["domain"](xs, self.actions)
            elif source != "initial":
                raise ValueError(source)
            names = {x: name for name, x in self.starts.items()}
            labels = [names.get(x, "".join(map(str, x)) if isinstance(x, tuple) else str(x)) for x in xs]
            return labels, compact(self.objects(p, xs))
        if source != "initial":
            raise ValueError(source)
        if level == "transformation" and sensor == "reading":
            if p == "any":
                cols = ((policy + " · " + name, values)
                        for policy in self.ts for name, values in self.transformations(policy))
            else:
                cols = self.transformations(p)
            return list(self.actions), compact(cols)
        if (level, p, sensor) == ("protocol", "-", "admission"):
            return list(self.ts), compact(self.protocols())
        raise ValueError((level, source, p, sensor))


def matrices(path):
    facts = ref["edges"](O3 / "results/successors.ontog")
    specs = plan(path)
    pending = set(specs)
    for data in ref["cases"](O4, old):
        space = Scope(data, facts)
        for spec in specs:
            level, within, source, under, sensor = spec
            if within not in ("all", space.name):
                continue
            pending.discard(spec)
            for p in space.ts if under == "each" else ["-" if under == "unknown" else under]:
                items, probes = space.matrix(level, source, p, sensor)
                key = "/".join((level, space.name, source, p, sensor))
                yield dict(id=key, level=level, scope=space.name, source=source, under=p,
                           sensor=sensor, items=items, probes=probes)
        space.delta.cache_clear()
    if pending:
        raise ValueError(pending)


def bits(mask):
    while mask:
        bit = mask & -mask
        yield bit.bit_length() - 1
        mask ^= bit


def solve(m):
    """Only this routine computes the quotient and both optima. No sort tags."""
    n = len(m["items"])
    cols = [p["values"] for p in m["probes"]]
    ids = canonical(tuple(tuple(c[i] for c in cols) for i in range(n)))
    reps = [ids.index(k) for k in range(max(ids) + 1)]
    pairs = list(combinations(reps, 2))
    cuts = [sum(1 << j for j, (x, y) in enumerate(pairs) if c[x] != c[y]) for c in cols]
    choices = [[k for k, c in enumerate(cuts) if (c >> j) & 1] for j in range(len(pairs))]
    order = sorted(range(len(pairs)), key=lambda j:len(choices[j]))
    universe = (1 << len(pairs)) - 1

    @cache
    def cover(need):
        if not need:
            return ()
        j = next(j for j in order if (need >> j) & 1)
        return min((tuple(sorted((k,) + cover(need & ~cuts[k]))) for k in choices[j]),
                   key=lambda x:(len(x), x))
    fixed = cover(universe)
    cover.cache_clear()

    # Disjoint families of questions form a directly checkable lower bound.
    # Prefer a packing of size |basis|, but exact cover above is authoritative.
    masks = [sum(1 << k for k in opts) for opts in choices]
    small = []
    for j in order:
        if all(masks[i] & masks[j] != masks[i] for i in small):
            small.append(j)

    def pack(left, k):
        if k == 0:
            return ()
        for pos, i in enumerate(left):
            if len(left) - pos < k:
                break
            rest = pack([j for j in left[pos+1:] if not masks[i] & masks[j]], k-1)
            if rest is not None:
                return (i,) + rest
        return None

    packing = pack(small, len(fixed))
    splits = []
    for col in cols:
        sides = {}
        for i in reps:
            sides[col[i]] = sides.get(col[i], 0) | (1 << i)
        splits.append(sides)
    fan = max([len(d) for d in splits]+[2])

    @cache
    def strategy(group, budget):
        if group.bit_count() <= 1:
            return {"class":ids[group.bit_length()-1]}
        if len(cols) == 0 or group.bit_count() > fan**budget:
            return None
        options = []
        for i, side in enumerate(splits):
            branch = [(v, b & group) for v, b in side.items() if b & group]
            if len(branch) > 1:
                options.append((max(b.bit_count() for _, b in branch), i, branch))
        for width, i, branches in sorted(options):
            if width > fan**(budget-1):
                continue
            tree = {}
            for v, b in branches:
                tree[v] = strategy(b, budget-1)
                if tree[v] is None:
                    break
            else:
                return {"probe":i, "answers":tree}
        return None

    for depth in range(len(fixed)+1):
        decision = strategy(sum(1 << x for x in reps), depth)
        if decision is not None:
            break
    else:
        raise ValueError("failed to find a strategy")
    strategy.cache_clear()
    m.update(classes=len(reps), quotient=ids, basis=fixed, depth=depth,
             tree=decision, packing=[pairs[j] for j in packing] if packing is not None else None)
    return m


def generate(out, path):
    out.mkdir(exist_ok=True, parents=True)
    cases = [solve(m) for m in matrices(path)]
    if len({m["id"] for m in cases}) != len(cases):
        raise ValueError("duplicate experiment")
    (out/"cases.json").write_text(json.dumps(cases, ensure_ascii=False,
                                  separators=(",", ":")) + "\n", encoding="utf8")
    with (out/"summary.tsv").open("w", encoding="utf8", newline="") as f:
        w = csv.writer(f, delimiter="\t", lineterminator="\n")
        w.writerow("level scope source protocol sensor candidates classes columns fixed adaptive".split())
        for m in cases:
            w.writerow([m[k] for k in ("level", "scope", "source", "under", "sensor")] +
                       [len(m["items"]), m["classes"], len(m["probes"]), len(m["basis"]), m["depth"]])
    with (out/"bases.ontog").open("w", encoding="utf8") as out_file:
        out_file.write("bases.relation {\n    {kind:unknown}｜{scope:within}｜{input:from}｜"
                       "{protocol:under}｜{observation:read}｜{experiment:ask}\n")
        for m in cases:
            for k in m["basis"]:
                row = [m[name] for name in ("level", "scope", "source", "under", "sensor")]
                out_file.write("\n    " + "\n    ".join(row+[m["probes"][k]["label"]]) + "\n")
        out_file.write("}\n")
    print(f"Derived {len(cases)} quotients, minimum fixed bases and decision trees.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", type=Path, default=ROOT/"profile/observations.ontog")
    parser.add_argument("--out", type=Path, default=ROOT/"results")
    args = parser.parse_args()
    generate(args.out, args.profile)
