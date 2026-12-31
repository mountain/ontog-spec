#!/usr/bin/env python3
"""Black box LSP replay over real stdio plus reader tests."""
import io
import json
from pathlib import Path
import subprocess
import sys
import unittest

from source import parse
from server import Positions

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LIFE = (ROOT / "research/cells/life.ontog").read_text()
HEAT = (ROOT / "research/qingdai/qingdai.ontog").read_text()
U, V = "untitled:life.ontog", "untitled:qingdai.ontog"


def point(line, char):
    return {"line": line, "character": char}


def edit(line, column, text):
    p = point(line, column)
    return {"range": {"start": p, "end": p}, "text": text}


def wire(messages):
    frames = bytearray()
    for method, params, *ident in messages:
        body = {"jsonrpc": "2.0", "method": method, "params": params}
        if ident:
            body["id"] = ident[0]
        raw = json.dumps(body, ensure_ascii=False).encode()
        frames.extend(f"Content-Length: {len(raw)}\r\n\r\n".encode() + raw)
    child = subprocess.run([sys.executable, "-B", HERE / "server.py"], input=frames,
                           capture_output=True, timeout=10, check=True)
    stream = io.BytesIO(child.stdout)
    while header := stream.readline():
        if stream.readline() != b"\r\n":
            raise ValueError("incorrect framing")
        n = int(header.removeprefix(b"Content-Length: "))
        yield json.loads(stream.read(n))


def at(text, word, last=False):
    i = text.rindex(word) if last else text.index(word)
    return point(text[:i].count("\n"), len(text[:i].split("\n")[-1]))


def ask(method, uri, pos, request):
    return "textDocument/"+method, {"textDocument": {"uri": uri}, "position": pos}, request


def opening(uri, text):
    return "textDocument/didOpen", {"textDocument": {
        "uri": uri, "languageId": "ontog", "version": 1, "text": text}}


def change(uri, version, *changes):
    return "textDocument/didChange", {"textDocument": {"uri": uri, "version": version},
                                       "contentChanges": changes}


def close(uri):
    return "textDocument/didClose", {"textDocument": {"uri": uri}}


class Protocol(unittest.TestCase):
    def test_stdio(self):
        fixture = (HERE.parent / "fixtures/unfinished-table.ontog").read_text()
        pos = at(HEAT, "{n:west}")
        packets = list(wire([
            ("initialize", {"processId": None, "rootUri": None, "capabilities": {}}, 1),
            ("initialized", {}), opening(U, LIFE), opening(V, HEAT),
            ask("documentSymbol", U, point(0, 0), 2),
            ask("definition", U, at(LIFE, "life.relation", True), 3),
            ask("hover", V, pos, 4), ask("documentHighlight", V, pos, 5),
            change(U, 3, {"text": fixture}),
            # The second position sees the first edit, including the surrogate pair.
            change(U, 4, edit(3, 4, "🌧中"), edit(3, 45, "d}\r\n}")),
            change(U, 2, {"text": "outdated"}),
            # Splitting that pair must also invalidate the preceding insertion.
            change(U, 5, edit(0, 0, "x"), edit(3, 5, "x")),
            # This edit would be valid on v4, but was based on the rejected v5.
            change(U, 6, edit(0, 0, "x")),
            ask("documentSymbol", U, point(0, 0), 6),
            ask("hover", V, pos, 7),
            change(V, 2, {"text": HEAT + "\ntrial.relation {\n    {template:note}\n\n    {n:"}),
            ask("completion", V, point(HEAT.count("\n")+4, 7), 8),
            change(U, 7, {"text": LIFE}), change(U, 8, edit(0, 0, " ")),
            close(U), opening(U, LIFE), close(U), close(V),
            ("shutdown", None, 9), ("exit", None)
        ]))
        replies = {p["id"]: p["result"] for p in packets if "id" in p}
        self.assertEqual(len(replies), 9)
        self.assertIsNone(replies[9])
        self.assertEqual(replies[1]["capabilities"]["positionEncoding"], "utf-16")
        self.assertEqual(len(replies[2]), 6)
        self.assertEqual(replies[3][0]["range"]["start"], at(LIFE, "life.relation"))
        self.assertEqual(replies[3][0]["uri"], U)
        self.assertIn("{n:west}", replies[4]["contents"]["value"])
        self.assertEqual(len(replies[5]), HEAT.count("{n:west}"))
        self.assertEqual([v["name"] for v in replies[6]], ["address.article"])
        self.assertEqual(replies[6][0]["location"]["range"]["start"], point(0, 0))
        self.assertEqual(replies[4], replies[7])
        self.assertIn("next-west", {v["label"] for v in replies[8]})
        updates = [p["params"] for p in packets if p.get("method") == "textDocument/publishDiagnostics"]
        self.assertEqual([(p["uri"], p["version"]) for p in updates],
                         [(U,1), (V,1), (U,3), (U,4), (V,2), (U,7), (U,8), (U,8),
                          (U,1), (U,1), (V,2)])
        self.assertEqual([i for i, p in enumerate(updates) if p["diagnostics"]], [2, 4])
        findings = {d["code"]: d["range"] for d in updates[2]["diagnostics"]}
        self.assertEqual(set(findings), {"missing-role", "open-definition", "open-expression"})
        self.assertEqual(findings["open-expression"], {"start": point(3,28), "end": point(3,42)})
        self.assertEqual(findings["missing-role"]["start"], point(3,42))

    def test_boundaries(self):
        index = Positions("🌧中\r\n🌡\n")
        for i in [0, 1, 2, 4, 5, 6]:
            self.assertEqual(index.offset(index.position(i)), i)
        self.assertEqual(index.position(2), point(0, 3))
        with self.assertRaises(ValueError):
            index.offset(point(0, 1))

    def test_editor_prefixes(self):
        files = list((HERE.parent / "fixtures").glob("*.ontog")) + [HERE.parent / "profile/source.ontog"]
        self.assertEqual(len(files), 16)
        for file in files:
            text = file.read_bytes().decode()
            for end in range(len(text)+1):
                self.assertEqual(parse(text[:end]).restore(), text[:end])
        for text in (LIFE, HEAT, (HERE / "editor.ontog").read_text()):
            self.assertFalse(parse(text).findings)


if __name__ == "__main__":
    unittest.main()
