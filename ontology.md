# ontology.md

AI-oriented genomic ontology for the Personalised-Medicine toolkit.

Agents emit Lisp generator expressions. This ontology defines the types, relations, and constraints those expressions must respect. It is deliberately dense so an agent can perform multi-hop reasoning and emit only well-typed forms.

## Namespaces

| Prefix   | Domain                                      |
|----------|---------------------------------------------|
| `genome:`| Sequence, coordinate, variant               |
| `anno:`  | Gene, transcript, exon, feature             |
| `tumor:` | Somatic context, allele-specific sequence   |
| `ther:`  | Therapeutic nucleotide construct            |
| `chem:`  | Chemical modification                       |
| `deliv:` | Delivery system                             |
| `fit:`   | Fitness / reward signal                     |

## Core classes

### genome:Sequence
- `genome:bases` : string (ACGTU)
- `genome:length` : int
- `genome:gc` : float
- `genome:reverse_complement` → genome:Sequence

### genome:Locus
- `genome:chrom` : string
- `genome:start` : int (1-based)
- `genome:end` : int
- `genome:strand` : + | -
- `genome:has_sequence` → genome:Sequence
- `genome:overlaps` → genome:Locus

### genome:Variant
- `genome:pos` : int
- `genome:ref` : string
- `genome:alt` : string
- `genome:type` : SNV | indel | CNV | SV
- `genome:allele_freq` : float
- `genome:in_locus` → genome:Locus

### anno:Gene
- `anno:symbol` : string
- `anno:ensembl_id` : string
- `anno:locus` → genome:Locus
- `anno:has_transcript` → anno:Transcript
- `anno:biotype` : protein_coding | lncRNA | ...

### anno:Transcript
- `anno:id` : string
- `anno:gene` → anno:Gene
- `anno:cds` → genome:Sequence
- `anno:utr5` → genome:Sequence
- `anno:utr3` → genome:Sequence
- `anno:exons` → list[anno:Exon]
- `anno:canonical` : bool

### tumor:TumorContext
- `tumor:patient_id` : string
- `tumor:sample_id` : string
- `tumor:has_somatic_variant` → genome:Variant
- `tumor:purity` : float
- `tumor:allele_specific_sequence(genome:Locus)` → genome:Sequence

### ther:Construct
- `ther:modality` : siRNA | ASO_gapmer | ASO_splice | mRNA | CRISPR_guide
- `ther:sequence` → genome:Sequence
- `ther:target` → anno:Transcript | genome:Locus
- `ther:source_expr` : string          ; full Lisp form (explainability)
- `ther:chemistry` → chem:ModificationSet
- `ther:delivery` → deliv:System
- `ther:reward` → fit:Reward

### chem:ModificationSet
- `chem:backbone` : PO | PS | PMO
- `chem:sugar` : 2'-OMe | 2'-F | 2'-MOE | LNA | unmodified
- `chem:base` : m1Ψ | 5-MeC | ...
- `chem:conjugate` : GalNAc | lipid | none

### deliv:System
- `deliv:type` : LNP | GalNAc | naked | electroporation
- `deliv:route` : IM | IV | SC | IT | local
- `deliv:lipid_ionizable` : string     ; SM-102, ALC-0315, ...

### fit:Reward
- `fit:known_similarity` : float       ; hard-filtered by modality
- `fit:on_target` : float
- `fit:allele_specificity` : float     ; tumor vs wild-type
- `fit:off_target_risk` : float
- `fit:composite` : float

## Relations agents must respect

- `(tumor-seq locus)` yields `genome:Sequence` under `tumor:TumorContext`
- `(window seq start len)` yields `genome:Sequence`
- `(generate :modality M :length N)` yields `ther:Construct`
- `(quote ...)` / quasiquote / unquote preserve structure for recombination
- Every `ther:Construct` carries `ther:source_expr`
- Wrong modality → `fit:known_similarity` = 0 (hard filter)
- Reward considers both tumor and wild-type alleles
- Zero candidates or invalid window → zero reward (learning signal)
- Primitives may write to the shared pool as a side effect

## Length constraints

| Modality          | Allowed length |
|-------------------|----------------|
| siRNA             | 19–23 nt       |
| ASO gapmer        | 16–20 nt       |
| ASO splice-switch | 15–30 nt       |
| CRISPR guide      | 20 nt          |
| mRNA (prototype)  | ≥ 30 nt        |

## Piping graph

```text
VCF/FASTA loader
  → tumor:TumorContext
    → (tumor-seq) → genome:Sequence
      → (window | generate | reverse-complement)
        → ther:Construct (with source_expr)
          → fit:Reward (known_therapeutics + allele scores)
            → shared pool (provenance preserved)
```

## Design decisions (locked)

- Explainability first: full Lisp provenance on every construct
- Hard modality filter
- Score against both tumor and wild-type alleles
- Reward function may observe held-out known therapeutics
- Primitives may write to shared pool
- Failure yields zero reward for the agent to learn from
