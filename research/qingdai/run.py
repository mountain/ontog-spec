#!/usr/bin/env python3
"""Deterministic, single-record subset of ontog-kind and WD1 C7."""
import argparse
from functools import lru_cache
from pathlib import Path
import re
import sys
from types import MappingProxyType

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "lsp/s1"))
from tables import SLOT, read_tables
from publication import Publication


def require(ok, why):
    if not ok:
        raise ValueError(why)


def number(value):
    require(re.fullmatch(r"[1-9][0-9]{0,18}", str(value)) and int(value) < 2**63,
            f"expected positive i64, got {value}")
    return int(value)


def load(path):
    imports = []
    tables = read_tables(path, imports=imports)
    for name in imports:  # Explicit execution only. One level of sibling imports.
        sibling = path.with_name(name)
        require(not sibling.is_symlink(), "symlink import")
        extra = read_tables(sibling)
        require(not (tables.keys() & extra.keys()), "ambiguous import")
        tables.update(extra)
    return tables


def slot(field):
    match = SLOT.fullmatch(field)
    require(match and match[1] == "n", f"expected a numeric slot in {field}")
    return match[2]


def predicate(pattern, row):
    """Both columns must match with one argument substitution."""
    args = {}
    for key, template in pattern.items():
        parts = re.split(r"\{v:([123])\}", template)
        regex = r"(\{n:[a-zA-Z0-9_-]+\})".join(map(re.escape, parts[::2]))
        m = re.fullmatch(regex, row[key])
        if not m:
            return
        for place, word in zip(parts[1::2], m.groups(), strict=True):
            if args.setdefault(place, slot(word)) != slot(word):
                return
    return tuple(args[i] for i in "123")


def solve(clauses, values):
    todo = list(clauses)
    while todo:
        deferred = []
        for op, (a, b, c) in todo:
            x, y, z = (values.get(k) for k in (a, b, c))
            if x is not None and y is not None:
                result = number(x + y if op == "sum" else x * y)
                require(values.setdefault(c, result) == result, f"conflict at {c}")
            elif z is not None and (x is not None or y is not None):
                value, target = (x, b) if x is not None else (y, a)
                require(op != "product" or z % value == 0, f"non-integral {target}")
                values[target] = number(z - value if op == "sum" else z // value)
            else:
                deferred.append((op, (a, b, c)))
        require(len(deferred) < len(todo), "insufficient bindings")
        todo = deferred


class Program:
    def __init__(self, path):
        t = self.tables = load(path)
        profile = t["evaluation.schemeta"].one(kind="ontog")
        entry = t[profile["entry"]].one()
        self.root = t[entry["root"]]
        require(all(ty == "n" for ty, _ in self.root.keys), "numeric constants only")
        self.inputs = {}
        for row in t[profile["inputs"]].records():
            require(row["reading"] == "bind" and row["input"] not in self.inputs, "invalid input")
            self.inputs[row["input"]] = slot(row["binding"])
        self.outputs = {}
        for row in t[profile["outputs"]].records():
            require(t[profile["forms"]].one(form=row["form"])["reading"] == "text", "text only")
            require(row["output"] not in self.outputs, "duplicate output")
            self.outputs[row["output"]] = t[row["source"]].one()[row["column"]]
        self.rule = entry[t[profile["providers"]].one(binding="n")["provider"]]
        step = t["step.schema"].one()
        self.check = step["check"]
        self.feedback = tuple((r["output"], r["input"]) for r in t[step["feedback"]].records())
        require(set(self.inputs) == {i for _, i in self.feedback}
                and len(self.inputs) == len(self.feedback), "incomplete feedback")

    @lru_cache(maxsize=8)
    def clauses(self, law):
        t = self.tables
        group = t["parts.schemeta"].one(whole=law.split(".")[1])["part"]
        names = [name for k, name in t["predicates.schemeta"].rows if k == group]
        result = []
        for row in t[law].records():
            hits = [(name, args) for name in names
                    if (args := predicate(t[name + ".predicate"].one(), row))]
            require(len(hits) == 1 and hits[0][0] in ("sum", "product"), f"unrecognized law {row}")
            result.append(hits[0])
        return tuple(result)

    def bind(self, inputs):
        require(self.inputs.keys() == inputs.keys(), "wrong inputs")
        v = {k: number(x) for k, x in self.root.one().items()}
        for name, role in self.inputs.items():
            require(role not in v, "input shadowing")
            v[role] = number(inputs[name])
        return v

    def project(self, inputs, names):
        values = self.bind(inputs)
        if any(m[2] not in values for name in names for m in SLOT.finditer(self.outputs[name])):
            solve(self.clauses(self.rule), values)
        def expand(m):
            return str(values[slot(m[0])])
        return {name: SLOT.sub(expand, self.outputs[name]) for name in names}

    def advance(self, state, reports=("zh", "en")):
        candidate = state.stage()
        try:
            names = tuple(dict.fromkeys([o for o, _ in self.feedback] + list(reports)))
            outputs = self.project(candidate.base.value, names)
            new = MappingProxyType({i: number(outputs[o]) for o, i in self.feedback})

            def checked(old, next_state):
                bindings = self.bind(old)
                for output, key in self.feedback:
                    role = slot(self.outputs[output])
                    require(bindings.setdefault(role, next_state[key]) == next_state[key],
                            "conflicting output")
                solve(self.clauses(self.check), bindings)
                return True

            candidate.verify(new, checked)
            candidate.publish()
            return outputs
        except (KeyError, ValueError):
            candidate.discard()
            raise


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("program", type=Path)
    parser.add_argument("inputs", nargs="+", metavar="KEY=NUMBER")
    parser.add_argument("--steps", type=int, default=1)
    args = parser.parse_args()
    try:
        program = Program(args.program)
        initial = dict(pair.split("=", 1) for pair in args.inputs)
        require(len(initial) == len(args.inputs) and args.steps > 0, "bad arguments")
        state = Publication(MappingProxyType({k: number(v) for k, v in initial.items()}))
        for _ in range(args.steps):
            row = program.advance(state)
            print(state.current.version, row["zh"], row["en"], sep="\t")
    except (KeyError, ValueError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    main()
