# DESIGN.md

High-level design for the Personalised-Medicine toolkit.

Primary users are AIs running in agentic mode. They emit Lisp generator expressions; a deterministic Rust layer evaluates those expressions against tumor genome views and produces scored nucleotide candidates.

## Core workflow

```mermaid
flowchart TD
    A[Agentic AI / LLM] -->|emits Lisp generator expression| B[Lisp Parser<br/>with quoting reader macros]
    B --> C[PrimitiveEvaluator]
    C --> D[Sequence Primitives<br/>window · reverse-complement<br/>tumor-seq · generate]
    D --> E[Candidate<br/>sequence + modality + source expression]
    E --> F[Scoring / Fitness]
    F --> G[Ranked outputs<br/>FASTA · TSV]
    F -.-> H[Shared repertoire pool<br/>Pareto front]
```

## Data flow (tumor region → candidate)

```mermaid
flowchart LR
    subgraph Input
        WT[Wild-type sequence]
        VAR[Variants]
    end
    WT --> TR[TumorRegion]
    VAR --> TR
    TR -->|tumor-seq| TS[Tumor sequence]
    TS -->|window / generate / rc| CAND[Candidate]
    EXPR[Lisp expression] --> CAND
    CAND --> SCORE[Objective scores]
```

## Expression lifecycle

```mermaid
sequenceDiagram
    participant Agent as Agentic AI
    participant Parser as Lisp Parser
    participant Eval as PrimitiveEvaluator
    participant Prim as Sequence Primitives
    participant Out as Output Writers

    Agent->>Parser: Lisp form (plain, quoted, or quasiquoted)
    Parser->>Eval: LispForm AST
    Eval->>Prim: calls (window, reverse-complement, tumor-seq, generate, …)
    Prim-->>Eval: Sequence fragments
    Eval-->>Agent: Candidates + source expression provenance
    Eval->>Out: ranked FASTA / TSV
```

## Key design choices

- **Homoiconic generators** — Lisp s-expressions are both code and data. Agents can recombine, quote, or template them. The evaluator stays small and deterministic.
- **Rust owns the nucleotides** — packing, windowing, reverse-complement, variant application, and scoring live in Rust for correctness and speed.
- **Provenance first** — every Candidate carries the expression that produced it. This is required for later shared-pool / clonal-selection style recombination.
- **Pluggable scoring** — current smoke tests use simple on-target + allele-specificity + GC. The interface is ready for multi-objective fitness (off-target risk, developmental fit, delivery properties, etc.).
- **Agent scale** — the design assumes many agents can emit expressions in parallel; the evaluator and scoring are pure functions of (expression, tumor region).

## Planned extensions (not yet implemented)

- Streaming VCF / FASTA loaders for whole-genome and tumor-genome data (see `loaders/`)
- Shared-pool data model and Pareto-front maintenance across agents
- Richer primitive set (k-mer features, LLM embeddings, CRISPR off-target predictors)
- Output writers for standard therapeutic formats
