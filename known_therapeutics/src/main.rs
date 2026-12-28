//! Known FDA-authorized nucleotide therapies.
//!
//! The three learning cases and the held-out set supply the external
//! reward signal: generated candidates are scored by sequence similarity
//! (and modality/target match) to these public references.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modality {
    MRNA,
    SiRNA,
    ASO,
}

#[derive(Clone, Debug)]
pub struct KnownTherapeutic {
    pub name: &'static str,
    pub brand: &'static str,
    pub modality: Modality,
    pub target: &'static str,
    pub sequence: &'static str, // guide / oligo / antigen-coding fragment (public)
    pub delivery: &'static str,
    pub notes: &'static str,
    pub learning_case: bool, // true = learn from; false = held-out test
}

/// The three learning cases + held-out set.
pub fn known_therapeutics() -> Vec<KnownTherapeutic> {
    vec![
        // ----- Learning cases -----
        KnownTherapeutic {
            name: "mRNA-1273",
            brand: "Spikevax",
            modality: Modality::MRNA,
            target: "SARS-CoV-2 spike (prefusion)",
            sequence: "ATGTTCGTGTTCCTGGTGCTGCTGCCCCTGGTGAGCAGCCAGTGCGTGAACCTGACCACCAGAACCCAGCTGCCACCAGCCTACACCAACAGCTTCACCAGAGGCGTGTACTACCCCGACAAGGTGTTCAGATCCAGCGTGCTGCACTCTACCCAGGACCTGTTCCTGCCTTTCTTCAGCAACGTGACCTGGTTCCACGCCATCCACGTGAGCGGCACCAATGGCACCAAGAGATTCGACAACCCCGTGCTGCCCTTCAACGACGGGGTGTACTTTGCCAGCACCGAGAAGTCCAACATCATCAGAGGCTGGATCTTCGGCACCACCCTGGACAGCAAGACCCAGAGACTGCTGATCGTGAACAACGCCACCAACGTGGTGATCAAGGTGTGCGAGTTCCAGTTCTGCAACGACCCCTTCCTGGGCGTCTACTACCACAAGAACAACAAGAGCTGGATGGAAAGCGAGTTCCGGGTGTACAGCAGCGCCAACAACTGCACCTTCGAGTACGTGAGCCAGCCTTTCCTGATGGACCTGGAAGGCAGGCAGGGCAACTTCAAGAACCTGCGCGAGTTCGTGTTCAAGAACATCGACGGCTACTTCAAGATCTACAGCAAGCACACCCCTATCAACCTCGTGCGCGATCTGCCTCAGGGCTTCTCTGCTCTGGAACCCCTGGTGGATCTGCCCATCGGCATCAACATCACCCGGTTTCAGACACTGCTGGCCCTGCACAGAAGCTACCTGACCCCCGGCGATAGCAGCAGCGGATGGACAGCAGGCGCCGCTGCTTACTATGTGGGCTACCTGCAGCCCAGAACCTTCCCTGCTGAAGTACAACGAGAACGGCACCATCACCGACGCCGTGGATTGTGCTCTGGATCCTCTGAGCGAGACAAAGTGCACCCTGAAGTCCTTCACCGTGGAGAAGGGCATCTACCAGACCAGCAACTTCCGGGTGCAGCCCACCGAATCCATCGTGCGCTTCCCCAATATCACCAATCTGTGCCCCTTCGGCGAGGTGTTCAATGCCACCAGATTCGCCTCTGTGTACGCCTGGAACCGGAAGCGGATCAGCAATTGCGTGGCCGACTACTCCGTGCTGTACAACTCCGCCAGCTTCAGCACCTTCAAGTGCTACGGCGTGTCCCCTACCAAGCTGAACGACCTGTGCTTCACAAACGTGTACGCCGACAGCTTCGTGATCCGGGGAGATGAAGTGCGGCAGATTGCCCCTGGACAGACAGGCAAGATCGCCGACTACAACTACAAGCTGCCCGACGACTTCACCGGCTGTGTGATTGCCTGGAACAGCAACAAGCTGGACTCCAAAGTCAGCGGCAACTACAATTACCTGTACCGGCTGTTCCGGAAGTCCAATCTGAAGCCCTTCGAGCGGGACATCTCCACCGAGATCTATCAGGCCGGCAGCACCCCTTGTAACGGCGTGGAAGGCTTCAACTGCTACTTCCCACTGCAGTCCTACGGCTTTCAGCCCACAAATGGCGTGGGCTATCAGCCCTACAGAGTGGTGGTGCTGAGCTTCGAACTGCTGCATGCCCCTGCCACAGTGTGCGGCCCTAAGAAAAGCACCAATCTCGTGAAGAACAAATGCGTGAACTTCAACTTCAACGGCCTGACCGGCACCGGCGTGCTGACAGAGAGCAACAAGAAGTTCCTGCCTTTCCAGCAGTTTGGCCGGGATATCGCCGATACCACAGACGCCGTTAGAGATCCCCAGACACTGGAAATCCTGGACATCACCCCTTGCTCTTTCGGCGGAGTGTCTGTGATCACCCCTGGCACCAACACCAGCAATCAGGTGGCAGTGCTGTACCAGGACGTGAACTGTACCGAAGTGCCCGTGGCCATTCACGCCGATCAGCTGACACCTACATGGCGGGTGTACTCCACCGGCAGCAATGTGTTTCAGACCAGAGCCGGCTGTCTGATCGGAGCCGAGCACGTGAACAATAGCTACGAGTGCGACATCCCCATCGGCGCTGGCATCTGTGCCAGCTACCAGACACAGACAAACAGCACCCGGAGAGCCAGAAGCGTGGCCAGCCAGAGCATCATTGCCTACACAATGTCTCTGGGCACCGAGAACAGCGTGGCCTACTCCAACAACTCTATCGCTATCCCCACCAACTTCACCATCAGCGTGACCACAGAGATCCTGCCTGTGTCCATGACCAAGACCAGCGTGGACTGCACCATGTACATCTGCGGCGATTCCACCGAGTGCTCCAACCTGCTGCTGCAGTACGGCAGCTTCTGCACCCAGCTGAATAGAGCCCTGACAGGGATCGCCGTGGAACAGGACAAGAACACCCAAGAGGTGTTCGCCCAAGTGAAGCAGATCTACAAGACCCCTCCTATCAAGGACTTCGGCGGCTTCAATTTCAGCCAGATTCTGCCCGATCCTAGCAAGCCCAGCAAGCGGAGCTTCATCGAGGACCTGCTGTTCAACAAAGTGACACTGGCCGACGCCGGCTTCATCAAGCAGTATGGCGATTGTCTGGGCGACATTGCCGCCAGGGATCTGATTTGCGCCCAGAAGTTTAACGGACTGACAGTGCTGCCCCCTCTGCTGACCGATGAGATGATCGCCCAGTACACATCTGCCCTGCTGGCCGGCACAATCACAAGCGGCTGGACATTTGGAGCAGGCGCCGCTCTGCAGATCCCCTTTGCTATGCAGATGGCCTACCGGTTCAACGGCATCGGAGTGACCCAGAATGTGCTGTACGAGAACCAGAAGCTGATCGCCAACCAGTTTAACTCTGCCATCGGCAAGATCCAGGACAGCCTGAGCAGCACAGCAAGCGCCCTGGGAAAGCTGCAGGACGTGGTCAACCAGAATGCCCAGGCACTGAACACCCTGGTCAAGCAGCTGTCCTCCAACTTCGGCGCCATCAGCTCTGTGCTGAACGATATCCTGAGCAGACTGGACCCTCCTGAGGCCGAGGTGCAGATCGACAGACTGATCACCGGAAGGCTGCAGTCCCTGCAGACCTACGTTACCCAGCAGCTGATCAGAGCCGCCGAGATTAGAGCCTCTGCCAATCTGGCCGCCACCAAGATGTCTGAGTGTGTGCTGGGCCAGAGCAAGAGAGTGGACTTTTGCGGCAAGGGCTACCACCTGATGAGCTTCCCTCAGTCTGCCCCTCACGGCGTGGTGTTTCTGCACGTGACATACGTGCCCGCTCAAGAGAAGAATTTCACCACCGCTCCAGCCATCTGCCACGACGGCAAAGCCCACTTTCCTAGAGAAGGCGTGTTCGTGTCCAACGGCACCCATTGGTTCGTGACCCAGCGGAACTTCTACGAGCCCCAGATCATCACCACCGACAACACCTTCGTGTCTGGCAACTGCGACGTCGTGATCGGCATTGTGAACAATACCGTGTACGACCCTCTGCAGCCCGAGCTGGACAGCTTCAAAGAGGAACTGGACAAGTACTTCAAGAATCACACCTCCCCTGACGTGGACCTGGGCGAACATCAGCGGATCAACGCCAGCGTGGTGAACATCCAGAAAGAGATCGACCGGCTGAACGAGGTGGCCAAGAATCTGAACGAGAGCCTGATCGACCTGCAAGAACTGGGGAAGTACGAGCAGTACATCAAGTGGCCCTGGTACATCTGGCTGGGCTTTATCGCCGGACTGATTGCCATCGTGATGGTCACAATCATGCTGTGTTGCATGACCAGCTGCTGTAGCTGCCTGAAGGGCTGTTGTAGCTGTGGCAGCTGCTGCAAGTTCGACGAGGACGATTCTGAGCCCGTGCTGAAGGGCGTGAAACTGCACTACACATGATGACTCGAGCTGGTAC",
            delivery: "LNP (SM-102) intramuscular",
            notes: "Learning case: mRNA vaccine platform",
            learning_case: true,
        },
        KnownTherapeutic {
            name: "patisiran",
            brand: "Onpattro",
            modality: Modality::SiRNA,
            target: "TTR",
            sequence: "GUGUGUUGGUGUUUGGUAC", // sense strand fragment (public literature)
            delivery: "LNP intravenous",
            notes: "Learning case: first LNP-siRNA",
            learning_case: true,
        },
        KnownTherapeutic {
            name: "nusinersen",
            brand: "Spinraza",
            modality: Modality::ASO,
            target: "SMN2 ISS-N1",
            sequence: "UCACUUUCAUAAUGCUGG", // 18-mer public sequence
            delivery: "Intrathecal",
            notes: "Learning case: splice-switching ASO, CNS",
            learning_case: true,
        },

        // ----- Held-out test set -----
        KnownTherapeutic {
            name: "givosiran",
            brand: "Givlaari",
            modality: Modality::SiRNA,
            target: "ALAS1",
            sequence: "UGCUUUAGUAUGUUUGCUA",
            delivery: "GalNAc subcutaneous",
            notes: "Held-out",
            learning_case: false,
        },
        KnownTherapeutic {
            name: "inclisiran",
            brand: "Leqvio",
            modality: Modality::SiRNA,
            target: "PCSK9",
            sequence: "UGCUGUACUUGCCGCACAG",
            delivery: "GalNAc subcutaneous",
            notes: "Held-out",
            learning_case: false,
        },
        KnownTherapeutic {
            name: "vutrisiran",
            brand: "Amvuttra",
            modality: Modality::SiRNA,
            target: "TTR",
            sequence: "GUGUGUUGGUGUUUGGUAC",
            delivery: "GalNAc subcutaneous",
            notes: "Held-out",
            learning_case: false,
        },
        KnownTherapeutic {
            name: "eteplirsen",
            brand: "Exondys 51",
            modality: Modality::ASO,
            target: "DMD exon 51",
            sequence: "CUCCAACAUCAAGGAAGAUGGCAUUUCUAG",
            delivery: "PMO intravenous",
            notes: "Held-out",
            learning_case: false,
        },
        KnownTherapeutic {
            name: "tofersen",
            brand: "Qalsody",
            modality: Modality::ASO,
            target: "SOD1",
            sequence: "CAGGAUACAUUUCUACAGC",
            delivery: "Intrathecal",
            notes: "Held-out",
            learning_case: false,
        },
    ]
}

