"""Read trusted, vertical field tables. No import is ever followed by the editor."""
from dataclasses import dataclass
from pathlib import Path
import re

SLOT = re.compile(r"\{([a-z][a-z0-9-]*):([a-zA-Z0-9_-]+)\}")
BLOCK = re.compile(r"([a-z0-9-]+\.[a-z0-9-]+)[ \t]+\{")


@dataclass(frozen=True)
class Table:
    keys: tuple
    rows: tuple

    def records(self):
        for row in self.rows:
            yield dict(zip((key[1] for key in self.keys), row, strict=True))

    def one(self, **match):
        candidates = [r for r in self.records() if match.items() <= r.items()]
        if len(candidates) != 1:
            raise ValueError(f"expected one row for {match}, found {len(candidates)}")
        return candidates[0]


def read_tables(path, *, imports=None, sentences=False):
    """Small trusted profile subset. Only an explicit runner may collect sibling imports."""
    return parse_tables(Path(path).read_text(encoding="utf-8-sig"),
                        imports=imports, sentences=sentences)


def parse_tables(text, *, imports=None, sentences=False):
    tables, active, patterns = {}, None, {}
    for line in text.splitlines():
        s = line.strip(" \t")
        if s.startswith(("# ", "#\t")):
            continue
        if active is None:
            if not s:
                continue
            if imports is not None and re.fullmatch(r"\{[a-z0-9-]+\.ontog\}", s):
                imports.append(s[1:-1])
                continue
            match = BLOCK.fullmatch(line.rstrip())
            if not match or match[1] in tables or match[1] in patterns:
                raise ValueError(f"bad or duplicate definition {line}")
            active, groups = match[1], [[]]
        elif line.rstrip() == "}":
            header, *rows = [block for block in groups if block]
            if len(header) != 1:
                raise ValueError(f"bad header in {active}")
            cols = [SLOT.fullmatch(s) for s in header[0].split("｜")]
            if not all(cols) and sentences:
                patterns[active] = (header[0], rows)
                active = None
                continue
            if not all(cols) or len(set(m[2] for m in cols)) != len(cols):
                raise ValueError(f"bad field list in {active}")
            if any(len(row) != len(cols) for row in rows):
                raise ValueError(f"wrong number of fields in {active}")
            tables[active] = Table(tuple(m.groups() for m in cols), tuple(map(tuple, rows)))
            active = None
        elif not s:
            if groups[-1]:
                groups.append([])
        else:
            if not line.startswith("    "):
                raise ValueError("the examples use a four-space margin")
            groups[-1].append(line[4:])
    if active:
        raise ValueError(f"unfinished {active}")
    for name, (header, rows) in patterns.items():
        tables[name] = read_sentence(tables, header, rows)
    return tables


def read_sentence(tables, header, rows):
    """WD1 C1 subset. Follow only matching dictionary prefixes. Stop at ambiguity."""
    slots = list(SLOT.finditer(header))
    keys = tuple(m.groups() for m in slots)
    if not keys or len({role for _, role in keys}) != len(keys) or len(keys) > 32:
        raise ValueError("expected 1 to 32 distinct named fields")
    words = []
    for kind, _ in keys:
        entries = tuple(tables[kind + ".relation"].records())
        if not entries or any(not r["zh"] or not r["id"] for r in entries):
            raise ValueError("expected literal nonempty zh and id columns")
        words.append(entries)

    def match(text, k=0, offset=0):
        start = slots[k-1].end() if k else 0
        if k == len(keys):
            if text[offset:] == header[start:]:
                yield ()
            return
        literal = header[start:slots[k].start()]
        if not text.startswith(literal, offset):
            return
        offset += len(literal)
        for row in words[k]:
            if text.startswith(row["zh"], offset):
                for tail in match(text, k+1, offset+len(row["zh"])):
                    yield (row["id"], *tail)

    records = []
    for row in rows:
        text = "｜".join(row)
        matches = match(text)
        one = next(matches, None)
        if one is None or next(matches, None) is not None:
            raise ValueError(f"expected one reading of {text}")
        records.append(one)
    return Table(keys, tuple(records))
