# 0003 · Storage, access and computation

[简体中文](0003-storage-access-and-computation.zh-CN.md) · [0001 · Execution](0001-execution.md) · [0002 · Identity across forms](0002-identity-across-forms.md) · [Relations](../research/storage/storage.ontog)

**Design note · 2026-12-31 · Open for discussion.** A small executable model accompanies the proposal. It adds no syntax, WD1 requirement or engine feature. The two editions share section numbers.

## 1. What can stay where it is?

Continue [0002 §7.1](0002-identity-across-forms.md) with a nine-byte notice. Write `\n` for one LF byte, hexadecimal `0A`. Count from zero in UTF-8 bytes. The vertical bar and surrounding spaces mark a piece boundary.

~~~text
A中 | B\nC\nD
41 E4 B8 AD | 42 0A 43 0A 44
~~~

How many LF bytes occur? Two. Where is the first? At 5. Now read through the first LF and leave the input ready to continue. The same answer, 5, comes with a further obligation. The next read must see `C` at 6.

A store could send the bytes, run a scan where the bytes reside, or answer from evidence it already holds. It could do different things for different pieces. **What a form can stand in for depends on the question and on what the caller may do next.** A verified summary can itself be a useful form even when it cannot reconstruct the notice.

For the live measurements see §6. To try publication, open the [HTML experiment](../research/storage/render.html) and follow §7.

## 2. Which relations decide?

Separate the location of an occurrence, the interactions a form admits, the work a site offers and the authority of this caller. A site can offer a fast implementation that this caller may never use.

| Form or view | Example operation | What must the provider establish? |
| --- | --- | --- |
| Cell or register | Read the current word | Selected instant, width, whether a read clears the cell |
| Array or slice | Fetch an interval | Bounds, unit, lifetime and stability of the view |
| Rope | Join adjacent pieces | Order, coverage and each occurrence of a shared piece |
| Addressed blocks | Run a predicate at the store | Snapshot consistency, predicate semantics and permitted disclosure |
| Stream | Consume a prefix | Cursor, remaining input, failure and observable reads |
| Verified summary | Project a count or combine two summaries | Provenance, validity and sufficiency for this observation |

The [example](../research/storage/storage.ontog) instantiates the rope and stream rows and uses summaries as evidence. Its `storage.schema` names eight ordinary relations. Placement locates a source revision. An interface relates a form to a protocol. Offers describe capabilities and prices. Grants restrict the role, request, extent and method. Methods name obligations. Cuts, claims and their compositions describe pieces and evidence.

~~~ontog
snapshot.protocol {
    {operation:ask}｜{observation:keep}｜{law:require}

    count-lf
    count
    preserve

    first-lf
    offset
    preserve
}

sequential.protocol {
    {operation:ask}｜{observation:keep}｜{law:require}

    consume-lf
    offset-and-suffix
    advance
}
~~~

Read a record downwards. For `first-lf` keep the relative offset and preserve the snapshot. For `consume-lf` keep the relative offset and the remaining input, and advance the live cursor. Absence has its own answer. A hit at offset zero is present.

The law of each request selects a separate obligation for each candidate method.

~~~ontog
methods.relation {
    {law:under}｜{operation:via}｜{obligation:check}

    preserve
    fetch
    exact-copy

    preserve
    scan
    same-query

    preserve
    reuse
    exact-evidence

    preserve
    combine
    ordered-cover

    advance
    pull
    consume-prefix

    deliver
    transfer
    byte-round-trip
}
~~~

A scan must implement the requested rule on precisely the selected bytes and disclose only the permitted result. A fetch needs permission to export those bytes. A pull must consume exactly through the delimiter, or to end of input if none occurs. The method names are data. The host must know what discharges each obligation. Replacing an obligation by an easier name cannot certify code.

## 3. How small can a sufficient summary be?

Fix a domain of immutable inputs and a total, deterministic, pure question $q$. A summary $s$ suffices exactly when

$$
s(x)=s(y) \Longrightarrow q(x)=q(y).
$$

