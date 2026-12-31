# 0002 · Identity across forms

[简体中文](0002-identity-across-forms.zh-CN.md) · [0001 · Execution](0001-execution.md) · [Language draft](../README.md)

**Design note · 2026-12-31 · A conjecture about language design.** No new primitive, storage model or equality rule is proposed for adoption here. The examples ask what we could express if no particular form had to stand for the whole object.

## 1. Can the object come last?

Imagine a language in which a file can answer a question before anyone has constructed an object in memory. Tomorrow the file disappears. Some questions can still be answered from a few retained distinctions. Which object, if any, remains?

Usually we start by naming an object, then describe its representations. Try reversing the order.

1. Start with occurrences we can point to, in whatever forms are available.
2. State which distinctions we can observe, which changes are possible and what evidence accompanies them.
3. Ask which occurrences we have grounds to treat as one object for a particular purpose.

The conjecture is that **some objects could first enter a program as the answer to a question of identity**. An identifier or a preferred storage layout could be introduced later. There may be several legitimate answers, depending on what the program will do next.

## 2. Memory and storage are available forms

The same subject may appear as the text `+014`, the signed little-endian 16-bit field `0E 00`, the expression `2 × 7` or the result of a register operation. A reading convention, a byte order and a theory of arithmetic help us relate them. None is recoverable from a bare address alone.

| Role | Question | Example |
| --- | --- | --- |
| Form | What distinctions does this arrangement make available? | A sequence of octets, a decimal inscription, a graph with shared nodes |
| Representation | How is this occurrence being interpreted? | A field read as a signed integer in a particular format |
| Carrier | What bears the inscription here? | A register, a memory page, a file extent |
| Occurrence | Which appearance are we examining? | A byte range in one revision of a file |

These are roles in a description. A file can carry a record, be the object of a backup, and serve as evidence of a previous execution. A memory layout and an on-disk layout are forms in their own right. We leave open whether `carrier` needs a separate concept. Here “form” has a wider use than the marked expressions studied in F0.

The R0 and P0 experiments distinguish reading a value, selecting its canonical spelling and reproducing an original inscription. The integer 14 supplies enough information to write `14`. To write back `+014` one also needs evidence about how this occurrence was spelled. That evidence can itself become an object of inquiry.

## 3. An object that need never be assembled

Take the 24 positive divisors of 360. In the O1–O2 experiments six questions distinguished them. Try splitting the questions between two stores. A 1 means “divides the subject”.

| Subject, shown for checking | In memory · 2, 4, 8 | In a file · 3, 9, 5 |
| --- | --- | --- |
| 8 | `111` | `000` |
| 40 | `111` | `001` |
| 45 | `000` | `111` |
| 360 | `111` | `111` |

The first group has four possible patterns, the second has six. Since $360=2^3\,3^2\,5$, the two groups together determine each divisor uniquely. This is a new storage thought experiment using the earlier questions.

- Does 4 divide the subject? Inspect one bit in memory.
- Does 5 divide it? Consult the other store.
- Does one divisor divide another? For each of the six questions, a yes for the first must imply a yes for the second. Stop at the first violation.
- Can we write the subject in decimal? Recover the three exponents and compute the number if requested.

For the first three tasks the program need never put a complete integer anywhere. It can even compute a greatest common divisor by intersecting the sets of affirmative answers, independently in the two stores.

Two assumptions matter. First, we need evidence that the halves belong together. With two memory rows and two file rows, swapping the partners can produce two different, perfectly valid objects. Pairing memory `111` and `000` with file `000` and `111` gives either 8 and 45 or 360 and 1. Local validity cannot select the pairing. Second, enlarge the domain to the divisors of 720 and both 8 and 16 give `111000`. A distinction that once sufficed has been lost.

This suggests a different role for a binding. It might retain access to related occurrences, their domain and the evidence linking them. A request determines which parts to read. A join key is one possible piece of evidence. If the experiment is supposed to discover the pairing, supplying the correct key in advance would settle the question by assumption.

## 4. Every round trip works. A tour changes the answer.

Suppose three forms each have two distinguishable positions. Each row is a proposed conversion, available in both directions by taking its inverse.

| Conversion | Input 0 | Input 1 |
| --- | ---: | ---: |
| A to B | 0 | 1 |
| B to C | 0 | 1 |
| C to A | 1 | 0 |

Every pair passes its round-trip test. Yet $A_0$ goes to $B_0$, then $C_0$, then $A_1$. Staying in A and travelling around the triangle give different answers to the question “which position?”.

