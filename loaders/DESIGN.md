# DESIGN.md — Streaming Loaders

## Goal

Allow the agentic pipeline to consume whole-genome or tumor-genome FASTA and VCF files without materializing the entire dataset in memory.

## Architecture

```mermaid
flowchart LR
    FA[FASTA file] --> FR[FastaReader<br/>Iterator]
    VC[VCF file] --> VR[VcfReader<br/>Iterator]
    FR --> WIN[Window / Slice]
    VR --> WIN
    WIN --> TR[TumorRegion<br/>wild-type + variants]
    TR --> EVAL[PrimitiveEvaluator]
```

## Data flow

1. **FastaReader** yields `FastaRecord` (id, description, sequence string) one at a time.
2. **VcfReader** yields `VcfVariant` (chrom, pos, ref, alt, …) one at a time, skipping headers.
3. A higher-level coordinator (not yet implemented) holds a sliding window over the reference sequence and applies overlapping variants to produce `TumorRegion` objects.
4. Those regions are handed to the existing Lisp evaluator and scoring path.

## Design choices

- **Iterator trait** — callers decide how far to consume and when to drop records. No forced buffering of the whole file.
- **Standard library only** — keeps the smoke-test and early prototype free of external crates. noodles (or similar) can be added later for bgzip/index support.
- **Minimal VCF model** — only the columns required for tumor-sequence construction. Genotype and multi-allelic handling can be extended when needed.
- **Separation of concerns** — loaders produce raw records; TumorRegion assembly and Lisp evaluation stay in their own modules.

## Integration points

- `FastaRecord.sequence` → `Sequence::from_str` (existing primitive)
- `VcfVariant` (pos, alt) → `Variant { offset, alt }` after coordinate translation into a window
- Resulting `TumorRegion` is already understood by `PrimitiveEvaluator`

## Planned extensions

- Indexed access (tabix / CSI) so agents can request only the chromosomes or loci of interest
- Streaming construction of `TumorRegion` windows of configurable size
- Parallel readers for multi-sample VCFs