Equivalently $q=g\circ s$ on that domain. For each attained summary choose any input producing it. The implication makes the answer independent of this choice. This proves existence. An executable plan still needs an implementation of $g$ with evidence for its law.

Consider only the count and first LF of a whole piece, with arbitrary finite bytes allowed on either side before asking. Let $S(x)=(c,p)$, where $c$ counts LF and $p$ counts bytes before the first LF, or all bytes when there is none. With $S(y)=(d,r)$ set

$$
S(xy)=S(x)\otimes S(y)=
\begin{cases}
(c+d,p) & c>0,\\
(c+d,p+r) & c=0.
\end{cases}
$$

The empty piece has summary $(0,0)$. A hit in the left piece wins. Otherwise its entire length shifts the first hit of the right piece. This proves the rule for every split. Concatenation gives associativity on attainable summaries. Order matters. The two pieces in §1 give $(0,4)\otimes(2,1)=(2,5)$. Exchanging them gives $(2,1)$.

**This is the coarsest sufficient distinction for those contexts.** Equal summaries remain equal under both left and right concatenation. If counts differ, ask for the count. If the second components differ, append one LF and ask for the first offset. That observation always recovers $p$, even on an empty piece. Every sufficient representation must distinguish these cases. Minimality here concerns equivalence classes. Encoding size is a separate question.

If length itself is observed, `\n` and `\nA` already need distinguishing. The fixture supplies length separately through extent metadata. With arbitrary subranges the change is larger. The equal-length pieces `\n\nA` and `\nA\n` both give $(2,0)$, yet their counts on `[1,2)` are 1 and 0. At fixed length $n$, counts on all unit intervals recover the entire LF mask. A self-contained exact index for arbitrary interval counts must distinguish $2^n$ masks, requiring at least $n$ bits in the worst case. A tree can defer work by descending to finer pieces or reading uncovered bytes.

This also limits disclosure. Permission to ask for a total need not confer the right to query every interval. Repeated questions can expose a whole pattern.

## 4. What makes one occurrence trustworthy?

The law for $S$ leaves open the truth of any particular claim. These candidates concern `notice` at revision `r1` under byte rule `lf-v1`. Intervals are half-open.

| Claim | Interval | Summary | Evidence |
| --- | --- | --- | --- |
| `opening` | `[0,4)` | $(0,4)$ | Check four bytes |
| `ending` | `[4,9)` | $(2,1)$ | Check five bytes |
| `whole` | `[0,9)` | $(2,5)$ | Check the cover and combine the two children |

~~~ontog
composition.relation {
    {claim:whole}｜{claim:left}｜{claim:right}

    whole
    opening
    ending
}
~~~

To justify a parent $[a,b)$ require $[a,m)$ followed by $[m,b)$ on the same pinned source, revision, unit and rule. Verify leaves against the bytes and both fields of every derived claim. Reject missing or circular dependencies. A shared leaf can have one proof. If it occurs twice, each logical position still contributes and needs placement evidence.

At revision `r2` byte 7 changes from LF to a period. The old count 2 is wrong. The first offset 5 happens to survive. Neither old claim alone justifies an answer about the new revision. Evidence of an unchanged prefix could support a narrower transfer. The model requires an exact revision match.

Even a single checked result can be useful. A count of 2 answers another count request within the same scope. It cannot locate a hit. Conversely a verified first hit in a prefix locates the first hit of the whole. The rest of the bytes may remain unread.

## 5. Which legal plan should run?

1. **Static presentation** shows declarations and references without touching the payload.
2. **Verification** connects the protocol to known implementations and checks evidence. In the small example it reads nine bytes once. Combining the claims needs no further read.
3. **Planning** matches the current request, authorization, capability and evidence. Check each subrequest separately. Compare costs only among admitted candidates. No plan means the request cannot be served under these conditions. It says nothing about whether an LF exists.
4. **Execution** requires the same guards to hold. A changing provider would need to pin the snapshot and authority or recheck before commitment. A retry after an observable effect requires its own recovery rule.