For deterministic conversions claimed to transport an identity, compare two admitted paths from the same starting point to the same form. For every observation the protocol promises at the destination, do they agree? Include the empty path. Check applicability and visible failure as well. In this example the two paths and one observation suffice to refute the claim. They do not identify which conversion to change.

A compiler that freely selects a cheaper path inherits this obligation. If a protocol intentionally exposes the route, a route change can be significant even when the final bytes agree. Conversely, when a protocol forgets position, it may not see the disagreement at all.

## 5. How far can the evidence determine sameness?

A computation can take 14 and 16 to the same reading, “even”. Treating every computational link as evidence of identity would collapse them. The two [Suzhou records](../conformance/corpus/labels/cities.relation) present a similar problem. A shared name permits more than one match. Compatibility with a partial description need not be transitive.

Here is a small finite model to try. Let X be the disjoint union of occurrences tagged by form. Fix a protocol P and a family of questions with independently specified ways of asking and comparing them across forms. For now assume each question has a determinate, comparable answer on X. A specified refusal can be an answer. Missing evidence is left unresolved.

- Let L contain only pairs that independent evidence **requires** us to identify for this purpose. Let $L^*$ be their reflexive, symmetric and transitive closure.
- Let $K_P$ relate occurrences giving equal answers to every authorized question. Include allowed continuations when later behavior matters.
- Seek an equivalence E respecting both constraints.

$$
L^* \subseteq E \subseteq K_P.
$$

Under just these assumptions the test is exact. If the lower bound crosses the upper, return a chain of required identifications and a question that separates its endpoints. If the bounds coincide, E is unique. If the lower bound is a proper subset of the upper, both bounds are admissible equivalences and they disagree on some pair. Report that pair as undecided. Taking the coarsest answer is an additional design choice.

In the triangle, requiring all conversion edges to preserve identity would join $A_0$ to $A_1$. The position question separates them. For the split divisor, the missing correspondence between rows must be resolved before we can apply the full six-question test. Unknown fields must not all be declared equal to a common placeholder.

We have assumed the ability to reidentify an occurrence, repeat a question and align the answers. Reversing which side of a distinction counts as “yes” in one form can change the alignment. A protocol or a permanent identifier may already contain the very judgment we hoped to derive. Record those choices explicitly.

## 6. The computation at step 117

