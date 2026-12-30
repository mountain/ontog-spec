# Names and mounts · WD1

[简体中文](names.zh-CN.md) · [Core](core.md) · [Library references](libraries.md) · [Cases](../conformance/README.md)

A weather author writes `{province:p}{{p}-city:c}`. The project binds `province` to a vocabulary. The person installing that vocabulary chooses where its files live. These decisions can change independently.

## N1. Identity

A definition has three coordinates, **namespace, instance and kind**. Its full name is `geo/cn/province.vocabulary`. Split at the last slash, then at the single dot. The namespace is `geo/cn`, the instance `province` and the kind `vocabulary`. Namespace prefixes imply no visibility or inheritance.

- Each namespace segment, instance, kind and import alias MUST match `[a-z0-9]+(-[a-z0-9]+)*` in full. A namespace has one or more segments separated by `/`.
- Exclude `con`, `prn`, `aux`, `nul`, `com1` through `com9` and `lpt1` through `lpt9` as individual atoms. Reject uppercase and duplicates, including case-only collisions. Never silently fold a declared name.
- These rules apply to logical names. Field values and template text may use any language. Roles follow C2.

## N2. Filesystem binding

The host selects a stable deployment directory. Its optional `mounts.schemeta` is a relation. Here are two records from the [fixture](../conformance/corpus/mounts.schemeta).

~~~text
{namespace:space}｜{directory:root}

geo/cn
labels

weather
reports
~~~

If absent, mount `main` at `.`. If present, require at least one record. Resolve roots from the deployment directory. Only `.` by itself denotes that directory. Otherwise use nonempty relative segments joined by `/`. Reject embedded `.` or `..`, absolute paths, trailing slashes, backslashes, colons, control characters and components ending in a dot or space. Physical directory names can include spaces and non-ASCII characters if the host permits them.

Each namespace MUST have one root, and the resolved roots MUST be disjoint, with neither equal nor nested directories. Reject missing roots, escapes, symbolic links on the way to a root, links and special files encountered in a scan, and mounts without sources. Recursively scan regular files. Skip dot-prefixed entries and the deployment's own `mounts.schemeta` and `libraries.schemeta`. Each remaining file MUST be a UTF-8 source named `instance.kind`. Keep documentation and tests outside the mount. Hosts MUST supply a consistent view while loading.

## N3. Portable layout

Ordinary folders organize files. They contribute no name segments. Within the `geo/cn` mount the following spellings illustrate the rule.

| Relative source | Full name |
| --- | --- |
| `regions/province.vocabulary` | `geo/cn/province.vocabulary` |
| `jiangsu-suzhou-district.vocabulary` | `geo/cn/jiangsu-suzhou-district.vocabulary` |
| `@/jiangsu/suzhou/district.vocabulary` | `geo/cn/jiangsu-suzhou-district.vocabulary` |

Prefer the flat filename for interchange. As a compatibility layout, a directory named `@` directly under a mount joins the following directory atoms and the instance with hyphens. Keep the kind unchanged. Reject two sources for one full name, including the last two rows together. A loader MUST never choose by traversal order.

On POSIX, `@/` can denote a directory named `@`. The slash separates path components. The [portable filename character set](https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap03.html) excludes `@`. The convention has no role in templates, imports or full names. A portable package can use flat files exclusively. Check path and component length limits on the target host.

## N4. Visible names and imports

Collect all definitions before resolving references. In its own namespace each definition is visible as `instance.kind` and also as `instance` when unique across kinds. If both `chords.law` and `chords.construction` exist, a request for `chords` is ambiguous. Report both candidates. An explicit kind succeeds independently.

Only the mount root may contain `imports.schemeta`. Each record binds one local alias to an existing full definition. For example, in the weather package write

~~~text
{name:local}｜{name:source}

province
geo/cn/province.vocabulary
~~~

The source MUST identify a definition directly. Reject alias chains, wildcard imports, missing targets, duplicate aliases and shadowing of any local instance, even an ambiguous one. Two distinct aliases may denote the same definition. An import adds no records or choices. The resulting lookup table can itself be described as `{namespace:space}｜{name:local}｜{name:source}`.

Slots use visible names in the **defining namespace** of the template. Full names belong in the import relation. Never interpret a slot as a path or search the caller, an ancestor namespace or a global directory. Resolve sentence dictionaries here too. Shared choices follow C2.

## N5. Dependent vocabularies

For `{province:p}{{p}-city:c}{{c}-district:d}` use the defining namespace of the parent vocabulary, even when imported. Extract the runs of ASCII letters and digits from its selected English value, lowercase them and join them with `-`. Append this key to the current chain of ancestor keys. Append the selector suffix and `.vocabulary`. Each step uses a direct definition, without alias lookup.

| Selected values | Required child |
| --- | --- |
| Jiangsu | `geo/cn/jiangsu-city.vocabulary` |
| Jiangsu, Suzhou | `geo/cn/jiangsu-suzhou-district.vocabulary` |
| Anhui, Suzhou | `geo/cn/anhui-suzhou-district.vocabulary` |

The current cascade supplies the ancestors. Starting directly from a city vocabulary starts a new chain. Do not infer ancestry from its filename. Check each referenced family at load time. Reject empty keys, missing children or distinct parent values claiming the same child. Repeated identical rows in one parent keep separate chances and share the child. No fallback to translated labels, shorter names or a caller's table is allowed. Generation visits only the sampled branch. Reverse lookup uses the same bindings.

## N6. Interpretation and loading

For each of `parts`, `choices`, `links` and `predicates` use the defining namespace's local `.schemeta` table or an explicit alias of that name to such a table. Otherwise use the corresponding host [profile](../profile/) table. Replace a whole table at a time. Resolve predicate names for a law in its own namespace. A predicate alias preserves the operation of its target.

In the corpus, `proof/chords.law` is a sequence. The alias `problem` in that namespace selects `geometry/chords.law`, whose records express constraints. Both readings survive even when the two sources contain identical bytes.

Validate all mounts, optional [locks](libraries.md), definitions, imports, interpretation plans and static links before serving a deployment. Name resolution consumes no random choices. A failed reload MUST leave any previously published deployment unchanged.
