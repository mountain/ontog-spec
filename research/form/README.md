# F0 · Making and indicating a distinction

[简体中文](README.zh-CN.md) · [Relations](profile/form.ontog) · [Claims](profile/claims.ontog) · [Fixed theory](proofs/basis.mm) · [Metamath database](proofs/form.mm)

Non-normative experiment, 2026-12-31. This standalone Rust crate in `ontog-spec` uses the S0 reader and R0 position chooser. The working draft, original engine and verifiers remain unchanged. The label F0 refers to finite forms. Functions and protocols can build on this study later.

## A distinction has two sides

In a finite domain of Hangzhou, Ningbo and Nanjing, draw a distinction for Zhejiang and one for Hangzhou. The rows in `distinctions.relation` tell which side each point lies on. Every boundary must classify every point in the union exactly once. Missing rows fail instead of becoming negative facts. `indications.relation` selects a boundary and a side for a role. These ordinary records read as follows.

| Role | Boundary | Selected side | Points |
| --- | --- | --- | --- |
| a | zhejiang | marked | Hangzhou, Ningbo |
| b | hangzhou | marked | Hangzhou |
| c | hangzhou | unmarked | Ningbo, Nanjing |

`((a)(c))` indicates Ningbo. Change the side of `b` and its extension becomes the extension of `c` without moving either boundary. The Rust tests make this edit, rename the two states, invert the order of cases and switch the observer of a population. Writing `aa` gives the same region as `a`. This fact alone licenses no change to the sampling population.

The root `form.schema` selects eight tables by role. Besides distinction and indication it picks crossing, the signs, juxtaposition, permitted reductions, the order of branches and the observer. Reverse lookup iterates over the preimages of a value under juxtaposition. A variable is looked up only when demanded and its binding is shared. Under the default table a marked left operand can settle the result before reading its sibling. Data may choose the order and available identities. Each algebraic reduction must match an unconditional proved identity or a fixed initial. A ground transition carries its own justification. A profile that maps two marks to blank fails before solving.

## The finite calculus

