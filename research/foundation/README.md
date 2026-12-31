# O0 · Distinction, indication and objects

[简体中文](README.zh-CN.md) · [Profile](profile/observations.ontog) · [Finite results](results/observations.tsv) · [Rust experiments](src/tests.rs)

Can we start with a distinction and an indication, then recover the other seven notions? The answer depends on what is already available and what counts as recovering something. O0 is a proposed finite semantics. It changes neither WD1 nor the production engine.

## What is given

G. Spencer-Brown starts *Laws of Form* with distinction and indication and makes the act of indicating depend on drawing a distinction ([chapter 1, pp. 1–2](https://sites.ufpe.br/wp-content/uploads/sites/49/2021/10/Ciber-3a-29-out.-Spencer-Brown-Laws-of-Form.pdf#page=25)). O0 interprets this in a finite model. The following assumptions and minimality claims belong to O0.

Start with a finite domain U of points that we can address repeatedly. We can already tell positions apart and compare readings for equality. We assume total two-sided classifications. The model uses sets and functions in its description. It makes no attempt to derive the foundations of logic or set theory from a mark.

An unoriented distinction is a partition into two nonempty sides. An indication picks one side S. On these assumptions the pair gives the predicate p(x) = 1 exactly when x is in S. Conversely any nonconstant binary test gives the partition into its two fibers and its selected 1-fiber. Constant predicates are allowed results, including the empty and full extensions. They do not separate any points.

On a two-point domain, swapping the points preserves the unordered partition and exchanges its sides. No choice that respects this symmetry can select a side using only that partition. A name, ordering or already designated side adds information. Thus the pair may be replaced by one **oriented test** for extensional work. Its table alone need not remember a name, motive, rule or particular act of pointing. In F0 the side labels and the chosen side of each role are both present.

## The nine terms

| Term | Proposed use | Information needed |
|---|---|---|
| distinction | A separation into sides | Given in the split presentation, recoverable from a nonconstant test |
| indication | A choice relative to a distinction | An orientation. It can also be recorded as a role binding |
| observation | Read a test at a point or collect a family of readings | The values follow from the tests. Choosing the tests is a protocol decision |
| entity | Something recognized as the same across records | A criterion of identity or supplied key for this purpose |
| object | What a reference or question is about | A role. A city, an entire relation or an observation class can fill it |
| concept | An applicable criterion, with an extension in a domain | Its extension follows from testing. Several criteria can have that extension |
| kind | A classifier adopted by a schema for a position | An explicit typing or admission convention. Full typing can also govern operations |
| instance | The subject of a classification relative to a kind | The relation and its evidence. `instance.kind` also names a definition |
| relation | An extension on tuples with named roles | Argument domains, tuple construction and a predicate or actual incidences |

This vocabulary describes uses. A concept can itself be an object. A named definition such as `city.concept` can stand for a concept, while `{city:destination}` uses a kind at a role. The lexical name `city` supplies no proof of membership. See [the naming study](../naming/README.md).

## What can be recovered?

Let O(x) be a tuple of allowed readings and Q(x) a question with one definite answer in V on U. Then

$$
\exists h:O(U)\to V,\quad Q=h\circ O
\quad\Longleftrightarrow\quad
\forall x,y\in U,\quad O(x)=O(y)\Rightarrow Q(x)=Q(y).
$$

Necessity follows by applying h. For sufficiency choose the answer of any point in each nonempty fiber. The condition makes this independent of the representative. It says nothing about unseen readings. A failure has a two-point witness. For a relation use the tuple of argument readings as O and the truth of the relation as Q. Projection by existential quantification always asks a different question when a fiber contains both answers.

With k realized signatures, all unions of fibers give exactly 2^k binary extensions. For finitely many binary readings, F0 negation and juxtaposition suffice to describe them. Match a signature by conjoining its positive and negative literals, then disjoin the selected signatures. The tests compare this construction to grouping for all 4,096 triples of two binary readings and a binary question on four labelled points, including constant readings. Exactly 1,880 factor and 2,216 have counterexamples.

If E is the supplied identity relation, an observation of entities must agree on E-equivalent records. To recover identity from O, equal readings must also imply E. The two directions are independent. Without E, the quotient by equal readings is a collection of observational classes. Treating those classes as objects is a useful further choice.

## Three trials

1. **Places.** [R0](../r0/examples/places.csv) has nine IDs and eight English names. The two Suzhous disagree about province but agree about being outside Zhejiang. English suffices for the latter question on this sample. Province with English distinguishes the nine IDs. A synthetic duplicate of Hangzhou with a different ID but the same visible descriptive fields shows why this observation cannot establish identity in a larger world.
2. **Positive divisors.** The [L1 list](profile/divisors.ontog) matches direct testing from 1 through 360. Tests of divisibility by 2, 3, 5 give eight classes. The thresholds 2, 4, 8, 3, 9, 5 recover all three prime exponents and give 24 classes. Every one is forced among fixed single tests of the form k divides x. On the pair p^(j−1), p^j the only separating positive k is p^j. Five arbitrary bits are necessary since 16 < 24 and sufficient using divisibility by 4, the compound “2 divides and 8 does not”, and divisibility by 3, 9, 5. The compound uses F0 `((a)c)`. This counts exposed bits, not the cost of computing them. Add 16 and the six tests confuse 8 with 16. Add the negatives instead and one can recover magnitude, never sign.
3. **F0.** On Hangzhou, Ningbo and Nanjing, a indicates Zhejiang, b Hangzhou, c its other side. Changing b's indication leaves both cuts intact. Three roles use two boundaries. `((a)(c))` selects Ningbo. Expressibility here also uses the F0 operation tables. The closed Calling law `()() = ()` and the derived iteration `aa = a` concern values. In a sequence of sampling positions AAB and AB, the probability of A changes from 2/3 to 1/2.

Two further controls use the 24 divisors. Being even and failing to divide 45 select the same 18 points. They differ at 7 outside the domain. Using the first test to admit an `even-divisor` is an explicit local choice. Removing that record leaves all observations untouched. Also, the pairs (d, 360/d) and (d, d) have identical projections on both columns but no common pair, since 360 is not a square. Point identities and unary projections do not determine a pairing. On the 576 ordered pairs the predicate xy = 360 selects exactly 24.

## Replay

~~~sh
cargo test --offline --locked --release
cargo run --offline --locked --release -- profile/observations.ontog > target/seen.tsv
cmp results/observations.tsv target/seen.tsv
~~~

Rust 1.89. S0 through F0 reads the schema. R0 supplies the city records. Rust supplies adapters and the finite grouping criterion. The tables choose observations, questions, divisibility thresholds, F0 forms and a local admission example on the divisor domain. Check all rows of each stated domain to establish a finite positive result. Missing features are errors. No enumeration of possible worlds, random draw, syntax change or general kind checker is involved.

The input list wraps the rows of OntoG L1 `data/number/listed.relation` (original SHA-256 `6b95b4011f967c9fbaa751e6ff6494c5242611d1388d584e32fffd5bc6a90483`). The [F0 replay](results/f0-replay.json) independently checks the existing 82 F0 theorem labels, including Calling and iteration. It covers only those derivations. The factorization result above has a direct mathematical argument and finite Rust checks. The proposed ontological roles are design choices.
