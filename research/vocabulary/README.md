# OntoG vocabulary · Review draft 1

[简体中文](README.zh-CN.md) · [Naming](../naming/README.md) · [O0](../foundation/README.md) · [O5](../distinction/README.md)

Start with [ontology.ontog](ontology.ontog). Hangzhou is one city. On a round trip, that same city fills two roles. The example distinguishes the name of a definition, classification of an instance and use of an object in a relation.

| Group | Concepts | Example to examine |
| --- | ---: | --- |
| [Distinction](distinction.ontog) | 7 | Keep a boundary fixed and reverse its indication |
| [Ontology](ontology.ontog) | 9 | Bind Hangzhou to both origin and destination |
| [Identity](identity.ontog) | 11 | Distinguish the two cities called Suzhou by looking up provincial capitals |
| [Structure](structure.ontog) | 14 | Keep three positions and two members |
| [Representation](representation.ontog) | 12 | Reconstruct the header of the 108 entries from three ordinary rows |
| [Mechanism](mechanism.ontog) | 14 | Reverse the order of negation and absolute value |
| [Protocol](protocol.ontog) | 13 | Ask whether a call may repeat and where a handoff can occur |
| [Logic](logic.ontog) | 13 | Withdraw support for a default without asserting its opposite |
| [Verification](verification.ontog) | 15 | Compare preservation of membership, probability and occurrence count |

Each English term has one named definition of kind `concept`. Its single record gives the Chinese label and two short descriptions. The spelling of a concept is a reviewable choice. Defining a term here does not add a keyword, a primitive or a standard library package.

Each file contains one matched pair of definitions. The schema record names a concept for each role. The matching relation gives examples using those names as field kinds. For instance, the first value in `classification.schema` is `instance.concept`. Its role is `subject`, so the first field of `classification.relation` reads `{instance:subject}`. This is a local, checkable convention. It adds no implicit imports or new syntax. The nine files share a catalogue of explicit names. The header types of the descriptive records, such as `name` and `description`, belong to the review format.

Several choices deserve review. Do property and attribute need separate terms? Should a transformation always preserve the kind of its input? Should reader and writer name roles, protocols, or both? The examples record one working interpretation. The hospital is fictional. Its observations express the assumptions of the case.

Run `python3 -B check.py` from this directory with Python 3.9+. The local checker reads the literal subset used here, checks all names, rows, concept references, signatures and the schema catalogue, and recomputes selected example results. It does not run the production engine, establish the definitions as axioms or verify the unrestricted meanings of the examples.

To build the offline bilingual review page and check its search and source links, run the following in this directory. The optional second command requires Node 18+ and uses a simulated DOM.

~~~sh
python3 -B view.py . OntoG-Vocabulary.html
node check-review.js . OntoG-Vocabulary.html
~~~
