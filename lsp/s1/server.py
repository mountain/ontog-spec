#!/usr/bin/env python3
"""S1 · static OntoG editor over LSP 3.17 stdio. No URI is ever opened."""
from bisect import bisect_left, bisect_right
import json
from pathlib import Path
import re
import sys

from publication import Publication
from source import parse
from tables import read_tables

PROFILE = read_tables(Path(__file__).with_name("editor.ontog"))
REQUESTS = PROFILE[PROFILE["editor.schema"].one()["requests"]]
VIEWS = {r["ask"]: r["answer"] for r in REQUESTS.records()}
CAPABILITIES = {
    "positionEncoding": "utf-16",
    "textDocumentSync": {"openClose": True, "change": 2},
    **{r["offer"]: {"triggerCharacters": [":"]} if r["answer"] == "role-names" else True
       for r in REQUESTS.records()},
}


class Positions:
    """Convert half-open code point spans to UTF-16. Never split a surrogate pair."""
    def __init__(self, text):
        self.starts = [0]
        self.ends = []
        for br in re.finditer(r"\r\n|\r|\n", text):
            self.ends.append(br.start())
            self.starts.append(br.end())
        self.ends.append(len(text))
        self.wide = [m.start() for m in re.finditer(r"[\U00010000-\U0010ffff]", text)]
        self.second = [i + n + 1 for n, i in enumerate(self.wide)]

    def units(self, i):
        return i + bisect_left(self.wide, i)

    def offset(self, pos, *, edit=False):
        line, col = pos["line"], pos["character"]
        if not (type(line) is int and 0 <= line < len(self.starts)
                and type(col) is int and col >= 0):
            raise ValueError("invalid position")
        u = self.units(self.starts[line]) + col
        if u > self.units(self.ends[line]):
            if edit:
                raise ValueError("edit outside line")
            return self.ends[line]
        count = bisect_left(self.second, u)
        if count < len(self.second) and self.second[count] == u:
            raise ValueError("position splits a surrogate pair")
        return u - count

    def position(self, i):
        line = bisect_right(self.starts, i) - 1
        col = self.units(min(i, self.ends[line])) - self.units(self.starts[line])
        return {"line": line, "character": col}

    def span(self, bounds):
        return {"start": self.position(bounds[0]), "end": self.position(bounds[1])}


def apply_changes(text, changes):
    if not isinstance(changes, list) or not changes:
        raise ValueError("missing changes")
    for change in changes:
        replacement = change["text"]
        if not isinstance(replacement, str):
            raise ValueError("missing source")
        if "range" not in change:
            text = replacement
            continue
        index, bounds = Positions(text), change["range"]
        lo = index.offset(bounds["start"], edit=True)
        hi = index.offset(bounds["end"], edit=True)
        units = index.units(hi) - index.units(lo)
        length = change.get("rangeLength", units)
        if lo > hi or type(length) is not int or length != units:
            raise ValueError("inconsistent edit range")
        text = text[:lo] + replacement + text[hi:]
    return text


def completion(doc, index, cursor):
    """Suggest locally observed spellings. Never expand a role to its value."""
    line = bisect_right(index.starts, cursor) - 1
    before = doc.text[index.starts[line]:cursor]
    prefix = re.search(r"\{([^{}:\s]+):([\w-]*)$", before)
    if not prefix:
        return [{"label": name, "kind": 6} for name in sorted({n for n, _ in doc.variables})]
    start = cursor - len(prefix[2])
    tail = re.compile(r"[\w-]*").match(doc.text, cursor)
    span = index.span((start, tail.end()))
    names = {n[1:-1].partition(":")[2] for n, _ in doc.variables
             if n.startswith("{" + prefix[1] + ":")}
    return [{"label": name, "kind": 6, "textEdit": {"range": span, "newText": name}}
            for name in sorted(names) if name.startswith(prefix[2])]


def observe(view, params, uri, snapshot):
    doc = snapshot.value
    index = Positions(doc.text)

    def location(span):
        return {"uri": uri, "range": index.span(span)}

    if view == "definitions":
        return [{"name": d.name, "kind": 2, "location": location(d.span)}
                for d in doc.definitions]
    cursor = index.offset(params["position"])
    if view == "role-names":
        return completion(doc, index, cursor)

    def hit(items):
        return next(((name, span) for name, span in items if span[0] <= cursor < span[1]), None)

    slot = hit(doc.variables)
    if view == "equal-slots":
        return [{"range": index.span(span), "kind": 1}
                for name, span in doc.variables if slot and slot[0] == name]
    ref = hit(doc.references) or hit((d.name, d.selection) for d in doc.definitions)
    if view == "local-targets":
        if not ref:
            return []
        name = ref[0]
        return [location(d.selection) for d in doc.definitions
                if d.name == name or ("." not in name and d.name.split(".", 1)[0] == name)]
    if view == "description":
        item = slot or ref
        if not item:
            return None
        name, span = item
        if slot:
            count = sum(n == name for n, _ in doc.variables)
            description = f"{name} · {count} matching slot(s)"
        else:
            description = name
        return {"contents": {"kind": "plaintext", "value": f"{description} · v{snapshot.version}"},
                "range": index.span(span)}
    raise ValueError("unsupported static view")


