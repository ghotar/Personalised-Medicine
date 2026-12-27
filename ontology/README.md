# Genomic Ontology (AI-oriented)

Dense, relation-rich ontology intended for agentic AIs that emit Lisp generators. Humans may find it gnarly; the structure is optimized for programmatic traversal, type-checking of expressions, and multi-hop reasoning over tumor genomes.

## Namespaces

- `genome:` sequence, coordinate, variant
- `anno:` gene, transcript, feature
- `tumor:` somatic context, allele
- `ther:` therapeutic construct
- `chem:` chemical modification
- `deliv:` delivery system
- `fit:` fitness / reward signal

## Core classes and attributes

```text
genome:Sequence
  genome:bases : string (ACGTU)
  genome:length : int
  genome:gc : float
  genome:reverse_complement → genome:Sequence

genome:Locus
  genome:chrom : string
  genome:start : int (1-based)
  genome:end : int
  genome:strand : + | -
  genome:has_sequence → genome:Sequence
  genome:overlaps → genome:Locus

genome:Variant
  genome:pos : int
  genome:ref : string
  genome:alt : string
  genome:type : SNV | indel | CNV | SV
  genome:allele_freq : float
  genome:in_locus → genome:Locus

anno:Gene
  anno:symbol : string
  anno:ensembl_id : string
  anno:locus → genome:Locus
  anno:has_transcript → anno:Transcript
  anno:biotype : protein_coding | lncRNA | ...

anno:Transcript
  anno:id : string
  anno:gene → anno:Gene
  anno:cds → genome:Sequence
  anno:utr5 → genome:Sequence
  anno:utr3 → genome:Sequence
  anno:exons → list[anno:Exon]
  anno:canonical : bool

tumor:TumorContext
  tumor:patient_id : string
  tumor:sample_id : string
  tumor:has_somatic_variant → genome:Variant
  tumor:purity : float
  tumor:allele_specific_sequence(genome:Locus) → genome:Sequence

ther:Construct
  ther:modality : siRNA | ASO_gapmer | ASO_splice | mRNA | CRISPR_guide
  ther:sequence → genome:Sequence
  ther:target → anno:Transcript | genome:Locus
  ther:source_expr : string          ; the Lisp form
  ther:chemistry → chem:ModificationSet
  ther:delivery → deliv:System
  ther:reward → fit:Reward

chem:ModificationSet
  chem:backbone : PO | PS | PMO
  chem:sugar : 2'-OMe | 2'-F | 2'-MOE | LNA | unmodified
  chem:base : m1Ψ | 5-MeC | ...
  chem:conjugate : GalNAc | lipid | none

deliv:System
  deliv:type : LNP | GalNAc | naked | electroporation
  deliv:route : IM | IV | SC | IT | local
  deliv:lipid_ionizable : string     ; SM-102, ALC-0315, ...

fit:Reward
  fit:known_similarity : float       ; from known_therapeutics
  fit:on_target : float
  fit:allele_specificity : float
  fit:off_target_risk : float
  fit:composite : float
```

## Relations agents must respect when emitting Lisp

- `(tumor-seq locus)` yields `genome:Sequence` under `tumor:TumorContext`
- `(window seq start len)` yields `genome:Sequence` with length constraint
- `(generate :modality siRNA :length 21)` yields `ther:Construct`
- `(quote ...)` / `` ` `` / `,` preserve structure for later recombination
- Every `ther:Construct` must carry `ther:source_expr`
- Reward is computed by composing `fit:known_similarity` with on-target and allele-specificity

## Piping graph (for small Rust programs)

```text
VCF/FASTA loader
  → tumor:TumorContext
    → (tumor-seq) → genome:Sequence
      → (window | generate | reverse-complement)
        → ther:Construct
          → fit:Reward (known_therapeutics + local scores)
            → shared pool / Pareto
```

## Constraints an AI can check before emitting

- siRNA length ∈ [19,23]
- ASO gapmer length ∈ [16,20]
- CRISPR guide length = 20
- mRNA must contain CDS + at least one UTR fragment in the prototype
- GalNAc delivery implies liver-expressed target
- LNP delivery is modality-agnostic but preferred for mRNA and early siRNA

This ontology is deliberately dense so an agent can walk multi-hop paths (variant → allele-specific sequence → window → construct → chemistry → delivery → reward) and emit only well-typed Lisp.
