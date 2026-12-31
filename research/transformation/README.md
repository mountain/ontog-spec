# O3 · When can one transformation replace another?

[简体中文](README.zh-CN.md) · [Program](profile/transformations.ontog) · [Decisions](results/compare.tsv) · [Shortest counterexamples](results/witnesses.tsv) · [Tests](src/tests.rs)

Two transformations agree on every current input. Can we replace one call by the other? A later call may expose hidden information. An earlier call may introduce a new input. The caller may also inspect the declaration itself. All three possibilities occur in the examples below.

## A kind and a law

A declaration names one transformation, which can fill a role such as `{transformation:step}`. In the [O2](../continuity/README.md) city example the input slot within a group of equal English names can be counted from either end. O3 describes the output record directly.

~~~ontog
reverse-ties.transformation {
    {city:english}｜{city:front}

    {english}
    {back}
}

reverse-twice.transformation {
    {transformation:step}

    reverse-ties

    reverse-ties
}
~~~

The first declaration selects the unique city whose English spelling equals the input spelling and whose forward rank equals the input's backward rank. Each output field reads the same input. The second is a sequence of calls in record order. It is a single declaration to its caller. Inlining the two steps could change an adjacency check.

The root `transformation.schema` selects the ordinary relations. No event letters or manually named history states are needed.

~~~ontog
composition.relation {
    {protocol:name}｜{relation:between}

    reuse
    same-transformation

    change
    different-transformation

    free
    any-transformation
}
~~~

The first call is free. Each subsequent call is checked against its predecessor. The decision table specifies what each relation does on equal and distinct arguments. With three or more choices, requiring a change permits any different choice. It need not alternate between two fixed choices.

| Identity used by an adjacency law | How it is computed |
|---|---|
| `name` | Same declaration in this program. This is nominal equality. |
| `observation` | Same final reading for every initial input |
| `effect` | Same entire output state at every input reachable with the full menu before protocol restrictions |
| `context` | The substitution relation computed independently under `free` in this scope |

Thus a protocol can ask two questions independently. Which difference matters? Must that difference be preserved, changed or ignored? The generated [successor relation](results/successors.ontog) lists allowed ordered pairs. The [substitution relation](results/substitutions.ontog) lists all interchangeable ordered pairs including the diagonal. A scope can share declarations with another scope without sharing answers.

## Three experiments

**Cities.** Start with the nine [R0 rows](../r0/examples/places.csv). The output is the English spelling. Restricting the menu to preserving order, reversing ties and reversing twice makes all three indistinguishable under free composition. This holds for arbitrarily long words because every step preserves the spelling. Add `capital` using the province table. Starting at 苏州, the two alternatives still read Suzhou. The next call observes Nanjing or Hefei. Only the two Suzhous expose the difference. Preserving order and reversing twice remain equal even as full state maps.

**Divisors.** The [O0 list](../foundation/profile/divisors.ontog) is cross-checked by direct division. On all 24 positive divisors, preserving sign and taking magnitude agree as full values. When the menu gains `negate`, the ambient closure has 48 signed values, still starting at the same 24 inputs. At 8 a common prefix produces −8, so the two calls return −8 and 8. Under `reuse-observation` that prefix cannot precede either call. The two are interchangeable there. The input restriction is doing real work.

**Forms.** [F0](../form/README.md) on Hangzhou, Ningbo and Nanjing supplies the initial pairs (1,0) and (0,1). A form transformation returns a new pair and the observer reads b. The functions `read-b` and `opposite-c` agree while b and c remain complementary. A prefix copying b to c breaks this invariant. In contrast, `read-b` and `repeat-b` agree on all four pairs by iteration, $bb=b$. Replacing the second call in `read-b read-b` by `repeat-b` preserves the value but changes acceptance under `reuse-name`. The same replacement is safe under `reuse-effect`. F0 equations concern form values. Uniform draws still count positions. With two equivalent tickets and a distinct third one, deleting one changes the first class's mass from 2/3 to 1/2.

## The criterion and its proof

Fix the initial inputs I, menu M, final observation O and adjacency protocol P. Let R(x,w) be a tagged successful reading or a distinct rejection. Only the final reading and acceptance are observed. For two declarations f and g in M, define

