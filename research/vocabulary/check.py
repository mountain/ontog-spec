#!/usr/bin/env python3
"""Check the nine literal review files and their examples without invoking the engine."""
import argparse
import re
from fractions import Fraction
from pathlib import Path

GROUPS = {
    "distinction": "distinction indication observation form mark crossing calling",
    "ontology": "entity object concept kind instance relation role property attribute",
    "identity": "identity equality equivalence difference context invariant continuity "
                "substitutability sufficiency quotient basis",
    "structure": "element member collection set list map stack tuple struct field domain "
                 "interval progression occurrence",
    "representation": "representation description schema definition record vocabulary "
                      "template variable binding expression reference namespace",
    "mechanism": "operation function transformation composition application substitution "
                 "evaluation solution constraint projection intersection walk compose fold",
    "protocol": "protocol action event state transition trace history precondition "
                "postcondition effect resource reader writer",
    "logic": "proposition predicate fact condition rule world possibility necessity "
             "default preference exception scope dependency",
    "verification": "claim assumption premise conclusion axiom theorem law obligation "
                    "inference derivation proof witness counterexample verification provenance",
}
NAME = r"[a-z0-9]+(?:-[a-z0-9]+)*"
OPEN = re.compile(rf"({NAME}\.({NAME}))[ \t]+\{{")
SLOT = re.compile(rf"\{{({NAME}(?:\.{NAME})?):([a-zA-Z0-9_-]+)\}}")
CONCEPT = "{name:zh}｜{description:english}｜{description:chinese}"


def check(condition, where, reason):
    if not condition:
        raise ValueError(f"{where}: {reason}")


def balanced(s, where):
    stack = []
    for i, char in enumerate(s):
        if char in "{[":
            stack.append((i, char))
        elif char in "}]":
            check(stack, where, f"stray {char} at column {i+1}")
            start, opening = stack.pop()
            check(opening+char in ("{}", "[]"), where, "mismatched delimiters")
            field = s[start+1:i]
            check(field.strip() and not field.startswith(":") and not field.endswith(":"),
                  where, f"missing name or role at column {start+1}")
    check(not stack, where, "unclosed template slot")


def definitions(path):
    """Read the literal, field-header subset used here. Comments do not split rows."""
    active = None
    for n, raw in enumerate(path.read_bytes().decode("utf-8-sig").split("\n"), 1):
        at = f"{path.name}:{n}"
        s = raw.removesuffix("\r").strip(" \t")
        if re.match(r"#[ \t]", raw.lstrip(" \t")):
            continue
        if not active:
            if not s:
                continue
            active = OPEN.fullmatch(s)
            check(active, at, "expected instance.kind {")
            start, blocks = at, [[]]
        elif s == "}" and not raw.startswith((" ", "\t")):
            if not blocks[-1]:
                blocks.pop()
            check(blocks and len(blocks[0]) == 1, start, "expected a one-line header and blank separator")
            yield start, *active.groups(), blocks[0][0], blocks[1:]
            active = None
        elif not s:
            if blocks[-1]:
                blocks.append([])
        else:
            check(not OPEN.fullmatch(s), at, "nested definition or missing closing brace")
            blocks[-1].append((at, s))
    if active:
        raise ValueError(f"{start}: missing closing brace")


def audit(root):
    expected = {group+".ontog" for group in GROUPS}
    actual = {p.name for p in root.glob("*.ontog")}
    check(actual == expected, root, f"missing {sorted(expected-actual)}, unexpected {sorted(actual-expected)}")
    defined, refs, records, total = {}, [], 0, 0
    tables = {}
    for group, names in GROUPS.items():
        path = root / (group + ".ontog")
        want = {word+".concept" for word in names.split()}
        found, schemas, relations = set(), [], {}
        for start, name, kind, (at, header), rows in definitions(path):
            check(name not in defined, start, f"duplicate {name}, first at {defined.get(name)}")
            defined[name] = start
            tables[name] = (header, [tuple(x for _, x in row) for row in rows])
            cols = []
            for text in header.split("｜"):
                slot = SLOT.fullmatch(text)
                check(slot, at, f"invalid field {text!r}")
                cols.append(slot.groups())
            check(len({role for _, role in cols}) == len(cols), at, "duplicate role")
            if kind == "concept":
                check(header == CONCEPT and len(rows) == 1, start, "expected one bilingual concept row")
                found.add(name)
            elif kind == "schema":
                check(len(rows) == 1 and all(ty == "concept" for ty, _ in cols), start,
                      "a review schema needs one record and only concept columns")
                schemas.append((start, name.removesuffix(".schema")+".relation", cols, rows[0]))
            elif kind == "relation":
                relations[name] = (at, cols)
            for row in rows:
                check(len(row) == len(cols), row[0][0], f"{name} expects {len(cols)} fields, saw {len(row)}")
                for (ty, role), (loc, value) in zip(cols, row):
                    if ty == "concept":
                        refs.append((loc, value))
                    if ty in {"template", "port", "text", "bytes"}:
                        balanced(value, loc)
                records += 1
        check(found == want, path.name, f"missing {sorted(want-found)}, unexpected {sorted(found-want)}")
        check(len(schemas) == 1, path.name, f"expected one schema, saw {len(schemas)}")
        start, name, roles, fields = schemas[0]
        check(name in relations, start, f"missing {name} in this file")
        at, columns = relations[name]
        required = [(value.removesuffix(".concept"), role)
                    for (_, role), (_, value) in zip(roles, fields)]
        expected_header = "｜".join(f"{{{ty}:{role}}}" for ty, role in required)
        check(columns == required, at, f"header for {name} should match {start} as {expected_header}")
        total += len(found)
    for at, ref in refs:
        check(ref.endswith(".concept") and ref in defined, at, f"unresolved concept {ref!r}")
    check(total == 108, root, f"expected 108 concepts, saw {total}")
    examples(tables)
    external = sum(at.split(":")[0] != defined[ref].split(":")[0] for at, ref in refs)
    print(f"{len(actual)} files, {total} concepts, {len(defined)} definitions, {records} records, "
          f"{len(refs)} concept references ({external} across files).")


