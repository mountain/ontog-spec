#!/bin/sh
# Run from any directory inside a complete ontog-spec source tree.
set -eu
cd "$(dirname "$0")/.."
unset CARGO_TARGET_DIR
export CARGO_NET_OFFLINE=true
cargo test --release --locked --offline
cargo build --release --locked --offline
tool=target/release/ontog-protocol-identity
for mode in compare witnesses transformations laws probes relation; do
    case $mode in
        relation) file=equivalences.ontog ;;
        *) file=$mode.tsv ;;
    esac
    "$tool" --profile profile/protocols.ontog "$mode" >"target/$file"
    cmp "target/$file" "results/$file"
done
python3 -B tools/reference.py
test "$("$tool" run city-service two-steps 苏州 reverse-ties capital)" = 'ok(Hefei)'
test "$("$tool" run signed either-order 8 keep-sign keep-sign negate negate)" = 'rejected'
test "$("$tool" run valuations two-steps 10 copy-b-to-c opposite-c)" = 'ok(0)'
test "$("$tool" distinguish city-names reuse-context free)" = 'equivalent'
cd ../transformation
cargo test --release --locked --offline
cargo build --release --locked --offline
tool=target/release/ontog-transformation
for mode in compare machines witnesses relation successors; do
    case $mode in
        relation) file=substitutions.ontog ;;
        successors) file=successors.ontog ;;
        *) file=$mode.tsv ;;
    esac
    "$tool" --profile profile/transformations.ontog "$mode" >"target/$file"
    cmp "target/$file" "results/$file"
done
python3 -B tools/reference.py ../r0/examples/places.csv >target/reference.tsv
cmp target/reference.tsv target/compare.tsv
echo "O4 and O3 replay passed"
