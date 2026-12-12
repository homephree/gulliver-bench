---
title: The choice
view: map of @northvale-home-first
---


# Choose Home First: it is the only option that meets every need and pays back

Home First costs the most to start. We weighed three options for the [programme](@northvale-home-first#prog-home-first), each against the same needs and the
same limits, and it is the only one that both does what Northvale needs and pays its way.

## Only Home First meets all six needs; the others treat a symptom

**[Do minimum](@northvale-home-first#opt-do-minimum)** enlarges the [discharge team](@northvale-home-first#cost-dm-team) and [buys care home beds as needed](@northvale-home-first#cost-dm-beds).
It would bring [delayed discharges down to about 90 a day](@northvale-home-first#ben-dm-delays), but it does nothing about admissions, and care home bed
prices are rising faster than any budget.

**[Hospital-led virtual wards](@northvale-home-first#opt-hospital-led)** run hospital at home from Northvale General. They are quick to start and clinically
familiar. But the [published evidence](@northvale-home-first#ev-evaluations) is weakest for exactly this model: a ward run from the hospital finds people
late. It also leaves social care, general practice and the home care market as they are.

**[Home First](@northvale-home-first#opt-home-first)** makes all five moves together. It is the only option that meets
[carers' need for support](@northvale-today#need-carer-support) and [Eastmoor's need for fair access](@northvale-today#need-fair-access).

## It pays back, but only if the beds it frees are closed

The [economic case](@northvale-home-first#case-economic) finds a benefit-cost ratio of 1.6 over ten years, against 0.9 for the hospital-led option. Most of
the cash comes from [emergency bed days avoided](@northvale-home-first#ben-bed-days), and that money is real only when
[Ward 22 and twenty step-down beds close](@northvale-home-first#ms-ward-22). Without the closures the ratio falls to 1.1.

## It fits within every limit, though one of them we do not control

### The one-off money fits the cap exactly, with its contingency

Home First needs 15 million pounds once, plus a [10 per cent contingency](@northvale-home-first#cont-general). That is the whole of the
[cap on one-off transition money](@northvale-home-first#con-transition-cap). The [digital set-up](@northvale-home-first#cost-hf-digital-capital) sits within its own
[cap on digital capital](@northvale-home-first#con-capital-cap), and [running costs must be met from savings by 2030/31](@northvale-home-first#con-recurrent-neutral).

### Nurses are the hardest limit, and they bind the hospital-led option too

We can [recruit at most 120 extra registered nurses in three years](@northvale-home-first#con-nurses). Both options that change how care is given need
them, so this limit is not a reason to prefer the hospital-led option. It is a reason to go wave by wave.

## How the figures are worked out {.working}

Each picture and answer above is drawn from one of these queries, run on the model when the page is made. Amounts are millions of pounds
at 2026/27 prices.

```sparql options-compared
SELECT ?row ?needs ?once ?yearly ?benefit WHERE {
  [] default:hasOption ?row .
  { SELECT ?row (COUNT(DISTINCT ?n) AS ?needs) WHERE { ?a a nv:meets ; gul:source ?row ; gul:target ?n } GROUP BY ?row }
  OPTIONAL { SELECT ?row (SUM(xsd:decimal(?v)) AS ?once) WHERE {
    ?row default:incurs ?c . ?c nv:amount ?v ; nv:basis "Once" } GROUP BY ?row }
  OPTIONAL { SELECT ?row (SUM(xsd:decimal(?v)) AS ?yearly) WHERE {
    ?row default:incurs ?c . ?c nv:amount ?v ; nv:basis "PerYear" } GROUP BY ?row }
  OPTIONAL { SELECT ?row (SUM(xsd:decimal(?v)) AS ?benefit) WHERE {
    ?row default:yields ?b . ?b nv:amount ?v } GROUP BY ?row }
} ORDER BY ?needs
```

```sparql yearly-position
SELECT ?option (?benefit - ?cost AS ?net) WHERE {
  [] default:hasOption ?o . ?o default:name ?option .
  { SELECT ?o (SUM(xsd:decimal(?v)) AS ?cost) WHERE {
    ?o default:incurs ?c . ?c nv:amount ?v ; nv:basis "PerYear" } GROUP BY ?o }
  { SELECT ?o (SUM(xsd:decimal(?v)) AS ?benefit) WHERE {
    ?o default:yields ?b . ?b nv:amount ?v } GROUP BY ?o }
} ORDER BY ?net
```

```sparql home-first-ledger
SELECT ?row ?group ?once ?yearly ?cash WHERE {
  { :opt-home-first default:incurs ?row . BIND("Costs" AS ?group) BIND("" AS ?cash) }
  UNION
  { :opt-home-first default:yields ?row . ?row nv:cash ?c . BIND("Benefits" AS ?group)
    BIND(IF(?c = "Cash", "cash", IF(?c = "PartCash", "60 per cent cash", "not cash")) AS ?cash) }
  ?row nv:amount ?v ; nv:basis ?b .
  BIND(IF(?b = "Once", ?v, "") AS ?once) BIND(IF(?b = "PerYear", ?v, "") AS ?yearly)
} ORDER BY DESC(?group) DESC(xsd:decimal(?v))
```

```sparql cash-resting-on-closure
SELECT ?benefit ?amount ?restsOnClosure WHERE {
  :opt-home-first default:yields ?b .
  ?b default:name ?benefit ; nv:amount ?amount ; nv:cash ?c . FILTER(?c != "NotCash")
  BIND(EXISTS { ?b default:evidencedBy :claim-beds-close } AS ?restsOnClosure)
} ORDER BY ?benefit
```

```sparql one-off-against-cap
SELECT ?needed ?cap WHERE {
  :con-transition-cap nv:amount ?cap .
  { SELECT (SUM(xsd:decimal(?v)) * 1.1 AS ?needed) WHERE {
    :opt-home-first default:incurs ?c . ?c nv:amount ?v ; nv:basis "Once" } }
}
```

```sparql options-the-nurse-limit-binds
SELECT ?option WHERE { ?o default:limitedBy :con-nurses . ?o default:name ?option } ORDER BY ?option
```