The subject is the primary arithmetic and primary algebra of G. Spencer-Brown, *Laws of Form* (1969), chapters 1, 4 and 6. See [chapter 6, printed pp. 28–35](https://sites.ufpe.br/wp-content/uploads/sites/49/2021/10/Ciber-3a-29-out.-Spencer-Brown-Laws-of-Form.pdf#page=52) and [the equation concordance](https://naipmoro.github.io/2017/10/25/lof-reference.html). The formulas here are a linear encoding.

A blank is written `ε` in a required field. Parentheses enclose one space. Juxtaposition folds left in the implementation. A lowercase letter from a to z or a slot such as `{form:a}` denotes a variable. These are data inside an ordinary OntoG field. No new OntoG token or block type is reserved. We choose the two-state reading where blank is false, the empty mark `()` is true, enclosure complements and juxtaposition joins. This is one interpretation of the calculus.

| Equation | Reading |
| --- | --- |
| `()() = ()` | A1, calling of empty marks |
| `(()) = ε` | A2, crossing twice from blank |
| `((a)a) = ε` | J1, position |
| `((ac)(bc)) = ((a)(b))c` | J2, transposition |
| `aa = a` | C5, iteration for every form |

The arithmetic interpreter reduces closed input with the table of boundaries and the table of juxtaposition. A separate test repeatedly contracts literal A1 and A2 strings at the first or last available position. All 23,714 balanced words with zero through ten pairs agree with both strategies. Of these, 16,892 evaluate to marked. The [additional certificate checks](results/stress.txt) cover every closed expression through five pairs (65 cases). A further 441 pairs of small open terms are compared against pointwise evaluation. The tests do not constitute a proof of completeness of the implementation.

### From a query to a proof

The [fixed prefix](proofs/basis.mm) contains 13 Metamath `$a` statements. Three introduce syntax, five give the rules of equality and congruence, three make juxtaposition a commutative monoid, and the last two are J1 and J2. The grammar uses prefix terms to keep grouping unambiguous. The structural rules explicitly account for reordering, grouping and blank space. Metamath provides simultaneous uniform substitution. The writer builds 14 reusable lemmas as `$p` proofs, including A1 and A2, C1, C2, C3 and C5. For example, writing `n` for crossing and `+` for juxtaposition, the C5 path is

~~~text
a + a = n(n(a)) + a          by C1
      = n(n(a) + a) + a      by C2 in reverse
      = blank + a            by J1
      = a                    by the unit law
~~~

The [solver](src/solve.rs) simplifies both sides, stops on equality, otherwise chooses the first remaining variable. It solves just the necessary restrictions, sharing completed pairs. An unequal branch yields a concrete counterexample checked against the original terms. A failed batch prints no database. A successful branch needs a proof in the original variables. For `x` and its complement `(x)` the [certificate writer](src/proof.rs) lifts each restricted equation to an equation guarded by that disjunct. C2 transports the guard under a mark. Congruence transports it through juxtaposition. From `u+x=v+x` and `u+(x)=v+(x)`, J2 and J1 recover `u=v`. The derived lemma `cases` proves exactly this step inside Metamath. Neither truth-table agreement nor an external case-split oracle is an axiom.

[Sixteen public goals](profile/claims.ontog) cover both arithmetic laws, a nested example, both initials, C1–C9, a substitution and a change below a mark. The main database has 14 helper proofs, 52 subgoals and 16 named conclusions. [The independent parser](tools/audit_claims.py) checks all public conclusions against the input syntax and enumerates 103 valuations. [The verifier driver](tools/recheck.py) pins the basis digest and the ProofScaffold file, invokes the archived OntoG M0.7 Rust verifier and ProofScaffold's Python verifier separately, compares their theorem order and checks that M0.7 replays the same dependency trace.

Three altered proofs fail in both verifiers. They omit a binding, change a target or supply a branch argument with the correct type but the wrong required hypothesis. The last leaves the true conclusion intact. A fourth control replaces the public proof of A1 with an axiom. Both verifiers accept that different theory. The export audit rejects it by forbidding new axioms and requiring the requested conclusions as global proofs. Trust rests on the fixed theory, the mapping of claims, the audit and the checkers. This exercise does not certify the whole Rust application, the geographic facts or the PRNG.

## When is a contraction sound?

Let `A` stand for Hangzhou and `B` for Ningbo. Role `membership` compares support. Role `ticket` compares normalized multiplicities exactly by integer cross products. Role `by-name` chooses a distinct name uniformly in first-appearance order and then one occurrence of that name. A trace here includes requested bounds and positions. The stronger check requires the same ordered keys at all positions. No optimization modifies the actual population. No proof or equality check uses the RNG.

| Proposed change | Same members | Uniform occurrence probability of A | Changed outputs | Changed bound/index | Changed RNG state |
| --- | --- | --- | ---: | ---: | ---: |
| AAB → AB | yes | 2/3 → 1/2 | 494 | 1,024 | 331 |
| AAABBB → AB | yes | 1/2 → 1/2 | 321 | 1,024 | 331 |
| AA → A | yes | 1 → 1 | 0 | 1,024 | 0 |

Each comparison uses the same 1,024 seeds on both sides. The [WD1 probe](results/choices.txt) checks five populations, hence 5,120 original-vs-R0 draws, including bilingual bytes, selected position, all 624 RNG words and cursor. The displayed changes compare different populations after this agreement check. Exhaustive tests also cover 47,628 pairs and readings for binary lists of lengths one through six. An observed zero in the table is a finite measurement. For probabilities, the formulas are exact. Equal masses never suffice to justify modifying a position-sensitive program.

## Measurements

Linux x86-64, Xeon Platinum 8573C, one logical CPU, Rust 1.89 release, Python 3.12.16. [Solver runs](results/times.json) and [independent verification](results/verify.json) are recorded separately. All times below are medians of nine fresh processes. Each warm in-process phase reports its own median after one untimed run, for up to 1,001 operations or 2 ms. Setup is timed once per process. Memory is the largest process high-water RSS observed while holding the first result, including inputs and preparation. Rust construction starts with parsed queries and a prepared profile and includes assembling the database in memory. File access, final drops and independent verification are outside this timing. External verifier wall time includes process launch, reading the file, checking and exit with warm file caches. Its memory comes from Linux wait4. The M0.7 internal timer alone reported 8.35 ms for verification.

| Phase | Median | Peak MiB |
| --- | ---: | ---: |
| Load profile and prepare fixed lemmas | 0.447 ms | 1.52 |
| Parse and evaluate 23,714 forms one at a time | 18.90 ms | 3.38 |
| Evaluate all 23,714 resident syntax trees | 7.78 ms | 23.89 |
| Select Ningbo over three points | 0.205 µs | 1.51 |
| Construct 16 proofs with reductions enabled | 1.301 ms | 1.90 |
| Construct the same 16 without the reduction table | 3.855 ms | 2.18 |
| M0.7 complete process, default database | 24.57 ms | 4.59 |
| ProofScaffold complete process, default database | 102.04 ms | 10.24 |

Changing just the `simplification` reference to `without-shortcuts.relation` leaves the basis and goals untouched. The two external verifiers accepted both outputs. Enabling the nine local reductions lowered splits from 73 to 20, bytes from 298,293 to 89,045 and M0.7 proof steps from 60,307 to 18,058. The prelude that proves the reductions remains in both databases.

For a growth test, concatenate `(ac)(bd)` and compare with the same two pieces in reverse. At size k the first k letters pair with the next k letters. The proof search uses alphabetical order. Both verifiers checked each database.

| Variables | Splits | Reuse hits | Bytes | Build | Peak MiB |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 4 | 3 | 0 | 19,571 | 0.196 ms | 1.55 |
| 8 | 29 | 16 | 111,306 | 1.481 ms | 1.88 |
| 12 | 145 | 104 | 636,898 | 9.325 ms | 2.68 |

By contrast, `()abcdefghijklmnopqrstuvwxyz = ()` takes zero splits, without enumerating the 67,108,864 possible assignments. Even there a proof must describe the syntax of the unused operand. Core algorithms in Rust still handle parsing, pattern matching, substitution, guarded decomposition, certificate construction and exact multiplicity comparisons. Case analysis can grow exponentially. Parsed terms have a depth budget below 192, search has a 16,384-goal limit and certificate construction has size guards. The verifier also has a per-proof resource limit. A budget failure makes no mathematical claim. Recursive re-entry, infinite expressions, and verification of probabilistic programs remain outside the finite study.

## Reproduction

With the reference tree in the offline kit, work in this directory. The top-level `verify.sh` builds both sides, checks the included certificate byte for byte, runs both external verifiers, exercises negative controls and repeats WD1 sampling. Use `--bench` for fresh solver measurements.

~~~sh
cargo test --release --locked --offline
cargo build --release --locked --offline --lib --bins --examples
f=target/release/ontog-form
"$f" value '(()())(((())()))'
"$f" select '((a)(c))'
"$f" reverse marked
"$f" equal '((a)b)a' a >target/occultation.mm
"$f" observe ticket hangzhou,hangzhou,ningbo hangzhou,ningbo hangzhou
"$f" prove >target/form.mm
cmp target/form.mm proofs/form.mm
python3 -B tools/audit_claims.py profile/claims.ontog target/form.mm proofs/basis.mm
python3 -B tools/measure.py target/times-new.json --trials 9
~~~

`equal a ab` is expected to fail with a concrete witness. Supply `--schema PATH` before any command to load a separate local profile. The machine-readable results in this directory are evidence for one recorded build. New measurements vary with the host.
