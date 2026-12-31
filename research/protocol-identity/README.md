# O4 · When can one protocol replace another?

[简体中文](README.zh-CN.md) · [OntoG source](profile/protocols.ontog) · [Comparisons](results/compare.tsv) · [Shortest witnesses](results/witnesses.tsv) · [Replay](tools/verify.sh)

Consider two rules. After the first call, one requires the same declaration again. The other requires a different one. Both induce exactly the same [O3](../transformation/README.md) substitution relation. For any two distinct declarations $f,g$, compare $ff$ with $fg$. One program is admitted and the other rejected under either rule. Thus only a declaration itself can replace it. Yet the two rules disagree on $ff$.

This is a small counterexample to reconstructing a protocol from the identities it induces. It also explains what information a compiler needs to preserve before composing protocols.

## 1. Reading a protocol

An O4 protocol controls permission to run a finite sequence of calls. The transformations, initial inputs and final reading are fixed by the scope. Rejection is observable and distinct from every successful reading. The earlier [P0](../protocol/README.md) contracts also specified observations and proof obligations. Here we isolate one part of that larger problem.

~~~ontog
reuse-name.protocol {
    {law:between}｜{identity:by}

    reuse
    name
}

change-name.protocol {
    {law:between}｜{identity:by}

    change
    name
}

reuse-then-change.protocol {
    {protocol:left}｜{composition:by}｜{protocol:right}

    reuse-name
    then
    change-name
}
~~~

An atomic declaration picks one O3 adjacency law and one meaning of transformation identity. A composite declaration has two ordinary protocol roles. Each of the three rows in the following relation gives the interpretation of a composition.

~~~ontog
composition.relation {
    {composition:name}｜{word:over}｜{condition:require}

    both
    whole
    all

    either
    whole
    any

    then
    split
    all
}
~~~

For a protocol $P$, write $L(P)$ for its set of admitted words over the scope's menu. Each word records declaration names in call order, including repeated occurrences.

| Composition | Language | Meaning |
| --- | --- | --- |
| `both` | $L(P)\cap L(Q)$ | Both must admit the whole word. |
| `either` | $L(P)\cup L(Q)$ | At least one must admit the whole word. The choice holds for the entire word. |
| `then` | $L(P)L(Q)$ | Some cut gives a prefix admitted by P and a suffix admitted by Q. Either may be empty. At the cut, reset protocol history and preserve the data. |

A cut is a witness to permission. Multiple valid cuts never multiply sampling opportunities. Nothing in the checker samples or deletes repeated source positions.

The ordinary `protocol.schema` links six relations. `composition` chooses a word test. `identity` pairs each name with an observation. `menus` restricts an existing transformation menu. `probes` places both operands in the same surroundings. `terms` builds intermediate expressions with the three roles above. `laws` selects two expressions and a criterion of equality. A law binds only the variables it uses among `first`, `second` and `third`. No infix parser, special operator characters or history labels are needed.

The [O3 profile](../transformation/profile/transformations.ontog) supplies the transformations, scopes, laws and transformation comparisons. O4 feeds its nine atomic protocol declarations in place of O3's protocol rows. Each profile resolves its own relation names. The O3 checker now accepts a finite controller so it can compute substitutions for compounds too.

## 2. Four different questions about identity

| Observation | What must agree? |
| --- | --- |
| `name` | The declaration itself in this profile |
| `substitution` | The O3 relation $E_P$ of interchangeable transformations, computed under each complete protocol |
| `pairs` | Which two-call programs are admitted |
| `trace` | Which programs of every finite length are admitted |

The [output relation](results/equivalences.ontog) records all ordered pairs, including the diagonal, for each scope and observation. The [matrix](results/compare.tsv) lists distinct pairs once using fixed diagnostic columns.

**Criterion.** A protocol context contains a hole and any finite nesting of the three compositions with fixed protocols on either side. The hole alone is also a context. In this model

$$
P\simeq Q \quad\Longleftrightarrow\quad
\forall C,x,w,\ R_{C[P]}(x,w)=R_{C[Q]}(x,w)
\quad\Longleftrightarrow\quad L(P)=L(Q).
$$

Here $R$ returns rejection or the tagged final reading. If the languages differ, use the hole alone, a word in the symmetric difference and any initial input. Conversely, equal languages remain equal under intersection, union and concatenation. Induction on the context gives equal admission. On success both sides run the same deterministic transformations in the same order. In particular they induce the same $E$. This proves the criterion for arbitrary nesting, beyond the finite test catalogue.

Checking only two calls suffices for the atomic laws because the first call is free and every later decision is local. For `either-name`, every pair satisfies one of the two rules but the three calls $ffg$ with $f\ne g$ satisfy neither rule over the whole program. A union of permitted adjacency edges would erase this distinction.

## 3. What is lost when only substitutions survive?

Write $R$ for `reuse-name` and $D$ for `change-name`. Initially $E_R=E_D$ is the diagonal. Put each into the same context $C[X]=X\cap R$. The first remains R. The second now allows exactly the empty program and single calls. Its substitution relation therefore compares the initial readings of single calls. All longer programs reject on both sides.

| Scope | Two declarations that become interchangeable only on the second side | How a continued computation can expose a distinction |
| --- | --- | --- |
| City service | `preserve-order`, `reverse-ties` | From 苏州 the two English readings are Suzhou. A subsequent `capital` yields Nanjing and Hefei. |
| Signed divisors of 360 | `keep-sign`, `magnitude` | They agree on all 24 positive inputs. After `negate`, input 8 gives −8 and 8. |
| LoF valuations | `read-b`, `repeat-b` | $b$ and $bb$ agree on all four assignments. Name-sensitive reuse distinguishes a repeated declaration from a different one. |

