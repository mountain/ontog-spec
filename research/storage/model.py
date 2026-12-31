"""0003 reference model. Only the literal, vertical records of storage.ontog."""
from dataclasses import dataclass
from functools import cache
from pathlib import Path
import re
from types import MappingProxyType

R1, R2 = ("notice", "r1"), ("notice", "r2")
LIVE = ("live", "r1")
DATA = MappingProxyType({R1: "A中B\nC\nD".encode(), R2: "A中B\nC.D".encode()})
# Trusted implementations and the obligations they actually discharge in this model.
OPERATIONS = {"count-lf": ("count", "preserve"), "first-lf": ("offset", "preserve"),
              "consume-lf": ("offset-and-suffix", "advance")}
IMPLEMENTATIONS = {"fetch": ("preserve", "exact-copy"), "scan": ("preserve", "same-query"),
                   "reuse": ("preserve", "exact-evidence"), "combine": ("preserve", "ordered-cover"),
                   "pull": ("advance", "consume-prefix"), "transfer": ("deliver", "byte-round-trip")}


def require(condition, why):
    if not condition:
        raise ValueError(why)


def read():
    """Read only the fixture dialect. Bind the schema's roles to named relations."""
    src = Path(__file__).with_name("storage.ontog").read_text(encoding="utf-8")
    tables, fields, name = {}, {}, None
    for line in src.splitlines():
        if line.lstrip().startswith("# "):
            continue
        if name is None:
            if not line.strip():
                continue
            require(re.fullmatch(r"[a-z-]+\.[a-z-]+ \{", line), line)
            name = line[:-2]
            require(name not in tables, name)
            blocks = [[]]
        elif line == "}":
            header, *rows = (block for block in blocks if block)
            require(len(header) == 1, name)
            cols = header[0].split("｜")
            require(all(re.fullmatch(r"\{[a-z-]+:[a-z-]+\}", c) for c in cols), name)
            fields[name] = tuple(c.split(":")[1][:-1] for c in cols)
            require(len(set(fields[name])) == len(cols), name)
            require(all(len(row) == len(cols) for row in rows), name)
            tables[name] = list(map(tuple, rows))
            name = None
        elif line.strip():
            blocks[-1].append(line.strip())
        elif blocks[-1]:
            blocks.append([])
    require(name is None, "unclosed definition")
    for schema in ("storage.schema", "measurement.schema"):
        bindings, = tables[schema]
        for role, ref in zip(fields[schema], bindings, strict=True):
            require(role not in tables, "duplicate binding")
            tables[role] = tables[ref]
    return tables


def summary(data):
    head, _, _ = data.partition(b"\n")
    return data.count(b"\n"), len(head)


def join(x, y):
    c, p = x
    d, q = y
    return c + d, p if c else p + q


def project(ask, value):
    c, p = value
    if ask == "count-lf":
        return c
    require(ask == "first-lf", "unknown projection")
    return p if c else None


def verify(t):
    """Check leaves once, then derive parents. Unit and rule are fixed in this index."""
    claims = {name: row for name, *row in t["summaries"]}
    edges = {name: (a, b) for name, a, b in t["joins"]}
    require(len(claims) == len(t["summaries"]), "duplicate claim")
    require(len(edges) == len(t["joins"]) and edges.keys() <= claims.keys(), "bad parent")
    index, active, inspected = {}, set(), 0

    @cache
    def visit(name):
        nonlocal inspected
        require(name in claims and name not in active, "missing or cyclic claim")
        active.add(name)
        obj, rev, unit, start, end, law, count, prefix = claims[name]
        key, lo, hi = (obj, rev), int(start), int(end)
        require(unit == "byte" and law == "lf-v1", "unsupported observation")
        require(key in DATA and 0 <= lo <= hi <= len(DATA[key]), "invalid extent")
        if name in edges:
            (s, i, j, x), (r, k, u, y) = map(visit, edges[name])
            require(s == key == r and i == lo and j == k and u == hi, "bad cover")
            proof = join(x, y)
        else:
            # Derive witnesses independently of the query code.
            hits = [i - lo for i in range(lo, hi) if DATA[key][i] == 10]
            proof = len(hits), hits[0] if hits else hi - lo
            inspected += hi - lo
        require(proof == (int(count), int(prefix)), "false claim")
        index[key, lo, hi] = proof
        active.remove(name)
        return key, lo, hi, proof

    for name in claims:
        visit(name)
    return MappingProxyType(index), inspected


