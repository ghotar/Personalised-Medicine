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
    // Each form carries an inline comment describing intent, modality, and constraints.
    // Quoted / quasiquoted forms are recombinable generator templates.
    let forms = vec![
        // Concrete generators (not recombinable templates)
        "(generate :modality siRNA :length 21 :target TTR) ; 21-nt siRNA guide against TTR (patisiran-like)",
        "(generate :modality ASO-gapmer :length 18 :target SMN2) ; RNase-H gapmer, 18-nt, SMN2",
        "(generate :modality ASO-splice :length 30 :target DMD-exon51) ; splice-switching ASO, exon 51",
        "(generate :modality mRNA :cds-fragment spike :utr minimal) ; mRNA antigen fragment + minimal UTR",
        "(generate :modality CRISPR-guide :length 20 :locus chr12:25398284) ; 20-nt CRISPR guide",

        // Recombinable generator-style templates (quoted / quasiquoted)
        "'(generate :modality siRNA :length 21 :target ,gene) ; template: siRNA, gene slot",
        "`(generate :modality ASO-gapmer :length ,len :target ,gene) ; template: gapmer, length + gene slots",
        "`(generate :modality ASO-splice :length ,len :target ,exon) ; template: splice-switch, length + exon slots",
        "`(generate :modality mRNA :cds-fragment ,antigen :utr ,utr-style) ; template: mRNA, antigen + UTR slots",
        "`(generate :modality CRISPR-guide :length 20 :locus ,locus) ; template: CRISPR, locus slot",
        "'(window (tumor-seq) ,start ,len) ; template: raw window over tumor sequence",
        "`(rc (window (tumor-seq) ,start ,len)) ; template: reverse-complement window",
    ];

    let recombinable = forms.iter().filter(|f| f.trim_start().starts_with('\'') || f.trim_start().starts_with('`')).count();

    println!("Self-documenting Lisp s-expressions\n");
    println!("Total forms: {}", forms.len());
    println!("Recombinable generator-style templates: {}\n", recombinable);

    println!("{:<55} {:<18} length-ok", "expression (truncated)", "modality");
    println!("{}", "-".repeat(90));

    for expr in &forms {
        let c = eval_generator(expr);
        let ok = length_ok(c.modality, &c.sequence);
        let display = expr.split(';').next().unwrap_or(expr).trim();
        println!(
            "{:<55} {:<18} {}",
            display.chars().take(53).collect::<String>(),
            format!("{:?}", c.modality),
            if ok { "yes" } else { "NO" }
        );
    }

    println!("\nAll forms carry an inline comment after ';' for explainability.");
    println!("Quoted (') and quasiquoted (`) forms are the recombinable generator templates.");
}
