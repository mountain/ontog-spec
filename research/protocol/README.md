# P0 · What a protocol may observe

[简体中文](README.zh-CN.md) · [Source relations](profile/protocol.ontog) · [Decisions](results/bindings.tsv) · [Obligations](results/obligations.tsv)

This is a research profile on top of [R0](../r0/README.md), [F0](../form/README.md) and [S0](../../lsp/README.md). The draft grammar and the production sampler are unchanged. A function can satisfy one protocol and fail another. A decision belongs to a **function, protocol and input domain together**.

## Reading the program

An observation names a subject kind and a way to compare two subjects. A function has typed ports and either a primitive interpretation or an ordered list of other functions. A protocol lists every law and observation its clients may rely on. For a preservation law and observers O, the equality required is

$$x \sim_O y \iff \forall o \in O,\quad o(x)=o(y).$$

The protocol states the observations a transformation must respect. It does not enforce secrecy of other fields. The same source uses ordinary relations to specify the two sides of a law and whether the arguments are identical or merely denote the same object. Here are the three records for a normalizer, in the existing vertical layout.

~~~text
    normalizer
    preserve
    meaning

    normalizer
    stabilize
    original

    normalizer
    coincide
    original
~~~

`checking.schema` references seven tables by role. Join `bindings` to `protocols`, `laws`, `observations` and `domains`. Expand the function via `steps` in record order. Substitute the same function for each `{function:f}`, evaluated left to right. `{function:input}` means the original argument. A two-input law can give the two expressions different spelling witnesses. The checker generates one goal per row and domain case. A symbolic codec case covers an abstract value and spelling variables. Ticket domains list exact finite inputs. No row supplies the answer.

The Rust implementation interprets the profile. Its fixed boundary includes the six primitive observations, the two ways of relating inputs, the five typed primitive operations and the proof backends. Only endomorphisms are bound as public entries in P0. The intermediate functions can change kinds. Composition is acyclic with a depth limit of 64, at most 32 expanded primitive steps per function and at most eight applications per side. A repeated ticket invocation must stay within the declared domain. Empty requirements, a law omitting the function, and syntactically identical sides on the same input are rejected. The profile supports local tables only.

## Why canonicalization needs two inputs

Represent a valid wire value as an ordered object x and a spelling witness s. Reading preserves both. Forgetting the witness yields x. Ordinary writing emits the standard spelling, while writing back restores s.

| Binding | Comparison required | Result |
|---|---|---|
| Write, read and forget | The original object fields, including order and duplicates | Weather, cities and Chinese brief pass |
| Read and write back | The exact original bytes | Weather and unfinished S0 source pass |
| Normalize N | Same decoded object, identical bytes after a second pass, identical output for any two spellings of that object | Weather passes |
| Normalize as editor | Preserve even noncanonical spelling | Refuted |
| Write back as normalizer | Collapse alternative spellings | Refuted |

Let D read and forget. For legal inputs u and v the three duties are

$$ D(N(u))=D(u),\qquad N(N(u))=N(u),\qquad D(u)=D(v)\Rightarrow N(u)=N(v). $$

The last two equalities compare bytes. Identity satisfies the first two. The third makes N select one representative per object. It does not by itself specify which representative. R0's writer supplies that choice. For a total N on a closed wire domain, the first and third duties already imply the second by taking v = N(u). We keep the redundant check for diagnosis. P0 does not yet derive dependencies among laws. The [57-byte weather record](../r0/examples/variants.csv) includes quoting, `+014`, CRLF and a missing final newline. Reproduction preserves 57 bytes. Normalization yields 43 bytes on both spellings. Removing just the third law admits the wrong implementation in a regression test. Adding position preservation to the set protocol rejects ten of its fourteen cases.

## Calling and occurrences

The ticket operation keeps the first occurrence of each label. In an extensional set, Calling is admissible. Under uniform draws over positions, keep the exact vector of relative counts. Under replay, keep the ordered position-to-label map including the bound. The last observer models possible draw events, independent of any particular seed. P0 never draws to estimate a probability.

| Change | Same members | Same distribution | Same position map |
|---|---|---|---|
| AAB to AB | yes | no, P(A) changes from 2/3 to 1/2 | no |
| AAABBB to AB | yes | yes | no |
| AA to A | yes | yes | no |
| AB to AB | yes | yes | yes |

The small domain lists all 14 binary words of lengths 1–3. The balanced domain explicitly lists four populations. An unlisted population such as ABAB is rejected by `balanced-draw` even though it has equal counts. Only `as-set`, `balanced-draw` and `distinct-replay` survive among the ticket entries. They return transformed tickets, never a random draw. A separate Rust test covers all 126 nonempty binary words up to length six. Membership survives for 126, the distribution for 40 and the position map for four. The [WD1 comparison](results/choices.txt) replayed 5,120 paired draws. The original sampler and F0 agreed on bilingual output, position and RNG state for identical input. Changing AAABBB to AB changed 321 of 1,024 same-seed outputs despite equal mass.

## Static inspection, verification and execution

