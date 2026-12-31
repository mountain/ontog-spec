#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 -B tools/check.py
python3 -B tools/independent.py ../protocol-identity > "$work/protocols.tsv"
cmp "$work/protocols.tsv" results/protocols.tsv
python3 -B ../protocol-identity/tools/reference.py
python3 -B tools/view.py results/cases.json "$work/view.html"
if command -v node >/dev/null 2>&1; then
    node tools/view-test.js "$work/view.html"
fi
