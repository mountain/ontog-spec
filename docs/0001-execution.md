# 0001 · Execution

[简体中文](0001-execution.zh-CN.md) · [Core](../spec/core.md) · [0002 · Identity across forms](0002-identity-across-forms.md)

**Design note · 2026-12-31 · Open for discussion.** This note changes no WD1 rule, syntax or sampling behavior. References to C1–C8 describe the working draft. Examples from separate interpreters are evidence for particular cases. The proposed vocabulary is provisional.

## 1. What does it mean to run a relation?

Take the [three entries](../conformance/corpus/labels/weighted.vocabulary) used by case N07.

~~~text
{word:zh}｜{word:en}

杭州
Hangzhou

杭州
Hangzhou

宁波
Ningbo
~~~

Ask for a city. Ask for every city. Ask how likely Hangzhou is. Ask which record produced the word. These questions call for different answers from exactly the same source.

| Request | Answer | Distinction to retain |
| --- | --- | --- |
| Draw one occurrence | Hangzhou with probability 2/3 | Multiplicity |
| Visit occurrences in order | Hangzhou, Hangzhou, Ningbo | Position and order |
| Visit members by first occurrence | Hangzhou, Ningbo | A criterion for membership identity |
| Match 杭州 exactly | Two derivations, total mass 2/3 | Both origins |
| Sample a derivation given 杭州 | The first or second position, each with probability 1/2 | Relative weights among matches |
| Replay the choice `(3, 1)` | The second Hangzhou | Candidate count and zero-based index |

Even a pure lookup has an interpretation. A reader may want a record, a value, a witness, a distribution or the relation itself. Can we describe the request as a protocol and let a schema select how to answer it?

## 2. Parsing along the generating structure

**Hypothesis.** For a template with an explicit generating structure, parsing may be selection and evaluation constrained by an observed representation.

Read the [weather article](../conformance/corpus/reports/today.article) in both directions.

~~~text
{template:zh}｜{template:en}

{{p}-city:c}今日天气
Today's weather in {{p}-city:c}

{province:p}省{{p}-city:c}有雨。
Rain in {{p}-city:c}, {province:p}.
~~~

In generation the city depends on the province. Both paragraphs and both languages share the choices. In English the first city name occurs before the province. At `Suzhou` a parser can still be looking at [苏州](../conformance/corpus/labels/jiangsu-city.vocabulary) or [宿州](../conformance/corpus/labels/anhui-city.vocabulary). A later `Jiangsu` resolves the ambiguity. An implementation can inspect that field first or retain the alternatives until it arrives.

A literal emits text in one direction and checks a span in the other. A repeated role reuses a choice or checks that the same choice still fits. Concatenation joins fragments or constrains where their spans meet. Selection can leave several candidates alive. Text order, dependency order and the order of search may differ.

For a pure template T, write $R_T(b,r,d)$ for compatible bindings $b$, representation $r$ and derivation $d$. This is mathematical shorthand. A derivation can retain the selected positions even when the bindings and output coincide.

| Given | Requested |
| --- | --- |
| Enough bindings and choices | Render a representation |
| A complete representation | Recover compatible bindings and derivations |
| Some bindings or spans | Propagate constraints, possibly returning a smaller relation |
| Neither bindings nor representation | Sample or visit derivations under a stated policy |
| Bindings and representation | Check whether a derivation exists |
| A choice witness and the same ordered candidates | Replay and check each decision |

Success depends on the question. A prefix may leave input unread. A full match consumes the whole form. A C1 sentence header requires one unambiguous match. C6 exact reverse lookup retains every compatible derivation and its mass. N12 and N36 in the [case list](../conformance/cases.json) exercise shared roles across paragraphs. C8 leaves arbitrary program inversion open. Static inspection of an unfinished source must also preserve fragments with no complete parse.

## 3. Five questions about an execution

| Question | Examples |
| --- | --- |
| Direction — what is known? | Bind inputs, constrain outputs, supply parts of both |
| Selection — how are candidates chosen? | Position, key, order, weight, match, constraint or recorded choice |
| Consumption — how much is needed? | A witness, a prefix, every answer, until a condition or EOF |
| Composition — how do answers combine? | Keep rows, join bindings, concatenate, deduplicate, accumulate or fold |
| Effects — what can change outside this evaluation? | Advance a random stream, read, write, update state, acquire or release a resource |

These questions interact. A first answer depends on order. Removing duplicate rows changes some draws. Publishing a row makes its timing observable. A protocol should state which answers, failures and later interactions matter.

WD1 C4 already separates selection by key or position from keeping facts, linking a sequence and solving conditions together. In an article, joining paragraphs before expansion gives **one** template with shared bindings. Enumerating paragraphs as independent outputs would change the program.

## 4. What the experiments already do

The following are different interfaces to related operations. They are not a common command set.

