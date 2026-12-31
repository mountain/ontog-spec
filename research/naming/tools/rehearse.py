#!/usr/bin/env python3
"""Disposable WD1 spelling experiment for the bundled fixtures only.

Run with --spec /path/to/ontog-spec --engine /path/to/ontog. Requires
Cargo, the pinned dependencies (local cache or ../vendor next to ontog)
and the two original checkouts. No input files are written. Output is JSON.
This tests a single grammar per deployment. It is not a user-file converter.
"""
import argparse
import contextlib
import io
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def plan(root, profile=False):
    # The WD1 fixtures have disjoint, top-level mount directories. N3 makes
    # paths below each mount irrelevant. Scope the seed rename to the profile.
    targets, moves = {}, []
    for src in sorted(root.rglob("*")):
        if not src.is_file() or src.suffix.lower() not in (".schema", ".schemeta"):
            continue
        seed = profile and src == root / "schemeta.schemeta"
        dst = root / "schemata.schema" if seed else src.with_suffix(".schema")
        rel = src.relative_to(root)
        key = ("." if profile or len(rel.parts) == 1 else rel.parts[0], dst.name.lower())
        if key in targets:
            raise ValueError(f"same target {key}: {targets[key]} and {rel}")
        targets[key] = str(rel)
        if src.suffix == ".schemeta":
            moves.append((src, dst))
    return moves


def stage(root, profile=False):
    moves = plan(root, profile)
    for src, dst in moves:
        # Only the declared fields below can contain these tokens in the
        # fixed fixtures. No replacements in templates, aliases or comments.
        if src.name == "parts.schemeta":
            data = src.read_bytes()
            require(data.count(b"\nschemeta\nfacts\n") == 1, "unknown parts layout")
            src.write_bytes(data.replace(b"\nschemeta\nfacts\n", b"\nschema\nfacts\n"))
        if profile and src.name == "schemeta.schemeta":
            data = src.read_bytes()
            require(data.count(b"\nschemeta.schemeta\n") == 1, "unknown seed layout")
            src.write_bytes(data.replace(b"\nschemeta.schemeta\n", b"\nschemata.schema\n"))
        if src.name == "imports.schemeta":
            lines = src.read_bytes().splitlines(keepends=True)
            require(lines[0].rstrip() == "{name:local}｜{name:source}".encode(), "imports layout")
            col = 0
            for i, line in enumerate(lines[1:], 1):
                if not line.strip() or line.lstrip().startswith((b"# ", b"#\t")):
                    continue
                if col == 1 and line.rstrip().endswith(b".schemeta"):
                    head, _, end = line.rpartition(b".schemeta")
                    lines[i] = head + b".schema" + end
                col ^= 1
            require(col == 0, "incomplete import")
            src.write_bytes(b"".join(lines))
        src.rename(dst)
    return len(moves)


def compile_pair(engine, spec, tmp):
    # Build both readers from the same copied sources and lockfile.
    work = tmp / "reader"
    work.mkdir()
    for name in ("Cargo.lock", "Cargo.toml"):
        shutil.copyfile(engine / name, work / name)
    for name in ("src", "geometry", "core", "wd1"):
        shutil.copytree(engine / name, work / name, ignore=shutil.ignore_patterns("target"))
    vendor = engine.parent / "vendor"
    if vendor.is_dir():
        (work / ".cargo").mkdir()
        (work / ".cargo/config.toml").write_text(
            '[source.crates-io]\nreplace-with="local"\n[source.local]\ndirectory='
            + json.dumps(str(vendor), ensure_ascii=False) + '\n', encoding="utf8")

    def build(version):
        target = tmp / "objects"
        subprocess.run(["cargo", "build", "--release", "--locked", "--offline",
                        "--target-dir", str(target), "-p", "ontog-wd1", "--bin", "ontog-wd1"],
                       check=True, cwd=work)
        return shutil.copy2(target / "release/ontog-wd1", tmp / version)

    profile = work / "wd1/profile"
    for src in (spec / "profile").glob("*.schemeta"):
        require(src.read_bytes() == (profile / src.name).read_bytes(), src.name)
    old = build("original")
    count = stage(profile, profile=True)
    rust = work / "wd1/src"
    for src in rust.glob("*.rs"):
        # Adapter filename constants and kind check, including diagnostics.
        before = src.read_text(encoding="utf8")
        code, marker, tests = before.partition("#[cfg(test)]")
        code = "".join(line if line.lstrip().startswith("//") else
                       line.replace("schemeta.schemeta", "schemata.schema")
                           .replace(".schemeta", ".schema").replace('"schemeta"', '"schema"')
                       for line in code.splitlines(keepends=True))
        if src.name == "mount.rs":
            # Failing to notice an old root lock would turn a pinned deployment
            # into an unpinned one when the root itself is not a mount.
            anchor = "let manifest = root.join(MOUNTS);"
            require(code.count(anchor) == 1, "unexpected mounts reader")
            code = code.replace(anchor, '''
    for legacy in ["mounts.schemeta", "libraries.schemeta"] {
        match fs::symlink_metadata(root.join(legacy)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(e),
            Ok(_) => return Err(invalid("legacy root metadata")),
        }
    }
    let manifest = root.join(MOUNTS);''')
            anchor = "if name == IMPORTS && parent != dir {"
            require(code.count(anchor) == 1, "unexpected definition reader")
            code = code.replace(anchor, '''if name.ends_with(".schemeta") {
                    return Err(invalid("legacy definition"));
                }
                if name == IMPORTS && parent != dir {''')
        if code + marker + tests != before:
            src.write_text(code + marker + tests, encoding="utf8")
    return old, build("trial"), count


