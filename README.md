# Personalised-Medicine

Rust toolkit for generating therapeutic nucleotide candidates (siRNA, ASO, mRNA fragments) from tumor genome data.

**Intended audiences**
- Software engineers building or extending the genetic-programming / agentic pipeline
- Pharmaceutical scientists who need to understand what the system produces and how to interpret the outputs

## What it does

Given a tumor region (wild-type sequence + variants), the system evaluates Lisp generator expressions and produces ranked nucleotide candidates. Each candidate carries the expression that created it, so the generation process remains fully traceable.

Current smoke-test path:
1. Load a short tumor excerpt (KRAS G12D, TP53 R175H, BRAF V600E).
2. Evaluate generator expressions such as `(generate :length 21)` or quoted templates.
3. Score candidates for on-target match, allele specificity, and simple sequence properties.
4. Emit ranked FASTA / TSV for review.

## Quick start (engineers)

```bash
# End-to-end smoke test (Lisp parser + evaluator + primitives)
cd e2e-smoke
cargo run

# Earlier primitives smoke test (includes known-therapeutic comparison)
cd smoke-test
cargo run
```

## Layout

| Path | Purpose |
|------|---------|
| `e2e-smoke/` | Current end-to-end path: parser (with quoting), PrimitiveEvaluator, sequence primitives, scoring |
| `smoke-test/` | Earlier self-contained primitives + comparison against known therapeutic-style sequences |
| `known_therapeutics/` | Public sequences of FDA-authorized therapies used as RL / fitness signal |

## Status

Early smoke-test stage. The core path (parse → evaluate → candidate → score) is working on short excerpts. Full-genome VCF/FASTA loading, multi-objective Pareto maintenance, and distributed agent coordination are planned next.

## License

MIT
