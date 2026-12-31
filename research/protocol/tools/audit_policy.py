#!/usr/bin/env python3
"""Independently derive P0 obligations, public conclusions and a candidate plan.

This module consumes a local profile, not a compiler's interpretation of it.
It writes no files and does not certify Metamath steps. Release requires a
successful proof replay on the same database as well as this policy check.
"""
import argparse
import re
from collections import defaultdict
from fractions import Fraction
from hashlib import sha256
from pathlib import Path

PINNED = {
    "forms.mm": "be2a3c09762c5ee0e9ce584e5aacdd8210a604779c62883ab218f55869e661af",
    "codec.mm": "f107301959fb559490c6cc63c66d55b15b11a8013c275e57361884952cfad0fe",
    "mass.mm": "b44a3950a27aa85fd97035448a807aa311491b7a239e5af1c421a0a25b532540",
}
SIGNATURES = {
    "read": ("wire", "annotated"),
    "forget": ("annotated", "object"),
    "write": ("object", "wire"),
    "restore": ("annotated", "wire"),
    "contract": ("tickets", "tickets"),
}
SUBJECT = dict(value="object", decoded="wire", bytes="wire",
               set="tickets", mass="tickets", trace="tickets")
FORMS = {"weather-csv", "places-csv", "brief-zh", "source"}
COLUMNS = "label entry domain function protocol law observation case result".split()


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def names(*fields):
    for s in fields:
        require(re.fullmatch("[a-z0-9-]+", s), f"invalid identifier {s!r}")


def tables(profile):
    """Read only the local WD1 profile subset. Record boundaries matter."""
    data = {}
    name = None
    rows, record = [], []
    for line in profile.read_text(encoding="utf-8-sig").splitlines():
        s = line.strip()
        if s.startswith(("# ", "#\t")):
            continue
        if name is None:
            if not s:
                continue
            head = re.fullmatch(r"([a-z0-9-]+\.(?:schema|relation))\s*\{", s)
            require(head and head[1] not in data, f"bad or duplicate table {s!r}")
            name, rows = head[1], []
        elif s and s != "}":
            record.append(s)
        else:
            if record:
                rows.append(record)
                record = []
            if s == "}":
                require(rows and len(rows[0]) == 1, f"bad header in {name}")
                columns = []
                for token in rows[0][0].split("｜"):
                    m = re.fullmatch(r"\{[a-z0-9-]+:([a-z0-9-]+)\}", token)
                    require(m and m[1] not in columns, f"bad column in {name}")
                    columns.append(m[1])
                require(all(len(row) == len(columns) for row in rows[1:]),
                        f"wrong row width in {name}")
                data[name] = (columns, rows[1:])
                name = None
    require(name is None, "unclosed table")

    def read(key, roles):
        require(key in data, f"missing {key}")
        columns, values = data[key]
        require(set(columns) == set(roles.split()), f"wrong roles in {key}")
        indices = [columns.index(role) for role in roles.split()]
        return [tuple(row[i] for i in indices) for row in values]

    roles = "observations functions steps laws protocols domains bindings"
    root = read("checking.schema", roles)
    require(len(root) == 1, "expected one checking schema")
    refs = dict(zip(roles.split(), root[0]))
    require(all(r.endswith(".relation") for r in refs.values()), "expected relation names")
    return lambda key, roles: read(refs.get(key, key), roles)


def indexed(rows):
    result = {}
    for key, *fields in rows:
        names(key)
        require(key not in result, f"duplicate definition {key}")
        result[key] = tuple(fields)
    return result


def functions(read):
    specs = indexed(read("functions", "name input output by"))
    steps = defaultdict(list)
    for owner, call in read("steps", "owner call"):
        require(owner in specs and call in specs, "unknown function in composition")
        steps[owner].append(call)
    expanded, pending, height = {}, set(), {}

    def expand(name):
        if name in expanded:
            return expanded[name]
        require(name not in pending and len(pending) < 64, f"recursive or deep composition at {name}")
        pending.add(name)
        src, dst, op = specs[name]
        if op == "compose":
            require(steps[name], f"no steps for {name}")
            ops = []
            port = src
            for call in steps[name]:
                a, b, body = expand(call)
                require(a == port, f"incompatible step {call} in {name}")
                port = b
                ops.extend(body)
                require(len(ops) <= 32, "composition exceeds audit budget")
            require(dst == port, f"wrong output kind in {name}")
        else:
            require(not steps[name] and SIGNATURES.get(op) == (src, dst),
                    f"invalid primitive {name}")
            ops = [op]
        height[name] = 1 + max((height[child] for child in steps[name]), default=0)
        require(height[name] <= 64, f"composition too deep at {name}")
        pending.remove(name)
        expanded[name] = (src, dst, ops)
        return expanded[name]

    for name in specs:
        expand(name)
    return expanded


