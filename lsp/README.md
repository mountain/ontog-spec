# S0 · Reading OntoG source without running it

[简体中文](README.zh-CN.md) · [Reader profile](profile/source.ontog) · [Draft](../spec/core.md) · [Measurements](reports/s0-bench.json)

Non-normative editor research in `ontog-spec`, 2026-12-31. This Rust library and CLI read the experimental v0.0.2 module layout, including incomplete buffers. There is no change to WD1 or the engine. The [S1 experiment](../research/cells/README.md) now has a separate Python stdio server that accepts UTF-16 range edits and reparses the buffer.

## Which thing is singular?

A kind normally names one sort of thing. An instance names what its author means to refer to. A role names the value in one binding. Choose the number at each level independently. In [the running profile](profile/source.ontog) one catalog refers to two schemata.

~~~text
schemata.relation {
    {operation:use}｜{name:schema}

    read
    source.schema

    render
    presentation.schema
}
~~~

| Name | What it names |
| --- | --- |
| `source.schema`, `presentation.schema` | One description each. Several rules can implement the same description. |
| `schemata.relation` | The catalog. Each row associates an operation with one schema. |
| `{name:schema}` | One name in that row. |
| `city.vocabulary` and `{city:c}` | The concept selected in a slot. A vocabulary can have thousands of records. |
| `province-city.relation` | A relation named by its two argument roles. |
| `records.relation` | The collection of all record occurrences in this document. |

A future `schemata.schema` could describe the catalog itself. If it coexists with `schemata.relation`, [N4](../spec/names.md) would require the explicit kind to disambiguate them. S0 only needs the existing field header. Its bootstrap reads that header directly.

This is a writing convention. Spelling never selects a quantifier, a return type, an order, uniqueness or a probability distribution. A one-row catalog remains a catalog. `schema` and `schemata` are the singular and plural chosen here. WD1 uses the historical literal `schemeta` even in [its self-description](../profile/schemeta.schemeta). S0 preserves all three spellings independently. There is no implicit alias, rename or new punctuation.

## The editor contract

For the default profile, both `render(parse(b))` and `restore(export(parse(b)))` must return the original bytes, including invalid UTF-8. Parse accepts only a byte slice. Its crate has no dependencies. It cannot resolve imports, open assets, request a proof, consume a random draw or invoke a port. The host chooses the profile. A profile-looking block inside the input has no authority.

[The profile](profile/source.ontog) routes operations by name. The first matching row of `lines.relation` selects a line action and next state. A comment preserves a pending record. An empty line ends it. `pairs.relation` supplies delimiters, `columns.relation` distinguishes expressions, references and literal data, and `printing.relation` projects each piece using `{text:value}`. Tests change each policy and check the effect. A different printing template can intentionally produce a different view.

Rust still frames a small canonical table subset for profile and archive bootstrapping, recognizes line events and expression forms, maintains the pairing stack, interns bytes, checks offsets and applies the selected actions. This is a finite configurable reader. It does not evaluate arbitrary OntoG code to read source. It can read its own profile, restore it and reload the same reader.

### Twelve ordinary relations

| Relations | Use |
| --- | --- |
| `document`, `spellings`, `pieces` | Counts, byte dictionary and ordered occurrences. These three suffice for reconstruction. |
| `definitions`, `headers`, `records`, `fields` | Definition and header ranges, record ownership, field order and physical line ranges. |
| `references`, `expressions`, `variables` | Lexical occurrences including selectors, roles, imports, dependent names and calls. No name resolution. |
| `comments`, `incomplete` | Comments and local recovery observations. These are provisional editor hints. |

All offsets are zero-based half-open byte ranges. Spaces, tabs, line breaks, marks, comments, BOM and ordinary text retain their positions. Equal bytes share a dictionary entry and keep independent occurrences. Printable spellings start with `=`. Others use `x` followed by hex. The nine derived relations can be recomputed. Edits that change byte lengths also require new offsets. There is no hidden original file in a document.

