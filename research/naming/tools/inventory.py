#!/usr/bin/env python3
"""Read-only migration screen for the WD1 / S0 reference snapshots.

Counts physical sources, including duplicate copies. One .ontog block counts as
one declaration. A field headed {schema:columns} is a type spelling, while
{name:schema} uses a role. Neither establishes the identity of a definition.
This scan does not resolve imports, aliases, libraries or dynamic names.
"""
import argparse
import json
import re
from collections import Counter, defaultdict
from pathlib import Path

SPELL = r"(?:schemeta|schemata|schema)"
WORD = re.compile(r"(?<![a-z0-9_-])" + SPELL + r"(?![a-z0-9_-])")
OPEN = re.compile(r"([ \t]*)([a-z0-9-]+)\.([a-z0-9-]+)[ \t]+\{[ \t]*")
MANIFEST = {"mounts", "imports", "libraries"}


def files(root):
    return sorted(p for p in root.rglob("*") if p.is_file()
                  and not {".git", "target"}.intersection(p.relative_to(root).parts))


def scan(paths):
    counts, names, hits, collisions = Counter(), Counter(), Counter(), []
    for path in paths:
        kind, module = path.suffix[1:], path.suffix == ".ontog"
        active, margin, header = False, None, not module
        local = set()
        if not module:
            names[path.name] += 1
            if kind == "schemeta" and path.with_suffix(".schema").exists():
                collisions.append([path.name, path.with_suffix(".schema").name])
        for line in path.read_text(encoding="utf-8-sig").split("\n"):
            line = line.removesuffix("\r")
            text = line.strip(" \t")
            if not text:
                continue
            if line.lstrip(" \t").startswith(("# ", "#\t")):
                for token in WORD.findall(line):
                    counts["comments." + token] += 1
                continue
            if module and margin is None:
                m = OPEN.fullmatch(line)
                if not m:
                    continue  # top-level imports in these snapshots
                margin, instance, kind = m.groups()
                local.add((instance, kind))
                counts["definitions"] += 1
                if re.fullmatch(SPELL, kind):
                    counts["declared_kind." + kind] += 1
                if re.fullmatch(SPELL, instance):
                    counts["declared_instance." + instance] += 1
                active |= kind == "schemeta" or instance == "schemeta"
                header = True
                continue
            if module and line.rstrip(" \t") == margin + "}":
                margin = None
                continue
            for m in re.finditer(r"(?<![a-z0-9_])schemeta(?=-)", line):
                counts["compound.schemeta"] += 1  # a historical path, not a kind
            for m in WORD.finditer(line):
                token = m.group()
                before, after = line[:m.start()], line[m.end():]
                if before.endswith("."):
                    role = "dotted_suffix"
                elif after.startswith("."):
                    role = "dotted_instance"
                elif header and before.endswith("{") and after.startswith(":"):
                    role = "header_type"
                elif header and before.endswith(":") and after.startswith("}"):
                    role = "header_role"
                elif token == text:
                    role = "bare_field"
                else:
                    role = "other"
                active |= token == "schemeta"
                counts[role + "." + token] += 1
            header = False
        if margin is not None:
            raise ValueError(f"Unclosed block in {path.name}")
        for name, old in sorted(local):
            if old == "schemeta" and (name, "schema") in local:
                collisions.append([path.name, name + ".schemeta", name + ".schema"])
        hits["files"] += 1
        hits["with_legacy_tokens_excluding_comments_and_compounds"] += int(active)
    return {**hits, "standalone_names": names, "occurrences": counts,
            "same_module_or_sibling_collisions": collisions}


def rust_literals(root):
    # Source leads for review, not a count of runtime branches or calls.
    output = {}
    for path in files(root):
        if path.suffix != ".rs" or "tests" in path.relative_to(root).parts:
            continue
        src = path.read_text().split("\n#[cfg(test)]", 1)[0]
        lines = [i for i, line in enumerate(src.splitlines(), 1)
                 if not line.lstrip().startswith("//") and "schemeta" in line]
        if lines:
            output[path.relative_to(root).as_posix()] = lines
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--spec", type=Path, required=True)
    parser.add_argument("--engine", type=Path, required=True)
    args = parser.parse_args()
    spec, engine = args.spec, args.engine
    for root in (spec / "profile", spec / "conformance/corpus", spec / "lsp/profile",
                 engine / "wd1/profile", engine / "research/ontog-kind", engine / "catalog"):
        if not root.is_dir():
            parser.error(f"missing {root.name} directory")
    cases = json.loads((spec / "conformance/cases.json").read_text())
    result = {
        "spec.profile": scan(files(spec / "profile")),
        "spec.corpus": scan(files(spec / "conformance/corpus")),
        "spec.locks": scan([spec / "conformance/libraries.schemeta"]),
        "spec.case_ids_with_legacy_text": [
            c["id"] for c in cases if "schemeta" in json.dumps(c)
        ],
        "spec.s0": scan(files(spec / "lsp/profile")),
        "engine.profile": scan(files(engine / "wd1/profile")),
        "engine.rust_review_lines": rust_literals(engine),
    }
    groups = defaultdict(list)
    for p in files(engine):
        if p.suffix == ".ontog":
            section = p.relative_to(engine).parts
            label = "/".join(section[:2]) if section[0] == "catalog" else section[0]
            groups["engine.modules." + label].append(p)
            groups["engine.modules.total"].append(p)
        elif p.stem in MANIFEST and p.suffix in (".schemeta", ".schema"):
            groups["engine.manifests"].append(p)
    result.update((key, scan(paths)) for key, paths in groups.items())
    print(json.dumps(result, ensure_ascii=False, sort_keys=True, indent=2))


if __name__ == "__main__":
    main()
