# R0 · One relation for reading and writing

[简体中文](README.zh-CN.md) · [Profile](profile/io.ontog) · [Lexical rules](profile/lexical.ontog) · [Rust API](src/lib.rs) · [Tests](tests/roundtrip.rs) · [Measurements](results/bench.txt)

Non-normative research, 2026-12-31. Based on [the naming proposal](../naming/README.md) at `a91025b`, [S0](../../lsp/README.md) at `0aba938` and the engine snapshot `mountain/ontog@de8df9a`. R0 has its own Rust crate in the specification repository. It changes neither WD1 nor the deployed engine. No new punctuation, built-in file extension, import or global rename is required.

## What the schema selects

Take the same observation through four representations. The following lines are field patterns excerpted from separate records of [the profile](profile/io.ontog).

~~~text
{text:place}｜{text:outlook}｜{integer:low}｜{integer:high}

{csv:place},{csv:outlook},{csv:low},{csv:high}
{utf8le:place}{utf8le:outlook}{i16le:low}{i16le:high}
{city-zh:place}今日{sky-zh:outlook}，最低气温{decimal:low}℃，最高气温{decimal:high}℃，昼夜温差{decimal:span}℃。
{sky-en:outlook} in {city-en:place} today, with a low of {decimal:low}°C and a high of {decimal:high}°C. The temperature range is {decimal:span}°C.
~~~

A role identifies one value. The word before it selects an interpretation in the current table. A structure uses `integer`, a text representation uses `decimal`, and a binary representation can use `i16le` for the same `low`. The order of the fields can change. Even if `span` comes first, the reader can check it once both operands have arrived. The writer computes it only when a field calls for it.

| Entry in `io.schema` | Relation in this experiment | Responsibility |
| --- | --- | --- |
| `reader` | `forms.relation` | Match literals, decode fields and unify repeated roles |
| `writer` | `forms.relation` | Project bindings and write the literals and fields |
| `structure` | `structures.relation` | Name each struct and declare its typed fields |
| `collection` | `collections.relation` | Select one record, an ordered list or a collection with unique keys. Configure sampling independently |
| `labels` | `labels.relation` | Choose key and display columns for reversible dictionaries |
| `laws` | `laws.relation` | Relate two input roles to a derived role, here `high − low = span` |

The first two references share a compiled plan. Separate tables can restrict one direction, for example to permit an export only. The common round-trip contract then applies only where compatible definitions exist in both directions. `io.schema` uses the singular spelling locally. S0 reads the trusted profile at setup. Source presented as data cannot install a schema, import a module, run a template or trigger program verification.

The tests introduce a new `station` struct and a `stations` collection, then change the representation from `North [9]` to a byte and a length-prefixed name. The profile alone supplies these definitions. Numeric key equality rejects a second station with code `+09`. Only the test harness knows this example.

## Two round trips

For a form `f` on its representable domain, let `read(f,b) = (x,w)`. The object `x` preserves ordered records, repeated occurrences and typed values. The annotation `w` retains exceptional spellings and record boundaries. Test these laws separately.

1. `value(read(f,write(f,x))) = x`. Construct an object even with no input bytes. Encode and read it back.
2. `write(f,x,w) = b` for unedited rows of the original plan. Preserve the spelling of every unchanged occurrence and its line ending.
3. `write(f,x) = canonical(f,b)` after discarding `w`. Another form can carry the same value and still omit the original spelling.

In [variants.csv](examples/variants.csv) the first row ends with CRLF and the last has no terminator. The fields `"+014"` and `0023` bind 14 and 23. Changing the low to 15 invalidates the old quoted spelling and any displayed range that depended on it. The unrelated `0023` survives. The unedited input has 57 bytes and its canonical version has 43. Going through `weather-bin` preserves the values but loses optional spelling. A caller that needs the original must keep its annotated rows. One displayed sentence cannot identify which identical occurrence was sampled either. Keep the selection trace for that question.

## Checks and counterexamples

