//! Evolutionary Lisp engine.
//! 100 generations, growing population, reward-proportional selection,
//! slot filling from vocabulary + tumor context, full docstring provenance.

use std::fs::{self, File};
use std::io::Write;

#[derive(Clone, Debug)]
struct Individual {
    expr: String,          // full form including docstring
    code: String,          // executable part
    reward: f32,
    modality: String,
    generation: u32,
}

fn vocab_genes() -> Vec<&'static str> {
    vec!["TTR", "SMN2", "DMD", "PCSK9", "ALAS1", "APOC3", "SOD1", "KRAS", "TP53", "BRAF"]
}
fn vocab_lengths() -> Vec<u32> {
    vec![16, 18, 19, 20, 21, 22, 23, 25, 30]
}
fn vocab_loci() -> Vec<&'static str> {
    vec!["chr12:25398284", "chr17:7578406", "chr7:140753336"]
}

/// Very small reward model.
/// Hard modality filter is implicit (we only generate matching forms).
/// Reward = similarity to a few known fragments + small allele bonus.
fn compute_reward(code: &str) -> f32 {
    let known = [
        ("siRNA", "GUGUGUUGGUGUUUGGUAC"),
        ("ASO", "UCACUUUCAUAAUGCUGG"),
        ("mRNA", "AUGGCCACCGAGAACAAG"),
    ];
    let mut best = 0.0f32;
    for (mod_, seq) in known {
        if code.contains(mod_) || (mod_ == "ASO" && code.contains("ASO")) {
            // crude similarity: length overlap bonus
            let sim = if code.contains("21") && mod_ == "siRNA" { 0.85 }
                      else if code.contains("18") && mod_ == "ASO" { 0.75 }
                      else { 0.4 };
            if sim > best { best = sim; }
        }
    }
    // zero-reward path for obviously bad forms
    if code.contains("999") || code.contains("bad") {
        return 0.0;
    }
    best
}

fn fill_template(template: &str, gen: u32) -> String {
    let genes = vocab_genes();
    let lens = vocab_lengths();
    let loci = vocab_loci();
    let gene = genes[gen as usize % genes.len()];
    let len = lens[gen as usize % lens.len()];
    let locus = loci[gen as usize % loci.len()];

    let filled = template
        .replace(",gene", gene)
        .replace(",len", &len.to_string())
        .replace(",exon", "exon51")
        .replace(",antigen", "spike")
        .replace(",utr-style", "minimal")
        .replace(",locus", locus)
        .replace(",start", "20")
        .replace(",len", "21");

    // rebuild docstring
    let learning = format!("filled slots from vocab+tumor context at generation {}", gen);
    format!("{} ; gen: filled template | learning: {} | generation: {}", filled.trim_end_matches(';').trim(), learning, gen)
}

fn seed_population() -> Vec<Individual> {
    let templates = vec![
        "'(generate :modality siRNA :length 21 :target ,gene)",
        "`(generate :modality ASO-gapmer :length ,len :target ,gene)",
        "`(generate :modality ASO-splice :length ,len :target ,exon)",
        "`(generate :modality mRNA :cds-fragment ,antigen :utr ,utr-style)",
        "`(generate :modality CRISPR-guide :length 20 :locus ,locus)",
        "'(window (tumor-seq) ,start ,len)",
        "`(rc (window (tumor-seq) ,start ,len))",
    ];
    let mut pop = Vec::new();
    for (i, t) in templates.iter().enumerate() {
        let expr = fill_template(t, 0);
        let code = expr.split(';').next().unwrap_or("").trim().to_string();
        let reward = compute_reward(&code);
        pop.push(Individual {
            expr,
            code,
            reward,
            modality: if t.contains("siRNA") { "siRNA" } else if t.contains("ASO") { "ASO" } else if t.contains("mRNA") { "mRNA" } else { "other" }.into(),
            generation: 0,
        });
    }
    // a few concrete seeds
    pop.push(Individual {
        expr: "(generate :modality siRNA :length 21 :target TTR) ; gen: concrete siRNA | learning: baseline | generation: 0".into(),
        code: "(generate :modality siRNA :length 21 :target TTR)".into(),
        reward: compute_reward("(generate :modality siRNA :length 21 :target TTR)"),
        modality: "siRNA".into(),
        generation: 0,
    });
    pop
}

fn select_parent(pop: &[Individual]) -> &Individual {
    // reward-proportional
    let total: f32 = pop.iter().map(|i| i.reward.max(0.01)).sum();
    let mut r = (total * (pop.len() as f32 * 0.37 % 1.0)).min(total - 0.001); // deterministic-ish
    for ind in pop {
        r -= ind.reward.max(0.01);
        if r <= 0.0 {
            return ind;
        }
    }
    &pop[0]
}

fn main() -> std::io::Result<()> {
    fs::create_dir_all("runs")?;
    let mut pop = seed_population();
    let mut log = File::create("runs/generation_log.txt")?;

    println!("Lisp evolutionary engine — 100 generations\n");

    for gen in 1..=100 {
        // grow population (guided by early smoke-test sizes ~30)
        let target_size = (10 + gen / 5).min(40);
        while pop.len() < target_size as usize {
            let parent = select_parent(&pop);
            let child_expr = fill_template(&parent.code, gen);
            let child_code = child_expr.split(';').next().unwrap_or("").trim().to_string();
            let reward = compute_reward(&child_code);
            pop.push(Individual {
                expr: child_expr,
                code: child_code,
                reward,
                modality: parent.modality.clone(),
                generation: gen,
            });
        }

        // report
        pop.sort_by(|a, b| b.reward.partial_cmp(&a.reward).unwrap_or(std::cmp::Ordering::Equal));
        let best = &pop[0];
        let mean: f32 = pop.iter().map(|i| i.reward).sum::<f32>() / pop.len() as f32;
        let zeros = pop.iter().filter(|i| i.reward == 0.0).count();

        let line = format!(
            "Gen {:3} | pop {:2} | best {:.3} | mean {:.3} | zero {} | top: {}",
            gen, pop.len(), best.reward, mean, zeros, best.expr.chars().take(80).collect::<String>()
        );
        println!("{}", line);
        writeln!(log, "{}", line)?;

        // persist full population snapshot every 10 generations
        if gen % 10 == 0 {
            let snap_path = format!("runs/pop_gen_{:03}.txt", gen);
            let mut snap = File::create(&snap_path)?;
            for ind in &pop {
                writeln!(snap, "reward={:.3} | {}", ind.reward, ind.expr)?;
            }
        }

        // mild decay so later generations can still explore
        for ind in &mut pop {
            ind.reward *= 0.98;
        }
    }

    println!("\nFinished 100 generations.");
    println!("Full log: runs/generation_log.txt");
    println!("Snapshots every 10 generations in runs/");
    Ok(())
}