| Experiment | What a caller can ask for |
| --- | --- |
| [Templates](https://github.com/mountain/ontog/blob/310af6dc88d11c0660a43dc37f51b7f54d336718/docs/templates.md) and [reverse forest](https://github.com/mountain/ontog/blob/310af6dc88d11c0660a43dc37f51b7f54d336718/core/src/forest.rs) | Draw, render, explain, match, count derivations, read a ranked witness, sum mass or sample conditionally |
| [Finite sets](https://github.com/mountain/ontog/tree/310af6dc88d11c0660a43dc37f51b7f54d336718/research/l1) | Check a member, find a witness, visit a prefix, keep occurrences, project members or sample |
| [Finite queries](https://github.com/mountain/ontog/tree/310af6dc88d11c0660a43dc37f51b7f54d336718/research/mse12/packages/logic/finite) | Walk, compose, stop at a witness, emit successive states or reduce to one answer |
| [C2](https://github.com/mountain/ontog/blob/310af6dc88d11c0660a43dc37f51b7f54d336718/research/mse12/DOMAINS.md) | Project a partially bound relation, save the remaining domain, intersect it and continue solving |
| [Arithmetic and tape programs](https://github.com/mountain/ontog/tree/310af6dc88d11c0660a43dc37f51b7f54d336718/programs) | Follow a deterministic transition, trace steps, suspend on a budget and resume from the remaining queue |
| [W1](https://github.com/mountain/ontog/tree/310af6dc88d11c0660a43dc37f51b7f54d336718/research/w1) | Withdraw support when a fact changes and recompute affected conclusions and explanations on demand |
| [Streams](https://github.com/mountain/ontog/blob/310af6dc88d11c0660a43dc37f51b7f54d336718/research/ontog-kind/TRANSITIONS.md) | Drive actions by events, deliver records in order and stop on EOF or a terminal state |

The [five transition tables](https://github.com/mountain/ontog/tree/310af6dc88d11c0660a43dc37f51b7f54d336718/research/mse12/packages/mechanism) give thirteen readings. `accumulate` serves `scan`, `take-one` serves `once`, `walk` serves `interval` and `compose` serves `collect`. `fold` serves `count`, `exists`, `maximum`, `minimum`, `first`, `length`, `null`, `head` and `last`. Here `once` takes the first matching record. In the stream experiment `once` starts a program once without input.

To check whether 45 divides 360, bind 45 and check it directly. To list the divisors, visit all answers. To find the largest prime below 100, a descending traversal can stop at 97. A row containing `false` is still a witness to the existence of a row. Empty, contradictory, underdetermined and unfinished computations need distinguishable outcomes wherever the caller relies on them.

## 5. Sampling and weighted traversal

For a finite, terminating tree with uniform local choices among $n_i$ candidates, a path has weight $w(d)=\prod_i 1/n_i$. For evidence E, sum the weights of matching paths. If the sum is positive, divide each matching weight by the sum to sample conditionally.

The [district example](../conformance/corpus/reports/place.article) has three leaves. One province offers two districts and the other offers one. Their weights are 1/4, 1/4 and 1/2. Uniform selection over the three leaves would give 1/3 each. Even after filtering, choosing uniformly at each surviving fork may disagree with conditioning the original distribution.

A proposed weighted traversal would expose derivations with their weights. It could support mass, conditional queries and expectations. A single draw should still follow just its chosen branch. Shared subtrees may allow exact sums without visiting every path. General recursion raises questions about fairness, nontermination and missing probability mass.

C6 consumes a draw even at a singleton and forbids implicit retries. The [constrained generator](https://github.com/mountain/ontog/blob/310af6dc88d11c0660a43dc37f51b7f54d336718/research/mse12/PREFIX.md) has an explicit rejection policy. Pruning must respect the promised random stream. Equal membership, equal probability, identical replay and the same future generator state are four different tests. For example, reducing `AAABBB` to `AB` preserves the first two and changes the positions available for replay.

## 6. Effects can follow an answer or drive the next step

A sampled résumé can be written once. A traversal can write each accepted record or publish a final count. In echo the input event itself decides whether there is another step. The stream experiments express `once`, `lines` and `chunks` by transition tables. An empty line is a record. EOF ends the input. A byte chunk may end inside a UTF-8 character.

Consider parsing one buffered record along two speculative paths. Both can inspect the same bytes. Backtracking must not read the next network record. A rejected candidate has no authority to publish. Conversely, two explicit writes of the same bytes are two actions. The prototype computes all outputs for one record before publishing them in order. A later write failure can leave a visible prefix. Retrying the whole record may duplicate it.

A possible model records a step as a relation between the prior state, authorized action, observed event and next state. The event constrains the next step. Exploring a possible history is separate from performing its actions. We still need rules for cancellation, buffering, resource limits and resumption after partial publication.

## 7. Which distinctions must a replacement preserve?

Keep three occasions separate. **Inspection** presents even broken source without running the program. **Verification** checks a binding against its protocol, domain, direction and evidence. **Execution** follows an admitted plan, checking actual inputs and responding to events. Asking a program to check an answer is itself an ordinary query. Verifying that checker is a separate undertaking.

A native multiplication can agree on the product and still lack the queue at step 117. A parser can recover the integer 14 and forget whether the input was `+014`. A replay can reproduce the present value and leave a different next draw. [0002](0002-identity-across-forms.md) asks what it would take to carry these distinctions between forms.

## 8. What might remain primitive?

Try three roles first. **Selection** restricts or chooses among candidates. **Evaluation** applies bindings and composes relations. **Effect** connects an authorized action to an actual event. Could a selection policy itself be a relation evaluated under bindings? If so, what selects its next step? A description of a random source, a scheduler or a device still needs an account of how an actual observation arrives.

Three tests would help decide how far this reduction goes.

1. Use one weather source for generation, exact parsing and validation. Preserve ambiguity until enough evidence arrives. Reject inconsistent repeated roles.
2. On the same occurrence tree, compare a draw, an ordered visit, an exact mass and a replay. Count how many branches each must inspect.
3. Feed one ambiguous record to a pair of parsers. Let one branch fail. Compare the number of reads, the published bytes and the next input position, including after interruption.

A smaller kernel is interesting only if these distinctions remain expressible and testable.