- **Geography.** Nine city IDs have eight English names. `jiangsu-suzhou` and `anhui-suzhou` survive CSV, a plain WD1 table with a header, and length-prefixed binary. The independent WD1 reader checked all 36 fields. A list keeps duplicates. A unique city index rejects them. Ambiguous scalar labels are rejected when compiling a dictionary.
- **Weather.** Four ordered observations include duplicate showers. All ordered pairs of the four collection formats above were checked. The original two-paragraph Chinese and English briefs are separate single-object forms. A wrong range, a contradictory repeated field, a truncated length or a narrow integer overflow fails. Converting an unknown place to binary never looks up a display name. A missing required label fails when requested.
- **Source.** The object is the S0 physical sequence of `(part, spelling)`. Positions follow by adding byte lengths. Each archive record is `{utf8le:part}{bytesle:spelling}`. A separate S0 process supplied reference classes, offsets and spellings. After removing the temporary input and S0 export, a new decoder restored the file from the archive alone. Re-encoding matched the entire archive. A forged class or invalid split fails when emitting source. Complete unedited conversion through the same lexical plan already witnesses every boundary. Edited rows, different plans and truncated prefixes still require a scan of the output. For example, a lone `#` may lose the comment context supplied by a following space.
- **Coverage.** [All 203 cases](results/roundtrip.tsv) passed both checks. They comprise 137 engine modules, one S0 profile, 15 fixed fixtures, 46 generated inputs, two naming modules and both R0 profiles. They include malformed and unfinished input, invalid UTF-8, a BOM and mixed endings. The [audit](results/audit.txt) compared 804,433 pieces from 2,193,238 bytes. The archive took 12,087,761 bytes, about 5.51 times the source. It stores evidence for each piece and offers no compression. The physical view does not recreate the higher S0 indexes.

## Demand and random choice

`Schema::visit` borrows bytes, yields one record at a time and returns the consumed offset. A one-record request succeeds before a broken second record. This gives no assurance about the suffix, even for a collection with a global key rule. `read` materializes every row. `convert` feeds the reader directly into the writer, keeping the input, output, one working row and any required key index. The CLI reads the file into memory first. A single very long field still needs to be scanned. This is demand-driven parsing of resident data, with no streaming transport yet.

No read, write or conversion draws a random number. `sample` accepts an eligible population and the caller's random draw function and returns an **occurrence index**. The group rule chooses a distinct key uniformly in first-seen order, then a position uniformly within it, even for a singleton. Thus the two Hangzhou shower rows together have probability `1/2 × 2/3 = 1/3` before filtering and `2/3` when Hangzhou is given. Sampling over a supplied population builds a vector of keys and grouping information. It does not enumerate combinations or retry a failed rendering.

The [independent engine probe](tools/choice-check.rs) used 1,024 seeds for each of six cases. WD1 weighted and cascaded choices exercise the R0 chooser at each selected level. Four weather populations exercise `Schema::sample`, the two brief writers and their readers. [All 6,144 pairs](results/choices.txt) agreed on output, chosen paths and all 624 generator words plus cursor. There were 8,192 exact weather read-backs. This is a differential test against the recorded engine, with the same RNG algorithm.

## Measurements

Linux x86-64, Xeon Platinum 8573C, CPU 1, Rust 1.89.0 release. [Raw results](results/bench.json) and [earlier five-trial run](results/bench-repeat5.json). Each phase uses nine fresh processes, one warm-up per process, then up to 127 calls or 0.5 ms of timed work. The table gives the median of process medians and the maximum process VmHWM observed while holding the first result. Includes resident input and setup allocations. Timings exclude file reads, schema construction, final destruction and correctness checks outside the operation. Building the schema took 0.282 ms across 27 cold starts, with a peak of 1.51 MiB. Source checks inside the writer are timed.

