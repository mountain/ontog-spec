#!/usr/bin/env python3
"""Replay one partial update protocol over memory, file names and TCP frames."""
import json
import os
from pathlib import Path
import re
import socket
from struct import Struct
from tempfile import TemporaryDirectory

from model import DATA, R1, read, require, summary

RULES = read()["publication.protocol"]
HEADER = Struct("!QI")  # base generation, payload length in bytes
INITIAL = DATA[R1]


class Publication:
    """A single writer. The public state is one immutable (generation, payload) pair."""
    def __init__(self):
        self.visible = 0, INITIAL
        self.phase = "published"
        self.pending = None

    def act(self, event, update=None, candidate=None):
        matches = [(check, after) for before, op, check, after in RULES
                   if (self.phase, event) == (before, op)]
        require(len(matches) == 1, "unavailable transition")
        [(check, after)] = matches
        gen, old = self.visible
        if (event, check) == ("stage", "read-current"):
            i, value = update
            require(0 <= i < len(old) and 0 <= value < 256, "bad update")
            self.pending = (gen, old, i, value)
        elif (event, check) == ("verify", "exact-update"):
            base, source, i, value = self.pending
            expected = source[:i] + bytes([value]) + source[i+1:]
            require(candidate == (base, expected), "wrong base or partial update")
            self.pending = base, expected
        elif (event, check) == ("publish", "current-base"):
            base, data = self.pending
            require(gen == base, "superseded base")
            self.visible = gen + 1, data
            self.pending = None
        elif (event, check) == ("discard", "keep-current"):
            self.pending = None
        else:
            raise ValueError("unsupported obligation")
        self.phase = after


def reject(fn):
    try:
        fn()
    except ValueError:
        return
    raise AssertionError("invalid transition accepted")


def replay(folder):
    # Compare three local observers. No simultaneous commit across media is assumed.
    memory, files, receiver = Publication(), Publication(), Publication()
    slots = [bytearray(INITIAL), bytearray(len(INITIAL))]
    def selected():
        generation = memory.visible[0]
        return generation, bytes(slots[generation % 2])

    name, tmp = folder / "visible", folder / "candidate"
    name.write_bytes(INITIAL)
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        with socket.create_connection(listener.getsockname(), timeout=5) as out, listener.accept()[0] as src:
            src.settimeout(5)
            stream = src.makefile("rb")
            with stream:
                for gen, (i, v) in enumerate([(7, 46), (6, 69)]):
                    old = memory.visible
                    for observer in (memory, files, receiver):
                        observer.act("stage", (i, v))
                    work = slots[1 - gen % 2]
                    work[:] = slots[gen % 2]
                    work[i] = v
                    data = bytes(work)
                    memory.act("verify", candidate=(gen, data))
                    tmp.write_bytes(data)
                    files.act("verify", candidate=(gen, tmp.read_bytes()))
                    with name.open("rb") as held:
                        out.sendall(HEADER.pack(gen, len(data)) + data[:4])
                        base, length = HEADER.unpack(stream.read(HEADER.size))
                        require(length == len(INITIAL), "unexpected length")
                        prefix = stream.read(4)
                        reject(lambda: receiver.act("verify", candidate=(base, prefix)))
                        reject(lambda: receiver.act("publish"))
                        require(selected() == memory.visible == files.visible == receiver.visible == old
                                and name.read_bytes() == old[1], "premature observation")
                        out.sendall(data[4:])
                        receiver.act("verify", candidate=(base, prefix + stream.read(length-4)))
                        memory.act("publish")
                        os.replace(tmp, name)
                        files.act("publish")
                        receiver.act("publish")
                        require(held.read() == old[1], "existing reader lost its version")
                    require(selected() == memory.visible == files.visible == receiver.visible == (gen+1, data)
                            and name.read_bytes() == data, "commit mismatch")
                    require(data == (b"A\xe4\xb8\xadB\nC.D", b"A\xe4\xb8\xadB\nE.D")[gen], "bad content")
                    print(gen+1, data.hex(), summary(data), "memory file tcp", sep="\t")
                    if gen:
                        require(old[1] != data and summary(old[1]) == summary(data), "summary collision")
                        stale = bytearray(INITIAL)
                        stale[i] = v
                        require(bytes(stale) != data, "stale back buffer should disagree")


def main():
    page = Path(__file__).with_name("render.html").read_text(encoding="utf-8")
    rules = re.search(r'<script id="rules" type="application/json">(.*?)</script>', page, re.S)
    require([tuple(r) for r in json.loads(rules[1])] == RULES, "HTML rules out of date")
    p = Publication()
    p.act("stage", (7, 46))
    reject(lambda: p.act("verify", candidate=(0, INITIAL)))
    p.act("discard")
    require(p.visible == (0, INITIAL), "discard changed current")
    p.act("stage", (7, 46))
    p.act("verify", candidate=(0, DATA[("notice", "r2")]))
    p.visible = 2, INITIAL  # same value and same slot parity, later generation
    reject(lambda: p.act("publish"))
    p.act("discard")
    require(p.visible == (2, INITIAL), "stale writer published")
    with TemporaryDirectory(dir=Path.cwd()) as tmp:
        replay(Path(tmp))


if __name__ == "__main__":
    main()
