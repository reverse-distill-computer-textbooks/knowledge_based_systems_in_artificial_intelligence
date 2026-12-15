# TEIRESIAS 2. The rule system underneath

## 2-1 The layers below the dialogue

Trace an output from its goal to its rule and then to its observations; the same trace gives the maintainer a starting point without teaching the system a new sorting rule.

## 2-2 Consultation programs

A sorter can ask for a spine label when no record identifies its format. The interaction is useful because the next question depends on the active goal rather than following a universal questionnaire.

### 2-2.1 The historical host system

TEIRESIAS was developed around an existing consultation architecture. To see the distinction without reproducing its application, imagine two independent programs: one routes library returns, the other helps inspect and revise the routing rules.

## 2-3 Organization of the companion

Keep the decision engine, rule store, and editing interface separate. A draft rule should be inspectable and testable without entering the live policy.

### 2-3.1 How domain rules are stored

Index rules by the conclusions they support. Rules for deciding a cart needn't be scanned when the current goal is deciding whether an accession code exists.

### 2-3.2 How goals drive inference

To prove “eligible for flat cart,” request candidate supports and evaluate each premise. Some premises become subgoals; an unanswered dimension is not a negative dimension fact.

### 2-3.3 Engine reuse and its limits

Swap the sorting vocabulary for connector-test facts and reuse traversal. A domain where the result depends on concurrent events might still require a different inference model.

## 2-4 Executable condition–conclusion units

A rule can link an oversized and undamaged return to a flat cart. Compare its named findings with a long procedure that buries the same distinction in several branches.

### 2-4.1 What a production looks like

Match conditions against working facts and derive a consequent or make an explicitly authorized state change. Specify which kind of conclusion a rule has; repeatable inference and irreversible action behave differently.

### 2-4.2 What the rule representation commits to

Putting separate premises in a conjunction makes each inspectable, but does not say why those observations are relevant. Add a rationale explicitly when explanation needs it.

### 2-4.3 How the representation shapes the rule base

Splitting one policy into size and material rules may duplicate premises but lets each rationale be tested independently. Watch for shared literals whose edit must be coordinated.

### 2-4.4 Rules as a language for experts

A typed rule for an item format is easier to review than an arbitrary object mutation. Keep purpose-specific terms close to domain usage and define their precise meanings.

## 2-5 Different kinds of knowledge

“The item is oversized” is a fact; “oversized items go on flat carts” is a rule; “prefer checking size rules before cart capacity” is control knowledge. Test and explain the three independently.

## Review Q&A

**Q.** Can a new vocabulary alone make a rule engine suitable for any problem? **A.** No. A new domain can require time, persistence, or conflict semantics unavailable in the original engine.
