#!/bin/sh
# Run from any directory. The matching engine checkout is the only argument.
set -eu
engine=$(cd "${1:?usage: sh tools/run.sh PATH_TO_ONTOG}" && pwd)
lab=$(cd "$(dirname "$0")/.." && pwd)
spec=$(cd "$lab/../.." && pwd)
kind="$engine/research/ontog-kind"
build=$(mktemp -d)
trap 'rm -rf "$build"' EXIT
# Use a private target directory so the audit never picks up a stale rlib.
export CARGO_TARGET_DIR="$build/release-libs"
(cd "$spec/lsp" && cargo build --release --locked --offline --lib)
(cd "$kind" && cargo build --release --locked --offline --lib)
release="$CARGO_TARGET_DIR/release"
rlib() {
    set -- "$release/deps/lib$1"-*.rlib
    [ "$#" = 1 ] && [ -f "$1" ] || exit 1
    echo "$1"
}
rustc --edition=2021 -O "$lab/tools/probe.rs" -o "$build/probe" \
  -L "dependency=$release/deps" \
  --extern "ontog=$(rlib ontog)" --extern "ontog_wd1=$(rlib ontog_wd1)" \
  --extern "ontog_kind=$release/libontog_kind.rlib" --extern "ontog_s0=$release/libontog_s0.rlib"
"$build/probe" "$spec" "$engine" "$build"
