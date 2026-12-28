# Personalised-Medicine

Explainer for biologists and physician scientists. Simplified Technical English.

## Glossary

| Term | Meaning |
|------|---------|
| **Rust** | A programming language. The system uses Rust for the parts that must be fast and correct (reading genomes, scoring sequences). |
| **Lisp** | A programming language that uses nested lists. Agents write short Lisp expressions to describe how to build a nucleotide candidate. |
| **s-expression** | A Lisp list. Example: `(generate :modality siRNA :length 21)`. |
| **Agent** | A program (often a large language model) that writes Lisp expressions and learns from the scores they receive. |
| **siRNA** | Small interfering RNA. A short double-stranded RNA that silences a target mRNA. |
| **ASO** | Antisense oligonucleotide. A short single-stranded DNA/RNA that binds a target RNA and can block it or cause it to be cut. |
| **mRNA** | Messenger RNA. In this system, a designed mRNA that codes for a therapeutic protein or vaccine antigen. |
| **Reward / score** | A number that says how good a candidate is. Higher is better. The score uses similarity to known approved drugs and checks against tumor and normal alleles. |
| **Generation** | One round of the evolutionary loop. Agents produce expressions, the system scores them, and the best are used to make the next round. |

---

> **Short version**  
> Tumor cells contain DNA changes. These changes can be targets for nucleotide drugs. Current design of siRNA, ASO, and mRNA is slow and manual.  
> The system reads the tumor genome. Agents write small Lisp programs. Rust runs the programs and scores the nucleotide candidates against known drugs. High-scoring candidates are kept and improved over generations.

## 1. Problem

A tumor genome contains many DNA changes. Some of these changes are possible targets for nucleotide therapies (siRNA, antisense oligonucleotides, mRNA). Today, scientists design these therapies mostly by hand. The process is slow. It is hard to test many ideas. It is also hard to keep a clear record of why a candidate was chosen.

## 2. Solution

The system works in a loop:

1. Read the tumor sequence and its variants.
2. Agents write short Lisp expressions. Each expression describes how to build a nucleotide candidate.
3. Rust code evaluates the expression. It produces one or more candidate sequences.
4. Each candidate receives a score. The score uses similarity to known approved therapies and checks against both the tumor allele and the normal allele.
5. High-scoring expressions are kept. Agents recombine them to make the next generation.
6. Every candidate stores the exact Lisp expression that created it. This gives a clear record.

## 3. Therapeutic categories

| Category          | Typical length | Action                              |
|-------------------|----------------|-------------------------------------|
| siRNA             | 19–23 nt       | Silences a target mRNA              |
| ASO gapmer        | 16–20 nt       | Recruits RNase H to cut the target  |
| ASO splice-switch | 15–30 nt       | Changes splicing of a pre-mRNA      |
| mRNA              | variable       | Codes for a therapeutic protein or antigen |
| CRISPR guide      | 20 nt          | Directs a nuclease to a DNA site    |

## 4. Example Lisp expression

An agent can emit:

```lisp
(generate :modality siRNA :length 21 :target TTR)
; gen: siRNA guide against TTR | learning: sequence motifs that match known siRNAs | generation: 0
```

The text after the semicolon is a note. It records what is generated, what is being learned, and the generation number. The Rust code keeps this note with the candidate.

## 5. Reward signal

The score (reward) comes from public, FDA-authorized therapies. Examples are patisiran (siRNA), nusinersen (ASO), and the Moderna COVID-19 mRNA vaccine. A candidate that matches the modality and is similar in sequence to a known therapy receives a higher score. A candidate of the wrong modality receives zero. Failure to produce a sequence also receives zero. The agent can learn from both success and failure.

## 6. What biologists see

- Ranked lists of nucleotide candidates (FASTA or table).
- The Lisp expression that produced each candidate.
- Scores that show similarity to known drugs and allele specificity.
- A generation-by-generation log of how the expressions improved.

## 7. Current status

The core path works on short tumor excerpts (KRAS, TP53, BRAF). Streaming readers for full FASTA and VCF files exist. An evolutionary engine that runs 100 generations is present. The system is early. It is ready for biologists to inspect outputs and for engineers to extend the primitives.
