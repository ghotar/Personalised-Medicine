# loaders

Streaming FASTA and VCF readers for tumor-genome and whole-genome data.

## Purpose

Provide memory-bounded, incremental access to large sequence and variant files so that downstream TumorRegion construction and candidate generation can operate on whole genomes without loading everything into RAM.

## Quick start

```bash
cd loaders
cargo test          # runs unit tests on in-memory FASTA / VCF snippets
cargo run           # prints readiness message
```

## Usage

```rust
use loaders::{FastaReader, VcfReader};

// Stream FASTA records
let mut fasta = FastaReader::from_path("tumor.fa")?;
for rec in fasta {
    let rec = rec?;
    println!("{}: {} bp", rec.id, rec.sequence.len());
    // construct Sequence / TumorRegion windows here
}

// Stream VCF variants
let mut vcf = VcfReader::from_path("tumor.vcf")?;
for var in vcf {
    let var = var?;
    println!("{}:{} {}>{}", var.chrom, var.pos, var.ref_bases, var.alt_bases);
    // apply to a reference window to build a TumorRegion
}
```

## Current scope

- FASTA: multi-line sequences, header parsing (id + description)
- VCF: skips `##` and `#` header lines, extracts CHROM/POS/REF/ALT/QUAL/FILTER/INFO
- Iterator-based; caller controls buffering and windowing
- No external dependencies (standard library only)

## Next steps

- Coordinate-aware windowing that joins FASTA reference slices with VCF variants to emit `TumorRegion`s
- Optional noodles integration for compressed / indexed formats (bgzip, CSI, tabix)
- Support for multi-allelic ALT fields and genotype columns when needed
