# O1 · When do distinctions determine identity?

[简体中文](README.zh-CN.md) · [O0](../foundation/README.md) · [OntoG profile](profile/identity.ontog) · [Cases](results/cases.tsv) · [Individual links](results/edges.tsv) · [Expressions](results/expressions.tsv)

Suppose two catalogues each distinguish every entry. Can we pair them? Even with perfect coverage and known columns, two bijections can preserve all the distinctions and have **no pair in common**. The divisors of 360 give a small example.

O1 is a finite model and a design proposal. It leaves WD1, the production engine and its sampling policy untouched.

## Which equality?

Let R consist of occurrences that we can point to again, for example a row in a particular edition. A local address identifies an occurrence within its domain and edition. We start with the ability to compare positions, apply a rule again and compare typed answers. These are assumptions of the model. No cross-edition entity key is given.

| Question | Criterion | What must already be fixed? |
|---|---|---|
| Do the observations agree? | Every authorized distinction puts the two occurrences on the same side | Domain and cuts, including their alignment when comparing different contexts |
| Are these the same by definition? | A declared comparison D accepts the pair. One useful case is equality of normal forms | Scope, version, admissible inputs and rules of conversion |
| Did this entity persist? | A link is forced in every history satisfying the premises, with at least one such history | What persists, admissible changes, coverage, independent evidence and its provenance |

A history specifies one proposed answer to the third question. Agreement of all admissible histories establishes **identifiability within the model**. Whether the actual history satisfies the premises is a further question. The three criteria need not form a hierarchy.

### Distinction before indication

For a family of cuts on one R, put

$$
K_O=\bigcap_{o\in O}\{(x,y)\mid o(x)=o(y)\}.
$$

Here o may label the sides either way. Each same-side relation is an equivalence and so is the intersection. Reversing any whole column leaves it unchanged. The quotient R/K_O and its equality are therefore available even before selecting a positive side. A constant column adds nothing, and an empty family puts everything in one class. A directed answer, such as “inside Zhejiang”, does require orientation.

A cut on the disjoint union of two editions already specifies how its sides align. A cut in each edition, taken separately, does not supply this alignment. Even identifying two columns as versions of the same test is an assumption. This is one place where a claim about recognition can quietly enter its own premises.

### Sufficient for which questions?

Fix a family Q of independently meaningful questions. Observations suffice precisely when

$$
K_O\subseteq K_Q.
$$

Every answer can then be read from the observational class by using any representative. Conversely a differing answer in one class is a witness of failure. Thus K_Q is the coarsest equivalence preserving these answers. A protocol can preserve extra distinctions. On the nine cities, English alone decides membership in Zhejiang but fails to decide province, as the two Suzhous show.

If Q includes “is this the very occurrence r?” for each r, it already contains point identity. If it contains a persistent ID derived from the answer key, testing its success only checks consistency with that key. If a protocol *defines* objects as its classes, identity on those objects follows immediately. Keep this construction distinct from validating a proposed identifier against an independently defined target.

For a supplied equivalence E, two implications have different jobs.

| Implication | Meaning | Failure |
|---|---|---|
| E ⊆ K_O | Invariant under the changes admitted by E | A renamed or re-encoded object gets split |
| K_O ⊆ E | The observations separate E-classes | Two entities collide |

Even answering the binary question E(x,y) from the two readings needs only the second implication. If readings agree, compare (x,x) with (x,y) and use reflexivity. Conversely, replacing arguments by others with the same readings preserves E by transitivity and symmetry. A timestamp may help answer a question while splitting one entity into many records. To use equality of the readings themselves as E, both implications are necessary and sufficient.

The [tests](src/tests.rs) compare every ordered pair of the 15 partitions of four labelled occurrences. Of 225 pairs, 45 are invariant only, 45 separating only, 15 both and 120 neither. The binary question is checked directly on all quadruples. The labels index the experiment and never select the true partition.

### Can one avoid supplying a complete E?

Assume only that independent positive links L must hold and the selected readings are invariant. Write L* for the equivalence closure of the links on R. The compatible equivalences are exactly

$$
L^*\subseteq E\subseteq K_O.
$$

Both inclusions follow from the assumptions. Conversely every equivalence between the bounds satisfies both assumptions. If the bounds are compatible, both endpoints are possible. **Uniqueness holds exactly when the endpoints coincide.** With no links the lower bound is the diagonal of occurrences. Stable readings alone can rule out a continuation, but never force two distinct occurrences to be one entity in this model. All 225 choices of closed lower and upper bounds on four positions are checked.

Further assumptions can force more. With one record per entity per edition, no splits or mergers, a history is a partial bijection. Under total persistence it is a bijection. These are additional restrictions, so the interval test alone no longer characterizes uniqueness. Even when each row and column has at least two candidates, global coverage may force a link. For candidate rows AB, AB, BC, CDE, CDE the first two consume A and B, forcing row three to C in all four perfect matchings. This control requires a general candidate graph, beyond simple key equality.

## Three experiments

### 1. A new representation of nine cities

[R0](../r0/examples/places.csv) supplies nine CSV records. Reverse the order, replace the local city keys, write and read the R0 binary representation, then withhold the construction history from the matcher. Only English and province are exposed. Chinese names help a reader inspect the example. The second edition and archival claims are synthetic.

