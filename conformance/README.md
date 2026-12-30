# WD1 conformance cases

[简体中文](README.zh-CN.md) · [Core](../spec/core.md) · [Names and mounts](../spec/names.md) · [Library references](../spec/libraries.md)

[cases.json](cases.json) contains 48 examples with 24 expected successes and 24 expected rejections. The suite exercises selected WD1 rules, including optional reverse lookup and integer constraints. Passing all cases gives evidence for these examples only. The suite does not measure sampling frequencies or cover every language rule.

| IDs | What they exercise |
| --- | --- |
| N01–N06 | Name resolution, ambiguity, scope and identity projection |
| N07–N12 | Path mass, repeated records, homonyms, aliases and shared bindings |
| N13–N20 | Hash literals, sequencing, imported predicates and constraint outcomes |
| N21–N22 | Moving a mount or a dependent vocabulary while preserving reverse probability |
| N23–N34 | Invalid definitions, imports, mounts, dependencies and cycles |
| N35–N36 | Local sequence links and inconsistent shared identities |
| N37–N39 | Filename identity, missing dependent tables and duplicate names across directories |
| L01–L07 | Library pins, relocation, changed content or imports, and invalid pin sets |
| L08–L09 | Moving a file with its name intact versus renaming it under an unchanged lock |

N37 places `city.vocabulary` in `@/jiangsu/` alongside an existing `jiangsu-city.vocabulary` at the mount root. Both definitions must resolve under their own filenames. N38 removes the latter by moving it to the shorter filename. The directory contributes no prefix, so the required child table is missing.

## Run the checks

From the repository root, use Python 3.7 or later with the standard library.

~~~sh
python3 conformance/check.py
python3 conformance/check.py --adapter /path/to/adapter
~~~

The first command checks the five baseline digests in [libraries.schemeta](libraries.schemeta) and prepares every case without running an engine. The second also runs an adapter you supply. A command prefix such as `--adapter python3 my_adapter.py` works too. The runner stops at the first failure.

With the [Rust implementation](https://github.com/mountain/ontog/blob/main/docs/wd1.md) checked out in `../ontog`, build the adapter and run the entire suite from this repository.

~~~sh
cargo build --manifest-path ../ontog/Cargo.toml --locked --release -p ontog-wd1
python3 conformance/check.py --adapter ../ontog/target/release/ontog-wd1
~~~

For each case, [check.py](check.py) copies [corpus](corpus/) to a fresh directory, adds `libraries.schemeta` if `pin` is true, then applies `move`, `remove` and `write` in order. Paths are relative to that copy. The runner sets `ONTOG_ROOT` to its absolute path, leaves the working directory unchanged and appends the case's `argv` as separate arguments without shell parsing. Each invocation has a 180-second timeout.

## Adapter contract

Use the [WD1 profile](../profile/) and load the deployment at `ONTOG_ROOT`. These commands and output conventions belong to this test harness.

| Arguments | Expected behavior |
| --- | --- |
| `list` | Load and validate the entire deployment, including imports and any pins. |
| `where SPACE NAME` | Print the full name of the definition on the first line. |
| `run SPACE NAME [SEED [KEY=VALUE ...]]` | Interpret the definition with any supplied numeric bindings. |
| `reverse SPACE NAME FORM TEXT` | Match the entire text in the specified form (e.g. `zh`). Print path count and mass first, then any requested trace details. |

Accept a decimal seed when present. WD1 leaves the random generator and seed sequence to implementations. The examples use `42` with deterministic constraints. N07 checks the exact result `2 paths, mass 2/3` for 杭州 because it occurs twice in [three rows](corpus/labels/weighted.vocabulary).

Write UTF-8. On success, exit zero. The runner normalizes line endings, strips trailing newlines from stdout and applies every supplied check. `exact` compares the whole result, `first` compares the first line and `contains` requires every listed substring. N17 returns `Conflict` successfully. N36 likewise succeeds with `0 paths, mass 0`.

For `reject`, exit with a positive status and include the specified case-sensitive fragment in stderr. An adapter may translate native diagnostics to these fragments. For example, N18 requires `underdetermined` when too few values are known.
