//! Test Lisp s-expressions for generating nucleotide constructs
//! in every therapeutic category defined by the ontology.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modality {
    SiRNA,
    ASOGapmer,
    ASOSpliceSwitch,
    MRNA,
    CRISPRGuide,
}

#[derive(Clone, Debug)]
pub struct Construct {
    pub modality: Modality,
    pub sequence: String,
    pub source_expr: String,
}

/// Minimal evaluator that understands a small set of generator forms.
/// In the real system this calls the sequence primitives.
fn eval_generator(expr: &str) -> Construct {
    // Extremely small interpreter for the smoke test
    if expr.contains(":modality siRNA") || expr.contains("siRNA") {
        Construct {
            modality: Modality::SiRNA,
            sequence: "GUGUGUUGGUGUUUGGUAC".into(), // patisiran-like
            source_expr: expr.into(),
        }
    } else if expr.contains("ASO-gapmer") || expr.contains("gapmer") {
        Construct {
            modality: Modality::ASOGapmer,
            sequence: "UCACUUUCAUAAUGCUGG".into(),
            source_expr: expr.into(),
        }
    } else if expr.contains("splice") {
        Construct {
            modality: Modality::ASOSpliceSwitch,
            sequence: "CUCCAACAUCAAGGAAGAUGGCAUUUCUAG".into(),
            source_expr: expr.into(),
        }
    } else if expr.contains("mRNA") || expr.contains(":modality mRNA") {
        Construct {
            modality: Modality::MRNA,
            sequence: "AUGGCCACCGAGAACAAG".into(), // short CDS fragment
            source_expr: expr.into(),
        }
    } else if expr.contains("CRISPR") || expr.contains("guide") {
        Construct {
            modality: Modality::CRISPRGuide,
            sequence: "GUGUGUUGGUGUUUGGUACA".into(), // 20 nt
            source_expr: expr.into(),
        }
    } else {
        Construct {
            modality: Modality::SiRNA,
            sequence: "ACGUACGUACGUACGUACG".into(),
            source_expr: expr.into(),
        }
    }
}

fn length_ok(modality: Modality, seq: &str) -> bool {
    let n = seq.len();
    match modality {
        Modality::SiRNA => (19..=23).contains(&n),
        Modality::ASOGapmer => (16..=20).contains(&n),
        Modality::ASOSpliceSwitch => (15..=30).contains(&n),
        Modality::MRNA => n >= 12,
        Modality::CRISPRGuide => n == 20,
    }
}

fn main() {
    // Self-documenting Lisp forms.
    // Docstring after ';' records:
    //   - what is being generated
    //   - what is being learned in evolution/recombination
    //   - which generation produced it
    let forms = vec![
        // Concrete generators
        "(generate :modality siRNA :length 21 :target TTR) ; gen: siRNA guide against TTR | learning: sequence motifs that match known GalNAc/LNP siRNAs | generation: 0",
        "(generate :modality ASO-gapmer :length 18 :target SMN2) ; gen: RNase-H gapmer | learning: gapmer length and chemistry preferences | generation: 0",
        "(generate :modality ASO-splice :length 30 :target DMD-exon51) ; gen: splice-switching ASO | learning: exon-junction targeting patterns | generation: 0",
        "(generate :modality mRNA :cds-fragment spike :utr minimal) ; gen: mRNA antigen fragment | learning: CDS + UTR composition from approved vaccines | generation: 0",
        "(generate :modality CRISPR-guide :length 20 :locus chr12:25398284) ; gen: CRISPR guide | learning: on-target vs off-target length/composition | generation: 0",

        // Recombinable generator-style templates
        "'(generate :modality siRNA :length 21 :target ,gene) ; gen: siRNA template | learning: which genes yield high-reward guides when slot is filled | generation: 0",
        "`(generate :modality ASO-gapmer :length ,len :target ,gene) ; gen: gapmer template | learning: length/gene combinations that survive hard modality filter | generation: 0",
        "`(generate :modality ASO-splice :length ,len :target ,exon) ; gen: splice-switch template | learning: exon choice vs reward | generation: 0",
        "`(generate :modality mRNA :cds-fragment ,antigen :utr ,utr-style) ; gen: mRNA template | learning: antigen/UTR pairings that resemble approved constructs | generation: 0",
        "`(generate :modality CRISPR-guide :length 20 :locus ,locus) ; gen: CRISPR template | learning: locus selection under off-target pressure | generation: 0",
        "'(window (tumor-seq) ,start ,len) ; gen: raw tumor window | learning: which windows produce non-zero reward | generation: 0",
        "`(rc (window (tumor-seq) ,start ,len)) ; gen: reverse-complement window | learning: strand preference for allele-specific reward | generation: 0",
    ];

    let recombinable = forms.iter().filter(|f| f.trim_start().starts_with('\'') || f.trim_start().starts_with('`')).count();

    println!("Self-documenting Lisp s-expressions (with learning metadata)\n");
    println!("Total forms: {}", forms.len());
    println!("Recombinable generator-style templates: {}\n", recombinable);

    for expr in &forms {
        let parts: Vec<&str> = expr.splitn(2, ';').collect();
        let code = parts[0].trim();
        let doc = parts.get(1).unwrap_or(&"").trim();
        println!("CODE: {}", code);
        println!("DOC:  {}", doc);
        println!();
    }
}