def send(**fields):
    body = json.dumps({"jsonrpc": "2.0", **fields}, ensure_ascii=False,
                      separators=(",", ":")).encode("utf-8")
    sys.stdout.buffer.write(f"Content-Length: {len(body)}\r\n\r\n".encode("ascii") + body)
    sys.stdout.buffer.flush()


def receive():
    length = None
    stream = sys.stdin.buffer
    while line := stream.readline(8193):
        if len(line) > 8192:
            raise ValueError("oversized frame header")
        if line in (b"\r\n", b"\n"):
            if length is None or not 0 < length <= 64 * 1024 * 1024:
                raise ValueError("invalid frame length")
            body = stream.read(length)
            if len(body) != length:
                raise EOFError
            return json.loads(body.decode("utf-8"))
        key, _, value = line.partition(b":")
        if key.lower() == b"content-length":
            length = int(value)
    raise EOFError


def diagnostics(uri, snapshot, *, closed=False):
    items = []
    if not closed:
        index = Positions(snapshot.value.text)
        for code, bounds in snapshot.value.findings:
            items.append({"range": index.span(bounds), "code": code, "severity": 2,
                          "source": "ontog-s1", "message": code.replace("-", " ")})
    send(method="textDocument/publishDiagnostics",
         params={"uri": uri, "version": snapshot.version, "diagnostics": items})


class Buffer(Publication):
    """Keep the last readable snapshot separate from the editor's last edit."""
    def __init__(self, version):
        super().__init__(None, version - 1)
        self.seen = version - 1


def update(files, method, params):
    item = params["textDocument"]
    uri = item["uri"]
    if not isinstance(uri, str):
        raise ValueError("invalid URI")
    uri.encode("utf-8")
    if method == "textDocument/didClose":
        if uri in files:
            diagnostics(uri, files.pop(uri).current, closed=True)
        return
    version = item["version"]
    if type(version) is not int:
        raise ValueError("invalid version")
    if method == "textDocument/didOpen":
        if uri in files:
            return
        publication = Buffer(version)
        changes = [{"text": item["text"]}]
    else:
        publication = files[uri]
        changes = params.get("contentChanges")
    if version <= publication.seen:
        return
    missing_base = publication.seen != publication.current.version
    publication.seen = version
    if missing_base and not (isinstance(changes, list) and changes
                             and isinstance(changes[0], dict) and "range" not in changes[0]):
        return  # A full replacement or a close/open is needed to resynchronize.
    candidate = publication.stage(version)
    try:
        old = candidate.base.value
        text = apply_changes(old.text if old else "", changes)
        text.encode("utf-8")  # Reject isolated surrogates from malformed JSON strings.
        doc = parse(text)
        candidate.verify(doc, lambda _, value: value.restore() == text)
        snapshot = candidate.publish()
    except (ValueError, KeyError, TypeError):
        candidate.discard()
        raise
    files[uri] = publication
    diagnostics(uri, snapshot)


def main():
    files = {}
    phase = "start"
    while True:
        try:
            message = receive()
        except EOFError:
            return 0
        except (json.JSONDecodeError, UnicodeDecodeError):
            send(id=None, error={"code": -32700, "message": "Parse error"})
            continue
        except ValueError:
            return 1
        if not isinstance(message, dict) or not isinstance(message.get("method"), str):
            if not isinstance(message, dict) or not ("result" in message or "error" in message):
                send(id=None, error={"code": -32600, "message": "Invalid request"})
            continue
        method = message["method"]
        params = message.get("params", {})
        if "id" not in message:
            if method == "exit":
                return 0 if phase == "shutdown" else 1
            if phase == "ready" and method in ("textDocument/didOpen", "textDocument/didChange",
                                               "textDocument/didClose"):
                try:
                    update(files, method, params)
                except (ValueError, KeyError, TypeError):
                    pass  # No response to notifications. The prior snapshot remains current.
            continue
        request = message["id"]
        if method == "initialize" and phase == "start":
            phase = "ready"
            send(id=request, result={"capabilities": CAPABILITIES, "serverInfo": {"name": "ontog-s1"}})
        elif phase != "ready" or method == "initialize":
            send(id=request, error={"code": -32002 if phase == "start" else -32600,
                                    "message": "Invalid server state"})
        elif method == "shutdown":
            phase = "shutdown"
            send(id=request, result=None)
        elif method in VIEWS:
            try:
                uri = params["textDocument"]["uri"]
                result = observe(VIEWS[method], params, uri, files[uri].current)
            except (KeyError, ValueError, TypeError):
                send(id=request, error={"code": -32602, "message": "Invalid document or position"})
            else:
                send(id=request, result=result)
        else:
            send(id=request, error={"code": -32601, "message": "Method not found"})


if __name__ == "__main__":
    sys.exit(main())
