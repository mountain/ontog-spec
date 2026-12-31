# Naming individuals, concepts, collections, relations and schemata

[简体中文](README.zh-CN.md) · [Logical names](../../spec/names.md) · [Binding and choice](../../spec/core.md) · [S0](../../lsp/README.md)

**Research proposal · 2026-12-31.** WD1 and S0 remain unchanged. This study adds no syntax. Its experiments use the S0 snapshot `0aba938` and the reference subset of `mountain/ontog@de8df9a`.

## 1. Three questions before picking a word

1. **What does the definition name?** In `namespace/instance.kind`, the instance names a definition within a kind. It can name a city, a concept, a vocabulary or an entire relation. Use a singular count noun for a kind when possible. Keep the established readings of names such as `facts` and `alternatives`.
2. **What does this occurrence denote?** In a header, `{city:c}` declares a typed column. In a WD1 generation template, the left side looks up a visible definition. A sentence header looks up a dictionary and binds its ID. A module projection can instead read the chosen row or call a provider. Establish the context before renaming.
3. **Which use does the role identify?** Prefer a purpose such as `origin`, `destination`, `low` or `high`. Short local roles like `p` and `c` are natural in a cascade. A role consumed by another rule is part of an interface. Keep that spelling or update all consumers together.

Use number to convey what a name denotes. Let the reading determine how many values are selected and which ones count as equal. A single list can have a singular functional name such as `itinerary` or a plural content name such as `stops`. The empty list keeps its name.

| Referent | Definition | Column or occurrence | Reading |
| --- | --- | --- | --- |
| Individual | `hangzhou.city` | `{city:id}` | One city. Use a stable ID across translations. |
| Concept | `city.concept` | `{name:zh}` | Names the concept “city”. The fixture declares a facts reading. |
| Vocabulary for a concept | `city.vocabulary` | `{city.vocabulary:destination}` | One selected occurrence. Equal rows retain their chances. |
| Collection | `cities.relation` | `{city:member}` | A unary extension. Give the collection a plural name and a member a singular role. |
| Relation | `province-city.relation` | `{province:p}｜{city:c}` | Two arguments. Use role names to distinguish two arguments of the same kind. |
| Description | `source.schema` | `{relation:steps}` | One schema can refer to a table of many steps. |
| Catalog of descriptions | `schemata.relation` | `{operation:use}｜{relation:schema}` | Each use refers to one schema. |
| Description of the catalog | `schemata.schema` | `{file:source}｜{text:pattern}` | One description whose subject is a collection. |

The distinctions are about use. A relation can itself be an individual in a catalog. A unary relation represents a finite set when membership has a specified identity and multiplicity policy. A schema can describe any of the preceding objects. A human description of a place can still be an article. Reserve `.schema` for a structural or interpretive description in the proposed profile.

A role containing a collection reference may be plural, for example `{relation:cities}` holding one relation name. A role containing one member usually stays singular. Merely writing `{city:cities}` in a generation template never asks for all cities. No pluralization, stemming or implicit aliasing belongs in the resolver.

## 2. Province and city

[The fixture](examples/places.ontog) distinguishes Hangzhou, the concept of a city, a vocabulary, its two distinct candidates and a province–city relation. The local profile gives `concept` a facts reading. It provides no automatic classification or inference. The concept record labels the concept. It does not define a membership test.

~~~text
抵达{city.vocabulary:destination}。
Arriving in {city.vocabulary:destination}.
~~~

With `city.concept` and `city.vocabulary` visible together, `city` is ambiguous under N4. The catalog reports ambiguity. The paired compiler currently reports `Unknown class city` for the short slot. An editor could offer both candidates. Use an explicit kind or a unique import alias. Renaming the vocabulary to `cities.vocabulary` merely moves the ambiguity to `cities.relation`.

- The two Hangzhou rows give two matching paths with total mass 2/3 under either vocabulary name. Adding a duplicate to `cities.relation` yields three facts, two IDs and zero draws. The ordinary fixture profile rejects `cities.set` without a reading for `set`. Structure profiles may provide one.
- The L1 geography data contains nine city IDs, nine English occurrences and eight distinct spellings. Both `jiangsu-suzhou` and `anhui-suzhou` render as Suzhou. Distinct IDs preserve both places. The experiment checks the projection with a Rust set over the actual L1 rows.
- Across 256 seeds the following renaming preserved bilingual output, the full choice tree and final RNG state. The three paired reverse queries retained masses 1/4 (Gusu), 1/4 (Wuzhong) and 1/2 (Yongqiao). A mismatched pair had mass zero. Keep `-city` and `-district` unchanged. They participate in N5 lookup.

~~~text
{province:p}{{p}-city:c}{{c}-district:d}
{province:region}{{region}-city:city}{{city}-district:district}
~~~

Two aliases of the same province vocabulary show why renaming a single occurrence matters. `{province:p}与{region:p}` cannot generate 江苏与安徽. With `{region:other}` in both forms the mixed pair has mass 1/4.

## 3. Weather bulletin

The module declares four records in `observations.forecast`. It first chooses a city uniformly, then an occurrence in that city. Hangzhou has two identical shower records and one clear record. Nanjing has one cloudy record. The shower probability is therefore 1/3 overall and 2/3 given Hangzhou. These are exact path sums.

