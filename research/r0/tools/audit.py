#!/usr/bin/env python3
"""Compare R0 source ↔ archive with the physical relations of an independent S0 CLI.

Build both release binaries first. From research/r0 run
python3 -B tools/audit.py /path/to/ontog --manifest target/replayed.tsv
"""
import argparse
import csv
import os
import struct
import subprocess
import sys
from collections import Counter
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory, TemporaryFile

ROOT = Path(__file__).resolve().parents[1]
S0 = ROOT.parents[1] / "lsp"
sys.path.insert(0, str(S0 / "tools"))
import roundtrip as s0


def sources(engine):
    yield from s0.sources(engine)
    for group, root in [("naming", ROOT.parent / "naming"), ("r0", ROOT)]:
        for path in s0.files(root):
            if path.is_symlink() or not path.is_file():
                raise ValueError(f"expected a regular file: {path}")
            yield group, path.relative_to(root).as_posix(), path.read_bytes()


def require(condition, why):
    if not condition:
        raise AssertionError(why)


def rows(stream, table, width):
    """Read one S0 canonical table. Keep only the dictionary and one piece live."""
    require(stream.readline() == table + b".relation {\n", f"missing table {table!r}")
    require(stream.readline().startswith(b"    {"), "missing table header")
    while (separator := stream.readline()) != b"}\n":
        require(separator == b"\n", "invalid row separator")
        row = []
        for _ in range(width):
            line = stream.readline()
            require(line.startswith(b"    ") and line.endswith(b"\n"), "missing field")
            row.append(line[4:-1])
        yield row
    require(stream.readline() == b"\n", "invalid table separator")


def compare(reference, archive, data):
    with reference.open("rb") as stream, archive.open("rb") as r0:
        [counts] = rows(stream, b"document", 3)
        size, pieces, words = map(int, counts)
        require(size == len(data), "S0 document size mismatch")
        dictionary = []
        for index, encoded in rows(stream, b"spellings", 2):
            require(int(index) == len(dictionary), "dictionary index mismatch")
            require(encoded.startswith((b"=", b"x")), "invalid dictionary encoding")
            word = encoded[1:] if encoded.startswith(b"=") else bytes.fromhex(encoded[1:].decode("ascii"))
            require(word, "empty spelling")
            dictionary.append(word)
        require(len(dictionary) == words, "dictionary size mismatch")
        offset = count = 0
        for start, part, key in rows(stream, b"pieces", 3):
            require(int(start) == offset, "piece discontinuity")
            word = dictionary[int(key)]
            if not data.startswith(word, offset):
                raise AssertionError(f"S0 spelling mismatch at byte {offset}")
            # Use the independently obtained lengths even for malformed R0 output.
            for field in (part, word):
                if r0.read(4) != struct.pack("<I", len(field)) or r0.read(len(field)) != field:
                    raise AssertionError(f"R0 disagrees with S0 at piece {count}, byte {offset}")
            offset += len(word)
            count += 1
        require(count == pieces and offset == size, "incomplete piece stream")
        require(not r0.read(1), "trailing archive data")
    return count


def convert(binary, src_form, dst_form, src, dst):
    with TemporaryFile() as probe, dst.open("xb") as output:
        probe.write(b"input reserved for runtime\n")
        probe.seek(0)
        result = subprocess.run([binary, "convert", src_form, dst_form, src.name],
                                cwd=src.parent, stdin=probe, stdout=output,
                                stderr=subprocess.PIPE, timeout=90)
        require(result.returncode == 0, f"{src_form} to {dst_form}: {result.stderr[:400]!r}")
        require(probe.tell() == 0, "CLI consumed stdin")


def digest(path):
    h = sha256()
    with path.open("rb") as f:
        while chunk := f.read(s0.CHUNK):
            h.update(chunk)
    return h.hexdigest()


def check(legacy, binary, data):
    with TemporaryDirectory() as fresh:
        out = Path(fresh)
        archive = out / "pieces.bin"
        with TemporaryDirectory() as transient:
            work = Path(transient) / "project"
            work.mkdir()
            source = work / "source.ontog"
            source.write_bytes(data)
            target = work.parent / "tripwire.ontog"
            target.write_bytes(b"# unused\n")
            (work / "folder").mkdir()
            os.link(target, work / "neighbor.ontog")
            os.link(target, work / "folder/neighbor.ontog")
            reference = work / "reference.ontog"
            with s0.watch_import(target):
                convert(binary, "source", "archive", source, archive)
                s0.invoke(legacy, "parse", source, reference)
            require(source.read_bytes() == data, "changed input")
            count = compare(reference, archive, data)
        # The source tree and the reference export are both gone. The fresh
        # decoder has only the R0 archive as input, in a separate directory.
        saved = digest(archive)
        restored = out / "rebuilt.ontog"
        convert(binary, "archive", "source", archive, restored)
        require(digest(archive) == saved, "changed archive")
        actual = restored.read_bytes()
        require(actual == data, "restored bytes differ")
        rerun = out / "again.bin"
        convert(binary, "source", "archive", restored, rerun)
        with archive.open("rb") as a, rerun.open("rb") as b:
            while chunk := a.read(s0.CHUNK):
                require(chunk == b.read(len(chunk)), "re-encoded pieces differ")
            require(not b.read(1), "extra re-encoded pieces")
        return (len(data), count, archive.stat().st_size, sha256(data).hexdigest(),
                saved, sha256(actual).hexdigest(), digest(rerun))


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("engine", type=Path)
    p.add_argument("--manifest", type=Path)
    p.add_argument("--s0", type=Path, default=S0 / "target/release/ontog-s0")
    p.add_argument("--r0", type=Path, default=ROOT / "target/release/ontog-r0")
    args = p.parse_args()
    legacy, binary = args.s0.resolve(strict=True), args.r0.resolve(strict=True)
    totals = Counter()
    results = []
    for group, name, data in sources(args.engine.resolve(strict=True)):
        try:
            row = check(legacy, binary, data)
        except Exception as e:
            raise SystemExit(f"{group}/{name}: {e}") from e
        totals[group] += 1
        results.append((group, name, *row))
    if args.manifest:
        with args.manifest.open("w", encoding="utf-8", newline="") as stream:
            out = csv.writer(stream, delimiter="\t", lineterminator="\n")
            out.writerow(["group", "source", "bytes", "pieces", "archive_bytes", "source_sha256",
                          "archive_sha256", "restored_sha256", "reencoded_sha256"])
            out.writerows(results)
    print(" ".join(f"{k}={v}" for k, v in totals.items()))
    print(f"{len(results)} exact byte and object round trips, {sum(r[2] for r in results)} source bytes, "
          f"{sum(r[3] for r in results)} S0 pieces, {sum(r[4] for r in results)} archive bytes.")
    print("No stdin consumed. Import open/access monitor:",
          "passed" if sys.platform.startswith("linux") else "unavailable (Linux only).")


if __name__ == "__main__":
    main()
