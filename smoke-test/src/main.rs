// Smoke-test primitives and pipeline
// Self-contained for overnight verification + comparison to known therapeutics

use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    A, C, G, T,
}

impl Base {
    fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_uppercase() {
            'A' => Some(Base::A),
            'C' => Some(Base::C),
            'G' => Some(Base::G),
            'T' | 'U' => Some(Base::T),
            _ => None,
        }
    }
    fn to_char(self) -> char {
        match self {
            Base::A => 'A',
            Base::C => 'C',
            Base::G => 'G',
            Base::T => 'T',
        }
    }
    fn complement(self) -> Self {
        match self {
            Base::A => Base::T,
            Base::T => Base::A,
            Base::C => Base::G,
            Base::G => Base::C,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Sequence {
    bases: Vec<Base>,
}

impl Sequence {
    pub fn from_str(s: &str) -> Result<Self, String> {
        let bases = s.chars()
            .filter_map(Base::from_char)
            .collect::<Vec<_>>();
        if bases.is_empty() {
            Err("empty or invalid sequence".into())
        } else {
            Ok(Self { bases })
        }
    }

    pub fn len(&self) -> usize { self.bases.len() }
    pub fn as_str(&self) -> String {
        self.bases.iter().map(|b| b.to_char()).collect()
    }
    pub fn window(&self, start: usize, len: usize) -> Option<Self> {
        if start + len > self.bases.len() { return None; }
        Some(Self { bases: self.bases[start..start+len].to_vec() })
    }
    pub fn gc(&self) -> f32 {
        let gc = self.bases.iter().filter(|b| matches!(b, Base::G | Base::C)).count();
        gc as f32 / self.len() as f32
    }
    pub fn reverse_complement(&self) -> Self {
        let bases = self.bases.iter().rev().map(|b| b.complement()).collect();
        Self { bases }
    }
}

#[derive(Clone, Debug)]
pub struct Variant {
    pub offset: usize,
    pub alt: Base,
}

#[derive(Clone, Debug)]
pub struct TumorRegion {
    pub name: String,
    pub gene: String,
    pub wildtype: Sequence,
    pub variants: Vec<Variant>,
}

impl TumorRegion {
    pub fn tumor_sequence(&self) -> Sequence {
        let mut bases = self.wildtype.bases.clone();
        for v in &self.variants {
            if v.offset < bases.len() {
                bases[v.offset] = v.alt;
            }
        }
        Sequence { bases }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Modality { SiRNA, ASO }

#[derive(Clone, Debug)]
pub struct Candidate {
    pub sequence: Sequence,
    pub modality: Modality,
    pub target_offset: usize,
    pub source: String, // "generated" or "known:NAME"
}

#[derive(Clone, Debug)]
pub struct Scored {
    pub candidate: Candidate,
    pub on_target: f32,
    pub allele_spec: f32,
    pub gc: f32,
    pub composite: f32,
}

// Generator: slide window, emit reverse-complement as guide/antisense
fn generate_candidates(region: &TumorRegion, modality: Modality, length: usize) -> Vec<Candidate> {
    let tumor = region.tumor_sequence();
    let mut out = Vec::new();
    if tumor.len() < length { return out; }
    for start in 0..=(tumor.len() - length) {
        if let Some(window) = tumor.window(start, length) {
            let guide = window.reverse_complement();
            out.push(Candidate {
                sequence: guide,
                modality,
                target_offset: start,
                source: "generated".into(),
            });
        }
    }
    out
}

fn score(candidate: &Candidate, region: &TumorRegion) -> Scored {
    let tumor = region.tumor_sequence();
    let guide = &candidate.sequence;
    let target_window = tumor.window(candidate.target_offset, guide.len())
        .unwrap_or_else(|| Sequence { bases: vec![] });

    // On-target: matches between guide RC and tumor window (i.e. guide complementarity)
    let mut matches = 0;
    let rc_guide = guide.reverse_complement();
    for i in 0..rc_guide.len().min(target_window.len()) {
        if rc_guide.bases[i] == target_window.bases[i] {
            matches += 1;
        }
    }
    let on_target = if guide.len() > 0 { matches as f32 / guide.len() as f32 } else { 0.0 };

    // Allele specificity
    let mut spec = 0.0;
    let mut var_count = 0;
    for v in &region.variants {
        if v.offset >= candidate.target_offset && v.offset < candidate.target_offset + guide.len() {
            var_count += 1;
            let local = v.offset - candidate.target_offset;
            // Prefer guides that match the alt (tumor) not the ref
            if local < rc_guide.len() && rc_guide.bases[local] == v.alt {
                spec += 1.0;
            }
        }
    }
    let allele_spec = if var_count > 0 { spec / var_count as f32 } else { 0.3 };

    let gc = guide.gc();
    let gc_pen = if (0.35..=0.65).contains(&gc) { 0.0 } else { 0.15 };
    let composite = 0.55 * on_target + 0.35 * allele_spec - gc_pen;

    Scored {
        candidate: candidate.clone(),
        on_target,
        allele_spec,
        gc,
        composite,
    }
}

// Known / published therapeutic-like sequences (approximated from literature for smoke test)
fn known_therapeutics() -> Vec<(String, String, Modality)> {
    vec![
        // Approximate from mutant-p53 siRNA literature (R175H-directed)
        ("TP53_R175H_MupSi_approx".into(), "AGGCACTGCCCCCACCATGA".into(), Modality::SiRNA),
        // Pan-KRAS or G12-related from various papers (shortened/representative)
        ("KRAS_G12_si_approx".into(), "GAGCTGGTGGCGTAGGCAAGA".into(), Modality::SiRNA),
        // Another published-style KRAS
        ("KRAS_pan_si_approx".into(), "UGAAUUAGCUGUAUCGUCAAG".into(), Modality::SiRNA),
        // BRAF-related placeholder from common designs
        ("BRAF_V600_si_approx".into(), "GAGATTTCACTGTAGCTAGAC".into(), Modality::SiRNA),
    ]
}

fn write_fasta(scored: &[Scored], gene: &str) -> io::Result<()> {
    let path = format!("/workspace/artifacts/smoke_{}.fasta", gene);
    let mut f = std::fs::File::create(&path)?;
    for (i, s) in scored.iter().take(8).enumerate() {
        writeln!(f, ">{}|{}|{}|rank{}|comp={:.3}|ont={:.3}|spec={:.3}|src={}",
            gene,
            match s.candidate.modality { Modality::SiRNA => "siRNA", Modality::ASO => "ASO" },
            s.candidate.source,
            i+1, s.composite, s.on_target, s.allele_spec, s.candidate.source)?;
        writeln!(f, "{}", s.candidate.sequence.as_str())?;
    }
    println!("Wrote {}", path);
    Ok(())
}

fn main() {
    let regions = vec![
        TumorRegion {
            name: "KRAS_G12D".into(),
            gene: "KRAS".into(),
            wildtype: Sequence::from_str("ATGACTGAATATAAACTTGTGGTAGTTGGAGCTGGTGGCGTAGGCAAG").unwrap(),
            variants: vec![Variant { offset: 34, alt: Base::A }],
        },
        TumorRegion {
            name: "TP53_R175H".into(),
            gene: "TP53".into(),
            wildtype: Sequence::from_str("CCTGCCCTCAACAAGATGTTTTGCCAACTGGCCAAGACCTGCCCTGTGC").unwrap(),
            variants: vec![Variant { offset: 22, alt: Base::A }],
        },
        TumorRegion {
            name: "BRAF_V600E".into(),
            gene: "BRAF".into(),
            wildtype: Sequence::from_str("GTGAAATCTCGATGGAGTGGGTCCCATCAGTTTGAACAGTTGTCTGGAT").unwrap(),
            variants: vec![Variant { offset: 20, alt: Base::A }],
        },
    ];

    println!("=== Smoke test: generated + known therapeutic nucleotides ===\n");

    let known = known_therapeutics();

    for region in &regions {
        println!("Region: {} ({})", region.name, region.gene);
        println!("  WT: {}", region.wildtype.as_str());
        println!("  Tumor: {}", region.tumor_sequence().as_str());

        let mut all_scored = Vec::new();

        // Generated
        let generated = generate_candidates(region, Modality::SiRNA, 21);
        for c in generated {
            all_scored.push(score(&c, region));
        }

        // Known (try to align them roughly; for smoke we score against offset 0 or best-effort)
        for (name, seq_str, modality) in &known {
            if let Ok(seq) = Sequence::from_str(seq_str) {
                // Place at a plausible offset (middle-ish)
                let offset = if region.wildtype.len() > seq.len() { region.wildtype.len() / 3 } else { 0 };
                let cand = Candidate {
                    sequence: seq,
                    modality: *modality,
                    target_offset: offset,
                    source: format!("known:{}", name),
                };
                all_scored.push(score(&cand, region));
            }
        }

        all_scored.sort_by(|a, b| b.composite.partial_cmp(&a.composite).unwrap());

        println!("  Total scored: {} (generated + known)", all_scored.len());
        println!("  Top 5 (mixed):");
        for (i, s) in all_scored.iter().take(5).enumerate() {
            println!("    {}. [{}] {}  comp={:.3} ont={:.3} spec={:.3} gc={:.2}",
                i+1,
                s.candidate.source,
                s.candidate.sequence.as_str(),
                s.composite, s.on_target, s.allele_spec, s.gc);
        }

        let _ = write_fasta(&all_scored, &region.gene);
        println!();
    }

    println!("Smoke test complete.");
    println!("FASTA outputs in /workspace/artifacts/smoke_*.fasta");
    println!("Known therapeutics were scored alongside generated candidates for comparison.");
}
