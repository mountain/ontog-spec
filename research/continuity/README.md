# O2 · Identity through a sequence of changes

[简体中文](README.zh-CN.md) · [O1](../identity/README.md) · [OntoG program](profile/continuity.ontog) · [Cases](results/cases.tsv) · [Observations](results/records.tsv) · [Witnesses](results/traces.tsv) · [Tests](src/tests.rs)

An entry is read as 8. After one operation it could read 8 or 40. After two operations its destination can be certain even if its intermediate destination is completely unknown. The decisive information is a constraint on the **combination** of operations.

O2 studies three finite catalogues. A record position, the content computed from it, and the carrier that once held that content have separate meanings. City records stand for entries in a simulated catalogue. Numbers label local codes. Neither a change of municipality nor a change of mathematical equality is asserted.

## One computation, three questions

Let each stage have its own set of local positions. A schema admits whole histories H. An event acts on an entire batch. Its field rules must induce a bijection between two consecutive snapshots. In a particular history h let

- $P_i^h$ send an input to the output computed from it at step i.
- $C_i^h$ describe which original carriers continue. Under `carry`, the carrier follows its computational output. Under `replace`, new carriers take all outputs and the old carriers end. Under `open`, either fate is possible independently at each step.

The data are identical for the two fates. The endpoint answer depends on the question. Use P for provenance and C for continuity. With nonempty H, the forced continuations are

$$
F_{0,n}=\bigcap_{h\in H}(C_n^h\circ\cdots\circ C_1^h).
$$

A link in the union but outside the intersection is contingent. Absence from the union rules it out. If H is empty, report a conflict and withhold the individual answers. A conflict differs from a history in which every original ends.

Each history consists of disjoint tracks because each step is a partial injection. Being on the same track is an equivalence on occurrences tagged by time, including isolated occurrences. Intersecting these equivalences again gives an equivalence. Its cross-time part is exactly F, since a pair lies on one track precisely when the intermediate links compose. This derives **what can be identified under the premises**. It does not establish that the actual process obeys them.

### The order of the quantifiers matters

It is enough for every history to have some intervening position connecting x to z. There need not be one intervening position that works for every history. In particular,

$$
\left(\bigcap_h C_2^h\right)\circ\left(\bigcap_h C_1^h\right)
\subseteq \bigcap_h(C_2^h\circ C_1^h)
$$

can be strict. Combining local unions can also create paths that no history permits. The three protocols below have exactly the same sets of possible first and second maps in each example. All use `carry` in this table.

| Protocol | Complete event words | Destination of the code read as 8 |
|---|---|---|
| Free | AA, AB, BA, BB | 8 or 40 |
| Reuse one unknown operation | AA, BB | 8 |
| Alternate the operations | AB, BA | 40 |

The two Suzhou positions give a minimal check. Among all 15 nonempty subsets of the four words, exactly two give a unique composite while both steps remain ambiguous. They are the reuse and alternate rows. The examples use reversals. A separate two-bit test exchanges columns and inverts one column, checking order when AB and BA differ.

## How the examples work

| Dataset | Event A | Event B | Forced after step one | Forced at the end, free / reuse / alternate |
|---|---|---|---:|---:|
| Nine cities | Stable English sort | Sort with reversed ties | 7 | 7 / 9 / 9 |
| 24 divisors | Copy six bits | Invert the last column | 0 | 0 / 24 / 24 |
| Three F0 roles | Preserve role during edit | Preserve region during edit | 1 | 1 / 3 / 3 |

**Cities.** Start with the [R0 CSV](../r0/examples/places.csv). The next two lists are sorted by English spelling. Neither province, Chinese name nor permanent ID enters the comparison. Rank is observable within a group of equal spellings. Jiangsu's Suzhou comes before Anhui's Suzhou initially. Reuse sends the first to the first Suzhou, alternation to the second. If no tie order was recorded, these two rules lack an input. Treating a file's arbitrary storage order as the missing evidence would change the problem.

**Divisors.** The [O0 list](../foundation/profile/divisors.ontog) is checked by division from 1 to 360. The bit columns test 2, 4, 8, 3, 9 and 5 in that order. Flipping the final bit exchanges the codes for d and 5d whenever d divides 360 and 5 does not divide d. The two codes for 8 and 40 are `111000` and `111001`. Every one of the 24 destinations differs between reuse and alternation. No individual first-step link is forced.

