#!/usr/bin/env python3
"""Tie the public Metamath conclusions to independently parsed OntoG claims.

This checks the export boundary and the two-state interpretation. The Metamath
verifier, run separately, is responsible for validating the actual proof steps.
"""
import argparse
import itertools
import re
from pathlib import Path


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def prefix(text):
    """Parse a single space, folding a juxtaposition to the left at each depth."""
    text = re.sub(r"\{form:([a-z])\}", r"\1", "".join(text.split()))
    spaces = [None]
    for ch in text:
        if ch == "(":
            spaces.append(None)
            continue
        if ch == ")":
            require(len(spaces) > 1, "unexpected closing mark")
            atom = ("cross", spaces.pop() or "blank")
        elif ch == "ε":
            atom = "blank"
        else:
            require("a" <= ch <= "z", f"invalid form token {ch!r}")
            atom = ch
        last = spaces[-1]
        spaces[-1] = atom if last is None else ("beside", last, atom)
    require(len(spaces) == 1, "unfinished mark")
    # Emit prefix without calling the Rust parser or using recursion.
    stack, out = [spaces.pop() or "blank"], []
    while stack:
        node = stack.pop()
        if isinstance(node, tuple):
            out.append(node[0])
            stack.extend(reversed(node[1:]))
        else:
            out.append(node)
    return out


def value(term, env):
    stack = []
    for token in reversed(term):
        if token == "beside":
            a, b = stack.pop(), stack.pop()
            stack.append(a or b)
        elif token == "cross":
            stack.append(not stack.pop())
        else:
            stack.append(False if token == "blank" else env[token])
    return stack.pop()


def goals(path):
    lines = [s.strip() for s in path.read_text(encoding="utf-8-sig").splitlines()]
    starts = [i for i, s in enumerate(lines) if re.fullmatch(r"claims\.relation\s*\{", s)]
    require(len(starts) == 1, "expected one claims.relation")
    data = []
    for line in lines[starts[0] + 1:]:
        if line == "}":
            break
        if line and not line.startswith(("# ", "#\t")):
            data.append(line)
    else:
        raise ValueError("unclosed claims.relation")
    header = "{name:claim}｜{form:left}｜{form:right}"
    require(data and "".join(data[0].split()) == header, "unexpected claims header")
    require(len(data) > 1 and len(data) % 3 == 1, "expected nonempty triples")
    expected, cases = {}, 0
    for i in range(1, len(data), 3):
        name, lhs, rhs = data[i:i + 3]
        require(re.fullmatch("[a-z0-9-]+", name) and name not in expected,
                f"invalid or duplicate claim {name}")
        a, b = prefix(lhs), prefix(rhs)
        expected[name] = ["eq", *a, *b]
        names = sorted({v for v in a + b if len(v) == 1})
        for vals in itertools.product((False, True), repeat=len(names)):
            env = dict(zip(names, vals))
            if value(a, env) != value(b, env):
                raise ValueError(f"counterexample to {name} at {env}")
            cases += 1
    return expected, cases


def tokens(raw):
    comment = False
    for token in raw.decode("ascii").split():
        if token == "$(":
            require(not comment, "nested comment")
            comment = True
        elif token == "$)":
            require(comment, "unmatched comment close")
            comment = False
        elif not comment:
            yield token
    require(not comment, "unfinished comment")


def audit(source, database, basis):
    expected, cases = goals(source)
    body, fixed = database.read_bytes(), basis.read_bytes()
    require(fixed.strip() and body.startswith(fixed), "static basis does not match")
    require(fixed[-1:].isspace() or body[len(fixed):len(fixed)+1].isspace(),
            "basis ends inside a token")
    labels, proved = set(), set()
    proofs = axioms = hypotheses = 0
    # Scan the two parts separately. A comment or scope may not cross the join.
    for trusted, raw in [(True, fixed), (False, body[len(fixed):])]:
        depth = 0
        stream = tokens(raw)
        for token in stream:
            if token in ("${", "$}"):
                depth += 1 if token == "${" else -1
                require(depth >= 0, "unmatched scope close")
                continue
            if token in ("$c", "$v", "$d"):
                require(trusted, f"new declaration {token}")
                label, kind = None, token
            else:
                label = token
                require(re.fullmatch("[A-Za-z0-9_.-]+", label) and label not in labels,
                        f"invalid or duplicate label {label}")
                labels.add(label)
                kind = next(stream, None)
                allowed = ("$a", "$e", "$f", "$p") if trusted else ("$e", "$p")
                require(kind in allowed, f"unexpected {kind} after {label}")
            if kind == "$e":
                require(depth > 0, f"global hypothesis {label}")
                hypotheses += 1
            if kind == "$a":
                axioms += 1
            formula, proof = [], None
            for part in stream:
                if part == "$.":
                    break
                if part == "$=" and kind == "$p" and proof is None:
                    proof = []
                else:
                    require("$" not in part, f"unexpected directive {part} in {token}")
                    if proof is None:
                        formula.append(part)
                    else:
                        require("?" not in part, f"incomplete proof {token}")
                        proof.append(part)
            else:
                raise ValueError(f"unterminated statement {token}")
            require(formula, f"empty statement {token}")
            if kind == "$p":
                require(proof, f"missing proof {token}")
                proofs += 1
            if label in expected:
                require(not trusted and kind == "$p" and depth == 0,
                        f"{label} must be a public theorem outside the basis and scopes")
                require(formula == expected[label], f"literal conclusion mismatch for {label}")
                proved.add(label)
        require(depth == 0, "unclosed scope")
    require(proved == expected.keys(), f"missing claims {sorted(expected.keys() - proved)}")
    print(f"Static basis matched, {axioms} fixed axioms, {proofs} proofs, "
          f"{hypotheses} scoped essential hypotheses.")
    print(f"{len(proved)} public conclusions matched exactly, "
          f"{cases} Boolean valuations passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("claims", "database", "basis"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    try:
        audit(args.claims, args.database, args.basis)
    except (OSError, ValueError) as error:
        parser.exit(1, f"audit failed: {error}\n")
