#!/usr/bin/env python3
"""Replay the finite checks and print the 0003 audit table. Python 3.10+."""
from io import BytesIO
from itertools import product
from model import DATA, R1, R2, Provider, join, read, require, summary, verify


def laws():
    words = splits = triples = 0
    images, with_length = set(), set()
    for n in range(9):
        for row in product((65, 10), repeat=n):
            word = bytes(row)
            words += 1
            value = summary(word)
            require(value == (word.count(10), (word + b"\n").find(10)), "distinguishing context")
            images.add(value)
            with_length.add((n, *value))
            for i in range(n + 1):
                splits += 1
                x = summary(word[:i])
                require(join(x, summary(word[i:])) == value, "split")
                for j in range(i, n + 1):
                    triples += 1
                    y, z = summary(word[i:j]), summary(word[j:])
                    require(join(join(x, y), z) == value == join(x, join(y, z)), "associativity")
    sizes = words, splits, triples, len(images), len(with_length)
    require(sizes == (511, 4097, 18943, 45, 129), "unexpected enumeration")
    a, b = b"\n\nA", b"\nA\n"
    require(summary(a) == summary(b) and a[1:2].count(10) != b[1:2].count(10), "slice")
    require(join(summary(b"\n"), summary(b"\n")) == (2, 0), "shared occurrence")
    require(summary(b"A\nX") == summary(b"A\nY") and b"A\nX"[2:] != b"A\nY"[2:], "suffix")
    require(sum(v.count(b"\r\n") for v in (b"\r", b"\n")) != b"\r\n".count(b"\r\n"), "CRLF")


def reject_changes():
    # The parent must also be checked when each child is individually correct.
    for i, column, new in [(0, 1, "other"), (0, 2, "r2"), (1, 3, "scalar"),
                           (2, 6, "crlf"), (2, 7, "3"), (0, 8, "0")]:
        t = read()
        row = list(t["summaries"][i])
        row[column] = new
        t["summaries"][i] = tuple(row)
        reject(t)
    for children in [("ending", "opening"), ("opening", "whole"), ("opening", "missing")]:
        t = read()
        t["joins"][0] = ("whole", *children)
        reject(t)
    for stop in (3, 5):
        t = read()
        row = t["summaries"][0]
        t["summaries"][0] = (*row[:5], str(stop), "lf-v1", "0", str(stop))
        reject(t)  # Both leaves still true. The cover has a gap or overlap.


def reject(t):
    try:
        verify(t)
    except ValueError:
        return
    raise AssertionError("bad evidence admitted")


def run():
    t = read()
    cold, warm = Provider(t), Provider(t, warm=True)
    require((cold.checked, warm.checked) == (0, 9), "leaf reads")
    comparisons = 0
    for key, data in DATA.items():
        for a in range(len(data) + 1):
            for b in range(a, len(data) + 1):
                x = data[a:b]
                for op, expected in (("count-lf", x.count(10)),
                                     ("first-lf", x.find(10) if 10 in x else None)):
                    for provider in (cold, warm):
                        result = provider.query("owner", op, key, a, b)
                        require(result and result.value == expected, "oracle mismatch")
                        comparisons += 1
    require(comparisons == 440, "missing queries")

    def count(p, a=0, b=9, key=R1, role="owner"):
        return p.query(role, "count-lf", key, a, b)

    print("case\tplan\tquote\tinspected\tmoved\tanswer\tcursor")
    def show(name, result, expected, cursor="-"):
        row = (str(result.plan), result.plan.quote, result.inspected, result.moved, result.value)
        require(row == expected, name)
        print(name, *row, cursor, sep="\t")

    show("cold-small", count(cold, 0, 3), ("fetch", 7, 3, 3, 0))
    show("cold-full", count(cold), ("scan", 16, 9, 0, 2))
    show("warm-full", count(warm), ("reuse", 1, 0, 0, 2))
    show("warm-slice", count(warm, 1, 9), ("combine(fetch,reuse)", 9, 3, 3, 2))
    show("warm-first", warm.query("owner", "first-lf", R1, 0, 9), ("reuse", 1, 0, 0, 5))
    show("warm-other-version", count(warm, key=R2), ("scan", 16, 9, 0, 1))
    show("guest-total", count(warm, role="guest"), ("reuse", 1, 0, 0, 2))
    require(count(warm, 1, 2, role="guest") is None, "singleton leak")
    require(warm.query("guest", "first-lf", R1, 0, 9) is None, "projection leak")
    t["access"][:] = [r for r in t["access"] if r[0] != "guest"]
    require(count(warm, role="guest") is None, "revocation")
    t["offers"].remove(("archive", "scan", "7", "1"))
    show("no-scan", count(cold), ("fetch", 19, 9, 9, 2))
    t["offers"].append(("archive", "scan", "0", "1"))
    show("new-price", count(cold, 0, 3), ("scan", 3, 3, 0, 0))
    t["methods"].remove(("preserve", "reuse", "exact-evidence"))
    require(str(count(warm).plan) == "scan", "missing obligation")
    t["snapshot.protocol"].remove(("count-lf", "count", "preserve"))
    require(count(warm) is None, "absent protocol operation")

    # Move the cut after the first LF, keep only the left certificate.
    u = read()
    u["cuts"][:] = [("notice", "r1", "6")]
    u["joins"].clear()
    u["summaries"][:] = [("prefix", "notice", "r1", "byte", "0", "6", "lf-v1", "1", "5")]
    early = Provider(u, warm=True).query("owner", "first-lf", R1, 0, 9)
    show("prefix-only", early, ("combine(reuse,fetch)", 9, 0, 0, 5))

    stream = BytesIO(DATA[R1])
    require(warm.consume("guest", stream) is None and stream.tell() == 0, "forbidden read")
    show("live", warm.consume("owner", stream), ("pull", 6, 6, 0, 5), stream.tell())
    require(stream.tell() == 6 and stream.read() == b"C\nD", "bad continuation")
    for data, value, pos in [(b"", None, 0), (b"AB", None, 2), (b"\nX", 0, 1)]:
        stream = BytesIO(data)
        require((warm.consume("owner", stream).value, stream.tell()) == (value, pos), "edge pull")


if __name__ == "__main__":
    laws()
    reject_changes()
    run()