Thus equality of $E$ fails even as a rule for composing substitution tables. The [probes](results/probes.tsv) list only comparisons where an equality is lost after composition. The last field gives the first newly distinguishing transformation pair and its two Boolean verdicts.

**Control with unbounded programs.** Use $C[X]=X\cup A$. Choose `reuse-effect` for the city and LoF cases and `reuse-observation` for signed divisors. Both sides now admit words of arbitrary length. The pairs $(f,g)$ below are interchangeable under $C[R]=A$. For signed divisors, `negate` cannot share a word with either of the two other operations under A. Under $C[D]$, $fgh$ is legal and $ffh$ is rejected. Every name in a row is distinct.

| Scope | $f$ | $g$ | $h$ |
| --- | --- | --- | --- |
| City service | preserve-order | reverse-twice | capital |
| Signed divisors | keep-sign | magnitude | negate |
| LoF valuations | read-b | repeat-b | copy-b-to-c |

**A limit on every such experiment.** In `sign-pair` retain only `keep-sign` and `negate`. Every protocol admits single calls, a property preserved by all three compositions. A positive input already separates these two calls. So even after *any* allowed composition, observing only $E$ always returns the diagonal. No sequence of these observations can distinguish R from D. Seeing admission itself supplies genuinely new information.

A stronger finite example in the same scope compares `free` and `either-order`. The latter admits either R followed by D or D followed by R. They agree on $E$ and on every word of length at most three. With input 8, `keep-sign keep-sign negate negate` gives 8 under `free` and rejection under `either-order`. Neither ordering has a legal cut.

## 4. Why one cut suffices

Every contiguous factor of a legal word is legal in this family. Local adjacency checks have that property. Intersection and union preserve it. A factor crossing a cut is a suffix of the left word followed by a prefix of the right, so concatenation preserves it too. If a cut is legal, moving it to the longest legal left prefix only shortens the right suffix. The right protocol still accepts. Rust switches to the right controller on the first call that the left would reject, handing that call to the right's initial state. The data pass through once. There is no search over cuts at execution time.

This closure also gives two laws for the family, writing juxtaposition for `then`.

$$
P(Q\cap R)=(PQ)\cap(PR),\qquad
(P\cap Q)R=(PR)\cap(QR).
$$

One inclusion follows from using the same cut twice. For the converse take the later of the two cuts in the first equation, the earlier in the second. The shorter suffix or prefix remains legal. Mere prefix closure would be insufficient for the first equation. Let $B_k$ admit all words through length $k$, $P=R=B_2$ and $Q=B_1\cup\{ab,abb\}$ over two letters. The word $aabb$ passes $PQ$ at cut 1 and $PR$ at cut 2, but fails $P(Q\cap R)$ because $bb$ is missing from Q.

[Six equations](results/laws.tsv) were checked on 109,242 bindings of the named protocols. Both commutative set operations, associativity of `then` and the two displayed laws passed every binding. Swapping the order of `then` failed on 1,268 of 2,023 ordered bindings. For example $ffg$ passes R followed by D and fails D followed by R. The general arguments above are mathematical proofs in prose. The executable catalogue supplies finite checks and counterexamples.

## 5. Computation, results and limits

Each comparison fixes one scope. The solver builds reachable controller states for the selected definitions. Breadth-first search on state pairs finds a shortest distinguishing word or exhausts the reachable product. A visited pair summarizes all common prefixes reaching it, with no length cutoff. Only substitution queries require a product with data and O3 refinement, except when an atomic rule already depends on the free substitution relation. The reported input for a language witness is the first input, since admission here does not depend on input values.

| Same substitutions | Same two-call permissions | Same language | Unordered comparisons |
| --- | --- | --- | ---: |
| Yes | Yes | Yes | 54 |
| Yes | Yes | No | 145 |
| Yes | No | No | 321 |
| No | Yes | No | 114 |
| No | No | No | 318 |

Seven scopes each contain 17 declarations. These counts include repeated pairs in different scopes. All 898 negative judgments have [shortest witnesses](results/witnesses.tsv), with lengths 2, 3 and 4 occurring 639, 243 and 16 times. The independent [Python checker](tools/reference.py) takes the O3 successor facts and data adapters as inputs, computes language derivatives, checks [391 marked transformation pairs](results/transformations.tsv) by a separate search and tries all cuts directly when replaying the witnesses. The [Rust tests](src/tests.rs) also check all 256 pairs of binary adjacency tables on words through length 8 and a synthetic bound whose first failure requires 81 calls.

This is a local research profile. WD1, S0 syntax and production sampling are unchanged. Rust supplies typed declaration loading, the three word tests, finite controllers, observation primitives and the judgment algorithm. The profile selects and combines those primitives. Acyclic terms have depth at most 96. A composition is limited to 65,536 live states and a witness search to 1,000,000 live pairs. Exceeding either limit reports an error. These limits do not bound the cost of O3 refinement or exhaustive law bindings. Underlying O3 transformations are total and deterministic. Changing the menu, observing protocol names, choices of cuts, branch multiplicity, effects, costs, I/O or random traces would require a new criterion.

## Replay

~~~sh
sh tools/verify.sh
tool=target/release/ontog-protocol-identity
"$tool" distinguish city-names free reuse-context
"$tool" distinguish sign-pair free either-order
"$tool" run city-service two-steps 苏州 reverse-ties capital
"$tool" run signed reuse-then-change 8 keep-sign keep-sign negate
"$tool" run valuations two-steps 10 copy-b-to-c opposite-c
"$tool" probes signed
"$tool" laws valuations
"$tool" relation city-service
~~~

Use `--profile profile/protocols.ontog` before the command to read a local file. Otherwise the binary embeds this profile. The offline replay requires Rust and Python 3, with only local Cargo dependencies and the Python standard library.
