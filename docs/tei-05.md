# TEIRESIAS 5. Introduction to knowledge revision

Study topics follow the 1982 print section IDs. Examples concern a fictional library sorter.

## 5-1 Maintenance as an inference task

Given a correct engine and an incorrect shelf decision, first look for the absent or misleading rule rather than changing search globally.

## 5-2 Tracing an unexpected recommendation

Replay why the sorter chose the general shelf, then find the first point where the expected flat-storage condition was lost.

## 5-3 Models of recurring rule shapes

A rule model describes recurring combinations of premises and conclusions, not a particular conclusion about a volume.

### 5-3.1 Recognizing structure with a model

As a geometric template narrows the search for corners, a rule template narrows interpretation of an unfamiliar condition. It does not make every corner match.

### 5-3.2 What a rule model describes

A routing model relates a condition family to an outcome family; bindings turn that abstraction into one proposed rule.

### 5-3.3 One concrete model

An item property and a destination capability belong together: oversized and wide-cart are a plausible pair if the task is routing by fit.

### 5-3.4 Learning a category of rules

Group three fit-based rules together so a fourth can share their structure without repeating their particular dimensions.

### 5-3.5 Consequences of a proposed category

Adding a model changes what revisions are offered. Compare feedback before installing a model that conflates suitability and priority.

### 5-3.6 How models support revision

Use a rule shape to constrain candidate premises and flag missing slots, while retaining a path for exceptions that do not fit.

## 5-4 A correction from trace to replay

Freeze the initial observations, draft a revision and rerun on the same fixture before broadening the test set.

### 5-4.1 Find the first wrong step

A failed conclusion could come from a false premise or a rule that never existed. Inspect eligible but unfired alternatives in addition to the successful path.

### 5-4.2 Interpret a proposed edit

When a librarian says “large ones go on the bottom,” ask whether large refers to height or breadth before translating it into predicates.

### 5-4.3 Verify interpretation

Read back the inferred rule on a borderline example; agreement with the English phrasing alone is weaker than agreement on a case.

### 5-4.4 Offer a better fit when warranted

If the supplied phrase matches two rule shapes, present both plausible outcomes instead of silently repairing it.

### 5-4.5 Check boundary cases before acceptance

Test tall-and-thin and short-and-wide volumes before approving a change that affects oversized items.

### 5-4.6 Record edit provenance

Save previous rule, new rule, fixture and revision reason under one version id so the decision is reversible.

### 5-4.7 Replay the session

Run the original item again with the same observations and distinguish corrected output from side effects on the second test item.

## 5-5 Other applications of rule models

A catalogue of rule models can guide acquisition and coverage reviews, but its silence may reflect an incomplete catalogue.

### 5-5.1 Summarize what is represented

Count rules by fit, fragility and availability rather than by line count so reviewers can inspect real areas of competence.

### 5-5.2 Identify gaps without asserting falsehood

No rule handles unusually shaped crates. Mark that as unrepresented, not proof that all shaped crates should be rejected.

## 5-6 Individual working perspectives

Keep a specialist's staging preferences separate from shared dimensions: two shifts may use different carts without disagreeing about fit.

## 5-7 Recognition and formation of models

Matching to a category and creating a new category are distinguishable operations with different validation needs.

### 5-7.1 Interpret through an existing model

A fit rule can suggest that “width” plays the limiting-dimension role, but ask for confirmation if the item is reoriented.

### 5-7.2 Form a new reusable category

After seeing several fragile-item rules, abstract a handling-capability family only if it predicts which new rules belong.

## 5-8 Assumptions and boundaries

Find out whether the editor assumes experts can explain a correction in the available vocabulary. Mark ambiguous feedback rather than forcing it to fit.

## 5-9 Open design issues

Triage revision costs separately from representational gaps: a smoother editor cannot express a relation missing from the rule language.

### 5-9.1 Local improvements

A clearer comparison between old and new cart assignments can reduce clerical errors without changing inference.

### 5-9.2 Broader unresolved work

If rule models themselves drift, track when a new abstraction replaces an earlier one rather than equating model learning with rule entry.

## 5-10 Takeaway for maintenance

An edit is ready when its intent, structural interpretation and replay outcome agree. Keep counterexamples as regression fixtures.

## Review Q&A

**How can a valid edit still harm the system?** It can fix the current trace while changing earlier successful decisions. Replay the original case and neighboring counterexamples.