The [interval model](../research/storage/model.py) gives fetching $n$ bytes a toy price $1+2n$, scanning at the store $7+n$, reuse 1 and a join 1. With $D(a,b)$ the cheapest admitted direct quote and $M(a,b)$ the admitted interior cuts, take

$$
C(a,b)=\min\left(\{D(a,b)\}\cup\{1+C(a,m)+C(m,b)\mid m\in M(a,b)\}\right).
$$

An unavailable alternative costs infinity. Memoize within this request and break ties by plan spelling. Only declared cuts participate. For a first hit, reserve both children but skip the right child when the left settles the question. This conservative planner still requires a possible fallback.

In the [audit](../research/storage/results.tsv), a cold query for three bytes fetches them. A cold whole count runs at the store. A warm whole count reuses the root. A warm count on `[1,9)` fetches `[1,4)` and reuses `[4,9)`. Their combined quote is $7+1+1=9$, below the scan price 15. In another run, a checked prefix `[0,6)` already contains the first LF. Verifying it read six bytes. Answering then touches no payload. Prices here are illustrative.

## 6. What happens on real facilities?

The [live experiment](../research/storage/lab.py) repeats the nine bytes and truncates at 4 MiB. The whole answer is $(932067,5)$. The first six bytes end with LF. The suffix starts with `C`. The `measurement.schema` selects provider records and the same method obligations as above. For example, one field sequence in `providers.relation` reads

~~~text
remote-array
summary.protocol
summarize-lf
scan
tcp-scan
~~~

The provider must answer both fields for this immutable input. A different protocol requires an exact byte round trip. A third requires consuming a prefix and preserving everything after it. A register or vector width describes how the scan runs. It becomes part of the caller's contract only if the caller may observe that distinction.

### 6.1. Three ways to answer one request

One TCP connection over loopback links two threads. A one-byte request names an installed operation. The reply is either the original data or two unsigned 64-bit fields in network byte order.

| Method | Where is the work done? | Reply bytes | Median µs |
| --- | --- | ---: | ---: |
| `tcp-fetch` | Caller receives bytes and runs SIMD | 4,194,304 | 1,077.915 |
| `tcp-scan` | Provider runs the same SIMD scan | 16 | 163.183 |
| `tcp-reuse` | Provider checks scope and returns the verified root | 16 | 17.075 |

Moving computation changes the reply size. Reuse keeps that size and saves the scan. The experiment measures all three under the owner's grants, then issues fresh requests using the cheapest eligible median. With neither scan nor checked evidence available it selects fetch. Enabling scan selects computation at the provider. Admitting a checked root selects reuse. A guest allowed only the count cannot request this pair at any price.

The tree uses 64 leaves of 64 KiB. Each native leaf answer is checked against independent byte operations, then combined in order. Only the root and its immutable source binding survive construction. Building and checking costs 1,211.784 µs in this run. Suppose building costs $V$, a scan costs $A$ and reuse costs $R$. With stable prices, no eviction and no changes, $k$ requests cover the build when $k(A-R)>V$. The TCP medians suggest nine requests. This estimate excludes retention cost and assumes a separate build. A scan that already supplied checked evidence would change the calculation.

### 6.2. Where did the bytes go?

| Operation on the same 4 MiB | Median µs | What was checked |
| --- | ---: | --- |
| Memory, scalar byte loop | 1,033.969 | Both fields |
| Memory, 64-bit general-purpose registers | 369.480 | Eight independent byte tests per word |
| Memory, SSE2 | 123.534 | Sixteen byte comparisons per vector |
| Local checked root | 0.118 | Immutable object, extent, unit and rule |
| Buffered file read and SIMD | 210.864 | Same bytes, file position unchanged |
| Direct file read and SIMD | 3,162.968 | Same bytes, file position unchanged |
| File stream write, sync, reopen and read | 4,307.261 | Every byte recovered |
| File stream consume and drain | 662.046 | Offset 5, logical cursor 6, exact suffix |
| TCP stream write and echo | 2,578.508 | Every byte returned in order |
| TCP stream consume and drain | 1,093.588 | Offset 5 and exact suffix |

