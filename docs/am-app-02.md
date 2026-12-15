# AM Appendix 2. A heuristic inventory

## 2-1 Concept-wide rules

Start with rules applicable across categories, then keep typed exceptions local.

### 2-1.1 Working with arbitrary facets

If a facet is empty, schedule fill only if its schema admits meaningful values.

### 2-1.2 Working with sample cases

Include both ordinary and boundary examples; test the zero input when it is in scope.

### 2-1.3 Working with conjectures

Given a universal candidate, seek a falsifying instance before committing proof-search resources.

### 2-1.4 Working with analogies

Map operands and results before transferring a law from a familiar concept.

### 2-1.5 Working with abstraction links

If P implies Q, verify that P is the narrower predicate; a reverse link should require separate evidence.

### 2-1.6 Working with alternate views

When comparing residues, normalize integers before counting; do not confuse residue equivalence with integer identity.

### 2-1.7 Working with participation links

Use an existing operation that produces a target type to generate examples of that type.

### 2-1.8 Working with definitions

Guard against circular definitions by checking whether a newly added dependency reaches the concept being defined.

## 2-2 Rules for live candidates

Active concepts compete for work; decay a stale priority without deleting the archived evidence.

## 2-3 Rules for tests of membership

Try complementing a yes/no predicate only after its domain is explicit.

## 2-4 Rules for mappings

For an operation with two identically typed arguments, testing a diagonal input provides a cheap special case.

## 2-5 Rules for composite mappings

Check the inner output type against the outer input type, then attempt the reverse order separately.

## 2-6 Rules for inserting elements

Exercise insertion at the beginning, interior and end of a list; insertion into an empty list is its own boundary test.

## 2-7 Rules for merging repeated items

Coalescing adjacent equal entries converts [a,a,b,a] to [a,b,a]. A global deduplication rule instead produces [a,b].

## 2-8 Rules for standard forms

Normalizing a fraction by gcd is idempotent if signs are normalized as well. Test 2/−4 and −1/2 for the same result.

## 2-9 Rules for replacing a component

Replace every a with b only in the intended structure; test whether nested scopes or repeated occurrences alter the operation.

## 2-10 Rules for narrowing applicability

Restrict doubling to nonnegative inputs and track that the output also becomes nonnegative. Do not alter the original map elsewhere.

## 2-11 Rules for reverse mappings

Squaring over the integers is not injective; restricting to nonnegative values makes a reverse map possible on square outputs.

## 2-12 Rules for Boolean combinations

Construct P∧Q only over a common domain, then test boundary cases where exactly one operand holds.

## 2-13 Rules for compound objects

A structure can carry invariants beyond membership, such as a bound on repeated elements. Preserve those when editing part of it.

## 2-14 Rules where ordering matters

Compare [1,2] with [2,1] to catch an invalid claim that all permutations preserve an operation’s result.

## 2-15 Rules where order is immaterial

Permutation should not change an unordered object; randomize iteration order to check that an implementation genuinely respects this.

## 2-16 Rules where multiplicity matters

Multiset {a,a,b} differs from {a,b}. Test with duplicates before selecting an ordinary set representation.

## 2-17 Rules for ordinary sets

Union is idempotent; testing S∪S can reject an implementation that concatenates entries without removing duplicates.

## Check your understanding

**Q:** Why index heuristic rules by types? **A:** It reduces irrelevant checks without forcing the same priorities across structurally different concepts.