def repetitions(text):
    if text == "{function:input}":
        return 0
    slot = "{function:f}"
    n = text.count(slot)
    require(1 <= n <= 8 and text == slot * n, f"invalid law template {text}")
    return n


def domains(read):
    result = {}
    for name, (kind, source) in indexed(read("domains", "name kind source")).items():
        if kind == "tickets":
            require(source.endswith(".relation"), "expected a population relation")
            cases = [x for x, in read(source, "population")]
            require(cases and len(set(cases)) == len(cases) and
                    all(re.fullmatch("[AB]{1,6}", x) for x in cases), f"bad domain {name}")
            form = ",".join(cases)
        else:
            require(kind in ("object", "wire") and source in FORMS, f"bad domain {name}")
            form, cases = source, ["-"]
        result[name] = (kind, form, cases)
    return result


def codec(kind, observer, given, paths):
    """Track spelling symbolically, independently of the emitted proof."""
    require(given == "same-input" or kind == "wire", "same-object requires wire input")
    if observer == "decoded":
        paths = [ops + ["read", "forget"] for ops in paths]

    def term(ops, spelling):
        prefix = ["p" + op for op in reversed(ops)]
        return prefix + (["pwire", "pX", spelling] if kind == "wire" else ["pobj", "pX"])

    def observe(ops, spelling):
        # Read and restore transport the witness unchanged. Only writing a
        # plain object introduces a standard spelling. Forgetting erases it.
        witness = spelling if kind == "wire" else None
        for op in ops:
            if op == "write":
                witness = "pstd"
            elif op == "forget":
                witness = None
        return witness

    left, right = paths
    y, z = "pY", "pZ" if given == "same-object" else "pY"
    ok = observe(left, y) == observe(right, z)
    if not ok:
        y, z = ("pstd" if observe(right, z) == "pZ" else "palt"), "palt"
        require({observe(left, y), observe(right, z)} == {"pstd", "palt"},
                "negative witness does not separate the two observed terms")
    return ok, ["peq" if ok else "papart", *term(left, y), *term(right, z)]


def tickets(population, observer, paths):
    def run(ops):
        x = population
        for op in ops:
            require(op == "contract", f"unknown ticket operation {op}")
            x = "".join(dict.fromkeys(x))
        return x

    a, b = map(run, paths)
    if observer == "set":
        def form(x):
            return ["beside"] * (len(x) - 1) + list(x.lower())
        require(set(a) == set(b), "expected an extensional set equality")
        return True, ["eq", *form(a), *form(b)]

    def seq(x):
        return ["q" + c for c in x] + ["qnil"]

    # A and B exhaust the support. Compare reduced fractions, not floats.
    if observer == "mass":
        ok = Fraction(a.count("A"), len(a)) == Fraction(b.count("A"), len(b))
    else:
        require(observer == "trace", "unknown ticket observation")
        ok = a == b
    return ok, ["q" + observer, "qsame" if ok else "qdifferent", *seq(a), *seq(b)]


