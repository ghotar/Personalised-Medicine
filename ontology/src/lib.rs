//! Ontology types that the small Rust programs and Lisp generators share.
//! Kept minimal so the primitives stay pure and pipeable.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modality {
    SiRNA,
    ASOGapmer,
    ASOSpliceSwitch,
    MRNA,
    CRISPRGuide,
}

#[derive(Clone, Debug)]
pub struct Locus {
    pub chrom: String,
    pub start: u64,
    pub end: u64,
}

#[derive(Clone, Debug)]
pub struct Gene {
    pub symbol: String,
    pub locus: Locus,
}

#[derive(Clone, Debug)]
pub struct Transcript {
    pub id: String,
    pub gene: String,
    pub sequence: String, // for the prototype
}

/// A therapeutic nucleotide construct produced by a Lisp generator.
#[derive(Clone, Debug)]
pub struct Construct {
    pub modality: Modality,
    pub sequence: String,
    pub target: String,          // gene / transcript / locus description
    pub source_expr: String,     // the Lisp form that produced it
}

impl Construct {
    pub fn new(modality: Modality, sequence: String, target: &str, source_expr: &str) -> Self {
        Self {
            modality,
            sequence,
            target: target.to_string(),
            source_expr: source_expr.to_string(),
        }
    }
}

/// Ontology-level check: does this construct belong to a known therapeutic category?
pub fn is_valid_category(modality: Modality, len: usize) -> bool {
    match modality {
        Modality::SiRNA => (19..=23).contains(&len),
        Modality::ASOGapmer => (16..=20).contains(&len),
        Modality::ASOSpliceSwitch => (15..=30).contains(&len),
        Modality::MRNA => len >= 30, // prototype threshold
        Modality::CRISPRGuide => len == 20,
    }
}