| Resident input | First record | Visit all | Materialize all | Read and write same form | Peak MiB, visit / materialize / round trip |
| --- | ---: | ---: | ---: | ---: | ---: |
| 9 places | 0.37 µs | 2.40 µs | 2.63 µs | 3.64 µs | 1.50 / 1.50 / 1.52 |
| 900 places | 0.37 µs | 235 µs | 332 µs | 373 µs | 1.54 / 1.64 / 1.54 |
| 90,000 places | 0.37 µs | 28.40 ms | 37.55 ms | 41.97 ms | 4.62 / 20.36 / 7.76 |
| 4 weather rows | 0.29 µs | 0.93 µs | 0.99 µs | 1.48 µs | 1.50 / 1.50 / 1.50 |
| 40,000 weather rows | 0.29 µs | 10.47 ms | 13.53 ms | 14.41 ms | 2.34 / 9.30 / 3.20 |
| Chinese brief, 118 B | 0.34 µs | 0.35 µs | 0.37 µs | 0.78 µs | 1.50 / 1.50 / 1.50 |
| English brief, 160 B | 0.34 µs | 0.35 µs | 0.37 µs | 0.82 µs | 1.50 / 1.50 / 1.51 |
| Unfinished source, 79 B | 0.11 µs | 0.53 µs | 1.64 µs | 1.53 µs | 1.50 / 1.50 / 1.50 |
| Largest module, 1,819,677 B | 0.11 µs | 12.33 ms | 82.71 ms | 37.26 ms | 3.24 / 92.62 / 5.05 |

The larger place and weather inputs repeat the original records. The first record is identical at all scales. Writing a brief from an existing row took 0.42 µs in Chinese and 0.45 µs in English. For the largest module, encoding the 10,302,048-byte archive cost 71.07 ms and 13.09 MiB. Restoring it with checks cost 165.68 ms and 13.16 MiB. These are separate measurements.

For the 137 engine modules (2,180,075 B), the sum of per-file medians and the largest process peak were 43.61 ms / 5.05 MiB for R0 physical read and write, 68.38 ms / 13.08 MiB for archive creation and 69.90 ms / 20.11 MiB for S0 parse and render. S0 also builds editor views, so these operations have different scope. The five-trial run gave 43.29 and 110.93 ms for the two source paths. Scheduling noise was substantial. No fixed speedup follows from this comparison.

## Running the experiment

From this directory with a reference checkout at `../../../ontog` and its locked dependencies available locally, run the following commands. The offline kit also has a top-level `verify.sh`.

~~~sh
cargo test --release --offline --locked
cargo build --release --offline --locked --lib --bins --example bench
r=target/release/ontog-r0
"$r" convert weather-csv brief-zh examples/weather.csv --limit 1
"$r" convert weather-csv weather-csv examples/variants.csv --canonical
"$r" convert places-csv places-rows examples/places.csv
"$r" convert source archive profile/io.ontog >target/io.bin
"$r" convert archive source target/io.bin | cmp - profile/io.ontog
cat profile/io.ontog profile/lexical.ontog >target/local.ontog
"$r" --schema target/local.ontog convert weather-csv en examples/weather.csv

(cd ../../lsp && cargo build --release --offline --locked --bins)
python3 -B tools/audit.py ../../../ontog --manifest target/check.tsv
cmp target/check.tsv results/roundtrip.tsv
sh tools/choice-check.sh ../../../ontog
python3 -B tools/bench.py ../../../ontog target/new.json --trials 9
~~~

## Remaining boundary

The profile selects among native framing, field codecs, role binding, dictionary lookup, checked subtraction, membership and choice mechanisms. The Rust scanner implements how to recognize the six configurable lexical classes. Binary lengths are little-endian u32 byte counts. The WD1 table form handles plain fields only. The compiler rejects missing fields, incompatible types and adjacent variable-width fields without a boundary. Additional restrictions such as delimiter collisions and integer widths are checked on concrete values. Arbitrary recursive data, unconstrained inverse arithmetic, every CSV dialect and arbitrary natural language remain outside R0. A useful next test is a length-delimited parent with nested children whose count and byte length can both be checked in either direction.
