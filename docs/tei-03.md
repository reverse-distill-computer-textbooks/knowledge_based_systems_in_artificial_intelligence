# TEIRESIAS 3. Making reasoning inspectable

## 3-1 What explanation is for

A reviewer wants to know how an item reached a queue, not simply hear that the queue was correct. Answer with the observations and rule decisions from that run.

## 3-2 Assumptions behind the interface

An explanation system needs data it can inspect and a way to relate it to a question. Neither automatically follows from accurate predictions.

### 3-2.1 Two useful design commitments

Keep operative knowledge explicit enough to retrieve, and ground an explanation in specific recorded activity. A hard-coded score with no rule trace weakens both commitments.

### 3-2.2 From assumptions to a trace

Log goal, selected rule, and premise status at each step. For a return missing its catalog ID, that lets the interface distinguish a failed precondition from a skipped branch.

## 3-3 What makes an answer useful

Ask whether it reflects actual execution, selects relevant evidence, and lets the reviewer follow up. A faithful full dump can fail usability even if it passes fidelity.

## 3-4 Two directions through the reasoning

“Why ask for size?” follows the active subgoal back toward the routing task; “How did you choose the tray?” follows a conclusion toward its support. The same graph serves both questions.

## 3-5 A validation dialogue

A flat-cart route traces to width above a threshold and format “folio.” A reviewer verifies each measured value and rule separately; a good explanation can faithfully reveal a bad rule.

## 3-6 Deciding how much to show

Start with the shortest support that distinguishes the reported answer from its closest alternative. Expand shared subgoals only on request so a long dependency chain remains navigable.

## 3-7 Beyond a single immediate reason

If either format or a shelving exception independently supports a hold, present both proven supports when asked. Mark alternative paths that were merely possible, not executed.

## 3-8 When a tailored answer helps

For “what counts as oversized?” show the declared threshold and units rather than reciting the inference stack. Route a narrow class of well-defined questions to appropriate structured views.

## 3-9 What a trace cannot explain

Make unknown reasons visible. If the engine never recorded why one rule won a tie, its explanation tool must not improvise a justification.

### 3-9.1 Porting outside the rule framework

A spreadsheet formula or learned ranking needs different provenance primitives. Port the explanation contract first, not the original trace vocabulary.

### 3-9.2 A trace is not a theory of explanation

A maintainer wants the exact failing literal; a desk clerk may want one corrective action. A recorded trace doesn't choose which answer best serves either reader.

### 3-9.3 Control can hide in the interpreter

Two applicable rules may be evaluated in a fixed order defined outside the rule base. Instrument the scheduling decision before claiming the trace accounts for priorities.

### 3-9.4 Choosing a medium

Use a dependency diagram to reveal shared support for several outcomes, and a numbered list to show temporal order. Do not infer timing from a dependency edge.

## 3-10 Debugging with observed execution

A copy routed to repair should have been marked missing a cover. Find the first disagreement between expected and logged states, correct the responsible fact or rule, and rerun accepted examples too.

## 3-11 Explanation checklist

Before trusting a trace, check its inputs, rule version, unsupported premises, and unvisited branches. A coherent explanation is neither a correctness proof nor an exhaustive search log.

## Review Q&A

**Q.** What should an explanation say about an unvisited rule? **A.** Say it was not evaluated; do not infer that it failed.