| Change in a temporary module | Observed behavior |
| --- | --- |
| Rename `observations.forecast` and its root reference to `observation.forecast` | 256 seeds × two input scopes gave identical headline, Chinese and English, traces and RNG state. Prefer the plural for a series of observations. |
| Change the column and input binding `{city:c}` to `{city:city}` | Rejected with `unknown role c`. The host choice rule still selects `{city:c}`. |
| Update the local `by-city` rule too | All 512 paired runs agreed again. |
| Share the call `{(weather.ontog):w}` across forms | One invocation. The headline requests no law. The two bodies share a single solution of `change.law`. |
| Give English a second call role | Two independent invocations. |

In the sentence `{name:place}今日{word:weather}，最低气温{n:low}℃，最高气温{n:high}℃。`, the labels and temperatures come from a row. `{n:span}` obtains the difference from a provider. The role is the use of one number. The unit and the number of source rows have no bearing on its grammatical number.

## 4. S0 and self-description

[The trial registry](examples/registry.ontog) supplies the start of an experimental profile. The probe appends the original S0 reader and renderer definitions.

~~~text
schemata.relation {
    {operation:use}｜{relation:schema}

    read
    source.schema

    render
    presentation.schema
}
~~~

Changing only the header from `{name:schema}` to `{relation:schema}` keeps the role expected by the bootstrap. S0 reads a name as literal data and a relation as a reference. The static relation references grow from six to eight, precisely the two targets above. The modified profile survives byte restoration and reload. The lexical reader does not resolve those names. Changing the role itself to `schemata` breaks this bootstrap. Keep other name fields literal.

The WD1 seed describes its own header using a source-to-pattern record. The S0 index maps an operation to a description. The trial loads the seed twice using its own header, then checks that N4 distinguishes the two full names. S0 still starts from its operation index. The separate WD1 rehearsal below tests the renamed embedded seed.

## 5. A versioned spelling change

Prefer singular `schema` as a kind and plural `schemata` as a collection name. Preserve historical WD1 literally. The proposed change is an explicit profile revision. Separate the spelling change from any later redesign of deployment manifests or choice rules.

| Historical name | Proposed name | Action |
| --- | --- | --- |
| `schemeta.schemeta` | `schemata.schema` | Update the embedded seed, self-row and reconstructed catalog. |
| `choices.schemeta`, `parts.schemeta`, etc. | `choices.schema`, `parts.schema`, etc. | Update interpretation lookup and the kind-to-facts rule. |
| `mounts.schemeta`, `imports.schemeta`, `libraries.schemeta` | Same stems with `.schema` | Coordinate discovery, import targets and locks. |
| `{schemeta:plan}` | Candidate `{schema:plan}` | Inspect its consumer and existing type domain first. |
| `schemata.relation` | Unchanged | Preserve the S0 operation index. |

**Inventory.** The S0 engine snapshot contains 137 modules, with legacy tokens in 56 outside comments and compound names. It includes 120 legacy kind declarations, 23 header types, ten bare fields and three dotted suffix occurrences. The separate 56 manifests include 33 imports, 17 mount tables and six locks. Some are historical examples. L1 already uses `{schema:columns}` for policies such as `shared` or `same`. Those values describe column policies. Resolve that vocabulary explicitly before merging types.

**Rehearsal.** The isolated WD1 trial rebuilt both readers. All 24 successful cases gave byte-identical stdout. All 24 failures retained their expected diagnostic category. Six profile files and seven deployment files including the lock were staged. With the WD1 digest algorithm unchanged, `geometry`, `proof` and `weather` needed new pins. `geo/cn` and `math` kept theirs. A future digest format change would be a separate decision. The trial rejected stale pins, six old-only or mixed metadata cases and a cross-directory logical collision. It preserved a local alias literally named `schemeta`, comments and literal strings while updating the alias target.

**Release conditions.** Select the profile externally before loading. Build a mapping by resolved identity across each mount and module closure. Reject collisions, new ambiguities, missing dependencies or mixed metadata before writing. An old lock must never look like an absent lock. Stage a new tree, check all references, bootstrap the full profile, recompute affected pins from a trusted baseline and compare both readers. Publish the new tree and profile together only after checking every migrated consumer. Keep the old tree, locks and reader for rollback. The script covers the fixed WD1 layout only. Production module loaders, flow verification, L1, historical archives and the standard library have not been migrated.

## Reproduce

[Probe results](results/probes.txt) · [Inventory](results/inventory.json) · [WD1 trial](results/rehearsal.json)

From this directory, set `ENGINE` to the matching engine root. Use Rust 1.89.0 and Python 3.11+ with the locked crate sources available offline. The distributed kit includes the vendor directory and a one-command check.

~~~sh
sh tools/run.sh "$ENGINE"
python3 -B tools/inventory.py --spec ../.. --engine "$ENGINE"
python3 -B tools/rehearse.py --spec ../.. --engine "$ENGINE"
~~~

The inventory is a lexical review list. Its same-module and sibling collision scan cannot replace namespace resolution. The rehearsal stages fixed fixtures and a temporary Rust adapter. Do not use it as an in-place conversion tool.
