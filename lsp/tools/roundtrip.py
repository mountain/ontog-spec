#!/usr/bin/env python3
"""Round-trip the OntoG sources in isolated processes, one archive at a time."""
import argparse
import codecs
from collections import Counter
from contextlib import contextmanager
import csv
import ctypes
from hashlib import sha256
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory, TemporaryFile


HERE = Path(__file__).resolve().parents[1]
CHUNK = 256 * 1024


def files(root):
    if (root / ".git").exists():
        names = subprocess.check_output(
            ["git", "-C", root, "ls-files", "-z", "--", "*.ontog"])
        return sorted(root / os.fsdecode(s) for s in names.split(b"\0") if s)
    result = []
    for directory, dirs, names in os.walk(root):
        dirs[:] = sorted(set(dirs) - {".git", "target"})
        result.extend(Path(directory) / name for name in names if name.endswith(".ontog"))
    return sorted(result)


def boundaries():
    yield "empty", b""
    yield "bom-only", b"\xef\xbb\xbf"
    yield "nul", b"before\0after\n"
    yield "all-octets", bytes(range(256)) * 2
    yield "blank-lines", b" \r\n\t\r\n\n\r"
    yield "utf8-overlong", b"\xc0\xaf"
    yield "utf8-surrogate", b"\xed\xa0\x80"
    yield "utf8-stray-continuations", b"\x80\xbf\r\n"
    yield "utf8-outside-range", b"\xf4\x90\x80\x80"
    yield "utf8-between-syntax", b"a.relation {\n    {text:x}\n\n    \xff{p}\x80\n}\n"
    for name, token in [("bom", "\ufeff"), ("two", "é"), ("three", "风"), ("four", "🌦")]:
        encoded = token.encode("utf-8")
        prefix = b"" if name == "bom" else b"note.article {\n    {text:t}\n\n    "
        for n in range(1, len(encoded)):
            yield f"partial-{name}-{n}", prefix + encoded[:n]
    # Separate edits can end at any delimiter, even halfway through a name.
    prefix = b"page.relation {\n    {text:item}\n\n    "
    nested = b"{{p}-city:c}{{c}-district:d}"
    for n in range(1, len(nested) + 1):
        yield f"edit-{n:02d}", prefix + nested[:n]


def sources(root):
    for category, folder in [("repository", root), ("profile", HERE / "profile"),
                             ("fixture", HERE / "fixtures")]:
        paths = files(folder)
        if not paths:
            raise ValueError(f"no .ontog inputs in {folder}")
        for path in paths:
            if path.is_symlink() or not path.is_file():
                raise ValueError(f"expected a regular source file: {path}")
            yield category, path.relative_to(folder).as_posix(), path.read_bytes()
    for name, data in boundaries():
        yield "generated", name, data


@contextmanager
def watch_import(path):
    """On Linux detect reads even if the parser discards the imported content."""
    if not sys.platform.startswith("linux"):
        yield
        return
    libc = ctypes.CDLL(None, use_errno=True)
    fd = libc.inotify_init1(os.O_NONBLOCK | os.O_CLOEXEC)
    if fd < 0:
        raise OSError(ctypes.get_errno(), "inotify_init1")
    try:
        # IN_OPEN | IN_ACCESS. Both a legal sibling and a traversal point
        # at the same ordinary file. Neither should be opened by the parser.
        if libc.inotify_add_watch(fd, os.fsencode(path), 0x20 | 0x01) < 0:
            raise OSError(ctypes.get_errno(), "inotify_add_watch")
        yield
        try:
            event = os.read(fd, 4096)
        except BlockingIOError:
            return
        if event:
            raise AssertionError("parser opened a file named by the input")
    finally:
        os.close(fd)


def invoke(binary, operation, source, dest):
    with TemporaryFile() as probe, dest.open("xb") as output:
        probe.write(b"reserved for the execution host\n")
        probe.seek(0)
        proc = subprocess.run([binary, operation, source.name], cwd=source.parent,
                              stdin=probe, stdout=output, stderr=subprocess.PIPE, timeout=90)
        if proc.returncode:
            raise AssertionError(f"{operation} exit {proc.returncode}: {proc.stderr[:400]!r}")
        if probe.tell():
            raise AssertionError(f"{operation} consumed the caller's input")


def archive_digest(path):
    # Decode incrementally so neither the report nor the test holds a large
    # certificate in memory. The original editor buffer may contain any bytes.
    decoder = codecs.getincrementaldecoder("utf-8")()
    digest = sha256()
    if not path.stat().st_size:
        raise AssertionError("empty archive")
    with path.open("rb") as archive:
        while chunk := archive.read(CHUNK):
            decoder.decode(chunk)
            digest.update(chunk)
        decoder.decode(b"", final=True)
    return digest.hexdigest()


def roundtrip(binary, data):
    with TemporaryDirectory() as fresh:
        archive = Path(fresh) / "archive.ontog"
        with TemporaryDirectory() as transient:
            root = Path(transient)
            work = root / "project"
            work.mkdir()
            source = work / "source.ontog"
            source.write_bytes(data)
            target = root / "tripwire.ontog"
            target.write_bytes(b"note.relation {\n    {text:value}\n\n    unused\n}\n")
            os.link(target, work / "neighbor.ontog")
            with watch_import(target):
                invoke(binary, "parse", source, archive)
            if source.read_bytes() != data:
                raise AssertionError("parser modified its source")
        # This second process has a different working directory. The only
        # input path it receives names the archive. Its source tree is gone.
        digest = archive_digest(archive)
        restored = Path(fresh) / "restored.bin"
        invoke(binary, "restore", archive, restored)
        actual = restored.read_bytes()
        if actual != data:
            offset = next((i for i, (a, b) in enumerate(zip(data, actual)) if a != b),
                          min(len(data), len(actual)))
            raise AssertionError(f"first difference at byte {offset}, lengths {len(data)}, {len(actual)}")
        return len(data), sha256(data).hexdigest(), archive.stat().st_size, digest, sha256(actual).hexdigest()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("repository", type=Path, help="Git checkout or unpacked corpus directory")
    p.add_argument("--bin", type=Path, default=HERE / "target/release/ontog-s0")
    p.add_argument("--manifest", type=Path, help="write a tab-separated hash manifest")
    args = p.parse_args()
    binary = args.bin.resolve(strict=True)
    root = args.repository.resolve(strict=True)
    results = []
    totals = Counter()
    for category, name, data in sources(root):
        try:
            row = roundtrip(binary, data)
        except Exception as exc:
            raise SystemExit(f"{category}/{name}: {exc}") from exc
        results.append((category, name, *row))
        totals[category] += 1
    if args.manifest:
        with args.manifest.open("w", encoding="utf-8", newline="") as stream:
            out = csv.writer(stream, delimiter="\t", lineterminator="\n")
            out.writerow(["group", "source", "bytes", "sha256", "archive_bytes",
                          "archive_sha256", "restored_sha256"])
            out.writerows(results)
    print(" ".join(f"{name}={n}" for name, n in totals.items()))
    print(f"{len(results)} exact round trips, {sum(r[2] for r in results)} source bytes, "
          f"{sum(r[4] for r in results)} archive bytes.")
    print("No stdin consumed. Import open/access monitor:",
          "passed" if sys.platform.startswith("linux") else "unavailable (Linux only).")


if __name__ == "__main__":
    main()