An [existing test](https://github.com/mountain/ontog/blob/310af6dc88d11c0660a43dc37f51b7f54d336718/tests/programs.rs) stops the multiplication of 123 by 456 after 117 steps. The remaining relation and queue suffice to finish at step 299 with 56088. Now imagine recording the checkpoint in a file, shutting down the process and restoring it on two machines. This extension is a thought experiment.

| Question | Evidence to seek |
| --- | --- |
| Did both finish with the same value? | Compare the two products |
| Did both recover the same abstract state? | Check the outstanding tasks, bindings, queue and any state required for later choices |
| Do both descend from the saved computation? | Check the history of the checkpoint and the two restorations |
| Which one may publish the result once? | Consult the rule for transferring authority and an independent record of its use |

A copied receipt for permission to publish cannot by itself enforce a single publication. If both restorations emit the result, a client counting events can tell. Even an identical memory image need not carry the same authority.

For continuity, follow O2 and compare whole histories. For each admissible history, compose its authorized continuation links in time order. An endpoint is forced only when at least one history is compatible and every compatible history supports it. No compatible history signals a conflict. Disagreement signals uncertainty. If the protocol permits branching, keep the lineage relation. An equivalence class alone loses which branch came from which origin. The original O2 experiment used partial injections. General branching is open.

## 7. A register, an array, a rope and a stream

Before choosing basic types, try asking what a program may do with an occurrence. A source may offer several of the following views at once.

| View | A question or action | What needs a separate promise? |
| --- | --- | --- |
| Cell or register | Read the current value of this named place | Whether it can be overwritten, read again unchanged, or read without triggering an event |
| Array | Read at an index within bounds | Index unit, snapshot, mutation, layout and cost |
| Slice | Read a specified interval of another form | Whether this is a snapshot or a live view, and how long it is valid |
| Rope | Join pieces and locate an interval across their boundaries | Which pieces are shared, what measure indexes the tree and whether its shape is observable |
| Stream | Request the next item or chunk | End, failure, temporary unavailability, ability to rewind or fork |
| Addressed blocks | Fetch a range from a store | Version, consistency, partial reads and durability of writes |

A **sequence** can describe the order and multiplicity of the elements we have. An **array** offers indexed access. A **rope** can represent a sequence as a tree of pieces. A **stream** describes a conversation over time. A file may support both indexing and streaming. A live source may have no known last element and no way to repeat yesterday's read. A register holding the current element need not expose its history.

Try the text `A中B`. Its UTF-8 octets in hexadecimal are `41 E4 B8 AD 42`. Split them into `41 E4` and `B8 AD 42`. A byte rope can retain that split. A stream decoder must carry the incomplete character across it. A rope whose leaves promise independently valid UTF-8 text must choose a different boundary. Index 1 from zero selects `E4` in bytes and `中` in Unicode scalar values. Neither position says how many visible characters a user sees in general.

Consider a parser that needs to revisit this position. An immutable indexed version permits a second lookup. A live stream may demand a retained prefix or a checkpoint. Restoring only the byte offset loses the pending `E4` if the source cannot be reread. The next observation determines which state is indispensable. This connects the speculative branches of [0001 §6](0001-execution.md) to the identity of a suspended computation.

The [shared symbol sequences](https://github.com/mountain/ontog/tree/310af6dc88d11c0660a43dc37f51b7f54d336718/research/m05) and [interval comparisons](https://github.com/mountain/ontog/tree/310af6dc88d11c0660a43dc37f51b7f54d336718/research/m06) in the proof experiments give us a starting point. They separate token equality from construction history. Can the same distinction support byte sequences and text without requiring the same storage layout or the same unit of indexing?

### 7.1. What can a block answer on its own?

Count newline bytes in a finite, immutable input. For any split into adjacent pieces, the count of the whole is the sum of their counts. A provider can scan each piece with [vector operations](https://doc.rust-lang.org/std/arch/index.html), combine counts stored in a rope, or schedule independent blocks near their data. A tree that already records exact counts may answer without reading a byte of the payload.

Now ask for the first newline and leave the stream ready to read the next byte. The first block to finish may contain a later newline. A provider needs offsets and evidence about earlier blocks. If it reads ahead on a nonseekable source, it must retain the unread suffix or restrict what the caller may do next. Some protocols even expose the physical reads. The same bytes admit different optimizations depending on what happens after the answer.

For each operation, try specifying the information a piece must retain, how to combine it with its neighbor and what a continuation may observe. Then compare the cost of moving the bytes, moving the computation and reusing a summary.

## 8. What might change in the language?

- **Variables.** Could a role bind a family of compatible forms and outstanding questions? Two uses might ask for a bit and a decimal rendering. Both would have to respect the same binding and choice history.
- **Storage.** Could moving a value from memory to a file, or retaining just the distinctions needed tomorrow, be ordinary declared transformations? Availability, lifetime and the right to act may themselves be observable.
- **Operations.** Could division tests or a greatest common divisor be answered directly in the split form? A native provider would owe evidence for the requested operation, domain, direction and observations. The caller might never request a conventional integer.
- **Explanation.** Could an identity query return the path that supports it, a distinguishing continuation, or two still-compatible histories? A bare yes or no loses the reason one form can stand for another.

A language with these properties could defer even the choice of a working representation. It would also have to tell us when no available form, or combination of forms, answers the question.

## 9. Questions for a prototype

1. Split the 24 divisors. Compare every divisibility judgment and greatest common divisor with ordinary arithmetic. Log which store was touched. Remove the pairing evidence and require the two incompatible reconstructions as witnesses.
2. Check the three pairwise round trips, then find the shortest conflicting tour. Show which observation detects it. Change the observation and repeat.
3. Restore the checkpoint twice. Compare a pure continuation with a protocol allowing one publication. Identify what must survive outside the copied state.
4. Split the UTF-8 example at every byte boundary. Resume from each split. Compare decoded text, original bytes, the next input position and the number of external reads under separate protocols.

The first two tests concern agreement among forms. The third asks who may carry a history forward. The fourth asks how much of that history we need to keep. [0001](0001-execution.md) describes the execution choices that make the difference observable.

**Research context.** The local `ontog-spec` research snapshot `081c88b` contains R0 (reading and writing), F0 (marked forms), P0 (protocol obligations), O1 (sufficient observations), O2 (continuity), O3–O4 (substitution in context) and O5 (minimal observations). The split storage experiment, conversion triangle and bounds in this note are proposals for further work. They add no claims to the WD1 conformance suite.
