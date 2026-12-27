// End-to-end smoke test: Lisp parser (with quoting) + evaluator + sequence primitives
// Pins down the architecture for recombinant fragment generation

use std::collections::HashMap;
use std::io::{self, Write};

// ---------- Sequence primitives ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base { A, C, G, T }

impl Base {
    fn from_char(c: char) -> Option<Self> {
        match c.to_ascii_uppercase() {
            'A' => Some(Base::A), 'C' => Some(Base::C),
            'G' => Some(Base::G), 'T' | 'U' => Some(Base::T),
            _ => None,
        }
    }
    fn to_char(self) -> char {
        match self { Base::A => 'A', Base::C => 'C', Base::G => 'G', Base::T => 'T' }
    }
    fn complement(self) -> Self {
        match self { Base::A => Base::T, Base::T => Base::A, Base::C => Base::G, Base::G => Base::C }
    }
}

#[derive(Clone, Debug)]
pub struct Sequence { bases: Vec<Base> }

impl Sequence {
    pub fn from_str(s: &str) -> Result<Self, String> {
        let bases: Vec<_> = s.chars().filter_map(Base::from_char).collect();
        if bases.is_empty() { Err("empty".into()) } else { Ok(Self { bases }) }
    }
    pub fn len(&self) -> usize { self.bases.len() }
    pub fn as_str(&self) -> String { self.bases.iter().map(|b| b.to_char()).collect() }
    pub fn window(&self, start: usize, len: usize) -> Option<Self> {
        if start + len > self.bases.len() { None } else { Some(Self { bases: self.bases[start..start+len].to_vec() }) }
    }
    pub fn reverse_complement(&self) -> Self {
        Self { bases: self.bases.iter().rev().map(|b| b.complement()).collect() }
    }
    pub fn gc(&self) -> f32 {
        let gc = self.bases.iter().filter(|b| matches!(b, Base::G | Base::C)).count();
        gc as f32 / self.len().max(1) as f32
    }
}

#[derive(Clone, Debug)]
pub struct Variant { pub offset: usize, pub alt: Base }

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
            if v.offset < bases.len() { bases[v.offset] = v.alt; }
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
    pub source_expr: String,
}

// ---------- Lisp AST + Parser (with quoting reader macros) ----------
#[derive(Clone, Debug, PartialEq)]
pub enum LispForm {
    Symbol(String),
    Number(f64),
    String(String),
    List(Vec<LispForm>),
}

#[derive(Debug)]
pub enum ParseError { UnexpectedEof, UnexpectedChar(char), UnclosedString, UnclosedList, InvalidNumber(String) }

pub struct Parser<'a> { chars: std::iter::Peekable<std::str::Chars<'a>> }

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self { Self { chars: input.chars().peekable() } }

    pub fn parse(&mut self) -> Result<LispForm, ParseError> {
        self.skip_ws();
        self.parse_form()
    }

    fn parse_form(&mut self) -> Result<LispForm, ParseError> {
        self.skip_ws();
        match self.chars.peek() {
            Some(&'(') => self.parse_list(),
            Some(&'"') => self.parse_string(),
            Some(&'\'') => self.parse_quote(),
            Some(&'`') => self.parse_quasiquote(),
            Some(&',') => self.parse_unquote(),
            Some(c) if c.is_ascii_digit() || *c == '-' || *c == '.' => self.parse_number(),
            Some(_) => self.parse_symbol(),
            None => Err(ParseError::UnexpectedEof),
        }
    }

    fn parse_list(&mut self) -> Result<LispForm, ParseError> {
        self.chars.next();
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            match self.chars.peek() {
                Some(&')') => { self.chars.next(); return Ok(LispForm::List(items)); }
                Some(_) => items.push(self.parse_form()?),
                None => return Err(ParseError::UnclosedList),
            }
        }
    }

    fn parse_string(&mut self) -> Result<LispForm, ParseError> {
        self.chars.next();
        let mut s = String::new();
        loop {
            match self.chars.next() {
                Some('"') => return Ok(LispForm::String(s)),
                Some('\\') => {
                    if let Some(c) = self.chars.next() { s.push(c); } else { return Err(ParseError::UnclosedString); }
                }
                Some(c) => s.push(c),
                None => return Err(ParseError::UnclosedString),
            }
        }
    }

    fn parse_quote(&mut self) -> Result<LispForm, ParseError> {
        self.chars.next();
        let inner = self.parse_form()?;
        Ok(LispForm::List(vec![LispForm::Symbol("quote".into()), inner]))
    }

    fn parse_quasiquote(&mut self) -> Result<LispForm, ParseError> {
        self.chars.next();
        let inner = self.parse_form()?;
        Ok(LispForm::List(vec![LispForm::Symbol("quasiquote".into()), inner]))
    }

    fn parse_unquote(&mut self) -> Result<LispForm, ParseError> {
        self.chars.next();
        let splicing = if self.chars.peek() == Some(&'@') { self.chars.next(); true } else { false };
        let inner = self.parse_form()?;
        let head = if splicing { "unquote-splicing" } else { "unquote" };
        Ok(LispForm::List(vec![LispForm::Symbol(head.into()), inner]))
    }

    fn parse_number(&mut self) -> Result<LispForm, ParseError> {
        let mut raw = String::new();
        while let Some(&c) = self.chars.peek() {
            if c.is_ascii_digit() || c == '.' || c == '-' { raw.push(c); self.chars.next(); } else { break; }
        }
        raw.parse::<f64>().map(LispForm::Number).map_err(|_| ParseError::InvalidNumber(raw))
    }

    fn parse_symbol(&mut self) -> Result<LispForm, ParseError> {
        let mut sym = String::new();
        while let Some(&c) = self.chars.peek() {
            if c.is_whitespace() || "()\"".contains(c) { break; }
            sym.push(c); self.chars.next();
        }
        if sym.is_empty() { Err(ParseError::UnexpectedChar('?')) } else { Ok(LispForm::Symbol(sym)) }
    }

    fn skip_ws(&mut self) {
        while let Some(&c) = self.chars.peek() {
            if c.is_whitespace() { self.chars.next(); }
            else if c == ';' { while let Some(ch) = self.chars.next() { if ch == '\n' { break; } } }
            else { break; }
        }
    }
}