**Forms.** In [F0](../form/README.md), a selects Zhejiang, b Hangzhou, and c its complement on three fixed points. The middle edition exchanges the indicated sides of b and c. The last restores the initial table. A keeps each role name, B keeps its region. Under reuse the initial b ends at b, under alternation at c. A and B are distinct editing histories compatible with all three visible tables. The alignment of the underlying points is given. An equation such as `bb = b` warrants no claim that the two occurrences persist through a contraction. Many-to-one edits lie outside this solver.

## Is the conclusion hidden in the allowed transformations?

A process law can refer to an independently checkable operation, to an explicit convention for persistence, or to an answer disguised as a field rewrite. O2 separates these cases.

1. **Independent constraint.** Feed a reference bit outside the catalogue through the same final-column circuit. Use the same rewrite relation as the data. Starting from zero, an output of zero admits AA and BB under the free protocol. An output of one admits AB and BA. Measuring 0, 1, 0 leaves BB alone. Reuse with final one contradicts the measurement. These are simulated signals. The common circuit and its behavior are assumptions that can be tested without a labelled subject pair.
2. **Bridge assumption.** Even with BB uniquely determined, allowing replacement at each step leaves four histories with identical computational provenance. All 24 origins are forced and zero carrier links are forced. One countermodel keeps all carriers alive but permits any carrier to receive each computed output. With n surviving carriers this admits n! endpoint assignments. The tests exhibit all n² possible links through just n cyclic reassignments with the same operation log. This last countermodel is outside the three profile policies.
3. **Circular rule.** The test suite supplies a lookup on the unique role names. Two choices of the lookup manufacture different unique answers. Neither reads a record locator. Reordering storage independently at each stage and erasing display labels preserves ordinary results up to relabelling. That test guards against index dependence but cannot certify independence from the answer. Document how candidate operations were obtained and which alternatives were excluded.

A useful question for a proposed rule is whether an experiment on a different batch could disprove it without knowing who is who here. Reuse and alternation are hypotheses in these trials. The separate calibration checks particular consequences of them. Choosing one after seeing the desired pairing would be circular.

## What the schema controls

The [program](profile/continuity.ontog) uses ordinary relations with named roles. The following four records govern the reusable operation. Each row below corresponds to one vertical record in `transitions.relation`.

| Protocol | Current state | Allow | Next state |
|---|---|---|---|
| reuse | start | A | after-a |
| reuse | start | B | after-b |
| reuse | after-a | A | after-a |
| reuse | after-b | B | after-b |

The root schema selects eight relations. Routes order the snapshots. Actions bind event symbols to transformations. Readings connect fields and changes specify value rewrites. Transitions determine which compositions survive. Inheritance controls continuity. Calibrations filter histories. Trials select combinations, with `all` expanding a table of experiment choices. These labels belong to this research profile. There is no new syntax or change to WD1, production sampling or the engine.

Rust supplies three snapshot adapters, field equality and lookup, local matching, function composition, carrier retention or loss, and finite-state propagation. A selected trial computes local maps when their events are reached. Prefixes sharing control state, probe value, cumulative provenance, surviving first-step map and survival flag have identical futures for these questions. They can therefore share a count and a representative witness. On 60 free steps with 24 codes and continuous carriers, the test counts $2^{60}$ words with at most four retained states per layer. Different questions about the past could require a larger state. Distinct maps can still grow rapidly. Counts are combinatorial and carry no probability interpretation.

The fragment supports 1–128 steps, 1–256 records per equally sized batch, deterministic field rewrites and one optional probe channel. A step must yield a unique destination per item and cover the output batch. Missing inputs and ambiguous output keys are unsupported. A well-typed event that cannot match the observed output is discarded. The solver stops on count overflow or over 50,000 states per layer. Partial replacements, merges, splits and uncertainty about the operation library are outside this prototype.

## Replay

~~~sh
cargo test --release --locked --offline
cargo build --release --locked --offline
for key in cases traces records links; do
  target/release/ontog-continuity "$key" profile/continuity.ontog >"target/$key.tsv"
done
target/release/ontog-continuity traces profile/continuity.ontog divisors-reuse-carry
python3 -B tools/reference.py ../r0/examples/places.csv >target/ref.tsv
python3 -B tools/reference.py ../r0/examples/places.csv --links >target/ref-links.tsv
cut -f1-10 target/cases.tsv | cmp - target/ref.tsv
cut -f1-4,7-9 target/links.tsv | cmp - target/ref-links.tsv
~~~

The [Python check](tools/reference.py) enumerates entire histories directly. It checks 32 cases and 26,622 individual verdicts and counts. Positions are zero-based. In `traces` each vector lists the destination of each initial position. A plus denotes retention and a minus replacement. One example represents the reported number of histories. The finite checks accompany the arguments above. The separate Metamath replay concerns existing F0 theorems only.
