# Library references · WD1

[简体中文](libraries.zh-CN.md) · [Names and mounts](names.md) · [Core](core.md) · [Cases](../conformance/README.md)

**A template refers to a relation by name.** A package declares what that name means. A deployment supplies the files and, optionally, locks their contents. A library can contain several packages. Each package contributes a namespace to a deployment.

## L1. Import one definition

Suppose a report needs a province and one of its cities. Its author writes

~~~text
{province:p}省{{p}-city:c}有雨。
~~~

The report package places the following relation in `imports.schemeta` at the root of its data. This example selects the province vocabulary from the [fixture](../conformance/corpus/labels/regions/province.vocabulary).

~~~text
{name:local}｜{name:source}

province
geo/cn/province.vocabulary
~~~

That one import suffices for the whole family of dependent tables. The selected province determines the city table under `geo/cn` (N5). Another package can import the complete article as `forecast` from `weather/today.article`. The article keeps its own bindings. The second package gains no implicit `province` alias. No library is implicitly open, including the standard library.

## L2. Install a package

An installer materializes the selected revision and its dependencies **before loading**. For a library following the [standard library conventions](https://github.com/mountain/ontog-stdlib), take `packages/<namespace>/data` from the selected tree. One possible deployment has the following `mounts.schemeta`.

~~~text
{namespace:space}｜{directory:root}

geo/cn
vendor/places/packages/geo/cn/data

weather
app/reports
~~~

This illustrates an installation layout. The examples use test data and imply no published package. Bind every required namespace explicitly, including transitive dependencies. Use the same namespace for the same package throughout a deployment. Reject competing providers or revisions for one namespace. To use incompatible versions, isolate deployments or choose distinct namespaces and update their references consistently. Local aliases alone cannot select two revisions of a single namespace.

N2–N6 apply equally to a standard library, project sources and a collection of observations. WD1 defines no download operation, search path, registry, version negotiation or dependency solver. Templates and relation readers MUST NOT fetch missing definitions.

## L3. Optional library lock

A deployment may provide `libraries.schemeta` next to `mounts.schemeta`. This is the first record of the [complete five-namespace lock](../conformance/libraries.schemeta).

~~~text
{namespace:space}｜{library:origin}｜{revision:revision}｜{digest:digest}

geo/cn
urn:ontog:wd1:example
wd1-fixture-1
sha256:8d5e5fde34ba5f42e4a402d7434332c0c99b7ba22eb25f24c58f0498c50839a5
~~~

Without this file local development is unlocked. With it, a loader MUST verify it before publishing the deployment or reject the unsupported feature. Require exactly one record per mounted namespace, including the application. Reject missing, duplicate and unmounted names or a digest mismatch.

The installer records the origin and exact revision as nonempty strings without surrounding whitespace. Reject `*` as a revision. For Git, prefer a repository URL and full commit ID. The loader treats these fields as opaque provenance. A successful check establishes agreement with the supplied digest. Authenticating the lock and the claimed origin is the installer's responsibility.

## L4. Digest of one namespace

1. Collect every source in that namespace under N2–N3, including `imports.schemeta` and local interpretation tables. Exclude both deployment manifests.
2. Sort by the UTF-8 bytes of the **full logical name** in ascending byte order. Start a SHA-256 stream with ASCII `OntoG WD1` followed by one LF byte.
3. For each source feed two fields in order, full name in UTF-8 and original source bytes. Prefix **each** field with its byte length as an unsigned 64-bit big-endian integer. Add no separators or terminators.
4. Write `sha256:` followed by the 64 lowercase hexadecimal digits of the result.

Comments, BOM, line endings, spelling and record order count. Moving or reordering mounts leaves the digest unchanged. Moving a source between visible directories within its mount also preserves the digest if the filename and bytes stay the same. Renaming the file changes the logical name covered by the digest. [The standalone checker](../conformance/check.py) recomputes the five fixture digests.

## L5. Upgrades and reproducibility

Stage the new tree, review the changed records, recompute affected pins and check both importing and imported packages. Confirm names, candidate order, reverse masses and representative outputs before publishing a complete replacement. A loader MUST NOT silently repair a stale lock.

A package digest alone cannot identify an execution. Record the dependency closure, binding map, host profile and engine version. For replay also retain the input and choice witness or a compatible random generator and state (C6). Two deployments can contain identical paired rows and resolve `province` differently.

**Editorial question, outside conformance.** One proposed criterion for the standard library is whether a relation follows from its stated definitions alone, as in an exact unit conversion. A city assignment may be stable for centuries yet change with the evidence or date. A facts collection could record its source, coverage and effective dates. Locking a release freezes the supplied bytes. It does not settle the truth of an observation.
