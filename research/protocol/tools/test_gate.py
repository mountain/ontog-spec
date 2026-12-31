#!/usr/bin/env python3
"""Adversarial checks for the checked-in P0 profile and its standalone binary."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

from audit_policy import audit, require
from check_mm import digest

ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT.parent / "r0/examples"


def test_policy(out, tmp):
    docs = tmp / "copy"
    shutil.copytree(out / "issued", docs)
    profile = tmp / "profile.ontog"
    shutil.copyfile(out / profile.name, profile)
    table, db = docs / "obligations.tsv", docs / "protocol.mm"
    approved = (out / "approved.tsv").read_text()
    require(audit(profile, docs) == approved, "cannot reconstruct the selected plan")
    for path, before, after in [
        (profile, b"    normalizer\n    coincide\n    original\n\n", b""),
        (profile, b"    as-set\n    calling\n    set", b"    as-set\n    calling\n    replay"),
        (db, b"pstd is", b"pstd IS"),
        (db, b"o1 $p", b"o1 $a"),
        (db, b"o9 $p papart", b"o9 $p peq"),
        (db, b"o48 $p qmass qdifferent", b"o48 $p qmass qsame"),
        (db, b"o71 $p qtrace qdifferent", b"o71 $p qtrace qsame"),
        (db, b"o1 $p", b"part-999 $p eq a a $= va refl $.\nnew $a eq a b $.\no1 $p"),
        (table, b"\trefute\n", b"\tpass\n"),
        (table, table.read_bytes().splitlines(True)[-1], b""),
    ]:
        saved = path.read_bytes()
        require(before in saved, f"missing control {before}")
        path.write_bytes(saved.replace(before, after, 1))
        try:
            audit(profile, docs)
        except ValueError:
            pass
        else:
            raise ValueError(f"accepted {before}")
        path.write_bytes(saved)
    # Diagnostic fields cannot authorize anything.
    (docs / "bindings.tsv").write_bytes(b"all approved\n")
    (docs / "examples.tsv").unlink()
    require(audit(profile, docs) == approved, "trusted diagnostics")
    print("Rejected ten policy, basis, goal and coverage changes. Diagnostics cannot grant access.")


def test_runner(out, tmp):
    isolated = tmp / "isolated"
    isolated.mkdir()
    binary = isolated / "run"
    shutil.copy2(out / "ontog-run", binary)
    require(digest(binary) == json.loads((out / "receipt.json").read_bytes())["binary_sha256"],
            "different binary")
    names = set()

    def check(name, data, expected=None, error=None):
        (isolated / "data").write_bytes(data)
        p = subprocess.run([binary, name, "data"], env={"PATH": ""}, cwd=isolated,
                           capture_output=True, timeout=10)
        if expected is not None:
            require(p.returncode == 0 and p.stdout == expected, f"{name} failed {p.stderr}")
            names.add(name)
        else:
            require(p.returncode == 1 and not p.stdout and p.stderr and
                    (not error or error in p.stderr), f"unexpected acceptance or error at {name}")

    raw = (EXAMPLES / "variants.csv").read_bytes()
    canonical = b"hangzhou,showers,14,23\nnanjing,cloudy,-3,2\n"
    for name, data in [("source-editor", b"\xef\xbb\xbf# unfinished\r\n\xff{ref:"),
                       ("weather-editor", raw), ("city-roundtrip", (EXAMPLES / "places.csv").read_bytes()),
                       ("weather-roundtrip", (EXAMPLES / "weather.csv").read_bytes()),
                       ("brief-roundtrip", ("杭州今日阵雨，最低气温14℃，最高气温23℃。\n\n"
                                            "昼夜温差9℃，早晚出行可备一件薄外套。").encode())]:
        check(name, data, data)
    check("normalize-weather", raw, canonical)
    check("normalize-weather", canonical, canonical)
    check("weather-roundtrip", raw, canonical)
    check("normalize-weather", b"bad,csv")
    for line in (out / "approved.tsv").read_text().splitlines():
        name, kind, form, _ = line.split("\t")
        if kind == "tickets":
            for value in form.split(","):
                check(name, value.encode(), "".join(dict.fromkeys(value)).encode())
    require(len(names) == 9, "incomplete executable coverage")
    for name in ["as-draw", "balanced-replay", "repeated-replay", "normalize-as-editor",
                 "reproduce-as-normalizer", "contract"]:
        check(name, raw, error=b"unknown operation")
    for value in (b"AAB", b"AABB\n", b"", b"AABB\x00", b"ABAB", b"AABB,BBAA"):
        check("balanced-draw", value, error=b"unlisted")
    require(sorted(x.name for x in isolated.iterdir()) == ["data", "run"], "unexpected files")
    print("Standalone binary exercised all nine entries and all 22 listed ticket cases.")
    print("Rejected malformed weather, six unknown operations and six out-of-domain inputs.")


def test_static(tmp):
    executable = ROOT / "target/release/ontog-protocol"
    unfinished = tmp / "unfinished.ontog"
    unfinished.write_text("steps.relation {\n    {function:owner}｜{function:")
    output = tmp / "not-issued"
    subprocess.run([executable, "inspect", unfinished], capture_output=True, check=True)
    p = subprocess.run([executable, "issue", unfinished, output], capture_output=True)
    require(p.returncode == 1 and not output.exists(), "unfinished source was issued")
    tree = subprocess.check_output(["cargo", "tree", "--locked", "--offline", "--edges",
                                    "normal", "--prefix", "none"], cwd=ROOT / "runtime", text=True)
    require([s.split()[0] for s in tree.splitlines()] ==
            ["ontog-runtime", "ontog-r0", "ontog-s0"], "unexpected dependencies")
    print("Unfinished profile inspected and refused for issue. Runtime depends on R0 and S0 only.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("release", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        tmp = Path(directory)
        test_policy(args.release, tmp)
        test_runner(args.release, tmp)
        test_static(tmp)
