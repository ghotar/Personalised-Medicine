# sexp-guide.md

Guide to the Lisp s-expressions used by the Personalised-Medicine toolkit.

Readable by humans and by agents. Describes the forms, the docstring convention, and how the Rust code emits them.

## 1. What an s-expression is here

An s-expression is a nested list that both describes and generates a therapeutic nucleotide construct.

```lisp
(generate :modality siRNA :length 21 :target TTR)
; gen: siRNA guide against TTR | learning: sequence motifs that match known GalNAc/LNP siRNAs | generation: 0
```

- The part before `;` is executable Lisp.
- The part after `;` is a docstring that travels with the expression for explainability.

## 2. Docstring convention

Every emitted form carries a docstring with three fields:

| Field        | Meaning                                              |
|--------------|------------------------------------------------------|
| `gen:`       | What is being generated                              |
| `learning:`  | What the evolutionary/recombination step is learning |
| `generation:`| Integer generation counter (0 = seed)                |

Example:
```
; gen: gapmer template | learning: length/gene combinations that survive hard modality filter | generation: 0
```

## 3. Concrete generators (non-template)

These produce a construct immediately.

```lisp
(generate :modality siRNA :length 21 :target TTR)
(generate :modality ASO-gapmer :length 18 :target SMN2)
(generate :modality ASO-splice :length 30 :target DMD-exon51)
(generate :modality mRNA :cds-fragment spike :utr minimal)
(generate :modality CRISPR-guide :length 20 :locus chr12:25398284)
```

## 4. Recombinable generator-style templates

These are quoted or quasiquoted. Agents fill the `,slots` during recombination.

There are currently **7** recombinable templates:

```lisp
'(generate :modality siRNA :length 21 :target ,gene)
`(generate :modality ASO-gapmer :length ,len :target ,gene)
`(generate :modality ASO-splice :length ,len :target ,exon)
`(generate :modality mRNA :cds-fragment ,antigen :utr ,utr-style)
`(generate :modality CRISPR-guide :length 20 :locus ,locus)
'(window (tumor-seq) ,start ,len)
`(rc (window (tumor-seq) ,start ,len))
```

- `'` (quote) — literal template, slots filled later.
- `` ` `` (quasiquote) — template with unquote slots (`,slot`).
- Agents recombine by supplying values for the slots and incrementing `generation`.

## 5. How the Rust code emits them

### Emission path

1. An agent (or a seed list) supplies a string containing the Lisp form + docstring.
2. The Rust reader (`Parser` in `e2e-smoke` or the stub in `lisp_generators`) splits on `;`.
   - Left side → AST (`LispForm`).
   - Right side → docstring metadata (preserved verbatim).
3. `PrimitiveEvaluator::eval` walks the AST:
   - `(generate ...)` → calls sequence primitives, produces one or more `Candidate`s / `ther:Construct`s.
   - `(window ...)`, `(rc ...)`, `(tumor-seq)` → pure sequence operations.
   - Quoted / quasiquoted forms → returned as templates (zero candidates until slots are filled).
4. Every result (including zero-reward failures) is written to the shared pool with:
   - the exact source expression (code + docstring)
   - modality
   - reward (hard modality filter applied)
   - tumor-allele and wild-type-allele similarities
5. On recombination the engine:
   - selects high-reward templates from the pool
   - fills `,slots`
   - emits a child form whose docstring has `generation: n+1` and an updated `learning:` note
   - writes the child back to the pool

### Provenance guarantee

The string stored in `source_expr` / `ther:source_expr` is the original form including its docstring.  
Calling `explain` on a pool entry returns the generation, what was generated, and what was being learned.

## 6. Constraints enforced at emission / evaluation

- Hard modality filter: wrong modality → reward 0.
- Length checks (siRNA 19–23, ASO gapmer 16–20, etc.).
- Failure (bad window, empty result) → zero-reward pool entry (learning signal).
- Both tumor and wild-type alleles are considered when computing reward.

## 7. Minimal example of a full cycle

```lisp
;; Generation 0 (seed)
`(generate :modality siRNA :length ,len :target ,gene)
; gen: siRNA template | learning: which length/gene pairs survive filter | generation: 0

;; After recombination (generation 1)
(generate :modality siRNA :length 21 :target TTR)
; gen: siRNA guide | learning: length 21 on TTR yielded non-zero reward | generation: 1
```

The Rust evaluator turns the generation-1 form into candidates, scores them, and stores the form + docstring so the next agent can see exactly what was tried and what was learned.
