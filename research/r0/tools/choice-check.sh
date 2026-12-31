#!/bin/sh
# The independent reference is built outside the R0 crate and the source tree.
set -eu
engine=$(cd "${1:?usage: sh tools/choice-check.sh PATH_TO_ONTOG}" && pwd)
tools=$(cd "$(dirname "$0")" && pwd)
spec=$(cd "$tools/../../.." && pwd)
kind="$engine/research/ontog-kind"
build=$(mktemp -d)
trap 'rm -rf "$build"' EXIT
(cd "$kind" && cargo build --target-dir "$build" --release --locked --offline --lib)
(cd "$tools/.." && cargo build --target-dir "$build" --release --locked --offline --lib)
release="$build/release"
rlib() {
    set -- "$release/deps/lib$1"-*.rlib
    [ "$#" = 1 ] && [ -f "$1" ] || exit 1
    echo "$1"
}
rustc --edition=2021 -O "$tools/choice-check.rs" -o "$build/probe" \
  -L "dependency=$release/deps" \
  --extern "ontog=$(rlib ontog)" --extern "ontog_wd1=$(rlib ontog_wd1)" \
  --extern "ontog_kind=$release/libontog_kind.rlib" --extern "ontog_r0=$release/libontog_r0.rlib"
"$build/probe" "$spec/conformance/corpus" "$kind/examples"
