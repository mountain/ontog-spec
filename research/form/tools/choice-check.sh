#!/bin/sh
# Supply the locked OntoG engine snapshot. Work only in a temporary copy.
set -eu
engine=$(cd "${1:?usage: sh tools/choice-check.sh PATH_TO_ONTOG}" && pwd)
tools=$(cd "$(dirname "$0")" && pwd)
spec=$(cd "$tools/../../.." && pwd)
build=$(mktemp -d)
trap 'rm -rf "$build"' EXIT
(cd "$engine/wd1" && cargo build --target-dir "$build" --release --locked --offline --lib)
(cd "$tools/.." && cargo build --target-dir "$build" --release --locked --offline --lib)
release="$build/release"
rlib() {
    set -- "$release/deps/lib$1"-*.rlib
    [ "$#" = 1 ] && [ -f "$1" ] || exit 1
    echo "$1"
}
rustc --edition=2021 -O "$tools/choice-check.rs" -o "$build/probe" \
  -L "dependency=$release/deps" --extern "ontog=$(rlib ontog)" \
  --extern "ontog_wd1=$release/libontog_wd1.rlib" \
  --extern "ontog_form=$release/libontog_form.rlib"
cp -R "$spec/conformance/corpus" "$build/fixture"
python3 - "$build/fixture/labels" <<'PY'
from pathlib import Path
import sys
dst = Path(sys.argv[1])
head, a, duplicate, b = (dst/'weighted.vocabulary').read_text().strip().split('\n\n')
assert a == duplicate and a != b
for name, pattern in [('contracted', 'AB'), ('scaled', 'AAABBB'), ('one', 'A'), ('twice', 'AA')]:
    data = [a if c == 'A' else b for c in pattern]
    (dst/(name+'.vocabulary')).write_text('\n\n'.join([head, *data]) + '\n')
PY
"$build/probe" "$build/fixture"
