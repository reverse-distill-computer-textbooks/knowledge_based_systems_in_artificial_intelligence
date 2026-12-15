# Start here

AM searches for mathematical ideas worth testing. TEIRESIAS helps inspect and refine knowledge that a reasoning system already uses. Both need explicit information about where to look next, but neither a promising candidate nor a plausible rule edit establishes correctness.

[Chapter index](../CHAPTERS.md) · [Exact print contents](https://external.dandelon.com/download/attachments/dandelon/ids/DE004E5356E4612C0A426C12579F90029B914.pdf) · [Cross-part review](review.md)

![Search and revision each have a separate check](../diagrams/two-loops.svg)

## Conjecture lab

Generate small mathematical candidate properties and test them on a finite domain. A counterexample is decisive for a universal claim; a finite pass is not. [Python](../examples/python/conjecture.py) · [Rust](../examples/rust/conjecture.rs)

## Refinement lab

Check a proposed rule revision against explicit examples and preserve the evidence for why the decision changed. [Python](../examples/python/refinement.py) · [Rust](../examples/rust/refinement.rs)

[Run both labs](../labs/README.md). Begin with [AM](am-01.md) or [TEIRESIAS](tei-01.md).
