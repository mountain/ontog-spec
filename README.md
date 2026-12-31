# OntoG language specification

[简体中文](README.zh-CN.md) · [Engine and demos](https://github.com/mountain/ontog) · [Standard library](https://github.com/mountain/ontog-stdlib) · [MIT](LICENSE)

**Working Draft 1 · 2026-12-30.** English is the primary text. The Chinese edition uses the same section numbers. This draft is open for review. The released engine and the draft have different feature sets.

An OntoG source describes a relation. Its first logical line describes one record. Its kind determines how the records combine. In [this weather article](conformance/corpus/reports/today.article) the two paragraphs share one city, and the two languages describe the same choice.

~~~text
{template:zh}｜{template:en}

{{p}-city:c}今日天气
Today's weather in {{p}-city:c}

{province:p}省{{p}-city:c}有雨。
Rain in {{p}-city:c}, {province:p}.
~~~

Follow [the import](conformance/corpus/reports/imports.schemeta) from `province` to [its vocabulary](conformance/corpus/labels/regions/province.vocabulary). If the province is Jiangsu, the next choice comes from [its cities](conformance/corpus/labels/jiangsu-city.vocabulary). Move a vocabulary within its mount and keep its filename. Neither the template nor the import changes. If the mount root moves, update [the mount record](conformance/corpus/mounts.schemeta).

## Read the draft

| Section | What it specifies |
| --- | --- |
| [C1–C8 · Core](spec/core.md) | Records, comments, shared roles, dependent selection, composition, sampling, replay and optional solvers |
| [N1–N6 · Names and mounts](spec/names.md) | Logical identity, physical layout, imports, name resolution and interpretation |
| [L1–L5 · Library references](spec/libraries.md) | Reusable packages, installation, dependency bindings and optional revision locks |
| [Initial profile](profile/) | Six readable relation files used to interpret the examples |
| [Conformance](conformance/README.md) | 48 positive and negative cases, their source trees and an adapter contract |

## Design notes under discussion

These notes explore questions outside WD1. They introduce no conformance requirements.

1. [0001 · Execution](docs/0001-execution.md) asks how selection, evaluation and effects interact when the same template generates or parses a representation.
2. [0002 · Identity across forms](docs/0002-identity-across-forms.md) asks when a program can recognize one object across memory, files and streams.
3. [0003 · Storage, access and computation](docs/0003-storage-access-and-computation.md) asks when a protocol permits moving bytes, moving a computation or answering from verified summaries.

[A running example](research/cells/README.md) applies 0003 to a cellular automaton, two temperatures and an editor buffer.

## Check the examples

~~~sh
python3 conformance/check.py
~~~

This checks five baseline library digests and prepares the cases. To test an implementation, follow the [adapter instructions](conformance/README.md). Implementations should state which optional features they support. The examples are test data. Admission to the standard library is a separate editorial decision.

[S0 · Static source relations and editor research](lsp/README.md) (non-normative)

[Research note · Naming and a staged schema migration](research/naming/README.md) (non-normative)

[R0 · Reading and writing structured collections](research/r0/README.md) (non-normative)

[F0 · Distinctions, indications and checked equations](research/form/README.md) (non-normative)

[P0 · Observations, functions and protocol obligations](research/protocol/README.md) (non-normative)

[O0 · Distinction, indication and objects](research/foundation/README.md) (non-normative)

[O1 · When do distinctions determine identity?](research/identity/README.md) (non-normative)

[O2 · Identity through a sequence of changes](research/continuity/README.md) (non-normative)

[O3 · Transformation identity and substitution in context](research/transformation/README.md) (non-normative)

[O4 · Protocol identity and composition](research/protocol-identity/README.md) (non-normative)

[O5 · How much must we observe?](research/distinction/README.md) (non-normative)

[Vocabulary · Nine groups of concepts for review](research/vocabulary/README.md) (non-normative)
