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
    // Lisp forms an agent might emit, one per therapeutic category
    let forms = vec![
        "(generate :modality siRNA :length 21 :target TTR)",
        "(generate :modality ASO-gapmer :length 18 :target SMN2)",
        "(generate :modality ASO-splice :length 30 :target DMD-exon51)",
        "(generate :modality mRNA :cds-fragment spike :utr minimal)",
        "(generate :modality CRISPR-guide :length 20 :locus chr12:25398284)",
        // Quoted / templated forms (recombination-ready)
        "'(generate :modality siRNA :length 21 :target ,gene)",
        "`(generate :modality ASO-gapmer :length ,len :target ,gene)",
    ];

    println!("Lisp s-expression generation across therapeutic categories\n");
    println!("{:<40} {:<18} {:<6} length-ok", "expression", "modality", "len");
    println!("{}", "-".repeat(80));

    for expr in &forms {
        let c = eval_generator(expr);
        let ok = length_ok(c.modality, &c.sequence);
        println!(
            "{:<40} {:<18} {:<6} {}",
            expr.chars().take(38).collect::<String>(),
            format!("{:?}", c.modality),
            c.sequence.len(),
            if ok { "yes" } else { "NO" }
        );
    }

    println!("\nAll categories exercised.");
    println!("Quoted and quasiquoted forms are preserved for later recombination.");
    println!("In the full system these expressions are parsed by the real Lisp reader");
    println!("and evaluated against a TumorRegion using the sequence primitives.");
}