def derive(profile):
    read = tables(profile)
    obs = indexed(read("observations", "name subject by"))
    for key, (kind, method) in obs.items():
        require(SUBJECT.get(method) == kind, f"bad observation {key}")
    ops = functions(read)
    on = domains(read)
    laws = {}
    for key, (given, a, b) in indexed(read("laws", "name given left right")).items():
        require(given in ("same-object", "same-input"), f"bad premise in {key}")
        l, r = repetitions(a), repetitions(b)
        require((given == "same-object" and l > 0) or l != r, f"vacuous law {key}")
        laws[key] = (given, l, r)
    obligations = defaultdict(list)
    for protocol, law, name in read("protocols", "name require through"):
        names(protocol)
        require(law in laws and name in obs, f"unresolved requirement of {protocol}")
        require(laws[law][0] == "same-input" or obs[name][0] == "wire",
                f"same-object needs a wire observer for {protocol}")
        require((law, name) not in obligations[protocol], f"repeated requirement of {protocol}")
        obligations[protocol].append((law, name))
    bindings = indexed(read("bindings", "entry use under on"))
    require(bindings, "no bindings")
    rows, goals, plan = [COLUMNS], {}, []
    for entry, (func, protocol, domain) in bindings.items():
        require(protocol in obligations and domain in on and func in ops, f"unresolved {entry}")
        kind, form, cases = on[domain]
        src, dst, body = ops[func]
        require(src == dst == kind, f"expected an endomorphism for {entry}")
        approved = True
        for law, name in obligations[protocol]:
            subject, method = obs[name]
            given, a, b = laws[law]
            require(kind == subject, f"ill-typed observation for {entry}")
            paths = [body * a, body * b]
            for case in cases:
                if kind == "tickets":
                    if max(a, b) > 1:
                        # Every ticket primitive is stable first-occurrence contraction.
                        require("".join(dict.fromkeys(case)) in cases,
                                f"domain not closed for repeated use of {func}")
                    ok, goal = tickets(case, method, paths)
                else:
                    ok, goal = codec(kind, method, given, paths)
                label = f"o{len(goals) + 1}"
                goals[label] = goal
                rows.append([label, entry, domain, func, protocol, law, name,
                             case, "pass" if ok else "refute"])
                approved &= ok
        if approved:
            plan.append([entry, kind, form, " ".join(body)])

    def tsv(records):
        return "".join("\t".join(row) + "\n" for row in records)
    return goals, tsv(rows), tsv(plan)


def check_export(db, goals):
    prefix = bytearray()
    for file, digest in PINNED.items():
        raw = (Path(__file__).resolve().parents[1] / "proofs" / file).read_bytes()
        require(sha256(raw).hexdigest() == digest, f"untrusted basis {file}")
        prefix.extend(raw)
    require(db.startswith(prefix), "wrong basis in protocol.mm")
    data = db[len(prefix):].decode("ascii")
    require(re.fullmatch(r"[\t\n\r -~]*", data), "nonprinting bytes in proof suffix")
    tokens = iter(data.split())
    checked, seen = set(), set()
    for label in tokens:
        require(label not in seen and next(tokens, None) == "$p", f"unexpected {label}")
        seen.add(label)
        target = []
        for word in tokens:
            if word == "$=":
                break
            require(re.fullmatch(r"[A-Za-z0-9_.-]+", word), f"invalid token in {label}")
            target.append(word)
        else:
            raise ValueError(f"no proof for {label}")
        if label in goals:
            require(goals[label] == target, f"wrong conclusion for {label}")
            checked.add(label)
        else:
            require(re.fullmatch("part-[1-9][0-9]*", label) and target[:1] == ["eq"],
                    f"unexpected theorem {label}")
        count = 0
        for word in tokens:
            if word == "$.":
                break
            require(re.fullmatch(r"[A-Za-z0-9_.-]+", word), f"invalid proof step in {label}")
            count += 1
        else:
            raise ValueError(f"unterminated proof for {label}")
        require(count, f"empty proof for {label}")
    require(checked == goals.keys(), f"missing obligations {sorted(goals.keys() - checked)}")


def audit(profile: Path, folder: Path) -> str:
    goals, tsv, plan = derive(profile)
    require((folder / "obligations.tsv").read_bytes() == tsv.encode("ascii"),
            "obligations.tsv differs from reconstructed policy")
    check_export((folder / "protocol.mm").read_bytes(), goals)
    return plan


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", type=Path)
    parser.add_argument("folder", type=Path)
    args = parser.parse_args()
    try:
        result = audit(args.profile, args.folder)
    except (OSError, ValueError) as error:
        parser.exit(1, f"policy audit failed: {error}\n")
    print(f"Policy and literal conclusions matched. {len(result.splitlines())} candidate entries.")
    print("Metamath proof replay is a separate requirement.")
