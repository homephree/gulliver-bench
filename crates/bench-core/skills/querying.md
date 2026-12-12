---
title: Querying
about: How the data is shaped and how to write a SPARQL query over a model or a schema. Read before the first query, or when one returns nothing or a warning.
---

# Querying a model or a schema

`query` runs a SPARQL SELECT or ASK over what a target *is* in the version you name: a model with
everything it imports and the variant's changes applied, plus the schemas it uses; or a schema with the
schemas it imports. Nothing is written.

## Prefixes

Write no full ids. `:` is the target's own namespace (a model's own element ids, as `:svc-day-surgery`).
`default:` is the model's schema, so `default:Service` is a class and `default:name` a property. Each
other label in the model's `schemas:` or `imports:` is a prefix too. For a schema target, `:` and
`default:` are both the schema. `rdf:`, `rdfs:`, `xsd:`, `sh:` and `gul:` are built in.

## Shapes

```
?e a default:Service .                   an element is typed with its class
?e default:name ?n .                     a property; the value is always a string
?e default:realisedBy ?s .               a reference to another element is a direct triple
?c a rdfs:Class ; rdfs:subClassOf ?parent ; gul:package ?p ; rdfs:comment ?about .     a class, in a schema
?s sh:targetClass ?c ; sh:property ?prop . ?prop sh:path ?path .     a class's own properties
```

`digest` gives the class and property names. Use them exactly.

## Habits that keep answers right

- **Instances of a class and of everything under it:** `?e a/rdfs:subClassOf* default:Service`. A plain
  `?e a default:Service` misses a more particular kind of service.
- **Absence** is `FILTER NOT EXISTS { … }`: "which services have no owner?".
- **Numbers** are strings: cast before comparing, `xsd:decimal(?v) > 3`.
- **Order** is not given: add `ORDER BY` whenever the order will be read.
- **A warning that a name occurs nowhere** is nearly always a wrong prefix (`:name` for `default:name`)
  or a misspelling. Mend the query; do not report an empty answer as a finding.
- **Count before listing** when a model is large: `SELECT ?type (COUNT(?e) AS ?n) … GROUP BY ?type`.
  `query` answers 200 rows unless `limit` says otherwise, and says how many it left out.
- One query that answers the question is better than several whose results you join yourself. Use
  `OPTIONAL`, `GROUP BY`, `GROUP_CONCAT`, `UNION` and property paths.
- **To see what a variant changed**, ask the same query of `common` and of the variant, or use `compare`,
  which says it directly.

## Seeing what a query selects

`view` takes a SELECT as `select`, and shows only the things it names as `?e` (or as its first variable), in any
view: `{"target": "model:@m", "view": "flow", "select": {"query": "SELECT ?e WHERE { … }"}, "around": 1}`.
`around` draws what is one link away as well, faded. The view `rows` lists the query's own answer. The answer's
`selected` says how many things were kept and carries the same warnings as `query`: a view that kept nothing is a
query to mend, as an empty answer is. `selectable` lists the classes, packages, links and viewpoints of a target.

Ids in the answer are in full. The part after `#` is what `change`, `thing` and a text's link take.
