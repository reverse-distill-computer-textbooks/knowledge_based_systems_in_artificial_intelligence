# TEIRESIAS 7. Representing strategies

Study topics follow the 1982 print section IDs. Examples concern a fictional library sorter.

## 7-1 Move from inference to strategy

Knowing a rule for assigning a book does not tell the system whether to ask about size or fragility first.

## 7-2 Make control choices inspectable

Represent priority as data and show the active reason for that priority in the trace.

## 7-3 Define the role of strategy

A strategy narrows which actions to consider before drawing a domain conclusion.

### 7-3.1 Tackle problems with incomplete structure

For an unfamiliar shipment, there may be no fixed procedure; choose a question that splits a plausible set of explanations.

### 7-3.2 Identify a strategic choice

Preferring low-effort measurements first changes the route to a decision, not the fit threshold.

### 7-3.3 Keep knowledge levels visible

A domain rule yields a shelf suggestion; a strategy orders such rules; a policy can choose between ordering strategies.

### 7-3.4 Choose useful control vocabulary

Use explicit verbs such as defer, prefer, and exclude. “Prefer” must not hide that alternatives remain available.

## 7-4 Encode strategies as meta-rules

A rule over rules can activate a group by shared characteristics rather than by listing their IDs.

### 7-4.1 Separate control conditions from actions

If the item is unusually shaped, prioritize dimensional rules: one clause tests context, the other changes the agenda.

### 7-4.2 Explain the effect of a meta-rule

Show the agenda before and after applying the preference to make its influence measurable.

### 7-4.3 Compare strategic representations

A priority table is simple for stable lists; semantic labels adapt better when new related rules are added.

### 7-4.4 Address interactions between controls

If two preferences form a cycle, use an explicit tie policy and log it; dependence on insertion order can be hard to debug.

### 7-4.5 Use explicit control in explanation and acquisition

Explain why the system asked about width before checking availability. Let an editor revise that preference without editing fit logic.

### 7-4.6 Recognize limits of the implementation

Tests of one priority policy do not establish that longer chains of meta-level reasoning remain tractable or interpretable.

## 7-5 Consider wider implications

Choosing rules by characteristics is reusable, but only if the characteristics are defined sharply enough to support predictable selection.

### 7-5.1 Name a rule or describe a set of rules

Invoking rule R12 pins one implementation; invoking all fit checks intentionally includes future additions.

### 7-5.2 External labels versus rule content

A tag may be cheap to index yet stale. Matching the rule structure can be exact for a limited language but costlier.

### 7-5.3 Select by content deliberately

A strategy seeking rules that read width can discover a newly installed dimensions rule without manually refreshing a named list.

### 7-5.4 Notice content matching limits

Rules that hide a width test in a helper may evade a shallow match. Write down the matching boundary and test examples on both sides.

### 7-5.5 Choose operating regimes

Use a fast route for labelled standard packages and a broader inquiry for incomplete records. Record the switch rather than silently changing behavior.

### 7-5.6 Review the control tradeoff

Compare maintainability and selection precision, not just runtime, when substituting a semantic matcher for named references.

## 7-6 Classify the kinds of knowledge involved

Describe a selection rule along multiple axes; a specific rule can still be highly explicit.

### 7-6.1 Measure scope of application

A width-first policy for one station is narrower than a policy for the entire sorting line.

### 7-6.2 Expose implicit assumptions

An ordering implied by code placement is harder to inspect than a declared preference with a recorded reason.

### 7-6.3 Decide where knowledge lives

Store preferences beside the rules if they are local, and in a shared module if they intentionally govern multiple catalogs.

### 7-6.4 Distinguish character from location

A condition can be declarative even when an interpreter uses it procedurally to alter evaluation order.

## 7-7 Identify formalism limits

Adding a control layer makes some choices easier to inspect but raises questions about its own cost and correctness.

### 7-7.1 Keep program organization comprehensible

Separate rule logic and meta-logic modules, with a small interface for rule tags and candidate lists.

### 7-7.2 Account for authoring difficulty

Ask a reviewer to predict behavior when policies interact. If they cannot, a stronger syntax alone will not solve the problem.

### 7-7.3 Track dynamically introduced rules

Validate generated rules against the same vocabulary and trace policies as hand-written ones before making them eligible.

### 7-7.4 Measure the overhead

Compare extra candidate filtering work with saved evaluations. A strategy that reduces search can still lose overall on easy inputs.

## 7-8 Summarize the design lesson

Make control a first-class test target: preserving answers does not ensure preserving the trace, latency or questions asked.

## Review Q&A

**Will changing an agenda necessarily change the eventual answer?** Not when every relevant positive rule still receives fair consideration to closure; bounded or first-match evaluation can behave differently.
