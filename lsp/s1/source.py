"""Static S1 views of Unicode editor buffers, driven by the trusted S0 profile."""
from collections import Counter
from dataclasses import dataclass
from pathlib import Path
import re

from tables import read_tables

Span = tuple[int, int]
PROFILE = read_tables(Path(__file__).resolve().parents[1] / "profile" / "source.ontog")
SCHEMA = PROFILE[dict(PROFILE["schemata.relation"].rows)["read"]]
SETTINGS = dict(zip((role for _, role in SCHEMA.keys), SCHEMA.rows[0], strict=True))
STEPS = PROFILE[SETTINGS["steps"]].rows
COLUMNS = dict(PROFILE[SETTINGS["columns"]].rows)
PAIRS = {kind: (chr(int(lo)), chr(int(hi)))
         for kind, lo, hi in PROFILE[SETTINGS["pairs"]].rows}
OPEN = dict(PAIRS.values())
CLOSE = set(OPEN.values())
ROLE = SETTINGS["role"]
DECLARATION = re.compile(r"([^. \t]+\.[^ \t]+)[ \t]+\{")


@dataclass
class Definition:
    name: str
    span: Span
    selection: Span


class Document:
    def __init__(self, text):
        self.text = text
        self.pieces: list[str] = []
        self.definitions: list[Definition] = []
        self.references: list[tuple[str, Span]] = []
        self.variables: list[tuple[str, Span]] = []
        self.findings: list[tuple[str, Span]] = []

    def restore(self) -> str:
        return "".join(self.pieces)


@dataclass
class Frame:
    start: int
    close: str
    colon: int | None = None
    nested: bool = False
    malformed: bool = False


def scan(doc, a, b):
    """Recover at a matching outer closer or line end, without recursive descent."""
    s = doc.text
    stack = []
    pending = Counter()
    first = len(doc.findings)
    for i in range(a, b + 1):
        ch = s[i] if i < b else None
        if ch in OPEN:
            if stack:
                stack[-1].nested = True
                if stack[-1].colon is not None:
                    stack[-1].malformed = True
            stack.append(Frame(i, OPEN[ch]))
            pending[OPEN[ch]] += 1
        elif ch == ROLE and stack:
            if stack[-1].colon is None:
                stack[-1].colon = i
            else:
                stack[-1].malformed = True
        elif ch is None or ch in CLOSE:
            if ch and not pending[ch]:
                doc.findings.append(("stray-closer", (i, i + 1)))
                continue
            while stack:
                f = stack.pop()
                pending[f.close] -= 1
                closed = ch == f.close
                span = f.start, i + int(closed)
                lo, hi = f.start + 1, f.colon if f.colon is not None else i
                bad = f.malformed or lo == hi
                if not closed:
                    doc.findings.append(("open-expression", span))
                elif bad or (not f.nested and s[lo] == "(" and s[hi-1] != ")"):
                    doc.findings.append(("unknown-expression", span))
                if f.colon == i - 1:
                    doc.findings.append(("missing-role", (i, i)))
                # Dynamic names, ports and selectors are not static definition targets.
                if closed and not (bad or f.nested) and f.close == PAIRS["text"][1]:
                    name = s[lo:hi]
                    if (not stack or f.colon is not None) and not name.startswith(("(", "_")):
                        doc.references.append((name, (lo, hi)))
                        if f.colon is not None and f.colon + 1 < i:
                            doc.variables.append((s[f.start:i+1], span))
                if closed:
                    break
    # Match the reader's opening order even when inner expressions close first.
    doc.findings[first:] = sorted(doc.findings[first:], key=lambda item: item[1][0])


def header(text):
    left, right = PAIRS["text"]
    columns = []
    for slot in text.split(SETTINGS["divider"]):
        inner = slot[1:-1]
        name, _, role = inner.partition(ROLE)
        if not (slot.startswith(left) and slot.endswith(right) and name and role):
            return None
        if left in inner or right in inner:
            return None
        columns.append(COLUMNS.get(name, COLUMNS["any"]))
    return columns


def parse(text: str) -> Document:
    doc = Document(text)
    state, margin = SETTINGS["start"], ""
    definition = columns = record = None
    fields = 0

    def finish():
        if record is not None and columns is not None and fields != len(columns):
            code = "short-record" if fields < len(columns) else "extra-field"
            doc.findings.append((code, record))

    offset = int(text.startswith("\ufeff"))
    if offset:
        doc.pieces.append(text[:offset])
    while offset < len(text):
        lf = text.find("\n", offset)
        end = len(text) if lf < 0 else lf + 1
        hi = end if lf < 0 else lf - int(lf > offset and text[lf-1] == "\r")
        raw = text[offset:hi]
        prefix = raw[:len(raw) - len(raw.lstrip(" \t"))]
        body = raw.strip(" \t")
        a, b = offset + len(prefix), offset + len(prefix) + len(body)
        doc.pieces.extend((prefix, body, text[b:hi], text[hi:end]))
        opening = DECLARATION.fullmatch(body)
        if not body.strip():
            event = "blank"
        elif raw[len(prefix):].startswith((SETTINGS["comment"] + " ", SETTINGS["comment"] + "\t")):
            event = "comment"
        elif opening:
            event = "open"
        elif body == "}" and prefix == margin:
            event = "close"
        elif body.startswith("{") and body.endswith(".ontog}"):
            event = "import"
        else:
            event = "content"
        action, dest = next((op, to) for src, on, op, to in STEPS
                            if src in ("any", state) and on in ("any", event))
        state = state if dest == "same" else dest
        if action not in ("note", "extend"):
            finish()
            fields, record = 0, None
        if action == "include":
            doc.references.append((body[1:-1], (a + 1, b - 1)))
        elif action == "enter":
            margin, columns, headed = prefix, None, False
            name = opening[1]
            definition = Definition(name, (a, len(text)), (a, a + len(name)))
            doc.definitions.append(definition)
        elif action == "leave":
            definition.span = (definition.span[0], b)
            if not headed:
                doc.findings.append(("missing-header", (a, a)))
            definition, margin = None, ""
        elif action == "header":
            headed, columns = True, header(body)
            scan(doc, a, b)
        elif action in ("begin", "extend", "missing-gap"):
            if action == "missing-gap":
                doc.findings.append(("missing-gap", (a, a)))
            record = (record[0] if record else offset, hi)
            mode = columns[fields] if columns and fields < len(columns) else "expression"
            fields += 1
            if mode == "reference":
                doc.references.append((body, (a, b)))
            elif mode == "expression" and body.lstrip("\\") != "}":
                scan(doc, a, b)
        elif action == "fragment":
            code = "open-import" if body.startswith("{") and not body.endswith("}") else "fragment"
            doc.findings.append((code, (a, b)))
            scan(doc, a, b)
        offset = end
    finish()
    if definition:
        doc.findings.append(("open-definition", definition.span))
    return doc
