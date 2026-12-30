# OntoG core · Working Draft 1 (WD1)

[简体中文](core.zh-CN.md) · [Names and mounts](names.md) · [Profile](../profile/) · [Conformance](../conformance/README.md)

**MUST** marks a requirement and **SHOULD** a recommendation. C1–C6 define the core with the supplied profile. Exact reverse lookup in C6 and numeric propagation in C7 are optional. Their requirements apply when offered.

## C1. Files and records

The first logical line describes one record. The file kind selects how records compose. For example, an article can contain two paragraphs, each with two forms.

~~~text
{template:zh}｜{template:en}

{city:c}早间天气
Morning weather in {city:c}

{city:c}今天最高气温{high:hi}℃。
A high of {high:hi}°C today in {city:c}.
~~~

A reader MUST decode UTF-8, accept LF and CRLF, and remove an optional initial BOM. Ignore a whole line if its first character after spaces and tabs is `#` followed by a space or tab. A comment never separates records. Before a leading hash, remove one backslash from a nonempty run of backslashes and retain the line literally. Thus `\# heading` yields `# heading`. Preserve `#`, `#234`, `/199#` and inline hashes.

One or more whitespace-only lines separate blocks. Ignore leading and trailing blank lines. The first block MUST contain exactly one line, the header. Each remaining block is one record. Preserve order, multiplicity and all other whitespace.

A field header contains one or more named slots separated by fullwidth `｜` (U+FF5C). Roles MUST be distinct across columns. A record MUST supply one physical line per column in header order. Braces and bars inside a field remain data until a reading interprets them. Representations such as `zh`, `en`, `math` and `svg` are ordinary columns.

A sentence header such as `{city:c}位于{province:p}。` includes literal text. Match each record against the header, joining its lines with `｜`. Each slot uses a nonempty field dictionary with literal Chinese labels in `zh`, an optional `en` column and one other column containing IDs. The match MUST be unique and reproduce the input exactly. Bind IDs. Reject missing, ambiguous or sentence-defined dictionaries. Schemeta declarations require field headers.

## C2. Slots and bindings

A template interleaves literal text with slots. A named slot `{city:c}` refers to the definition named `city` and gives the binding the role `c`. A role consists of one or more letters, digits, hyphens or underscores. Authors SHOULD name shared slots.

A template unit is a record or an assembled sequence. Expanding a nested template starts a new unit. Within one unit, repeated references to the same resolved definition and role MUST share one choice, even through aliases. Different roles allow independent choices. Anonymous `{city}` slots correspond by occurrence number for that definition in each form.

The supplied profile supports paired generation for vocabularies and articles with exactly the columns `zh` and `en`. A vocabulary MUST contain either all literal records or all records with slots. In paired generation, the assembled `zh` and `en` templates MUST use the same bindings. Order and named repetition may differ. C1 therefore draws one city for the entire article. Reject unbalanced braces and unmatched bindings.

## C3. Dependent selection

~~~text
{province:p}{{p}-city:c}{{c}-district:d}
~~~

The city depends on the chosen province. The district depends on the city and its ancestors. Every selector MUST refer to exactly one named parent in the unit. References may precede that parent in the text. Reject cycles and missing or conflicting child tables. See [name resolution](names.md) for the defining namespace and derived table names.

An expression may nest at most three brace levels. For example, `{{{province:p}-city:c}-district:d}` binds all three values and prints only the district. Adjacent slots can form a longer acyclic cascade. Implementations SHOULD document separate resource limits for recursion.

## C4. How records compose

Start at the file kind. Recursively substitute the parts of each whole in [parts.schemeta](../profile/parts.schemeta) in record order. Reject unknown parts, conflicting definitions and cycles. A plan consists of zero or more key choices followed by one terminal reading. A plan ending in a key alone MUST leave one row in every final group.

- **Key choice.** [Choices](../profile/choices.schemeta) specify a single typed role. Partition surviving records by its value, in order of first appearance. Choose one group uniformly. Preserve order within it. Reject missing, mistyped or repeated keys.
- **Occurrence choice.** The terminal identity `{occurrence:index}` chooses uniformly among remaining record positions. A column with that same identity would be ambiguous.
- **Facts.** Keep all remaining records.
- **Sequence.** A [link](../profile/links.schemeta) uses `{text:before}` and `{text:next}` once each, in that order, with literal text between. Combine each column before expanding slots. Keep each grouping key once. The supplied paragraph link inserts `｜`.
- **Conditions.** Apply the declared [predicates](../profile/predicates.schemeta) to the selected records under one assignment.

Only ungrouped facts may be empty. An `issue` chooses an edition and reads its paragraphs as an article. A `worksheet` chooses a problem and solves its laws. Neither weights a group by its length.

## C5. Self-description

The host supplies framing and an initial profile. The [catalog seed](../profile/schemeta.schemeta) contains one record describing its own header. Retrieve that pattern by source name and reread the body. Both the recovered header and the ordered relation MUST agree with the initial reading. Other catalog records come from file headers. The two rows of [slots.schemeta](../profile/slots.schemeta) likewise reproduce its field header.

Read the four declarations in C4 initially as facts. Their own interpretation of `schemeta` MUST preserve those facts unchanged.

## C6. Choices, replay and reverse lookup

Choose only along the selected path. In paired generation draw the root row, then expand bindings in first occurrence order in `zh`. Visit a dependent tree at its earliest occurrence, parent first, then children depth first in occurrence order. Assembling a sequence consumes no randomness. Generating its single paired template still draws one root row. Each choice MUST consume a draw even for a singleton. Failure MUST NOT trigger an implicit retry.

A path through candidate counts `n₁ … nₖ` has probability ∏ᵢ (1/nᵢ). Sum the probabilities of all paths producing the requested output. With Hangzhou twice and Ningbo once, Hangzhou has mass 2/3.

An ordered witness `{number:size}｜{number:index}` records local candidate counts and zero-based choices. Replay MUST reject missing or extra decisions, count mismatches and out-of-range indices. A witness assumes unchanged candidate order. It does not define future random state or a portable seed algorithm.

Exact reverse lookup MUST retain all matching paths and their original probability mass for the complete supplied form or forms. Shared bindings must agree across forms.

## C7. Optional positive-integer constraints

The numeric profile matches the `zh` and `math` columns jointly against one unique predicate and argument binding. Variables use `{n:a}`. Predicate identity follows its definition through imports.

| Predicate | Required relation |
| --- | --- |
| `sum(a,b,c)` | a + b = c |
| `product(a,b,c)` | a × b = c |
| `square(a,b)` | a² = b |
| `range(l,x,h)` | l ≤ x ≤ h |
| `ratio(l,x,y,h)` | l × y ≤ 100 × x ≤ h × y |

These signatures describe meanings. Authors write ordinary records.

~~~text
{template:zh}｜{template:math}

{n:a} 与 {n:b} 的积为 {n:m}。
{n:a} × {n:b} = {n:m}

{n:c} 与 {n:x} 的积为 {n:m}。
{n:c} × {n:x} = {n:m}
~~~

With a = 4, b = 9 and c = 3, propagation gives m = 36 and x = 12. With c = 5 the equations conflict over positive integers. Without c or x propagation stalls. Implementations MUST distinguish success, detected conflict and insufficient bindings. Stalling does not establish unsatisfiability.

## C8. Compatibility

Legacy headerless pairs require an adapter. The paired renderer reserves `｜` inside article fragments as its paragraph separator. WD1 leaves program calls, drawing operations, arbitrary inverse computation and network protocols outside this core.