| Required invariants and evidence | Coverage | Histories | Forced links |
|---|---|---:|---:|
| None | Total | 362,880 | 0 |
| English | Total | 2 | 7 |
| English and province | Total | 1 | 9 |
| English and province | Partial | 512 | 0 |
| Same, with one direct archival link | Partial | 256 | 1 |
| English and crossed archival link | Total | 1 | 9 |
| English, province and crossed link | Total | 0 | Conflict |

With English alone either a direct or a crossed link between the two Suzhous determines a unique but different matching under total persistence. Province invariance conflicts with the crossed claim. With partial coverage, even nine unique compatible pairs can independently be kept or omitted, giving 2⁹ histories. A missing link models an ending and a possible new start. Neither policy describes an asserted historical event.

### 2. Mathematical value, encoding and orientation

One representation uses the [O0 list](../foundation/profile/divisors.ontog), checked against direct division. The second is generated from exponent triples in the box 0..3 × 0..2 × 0..1. For positive divisors of 360 let [k|d] be 1 if k divides d and 0 otherwise. Then

$$
a=[2\mid d]+[4\mid d]+[8\mid d],\quad b=[3\mid d]+[9\mid d],\quad c=[5\mid d],\qquad d=2^a3^b5^c.
$$

Each prime contributes one positive answer per attained exponent threshold. This decoder proves that the six oriented readings recover equality of value on the declared domain. Comparing the decoded value directly is a positive control. Outside the domain 8 and 16 collide. The three prime tests alone yield eight classes, 74,649,600 complete matchings and only two forced pairs, for 1 and 5. Six aligned tests yield one complete matching. Allowing replacement gives 2²⁴ histories of **records**, even though equality of mathematical value is settled.

Now keep all six columns aligned by name and hide the polarity of the second binary encoding. A flip applies to an entire column. Every one of the 64 choices leaves the within-edition partition discrete. Only two admit a complete matching. The 4, 8, 3 and 9 columns are unbalanced and cannot flip. The balanced 2 column cannot flip while 4 stays fixed, since every multiple of 4 is even. The 5 column can flip, exchanging the twelve pairs

$$
d\longleftrightarrow 5d\qquad(5\nmid d,\ d\mid360).
$$

The two matches agree nowhere. One bit specifying the positive side of that last cut suffices. This uncertainty concerns an undocumented encoding. Knowing the full predicate “5 divides d” on both sides already supplies its orientation.

### 3. Form, denotation and role

In [F0](../form/README.md), a selects Zhejiang, b Hangzhou and c its complement on Hangzhou, Ningbo and Nanjing. The second edition exchanges the indicated sides of b and c. Point labels are shared here by stipulation. Preserving the role sends old b to new b. Preserving the region sends old b to new c. Both rules separately have one complete matching. Requiring both has none. With partial coverage, only the empty history and the link for a alone remain. A role surviving an edit gives no guarantee about its body or denotation.

| Pair in the initial context | Same spelling | Same parsed term | Same extension here | F0 derivation for free variables |
|---|---|---|---|---|
| `b` and `{form:b}` | No | Yes | Yes | Yes |
| `bb` and `b` | No | No | Yes | Yes, iteration C5 |
| `b` and `(c)` | No | No | Yes | No, set both variables to unmarked |
| `b` and `c` | No | No | No | No |

For this comparison D stops at the scoped parsed term. A richer definition of conversion would need to be stated. A proved equation has a separate justification. Closed Calling and iteration concern form values. Repeating a sampling position still changes AAB to a different distribution from AB, giving A probabilities 2/3 and 1/2 respectively. The matching experiment counts alternatives without sampling them or treating them as equally likely.

## What OntoG needs to record

The [ordinary relations](profile/identity.ontog) select domain, coverage, invariant readings, hypothetical links and formula comparisons. Keep an observation result, a conversion argument and evidence for a continuation distinguishable in a report. For a continuation the result depends on the assumptions in force. Changing them should retract only claims that no longer follow. O1 recomputes each scenario from its inputs.

Rust supplies the finite adapters, comparison operations and matching algorithm. The counter groups columns with identical candidate sets, preserves their multiplicities and memoizes residual counts. For each link it counts histories that contain it and histories that exclude it. A nonempty family supports `forced`, `impossible` or `contingent`. An empty family yields `conflict` for the whole case. The `possible` column includes forced links. Counters are exact within the resource limit. The adapter requires two equally sized snapshots of 1–24 rows, uses a 200,000-entry memo budget per count and can still take exponential work. There is no history of splits, mergers or three or more editions here. The matcher rejects unknown features and incorrectly scoped links. The provenance and independence of a supplied field still need human or external checks.

## Reproduce

~~~sh
cargo test --release --locked --offline
cargo build --release --locked --offline
for key in cases closed edges expressions records; do
  target/release/ontog-identity "$key" profile/identity.ontog >"target/$key.tsv"
  cmp "target/$key.tsv" "results/$key.tsv"
done
python3 -B tools/reference.py ../r0/examples/places.csv >target/reference.tsv
cmp target/reference.tsv results/closed.tsv
~~~

The [independent Python check](tools/reference.py) compares the 15 complete-coverage cases and the histogram of all 530 labelled square graphs of sizes 1–3. Rust also enumerates every admissible history directly on these small graphs under both coverage policies, checking each edge against the grouped counter. The [F0 replay](results/f0-replay.json) checks the existing 82 proofs with M0.7 and ProofScaffold. Its scope is F0 alone. The arguments in O1 are elementary proofs in prose accompanied by finite tests.