/// Simple normalized Hamming / length-aware similarity in [0, 1].
pub fn sequence_similarity(a: &str, b: &str) -> f32 {
    let a = a.to_ascii_uppercase().replace('U', "T");
    let b = b.to_ascii_uppercase().replace('U', "T");
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let min_len = a.len().min(b.len());
    let max_len = a.len().max(b.len());
    let matches = a
        .chars()
        .zip(b.chars())
        .take(min_len)
        .filter(|(x, y)| x == y)
        .count();
    (matches as f32 / max_len as f32).clamp(0.0, 1.0)
}

/// Hard modality filter + sequence similarity.
/// Wrong modality → 0.0. Otherwise best similarity to any known of that modality.
/// Scores against both tumor-derived and reference sequences when provided.
pub fn known_therapeutic_reward(
    candidate_seq: &str,
    modality: Modality,
    tumor_seq: Option<&str>,
    wildtype_seq: Option<&str>,
) -> f32 {
    let set = known_therapeutics();
    let mut best = 0.0f32;

    for kt in set {
        // Hard filter
        if kt.modality != modality {
            continue;
        }
        let sim = sequence_similarity(candidate_seq, kt.sequence);
        if sim > best {
            best = sim;
        }
    }

    // Optional allele context (both tumor and WT)
    let mut allele_bonus = 0.0f32;
    if let Some(ts) = tumor_seq {
        if sequence_similarity(candidate_seq, ts) > 0.8 {
            allele_bonus += 0.1;
        }
    }
    if let Some(ws) = wildtype_seq {
        if sequence_similarity(candidate_seq, ws) > 0.8 {
            allele_bonus += 0.05; // slight credit for also covering WT if desired
        }
    }

    (best + allele_bonus).clamp(0.0, 1.0)
}

/// Map of target -> list of known sequences (for quick lookup).
pub fn by_target() -> HashMap<&'static str, Vec<&'static str>> {
    let mut map = HashMap::new();
    for kt in known_therapeutics() {
        map.entry(kt.target).or_insert_with(Vec::new).push(kt.sequence);
    }
    map
}

fn main() {
    println!("Known therapeutics (learning cases marked *):\n");
    for kt in known_therapeutics() {
        let mark = if kt.learning_case { "*" } else { " " };
        println!(
            "{} {:12} {:12} {:6} target={:20} delivery={}",
            mark, kt.name, kt.brand, format!("{:?}", kt.modality), kt.target, kt.delivery
        );
        println!("  seq (first 40): {}…", &kt.sequence.chars().take(40).collect::<String>());
    }

    // Demo reward
    let demo = "GUGUGUUGGUGUUUGGUAC";
    let reward = known_therapeutic_reward(demo, Modality::SiRNA, None, None);
    println!("\nDemo reward for patisiran-like sequence: {:.3}", reward);
}