@dataclass(frozen=True)
class Plan:
    via: str
    quote: int
    lo: int
    hi: int
    children: tuple = ()

    def __str__(self):
        sub = ",".join(map(str, self.children))
        return self.via + (f"({sub})" if sub else "")


@dataclass(frozen=True)
class Outcome:
    """Internal audit only. The allowed caller projection is value."""
    value: int | None
    inspected: int
    moved: int
    plan: Plan


def available(t, key, role, ask, scopes):
    """Join placement, form, protocol, grant and implementation before using prices."""
    for obj, rev, form, site in t["storage"]:
        if key != (obj, rev):
            continue
        for kind, protocol in t["forms"]:
            if kind != form:
                continue
            for op, obs, law in t[protocol]:
                if ask != op or OPERATIONS.get(ask) != (obs, law):
                    continue
                for at, via, fixed, rate in t["offers"]:
                    if site != at or via not in IMPLEMENTATIONS:
                        continue
                    duty, check = IMPLEMENTATIONS[via]
                    if duty != law or (law, via, check) not in t["methods"]:
                        continue
                    if not any((role, ask, scope, via) in t["access"] for scope in scopes):
                        continue
                    require(min(int(fixed), int(rate)) >= 0, "negative quote")
                    yield via, int(fixed), int(rate)


class Provider:
    """Immutable data, trusted local policy and code. No remote trust or concurrency."""

    def __init__(self, tables, *, warm=False):
        self.t = tables
        self.index, self.checked = verify(tables) if warm else ({}, 0)

    def query(self, role, ask, key, lo, hi):
        """Plan without scanning. A None outcome means no admitted plan."""
        data = DATA[key]
        require(0 <= lo <= hi <= len(data), "out of bounds")

        @cache
        def solve(a, b):
            scopes = ("range", "whole") if (a, b) == (0, len(data)) else ("range",)
            plans = []
            for via, fixed, rate in available(self.t, key, role, ask, scopes):
                cost = fixed + rate * (b - a)
                if via == "combine":
                    for obj, rev, cut in self.t["cuts"]:
                        m = int(cut)
                        if (obj, rev) == key and a < m < b:
                            x, y = solve(a, m), solve(m, b)
                            if x and y:
                                plans.append(Plan(via, cost + x.quote + y.quote, a, b, (x, y)))
                elif via in ("fetch", "scan") or (via == "reuse" and (key, a, b) in self.index):
                    plans.append(Plan(via, cost, a, b))
            return min(plans, key=lambda p: (p.quote, str(p)), default=None)

        def run(p):
            a, b = p.lo, p.hi
            if p.via == "reuse":
                return Outcome(project(ask, self.index[key, a, b]), 0, 0, p)
            if p.via == "combine":
                left, right = p.children
                x = run(left)
                if ask == "first-lf" and x.value is not None:
                    return Outcome(x.value, x.inspected, x.moved, p)
                y = run(right)
                if ask == "count-lf":
                    value = x.value + y.value
                else:
                    value = None if y.value is None else left.hi - a + y.value
                return Outcome(value, x.inspected + y.inspected, x.moved + y.moved, p)
            # Only fetch exports the requested bytes. Scan returns the projection.
            block = data[a:b]
            if p.via == "fetch":
                block = memoryview(block).tobytes()
            return Outcome(project(ask, summary(block)), b - a, b - a if p.via == "fetch" else 0, p)

        plan = solve(lo, hi)
        return run(plan) if plan else None

    def consume(self, role, stream):
        """A single live cursor. Report cost on completion. No rewind or retry."""
        prices = [(fixed, rate) for via, fixed, rate in
                  available(self.t, LIVE, role, "consume-lf", ("cursor",)) if via == "pull"]
        if not prices:
            return None
        (fixed, rate), = prices
        n = 0
        while True:
            token = stream.read(1)
            require(token is not None, "would block")
            if not token:
                value = None
                break
            n += 1
            if token == b"\n":
                value = n - 1
                break
        return Outcome(value, n, 0, Plan("pull", fixed + rate * n, 0, n))