pub fn parse_lisp(input: &str) -> Result<LispForm, ParseError> {
    Parser::new(input).parse()
}

// ---------- Minimal evaluator ----------
#[derive(Debug)]
pub enum EvalError { UnknownForm(String), Arity, Type, Other(String) }

pub struct EvalContext<'a> {
    pub region: &'a TumorRegion,
    pub modality: Modality,
}

pub struct EvalResult {
    pub candidates: Vec<Candidate>,
    pub expression: String,
}

pub struct PrimitiveEvaluator;

impl PrimitiveEvaluator {
    pub fn eval_str(&self, src: &str, ctx: &EvalContext) -> Result<EvalResult, EvalError> {
        let form = parse_lisp(src).map_err(|e| EvalError::Other(format!("{:?}", e)))?;
        self.eval(&form, ctx, src)
    }

    fn eval(&self, form: &LispForm, ctx: &EvalContext, src: &str) -> Result<EvalResult, EvalError> {
        match form {
            LispForm::List(items) if !items.is_empty() => {
                if let LispForm::Symbol(head) = &items[0] {
                    match head.as_str() {
                        "quote" => {
                            // Return empty candidates; expression is preserved for templates
                            Ok(EvalResult { candidates: vec![], expression: src.to_string() })
                        }
                        "tumor-seq" => {
                            let seq = ctx.region.tumor_sequence();
                            Ok(EvalResult {
                                candidates: vec![Candidate {
                                    sequence: seq,
                                    modality: ctx.modality,
                                    target_offset: 0,
                                    source_expr: src.to_string(),
                                }],
                                expression: src.to_string(),
                            })
                        }
                        "window" => {
                            // (window <seq-form> start len)
                            if items.len() < 4 { return Err(EvalError::Arity); }
                            let start = match &items[2] { LispForm::Number(n) => *n as usize, _ => return Err(EvalError::Type) };
                            let len = match &items[3] { LispForm::Number(n) => *n as usize, _ => return Err(EvalError::Type) };
                            // Evaluate the sequence sub-form
                            let seq_result = self.eval(&items[1], ctx, src)?;
                            let mut cands = Vec::new();
                            for c in seq_result.candidates {
                                if let Some(w) = c.sequence.window(start, len) {
                                    cands.push(Candidate {
                                        sequence: w,
                                        modality: ctx.modality,
                                        target_offset: start, // relative; refined later if needed
                                        source_expr: src.to_string(),
                                    });
                                }
                            }
                            // Fallback: if sub-form was tumor-seq symbol-like, use region directly
                            if cands.is_empty() {
                                let tumor = ctx.region.tumor_sequence();
                                if let Some(w) = tumor.window(start, len) {
                                    cands.push(Candidate {
                                        sequence: w,
                                        modality: ctx.modality,
                                        target_offset: start,
                                        source_expr: src.to_string(),
                                    });
                                }
                            }
                            Ok(EvalResult { candidates: cands, expression: src.to_string() })
                        }
                        "rc" => {
                            if items.len() < 2 { return Err(EvalError::Arity); }
                            let inner = self.eval(&items[1], ctx, src)?;
                            let mut cands = Vec::new();
                            for c in inner.candidates {
                                cands.push(Candidate {
                                    sequence: c.sequence.reverse_complement(),
                                    modality: c.modality,
                                    target_offset: c.target_offset,
                                    source_expr: src.to_string(),
                                });
                            }
                            Ok(EvalResult { candidates: cands, expression: src.to_string() })
                        }
                        "generate" => {
                            // (generate :length N) — slide + rc over tumor
                            let mut length = 21usize;
                            for w in items.windows(2) {
                                if let (LispForm::Symbol(k), LispForm::Number(n)) = (&w[0], &w[1]) {
                                    if k == ":length" { length = *n as usize; }
                                }
                            }
                            let tumor = ctx.region.tumor_sequence();
                            let mut cands = Vec::new();
                            if tumor.len() >= length {
                                for start in 0..=(tumor.len() - length) {
                                    if let Some(w) = tumor.window(start, length) {
                                        cands.push(Candidate {
                                            sequence: w.reverse_complement(),
                                            modality: ctx.modality,
                                            target_offset: start,
                                            source_expr: src.to_string(),
                                        });
                                    }
                                }
                            }
                            Ok(EvalResult { candidates: cands, expression: src.to_string() })
                        }
                        _ => Err(EvalError::UnknownForm(head.clone())),
                    }
                } else {
                    Err(EvalError::Type)
                }
            }
            _ => Err(EvalError::Type),
        }
    }
}