def examples(tables):
    """Check the claims made in the examples, using only this review profile."""
    def rows(name):
        check(name in tables, name, "missing definition")
        return tables[name][1]

    def one(name):
        record, = rows(name)
        return record

    def expect(name, actual, expected):
        check(actual == expected, name, f"got {actual!r}, expected {expected!r}")

    # The catalogue, including its own description, and the common concept header.
    entries = rows("schemata.relation")
    expect("schemata.relation", sorted(v for _, v in entries),
           sorted(k for k in tables if k.endswith(".schema")))
    fields = rows("concept-fields.relation")
    expect("whole", set(k for k, _, _ in fields), {"concept"})
    expect("concept-fields", "｜".join(f"{{{k}:{role}}}" for _, k, role in fields), CONCEPT)
    for name, (_, records) in tables.items():
        for row in records:
            for value in row:
                if re.fullmatch(rf"{NAME}\.{NAME}", value):
                    check(value in tables, name, f"unresolved local ID {value}")

    journey = one("journey.relation")
    expect("classification", set(rows("classification.relation")),
           {(v, "city", k) for v, k in zip(journey, ("origin", "stop", "destination"))})
    for role, boundary, side, point, value in rows("observations.relation"):
        expect(role, side, {"b":"inside", "c":"outside"}[role])
        inside = point == boundary+".city"
        expect("observations", value, "yes" if inside == (side == "inside") else "no")
    for left, right, within, first, second in rows("comparisons.relation"):
        def reading(city):
            if within == "english-name":
                return one(city)[0]
            expect("comparisons", within, "capital-english-name")
            return {"jiangsu":"Nanjing", "anhui":"Hefei"}[city.split("-")[0]]
        expect(within, (first, second), (reading(left), reading(right)))

    # Occurrence identity, both language labels and the shared slot matter.
    places = rows("occurrences.relation")
    expect("positions", [int(i) for _, i, _ in places], list(range(1, len(places)+1)))
    expect("vocabulary", {source for source, _, _ in places}, {"city.vocabulary"})
    expect("entries", [one(v) for _, _, v in places], rows("city.vocabulary"))
    ids = [v for _, _, v in places]
    expect("members", rows("cities.relation"), [(x,) for x in dict.fromkeys(ids)])
    expect("Hangzhou", Fraction(ids.count("hangzhou.city"), len(ids)), Fraction(2, 3))
    for text in one("arrival.article"):
        expect("arrival", SLOT.findall(text), [("city.vocabulary", "destination")])

    # Compose the declared actions in order and compare the tabulated outcomes.
    def apply(action, x):
        env = {"{magnitude}":abs(x), "{opposite}":"negative" if x > 0 else "positive"}
        magnitude, sign = one(action+".transformation")
        return env[magnitude] * {"negative":-1, "positive":1}[env.get(sign, sign)]
    expect("steps", rows("negate-then-magnitude.transformation"), [("negate",),("magnitude",)])
    for x, a, b, result in rows("calculations.relation"):
        expect("calculation", apply(b, apply(a, int(x))), int(result))

    # Only the two local O4 name rules and their handoff occur here.
    def admitted(policy, word):
        spec = one(policy+".protocol")
        if len(spec) == 2:
            law, key = spec
            expect("name rule", key, "name")
            same = {"reuse":True, "change":False}[law]
            return all((a == b) == same for a,b in zip(word, word[1:]))
        left, op, right = spec
        expect("handoff", op, "then")
        check(left != policy and right != policy and
              all(len(one(k+".protocol")) == 2 for k in (left,right)), policy, "expected atomic inputs")
        return any(admitted(left,word[:i]) and admitted(right,word[i:]) for i in range(len(word)+1))
    for policy, calls, verdict in rows("admissions.relation"):
        for step in calls.split():
            one(step+".transformation")
        expect(policy, verdict, "allow" if admitted(policy,calls.split()) else "reject")
    for scope, fact, claim, status in rows("inferences.relation"):
        expect(scope, claim, "li-gets-easier-cases")
        expect(scope, status, {"by-skill":"supported","by-rotation":"undetermined",
                                "temporary-cover":"undetermined"}[fact])
    for rewrite, test, before, after, verdict in rows("obligations.relation"):
        a,b = rewrite.split("-to-")
        def read(word):
            return {"members":" ".join(sorted(set(word))),
                    "probability-of-A":str(Fraction(word.count("A"), len(word))),
                    "occurrence-count":str(len(word))}[test]
        expect(rewrite, (before, after, verdict),
               (read(a), read(b), "pass" if read(a) == read(b) else "fail"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, nargs="?", default=Path(__file__).resolve().parent)
    try:
        audit(parser.parse_args().directory)
    except (ValueError, KeyError, IndexError, OSError) as e:
        parser.error(str(e))