$$
 f\equiv_P g\quad\Longleftrightarrow\quad
 \forall x\in I,\ \forall u,v\in M^*,\quad
 R(x,u f v)=R(x,u g v).
$$

Words run left to right. The same prefix and suffix surround one hole. Comparing only words legal on both sides would silently discard the most important protocol counterexamples. Two rejections count as equal and give no success guarantee. For instance under `change-observation` all four form declarations agree on initial b, so no second call is permitted. All six pairs then pass. A high number of passing pairs can reflect a restrictive protocol.

**Finite check, unbounded word length.** A configuration holds the complete data state and the previous declaration, with a separate start and an absorbing rejection. Start at every initial input and enumerate only reachable configurations. Partition them by tagged reading. At each round split a class when some common next call goes to different previous classes. By induction the kth partition describes agreement on every suffix of length at most k. Each strict split increases the class count. At a fixed point every call preserves the classes, so induction on words covers every finite suffix. Two declarations are interchangeable exactly when their transitions from every reachable configuration enter the same final class. Breadth-first prefixes and the first separating refinement give a shortest witness minimizing the total number of surrounding calls.

This test forms an equivalence on declarations for a fixed scope and protocol. Replacing any finite number of occurrences is justified by changing them one at a time in the same environment. Adding a new operation or observable requires checking again.

**Reusing the result without circularity.** Compute E under free composition first. Then use E as the equality tested by either `reuse-context` or `change-context`. Under either new protocol the substitution relation is **exactly E**. If f E g, changing a call preserves both adjacent decisions. All legal words preserve the free result by the definition of E. If f and g are in different classes, compare ff with fg. One is accepted and the other is rejected, in opposite directions for the two laws. This proof uses free entry, a common type and observable rejection. A derived comparison may consume a previously solved protocol in the same scope. The loader rejects cycles. No protocol may assume its own safety to prove it.

## Results and scope

The six menus and nine protocols give 54 [machines](results/machines.tsv). The 198 comparisons cover all unordered pairs of distinct declarations within each machine. The same pair occurs under several policies. These counts describe the test matrix, not a success rate for unseen programs.

| Observation on initial inputs | Full effect | Substitutable | Comparisons |
|---|---|---|---:|
| Equal | Equal | Yes | 49 |
| Equal | Equal | No | 14 |
| Equal | Different | Yes | 18 |
| Equal | Different | No | 72 |
| Different | Different | No | 45 |

The [independent Python reference](tools/reference.py) enumerates legal word summaries by their first and last declarations and full induced maps. It computes closure without a length cutoff and checks prefix and suffix summaries in pairs. The Rust suite replays every negative witness, checks minimality, includes a family needing up to 22 following calls and checks the reuse result on 5,832 small models with two total maps on three points and a binary observation. The [separate proof replay](results/f0-replay.json) checks the existing 82 F0 proofs only. The arguments about O3 are given above, with finite tests.

This is a research interpretation of existing source layout. WD1, S0 and the production engine are unchanged. Rust supplies the three adapters and their initial domains, field matching, F0 evaluation, composition, comparison methods and finite-state solver. City and divisor fields accept a single slot or a literal. Form outputs use the F0 language. A call must give exactly one result of the same kind. This profile excludes partial or recursive transforms, mixed-kind pipelines, I/O, timing, randomness and intermediate observations. Menus have at most 64 declarations and nested expansion is limited to 96. Compiling a selected scope evaluates its reachable finite domain. No Cartesian product of call sequences is generated. Direct replay uses a compiled adjacency table. A derived comparison may require solving its base protocol at preparation time.

## Reproduce from this directory

~~~sh
cargo test --release --locked --offline
cargo build --release --locked --offline
tool=target/release/ontog-transformation
"$tool" compare >target/compare.tsv
python3 -B tools/reference.py ../r0/examples/places.csv >target/ref.tsv
cmp target/compare.tsv target/ref.tsv
"$tool" witnesses city-service free
"$tool" relation valuations reuse-context
"$tool" successors signed change-effect
"$tool" run signed free 8 negate magnitude
"$tool" run valuations reuse-name 10 read-b repeat-b
~~~

Use `--profile profile/transformations.ontog` before the command to select a source file. The default embeds that profile. Input labels for the three adapters are Chinese names, positive integers and two bits in b,c order. In the witness table ε denotes an empty word. Rejection is distinct from malformed data or a missing definition.