Try [the unfinished address](fixtures/unfinished-table.ontog). Its final line ends with `{provence:p}{{p}-city:c}{{c}-district:`. The selector `c` survives at [67,68). The open expression spans [65,79), the missing role is at [79,79) and the definition is still open. Nothing gets inserted. A lexical finding alone cannot establish whether a program is legal. Expression recovery stops at a line boundary.

## Evidence

The [current manifest](reports/roundtrip.tsv) covers all 137 tracked modules at `mountain/ontog@de8df9a`, the profile, 15 fixtures and 46 generated buffers. All 199 comparisons passed. The source copy was removed before a fresh process restored from the exported module. The tests monitored stdin and, on Linux, watched an import target for opens and reads. Inputs include an output loop, missing imports, partial UTF-8, arbitrary octets, duplicates, malformed headers and truncated selectors.

Two overlapping snapshots also passed separately, [127 modules on main](reports/main-roundtrip.tsv) at `310af6d` and [6 earlier modules](reports/early-roundtrip.tsv) at `1f66f90`. Counts are per snapshot. The main corpus has the same tracked module bytes as `c4a9872`.

[Independent audit](reports/audit.txt) compared the older module reader and WD1 field reader against 10 imports, 1,236 definitions, 74,109 records and 217,965 fields. They also read the 1,836 emitted tables from 153 archives and recovered 2,185,422 bytes independently. Only this separate test links the engine. The [WD1 adapter](reports/wd1.txt) passed its 48 cases. The editor reader itself makes no claim of validating them.

## Cost

Linux x86-64, Xeon Platinum 8573C, one pinned logical CPU, Rust 1.89.0 release. Five fresh workers per file and stage. Each warms once, then times up to 127 calls or 0.5 ms of work. The table uses the median of worker medians per file. Memory is the largest observed process VmHWM with the first result live, including setup and input. It does not measure heap allocations alone. Timings exclude I/O, process startup, destruction and preconditions. Initial profile construction took 40.38 µs (median of 15 fresh processes).

| Stage | Median file | P95 file | Sum over 137 files | Max process peak |
| --- | ---: | ---: | ---: | ---: |
| Parse to memory | 24.24 µs | 224.05 µs | 47.48 ms | 18.42 MiB |
| Print from memory | 4.35 µs | 32.42 µs | 8.70 ms | 20.16 MiB |
| Export text relations | 48.96 µs | 423.65 µs | 96.07 ms | 45.89 MiB |
| Restore from text relations | 63.95 µs | 541.32 µs | 104.02 ms | 30.59 MiB |

The 2,180,075 source bytes expand to 33,730,116 bytes in the readable archive (15.47×). Weather and geometry take 17.99 and 87.53 µs to parse. The unfinished address takes 2.00 µs. One 1,819,677-byte number world takes 40.40 ms. Keep compact relations in memory. Export on demand. For an editor, measure local reparsing of changed definitions next.

## Reproduce

From this directory with Rust and Python 3 on Linux, point `OG` at the matching engine checkout. For extracted sources omit `--git`. Use a new file for each timing report.

~~~sh
cargo test --release --locked --offline
cargo build --release --locked --offline --lib --bins --example bench
s0=target/release/ontog-s0
"$s0" parse fixtures/unfinished-table.ontog > target/address.ontog
"$s0" restore target/address.ontog > target/address.bytes
cmp fixtures/unfinished-table.ontog target/address.bytes
OG=../../ontog
python3 -B tools/roundtrip.py "$OG" --manifest target/replayed.tsv
cmp reports/roundtrip.tsv target/replayed.tsv
python3 -B tools/bench.py "$OG" target/measured.json --git --trials 5
(cd "$OG/research/ontog-kind" && cargo build --release --locked --lib)
sh tools/audit.sh "$OG"
~~~

`stats` summarizes a buffer and `render` prints from memory. An explicit `--profile PATH` precedes the command. The CLI limits restored source and output to 64 MiB by default. Supply a byte limit after the archive to change it. Hosts should also cap input size. See [tests](tests/source.rs) and the [measurement protocol](tools/bench.py).