The [native code](../research/storage/kernel.c) uses a byte loop, arithmetic on eight lanes in an integer and explicit SSE2. The [probe](../research/storage/native.py) inspects generated instructions including `imul`, `pcmpeqb`, `pmovmskb` and `psadbw`. It compares all three functions on 73,732 inputs ending at a guard page, including every 16-position LF mask and short tails. This checks code paths and results. It does not establish permanent residence in a register or a particular CPU cache.

On ext4 over a virtual block device, both file reads return 4 MiB through `preadv`. Median [`read_bytes`](https://man7.org/linux/man-pages/man5/proc_pid_io.5.html) deltas are 0 and 4,194,304 respectively. [`O_DIRECT`](https://man7.org/linux/man-pages/man2/open.2.html) uses an aligned buffer and a separate file here. These counters describe storage traffic charged to the process. The host may cache data below the virtual device. The [`fsync`](https://man7.org/linux/man-pages/man2/fsync.2.html) test checks successful completion and readback. Physical drive latency and survival of power loss remain unmeasured.

The two prefix trials deliberately drain the suffix to verify continuation. Their timings include this read. [TCP](https://man7.org/linux/man-pages/man7/tcp.7.html) framing uses agreed lengths and loops for short reads. The counts are application bytes, excluding transport headers. A local peer gives no estimate of a wide-area link.

## 7. What crosses media when we publish a version?

In a `DoubleBufferingArray`, `read` and `write` designate two views. Calling `swap` exchanges their roles. Double buffering suggests a mathematical object with two **roles**. One role holds the generation a reader can observe. The other holds a proposed successor. A generation can span many fields. A provider may use two arrays, an immutable tree with shared parts, a file name and a private file, or a receiver assembling a framed update.

For an index set $I$ and values $V$, take $x_g:I\to V$ and a finite partial update $u:I\rightharpoonup V$. A valid candidate $y$ satisfies

$$
y(i)=
\begin{cases}
u(i) & i\in\operatorname{dom}(u),\\
x_g(i) & \text{otherwise}.
\end{cases}
$$

The second line is crucial. After a swap the spare array can contain data from two steps ago. A partial write into that array can silently reverse an earlier edit. Copying the current array on first write, carrying a delta against its base or proving complete overwrite are different ways to discharge the obligation.

~~~ontog
publication.protocol {
    {state:before}｜{operation:ask}｜{obligation:check}｜{state:after}

    published
    stage
    read-current
    staging

    staging
    verify
    exact-update
    ready

    ready
    publish
    current-base
    published

    staging
    discard
    keep-current
    published

    ready
    discard
    keep-current
    published
}
~~~

Under this single-writer protocol staging, verification and discard leave a reader's observation unchanged. Publication may replace $(g,x_g)$ by $(g+1,y)$ only while the base is current. A slot reused after two swaps, even with identical contents, cannot authorize a delayed writer. A reader retaining an older version needs a separate promise about its lifetime. Keeping more than two versions live can require more storage or waiting.

[Replay the two edits](../research/storage/publish.py). Replace byte 7 with a period, then byte 6 with `E`. The second edit must keep the period. Three independent observers agree after each publication.

| Medium | Publication boundary | What the test observes |
| --- | --- | --- |
| Memory | Switch the selected slot after checking its image | The old version is visible during preparation |
| File | Replace one name with a checked file | A new open sees the new bytes. A held descriptor still reads the old bytes |
| TCP | The receiver checks a complete frame and its base | A four-byte prefix cannot publish. The previous generation remains visible |
| HTML | Replace one designated subtree with a prepared node | The reader's subtree is untouched during preparation, verification and discard. Each publication gives one replacement |

The [interactive page](../research/storage/render.html) replays the same transitions independently. Its embedded rows are checked against the source relation. The inspector shows private work outside the reader's subtree. Under `white-space: pre` the three generations occupy 3, 2 and 2 text rows. The last two summaries both equal $(1,5)$ while the letter changes. Switching to `white-space: normal` gives one row with exactly the same bytes. Restoring the style restores two rows. A rendering cache needs evidence about the requested observation and its dependencies, which can include style, available width and fonts.

Write $O_{P,e}(x)$ for what protocol $P$ can observe in environment $e$ when rendering content $x$. A candidate render key $K$ must satisfy

$$
K(x,e)=K(y,f)\Longrightarrow O_{P,e}(x)=O_{P,f}(y).
$$

For the LF count we can ignore the style. For the number of displayed rows we have just exhibited a witness against doing so. The same experiment distinguishes reusing the text, reusing layout and reusing a whole frame.

These are local publication boundaries. The test promises no simultaneous commit across media. The DOM observation covers the selected subtree and its layout. It leaves browser compositing, display refresh and the moment a human sees a frame outside the claim. A multi-field world would need one publication boundary for all fields that a reader may observe together.

## 8. When does reuse change the program?

- **Cursor.** The summaries of `A\nX` and `A\nY` agree. Reading after the delimiter distinguishes them. Returning a cached offset leaves a fresh stream at zero. Even seeking to the right place needs justification if reads themselves are observable.
- **Rule.** A CR at the end of one piece and an LF at the start of another form one CRLF pair. Both local pair counts are zero. This rule needs boundary information. A UTF-8 decoder may likewise need pending bytes.
- **Sampling.** In [0001](0001-execution.md) two occurrences of Hangzhou and one of Ningbo give Hangzhou mass $2/3$. Deduplicating before a uniform draw changes the mass to $1/2$. Reusing a previous draw changes the joint law of two independent draws. A replay protocol may also expose the position and subsequent choices.

For effects, compare answers, visible events and permitted continuations. For sampling, preserve the joint distribution including shared bindings. The pure factorization above covers only part of these obligations.

## 9. How to replay and what remains open

From the repository root run the first two commands with Python 3.10 or later. The third checks publication over local TCP and files. The fourth additionally needs Linux x86-64, GCC, objdump, loopback TCP and a writable, executable working directory on a filesystem such as ext4. Unsupported direct I/O is reported separately.

~~~sh
python3 -B research/storage/check.py > /tmp/ontog-0003.tsv
diff -u research/storage/results.tsv /tmp/ontog-0003.tsv
python3 -B research/storage/publish.py
python3 -B research/storage/lab.py
~~~

Open the HTML example with `#test` appended to its URL to run the DOM and layout checks. An offscreen Qt WebEngine run at 980 × 830 reported `PASS 3/2/2/1/2`.

The [finite checks](../research/storage/check.py) cover 511 words of length 0 through 8 over `{A, LF}`, 4,097 two-piece splits and 18,943 three-piece splits including empty pieces. The sample gives 45 distinct summaries, or 129 with length. All 440 interval answers match direct byte queries across two revisions, two operations and two index states. Negative cases include false claims, wrong units or rules, bad dependencies, gaps, overlaps, reversed pieces and revoked grants.

[Measurements](../research/storage/measurements.tsv) record one run on an AMD EPYC 9V45 virtual CPU, Linux x86-64, GCC 14.2 and Python 3.12. One warmup precedes 11 timed observations per row. The local lookup uses batches of 10,000, reported per call. Timings include host dispatch within each action. Compilation, connection setup, plan selection and final comparison are outside the timer. Leaf verification is included in the build. Different operations have different obligations. Compare providers for the same question.

The host reads only this literal subset of OntoG. It trusts local role assignments, immutable bytes, implementation contracts and policy during a call. Extents are public here. Plan and timing data belong to the experimenter's audit. The experiment checks specific outputs and recomputes claims. It establishes neither a security boundary nor a proof of an arbitrary remote implementation.

Two questions remain. Can a schema derive sufficient evidence from permitted continuations, including when a prefix proof makes a fallback unnecessary? Can an unchanged piece carry its proof across edits through a placement witness while every grant is checked afresh?