def call(adapter, root, *args, reject=None):
    proc = subprocess.run([adapter, *args], env=dict(os.environ, ONTOG_ROOT=str(root)),
                          capture_output=True, timeout=60)
    if reject is None:
        require(proc.returncode == 0, proc.stderr)
    else:
        require(proc.returncode > 0 and reject.encode() in proc.stderr, (reject, proc.stderr))
    return proc.stdout


def digests(adapter, root):
    return dict(row.split("\t") for row in call(adapter, root, "digests").decode().splitlines())


def pin(root, before, after):
    file = root / "libraries.schema"
    if not file.exists():
        return
    blocks = file.read_text(encoding="utf8").rstrip("\n").split("\n\n")
    for n in range(1, len(blocks)):
        space, origin, rev, value = blocks[n].splitlines()
        # Only translate the original baseline, never bless a mutated case.
        if value == before.get(space) and value != after[space]:
            blocks[n] = "\n".join([space, origin, rev + "-schema-trial", after[space]])
    file.write_text("\n\n".join(blocks) + "\n", encoding="utf8")


def rehearse(spec, engine, tmp):
    wd = spec / "conformance"
    check = runpy.run_path(str(wd / "check.py"))
    with contextlib.redirect_stdout(io.StringIO()):
        check["baseline"]()
    old, trial, profiles = compile_pair(engine, spec, tmp)
    root = shutil.copytree(wd / "corpus", tmp / "baseline")
    shutil.copyfile(wd / "libraries.schemeta", root / "libraries.schemeta")
    before = digests(old, root)
    count = stage(root)
    after = digests(trial, root)
    require(before.keys() == after.keys(), "changed namespace set")
    call(trial, root, "list", reject="library content mismatch")
    pin(root, before, after)
    call(trial, root, "list")
    for name in ("libraries", "mounts", "reports/imports"):
        a, b = root / (name + ".schema"), root / (name + ".schemeta")
        a.rename(b)
        why = "legacy definition" if "/" in name else "legacy root metadata"
        call(trial, root, "list", reject=why)
        shutil.copyfile(b, a)
        call(trial, root, "list", reject=why)
        b.unlink()
    collision = root / "notes/sub/parts.schemeta"
    collision.parent.mkdir()
    collision.write_bytes(b"")
    try:
        plan(root)
    except ValueError:
        pass
    else:
        raise RuntimeError("missed cross-directory collision")
    sample = shutil.copytree(wd / "corpus", tmp / "alias")
    imports = sample / "reports/imports.schemeta"
    imports.write_bytes(imports.read_bytes() + b"\nschemeta\nproof/parts.schemeta\n")
    words = sample / "reports/words.relation"
    literal = b"{word:value}\n\n# foo.schemeta\nschemeta\n\nproof/parts.schemeta\n"
    words.write_bytes(literal)
    query = ("where", "weather", "schemeta")
    require(call(old, sample, *query).splitlines()[0] == b"proof/parts.schemeta", "original alias")
    stage(sample)
    require(call(trial, sample, *query).splitlines()[0] == b"proof/parts.schema", "staged alias")
    require(words.read_bytes() == literal, "literal data changed")
    cases = json.loads((wd / "cases.json").read_bytes())
    successes = 0
    for i, item in enumerate(cases):
        case = tmp / f"case-{i}"
        check["prepare"](case, item)
        check["run"]([old], case, item)
        out = call(old, case, *item["argv"]) if "reject" not in item else None
        stage(case)
        pin(case, before, after)
        check["run"]([trial], case, item)
        if out is not None:
            require(out == call(trial, case, *item["argv"]), item["id"])
            successes += 1
    return dict(profile_files=profiles, baseline_files_including_lock=count,
                seed="schemata.schema", changed_pins=sorted(k for k in before if before[k] != after[k]),
                before=before, after=after, original_cases=len(cases), staged_cases=len(cases),
                equal_success_stdout=successes, same_rejection_category=len(cases)-successes,
                stale_pins_rejected=True, legacy_or_mixed_rejections=6,
                cross_directory_collision_rejected=True, alias_and_literal_preserved=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for option in ("--spec", "--engine"):
        parser.add_argument(option, type=Path, required=True)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        print(json.dumps(rehearse(args.spec.resolve(), args.engine.resolve(), Path(temp)),
                         sort_keys=True, indent=2))