// ---------- Scoring (same as before) ----------
#[derive(Clone, Debug)]
pub struct Scored {
    pub candidate: Candidate,
    pub on_target: f32,
    pub allele_spec: f32,
    pub composite: f32,
}

fn score(c: &Candidate, region: &TumorRegion) -> Scored {
    let tumor = region.tumor_sequence();
    let guide = &c.sequence;
    let rc = guide.reverse_complement();
    let mut matches = 0;
    for i in 0..rc.len().min(tumor.len().saturating_sub(c.target_offset)) {
        if c.target_offset + i < tumor.len() && rc.bases[i] == tumor.bases[c.target_offset + i] {
            matches += 1;
        }
    }
    let on_target = if guide.len() > 0 { matches as f32 / guide.len() as f32 } else { 0.0 };

    let mut spec = 0.0;
    let mut vc = 0;
    for v in &region.variants {
        if v.offset >= c.target_offset && v.offset < c.target_offset + guide.len() {
            vc += 1;
            let local = v.offset - c.target_offset;
            if local < rc.len() && rc.bases[local] == v.alt { spec += 1.0; }
        }
    }
    let allele_spec = if vc > 0 { spec / vc as f32 } else { 0.3 };
    let composite = 0.6 * on_target + 0.4 * allele_spec;

    Scored { candidate: c.clone(), on_target, allele_spec, composite }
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
    ];

    let evaluator = PrimitiveEvaluator;
    let expressions = [
        "(generate :length 21)",
        "(rc (window (tumor-seq) 30 21))",
        "'(generate :length 21 :over variants)",  // quoted template
        "(rc (window (tumor-seq) 20 21))",
    ];

    println!("=== End-to-end: Lisp expressions → candidates → scores ===\n");

    for region in &regions {
        println!("Region: {} ", region.name);
        let ctx = EvalContext { region, modality: Modality::SiRNA };

        for expr in &expressions {
            match evaluator.eval_str(expr, &ctx) {
                Ok(result) => {
                    let mut scored: Vec<_> = result.candidates.iter().map(|c| score(c, region)).collect();
                    scored.sort_by(|a, b| b.composite.partial_cmp(&a.composite).unwrap());
                    println!("  Expr: {}", expr);
                    println!("    → {} candidates, top composite: {:.3}",
                        scored.len(),
                        scored.first().map(|s| s.composite).unwrap_or(0.0));
                    if let Some(top) = scored.first() {
                        println!("      {}", top.candidate.sequence.as_str());
                    }
                }
                Err(e) => println!("  Expr: {} → error: {:?}", expr, e),
            }
        }
        println!();
    }

    // Write one FASTA from a generate expression
    let kras = &regions[0];
    let ctx = EvalContext { region: kras, modality: Modality::SiRNA };
    if let Ok(result) = evaluator.eval_str("(generate :length 21)", &ctx) {
        let mut scored: Vec<_> = result.candidates.iter().map(|c| score(c, kras)).collect();
        scored.sort_by(|a, b| b.composite.partial_cmp(&a.composite).unwrap());
        let path = "/workspace/artifacts/e2e_KRAS.fasta";
        let mut f = std::fs::File::create(path).unwrap();
        for (i, s) in scored.iter().take(5).enumerate() {
            writeln!(f, ">KRAS|siRNA|rank{}|comp={:.3}|expr={}", i+1, s.composite, s.candidate.source_expr).unwrap();
            writeln!(f, "{}", s.candidate.sequence.as_str()).unwrap();
        }
        println!("Wrote {}", path);
    }

    println!("\nArchitecture pinned:");
    println!("  Agent/LLM emits Lisp generator expressions (with quoting for templates)");
    println!("  Rust PrimitiveEvaluator turns them into Candidates via sequence primitives");
    println!("  Scoring + FASTA output unchanged");
    println!("  Ready for shared-pool provenance (expression stored with each candidate)");
}
