# AM Appendix 3. Analyzing a run trace

The print TOC gives this appendix no internal section identifiers. This companion uses a new trace rather than reproducing the original.

| Step | Candidate or observation | Next move |
| --- | --- | --- |
| 1 | Form the squares of 0–4 | Classify outputs modulo 4 |
| 2 | Observe only residues 0 and 1 | Try adversarial inputs or propose a proof |
| 3 | Split inputs into even and odd | Simplify each symbolic square |
| 4 | Both cases match the prediction | Upgrade the claim from conjecture to justified |

A trace should say what made a task eligible and why it was selected. Add a deliberately wrong conjecture, such as “all squares are 0 modulo 4,” and verify that the trace reports the counterexample 1 rather than merely suppressing that branch.

**Q:** Is recording the winning path enough for evaluation? **A:** No. Record abandoned jobs and budgets too; otherwise it is impossible to tell how much work the success took.
