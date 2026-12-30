"""Validate WD1 vectors. With an adapter, also execute each in a fresh root."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def destination(root, name):
    parts = name.split("/")
    if any(part in ("", ".", "..") or "\\" in part or ":" in part for part in parts):
        raise ValueError(name)
    return root.joinpath(*parts)


def prepare(root, item):
    shutil.copytree(HERE / "corpus", root)
    if item.get("pin"):
        shutil.copyfile(HERE / "libraries.schemeta", root / "libraries.schemeta")
    for src, dst in item.get("move", []):
        target = destination(root, dst)
        target.parent.mkdir(parents=True, exist_ok=True)
        destination(root, src).rename(target)
    for name in item.get("remove", []):
        destination(root, name).unlink()
    for name, body in item.get("write", {}).items():
        file = destination(root, name)
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(body.encode("utf-8"))
    checks = set(item) & {"first", "exact", "contains", "reject"}
    if not checks or ("reject" in item and len(checks) != 1):
        raise ValueError(item["id"])
    if not item["argv"] or not all(isinstance(arg, str) for arg in item["argv"]):
        raise ValueError(item["id"])


def run(adapter, root, item):
    proc = subprocess.run(
        [*adapter, *item["argv"]], env=dict(os.environ, ONTOG_ROOT=str(root)),
        capture_output=True, encoding="utf-8", timeout=180
    )
    out = proc.stdout.rstrip("\n")
    if "reject" in item:
        # An adapter should normalize diagnostic categories to these fragments.
        ok = proc.returncode > 0 and item["reject"] in proc.stderr
    else:
        ok = (proc.returncode == 0 and
              ("exact" not in item or out == item["exact"]) and
              ("first" not in item or out.partition("\n")[0] == item["first"]) and
              all(x in out for x in item.get("contains", [])))
    if not ok:
        raise RuntimeError(f"{item['id']} failed ({proc.returncode})\n{out[:450]}\n{proc.stderr[:450]}")


def baseline():
    """Independently check the shipped data using the fixed WD1 fixture layout."""
    corpus = HERE / "corpus"

    def records(file, header):
        blocks = file.read_text(encoding="utf-8").rstrip("\n").split("\n\n")
        if blocks[0] != header:
            raise ValueError(file)
        return [block.splitlines() for block in blocks[1:]]

    mounts = records(corpus / "mounts.schemeta", "{namespace:space}｜{directory:root}")
    locks = records(HERE / "libraries.schemeta",
                    "{namespace:space}｜{library:origin}｜{revision:revision}｜{digest:digest}")
    expected = {space: digest for space, _, _, digest in locks}
    if len(mounts) != len(locks) or len(locks) != len(expected) or not locks:
        raise ValueError("duplicate or missing baseline pin")
    for space, relative in mounts:
        package = destination(corpus, relative)
        sources = {}
        for path in package.rglob("*"):
            parts = path.relative_to(package).parts
            if any(p.startswith(".") for p in parts) or not path.is_file():
                continue
            name = "-".join(parts[1:]) if parts[0] == "@" else path.name
            key = (space + "/" + name).encode("utf-8")
            if key in sources:
                raise ValueError(f"duplicate source {key}")
            sources[key] = path.read_bytes()
        digest = hashlib.sha256(b"OntoG WD1\n")
        for pair in sorted(sources.items()):
            for field in pair:
                digest.update(len(field).to_bytes(8, "big"))
                digest.update(field)
        if not sources or "sha256:" + digest.hexdigest() != expected.pop(space, None):
            raise ValueError(f"baseline digest mismatch for {space}")
    print(f"{len(mounts)} baseline library digests verified.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--adapter", nargs="+", help="command followed by optional arguments")
    args = parser.parse_args()
    baseline()
    cases = json.loads((HERE / "cases.json").read_text(encoding="utf-8"))
    if not cases or len({c["id"] for c in cases}) != len(cases):
        raise ValueError("missing or duplicate IDs")
    for item in cases:
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve() / "deployment"
            prepare(root, item)
            if args.adapter:
                run(args.adapter, root, item)
    what = "adapter checks passed" if args.adapter else "fixtures prepared. No implementation tested"
    print(f"{len(cases)} {what}.")


if __name__ == "__main__":
    main()
