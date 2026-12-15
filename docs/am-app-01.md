# AM Appendix 1. Concept-record samples

## 1-1 A Lisp-shaped storage example

Represent a concept as an association of named fields; parse names separately from the predicates they denote.

### 1-1.1 Representing composition

For f(x)=x+1 and g(x)=2x, f after g gives 2x+1. Keep the order in the record so swapping operands is visible.

### 1-1.2 Representing ordered sets

A sorted unique list can implement an ordered-set operation, but list order should not be confused with arbitrary input insertion order.

## 1-2 Cataloging discovered concepts

Record each generated concept’s parent expressions and evidence, not just its nickname; then duplicate outputs can be traced to independent candidates.

## 1-3 Searching for divisor records

Across 1–8 the counts are 1,2,2,3,2,4,2,4. On a strict running-record interpretation, 6 sets a record and 8 ties it; document the tie policy.

## Check your understanding

**Q:** Why record the construction recipe? **A:** It tells you whether an output was generated independently or merely renamed.