1. `inspect` lists definitions and findings using S0, including unfinished input. It runs no program or proof search.
2. Rust `issue` produces a proposal with [61 concrete R0 comparisons](results/examples.tsv) and an offline certificate. The independent [policy audit](tools/audit_policy.py) parses the local subset again, derives every target, pins the three theory files and checks exact coverage. The two pre-existing verifiers independently check the derivations. Only after agreement does [the build](tools/release.py) embed the reconstructed list of passing entries in a new executable. Diagnostic tables and saved receipts cannot authorize an entry.
3. The separate [runtime](runtime/src/main.rs) depends only on R0 and S0. It reads an entry name and one file, checks the input, then executes the embedded steps. R0 initializes its built-in format description for representation work. The ticket path checks an exact input list. No P0 source, proof database, verifier, plan file or Python interpreter is needed at runtime. The CLI accepts object arguments encoded in their stated format and returns canonical bytes for object results. It buffers input and output. R0 can process individual records without materializing the entire object list.

**Results.** 14 bindings, 92 obligations, 78 established equalities and 14 certified contrasts. Nine entries met all requirements. The 76,063-byte [offline export](proofs/protocol.mm) contains 92 decisions, 14 F0 lemmas and 30 subgoals. Both checkers matched all 136 theorem labels. M0.7 matched independent counts of 10,918 steps, 1,496 comparisons including final claims and 1,026 direct edges. The stored dependency trace agreed with replay. Both rejected a missing step, a changed conclusion and three false equalities about spelling, chance and position. [Gate tests](results/gate.txt) separately attack scope, provenance and coverage.

**Scope.** Metamath is an offline interchange here. Its tokens have no role in the OntoG grammar. The proofs are relative to the pinned rules. For R0 they concern an abstract object and spelling model. For Calling they concern the explicitly constructed lists, with the input-to-output link checked independently by the auditor. A discrepancy between an abstract comparison and the concrete examples blocks issuance, including when a form lacks a witness for a proposed distinction. The binary and parsers have no machine-checked refinement proof. The checkout, interpretation of primitives, policy checker, toolchain and build directory remain trusted. A caller using the low-level library directly can choose arbitrary steps. Only the checked build produces the restricted command interface.

## Reproduce

In the offline distribution run `sh verify.sh --bench` from the distribution root. For just this directory, with the two reference checkers staged as in the distribution, use Linux, Python 3.11+, cc and Rust 1.89. Each release needs a fresh output directory.

~~~sh
cargo test --locked --offline --release
cargo build --locked --offline --release
target/release/ontog-protocol inspect profile/protocol.ontog
python3 -B tools/release.py ../../../form-ref profile/protocol.ontog target/checked --trials 9
python3 -B tools/test_gate.py target/checked
target/checked/ontog-run normalize-weather ../r0/examples/variants.csv
printf AAB > target/tickets
target/checked/ontog-run as-set target/tickets
~~~

## Measurements · 2026-12-31

Linux x86-64, Xeon Platinum 8573C, Rust 1.89 release, Python 3.12, one logical CPU. Times are medians of nine runs and memory is the largest observed process peak. Measurements are separate stages. They exclude compilation and cannot be summed to estimate build time. [Generation](results/generation.json), [independent replay](results/verify.json) and [standalone CLI](results/cli.json) use fresh processes with warm file cache after one excluded process. Wall time includes process startup, file access and exit. Memory uses Linux wait4.

| Process | ms | Peak MiB |
|---|---:|---:|
| Static inspection | 1.97 | 1.25 |
| Rust issuance including concrete comparisons | 3.82 | 1.96 |
| Python policy reconstruction, one invocation | 138.28 | 12.88 |
| M0.7 total, including 11.67 ms verification | 29.01 | 4.52 |
| ProofScaffold total | 104.32 | 10.25 |
| Standalone set contraction on AAB | 1.80 | 1.26 |
| Standalone normalization on 57 bytes | 1.88 | 1.35 |

[Resident library timings](results/runtime.txt) alternate direct R0 conversion and the same operation through P0's execution library. The [samples](results/runtime.json) include schema setup, first call and warm calls separately. The table gives warm calls, excluding file access, initialization, command dispatch and output drop. VmHWM includes input, setup and output. The library benchmarks include operations outside the public entry list. Differences from one run are sensitive to scheduling.

| Workload | Direct R0 | P0 | Peak MiB, R0 / P0 |
|---|---:|---:|---:|
| Reproduce 57 bytes | 1.023 µs | 1.022 µs | 1.48 / 1.48 |
| Normalize 57 bytes | 1.082 µs | 1.093 µs | 1.48 / 1.49 |
| Reproduce Chinese brief | 0.775 µs | 0.783 µs | 1.48 / 1.48 |
| Normalize 40,000 weather rows | 15.71 ms | 16.71 ms | 3.12 / 3.12 |
| Normalize 90,000 city rows | 47.13 ms | 49.29 ms | 7.69 / 7.73 |
| Reproduce 1,819,677 source bytes | 40.56 ms | 41.09 ms | 4.91 / 4.97 |
