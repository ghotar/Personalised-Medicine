# Personalised-Medicine

Modern Genetic Programming tools in Rust for personalised medicine.

**Primary users are AIs running in agentic mode** that emit Lisp generator expressions. These expressions are evaluated by a Rust primitive layer against tumor genome views to design therapeutic nucleotides (siRNA, ASO, mRNA fragments).

## Architecture (pinned)

```text
LLM / agentic AI
  emits Lisp generator expressions
  (plain forms, quoted templates, quasiquoted parameterized generators)
        ↓
Rust parser (with quoting reader macros) + PrimitiveEvaluator
  calls sequence primitives (window, reverse-complement, variant-aware tumor sequence, …)
  produces Candidate sequences (with expression provenance)
        ↓
Scoring / multi-objective fitness / shared pool / FASTA & TSV writers
```

## Current contents

- `e2e-smoke/` — End-to-end smoke test: Lisp parser + quoting + evaluator + sequence primitives + scoring. Runs on KRAS G12D and TP53 R175H excerpts.
- `smoke-test/` — Earlier primitives smoke test comparing generated guides against known therapeutic-style sequences.
- Example FASTA outputs from the smoke runs.

## Design notes

- Homoiconic Lisp s-expressions as the evolvable representation (classic GP lineage, updated for agentic LLMs).
- Rust owns correctness, packing, and performance of nucleotide operations.
- Agents evolve or recombine the generator expressions; the evaluator stays deterministic and fast.
- Provenance: every candidate carries the Lisp form that produced it (ready for a shared repertoire pool).

## Status

Early smoke-test stage. Core path works:

```text
(generate :length 21)  →  perfect on-target, allele-specific 21-nt guides
'(quoted template)     →  preserved for later recombination
```

## License

MIT
