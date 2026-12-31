#!/bin/sh
# Run after cargo build --release --locked --lib in both lsp and the
# reference checkout's research/ontog-kind. Use the same Rust toolchain.
set -eu
root=$(cd "${1:?usage: sh tools/audit.sh PATH_TO_ONTOG}" && pwd)
cd "$(dirname "$0")/.."
release="$root/research/ontog-kind/target/release"
set -- "$release"/deps/libontog_wd1-*.rlib
if [ "$#" -ne 1 ] || [ ! -f "$1" ]; then
    echo "Expected one release libontog_wd1 in $release/deps" >&2
    exit 1
fi
tmp=$(mktemp -d target/audit.XXXXXX)
trap 'rm -rf "$tmp"' EXIT
# lex is private in the old library. Compile that exact source, unmodified.
cp tools/audit.rs "$root/wd1/src/lex.rs" "$tmp/"
rustc --edition=2021 -O "$tmp/audit.rs" -o "$tmp/audit" \
    -L "dependency=$release/deps" --extern "ontog_wd1=$1" \
    --extern "ontog_kind=$release/libontog_kind.rlib" \
    --extern ontog_s0=target/release/libontog_s0.rlib
if [ -e "$root/.git" ]; then
    git -C "$root" ls-files -z -- '*.ontog' >"$tmp/files"
else
    (cd "$root" && find . -name target -prune -o -name .git -prune -o -type f -name '*.ontog' -print0) >"$tmp/files"
fi
"$tmp/audit" "$root" <"$tmp/files"
