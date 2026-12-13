//! Mini-Lean 4 Formal Proof Language Lexer, Recursive-Descent Parser & De Bruijn Elaborator.
//!
//! Compiles human-readable dependent-type `.pf` scripts (`axiom`, `theorem`, `Pi`, `->`,
//! `fun =>`, `Eq`, `refl`, `subst`, `Prop`, `Type u`) into core Calculus of Constructions
//! De Bruijn terms and verifies them inside the trusted `proofforge` kernel.

use crate::proofforge::{GlobalEnv, Term};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Ident(String),
    Nat(usize),
    LParen,
    RParen,
    Colon,
    ColonEq,
    Comma,
    Semi,
    Arrow,    // ->
    FatArrow, // =>
    KwAxiom,
    KwTheorem,
    KwPi,
    KwFun,
    KwProp,
    KwType,
    KwEq,
    KwRefl,
    KwSubst,
    Eof,
}

fn tokenize(src: &str) -> Result<Vec<Tok>, String> {
    let mut toks = Vec::new();
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut i = 0;

    while i < n {
        let c = bytes[i] as char;
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        // Line comment `-- ...`
        if i + 1 < n && bytes[i] == b'-' && bytes[i + 1] == b'-' {
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 < n && bytes[i] == b':' && bytes[i + 1] == b'=' {
            toks.push(Tok::ColonEq);
            i += 2;
            continue;
        }
        if i + 1 < n && bytes[i] == b'-' && bytes[i + 1] == b'>' {
            toks.push(Tok::Arrow);
            i += 2;
            continue;
        }
        if i + 1 < n && bytes[i] == b'=' && bytes[i + 1] == b'>' {
            toks.push(Tok::FatArrow);
            i += 2;
            continue;
        }
        match c {
            '(' => { toks.push(Tok::LParen); i += 1; continue; }
            ')' => { toks.push(Tok::RParen); i += 1; continue; }
            ':' => { toks.push(Tok::Colon); i += 1; continue; }
            ',' => { toks.push(Tok::Comma); i += 1; continue; }
            ';' => { toks.push(Tok::Semi); i += 1; continue; }
            _ => {}
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < n && (bytes[i] as char).is_ascii_digit() {
                i += 1;
            }
            let num: usize = src[start..i].parse().map_err(|_| "Invalid integer literal")?;
            toks.push(Tok::Nat(num));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < n {
                let ch = bytes[i] as char;
                if ch.is_ascii_alphanumeric() || ch == '_' || ch == '\'' {
                    i += 1;
                } else {
                    break;
                }
            }
            let word = &src[start..i];
            let tok = match word {
                "axiom" => Tok::KwAxiom,
                "theorem" => Tok::KwTheorem,
                "Pi" | "forall" => Tok::KwPi,
                "fun" => Tok::KwFun,
                "Prop" => Tok::KwProp,
                "Type" => Tok::KwType,
                "Eq" => Tok::KwEq,
                "refl" => Tok::KwRefl,
                "subst" => Tok::KwSubst,
                _ => Tok::Ident(word.to_string()),
            };
            toks.push(tok);
            continue;
        }
        return Err(format!("Unexpected character `{c}` at byte {i}"));
    }
    toks.push(Tok::Eof);
    Ok(toks)
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Tok {
        self.toks.get(self.pos).unwrap_or(&Tok::Eof)
    }

    fn next(&mut self) -> Tok {
        let t = self.peek().clone();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn expect(&mut self, expected: &Tok) -> Result<(), String> {
        let got = self.next();
        if &got == expected {
            Ok(())
        } else {
            Err(format!("Syntax error: expected {expected:?}, got {got:?}"))
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.next() {
            Tok::Ident(s) => Ok(s),
            other => Err(format!("Expected identifier, got {other:?}")),
        }
    }

    /// Parses full expression including `Pi`, `fun`, and right-associative `A -> B`.
    fn parse_expr(&mut self, scope: &mut Vec<String>) -> Result<Term, String> {
        match self.peek() {
            Tok::KwPi => {
                self.next();
                self.expect(&Tok::LParen)?;
                let var_name = self.expect_ident()?;
                self.expect(&Tok::Colon)?;
                let dom = self.parse_expr(scope)?;
                self.expect(&Tok::RParen)?;
                self.expect(&Tok::Comma)?;
                scope.push(var_name);
                let cod = self.parse_expr(scope)?;
                scope.pop();
                Ok(Term::Pi(Box::new(dom), Box::new(cod)))
            }
            Tok::KwFun => {
                self.next();
                self.expect(&Tok::LParen)?;
                let var_name = self.expect_ident()?;
                self.expect(&Tok::Colon)?;
                let dom = self.parse_expr(scope)?;
                self.expect(&Tok::RParen)?;
                self.expect(&Tok::FatArrow)?;
                scope.push(var_name);
                let body = self.parse_expr(scope)?;
                scope.pop();
                Ok(Term::Lam(Box::new(dom), Box::new(body)))
            }
            _ => {
                let lhs = self.parse_app(scope)?;
                if self.peek() == &Tok::Arrow {
                    self.next();
                    // Non-dependent function sugar `A -> B` == `Pi (_ : A), B`
                    scope.push(String::new());
                    let rhs = self.parse_expr(scope)?;
                    scope.pop();
                    Ok(Term::Pi(Box::new(lhs), Box::new(rhs)))
                } else {
                    Ok(lhs)
                }
            }
        }
    }

    fn is_atom_start(&self) -> bool {
        matches!(
            self.peek(),
            Tok::Ident(_) | Tok::LParen | Tok::KwProp | Tok::KwType
        )
    }

    fn parse_app(&mut self, scope: &mut Vec<String>) -> Result<Term, String> {
        match self.peek() {
            Tok::KwEq => {
                self.next();
                let ty = self.parse_atom(scope)?;
                let x = self.parse_atom(scope)?;
                let y = self.parse_atom(scope)?;
                Ok(Term::Eq(Box::new(ty), Box::new(x), Box::new(y)))
            }
            Tok::KwRefl => {
                self.next();
                let ty = self.parse_atom(scope)?;
                let x = self.parse_atom(scope)?;
                Ok(Term::Refl(Box::new(ty), Box::new(x)))
            }
            Tok::KwSubst => {
                self.next();
                let ty = self.parse_atom(scope)?;
                let x = self.parse_atom(scope)?;
                let motive = self.parse_atom(scope)?;
                let base = self.parse_atom(scope)?;
                let y = self.parse_atom(scope)?;
                let eq_proof = self.parse_atom(scope)?;
                Ok(Term::EqSubst {
                    ty: Box::new(ty),
                    x: Box::new(x),
                    motive: Box::new(motive),
                    base: Box::new(base),
                    y: Box::new(y),
                    eq_proof: Box::new(eq_proof),
                })
            }
            _ => {
                let mut head = self.parse_atom(scope)?;
                while self.is_atom_start() {
                    let arg = self.parse_atom(scope)?;
                    head = Term::App(Box::new(head), Box::new(arg));
                }
                Ok(head)
            }
        }
    }

    fn parse_atom(&mut self, scope: &mut Vec<String>) -> Result<Term, String> {
        match self.next() {
            Tok::KwProp => Ok(Term::Sort(0)),
            Tok::KwType => {
                let level = if let Tok::Nat(u) = self.peek().clone() {
                    self.next();
                    u
                } else {
                    0
                };
                Ok(Term::Sort(level + 1))
            }
            Tok::LParen => {
                let inner = self.parse_expr(scope)?;
                self.expect(&Tok::RParen)?;
                Ok(inner)
            }
            Tok::Ident(name) => {
                // Search lexical scope from innermost binder (Var(0)) outward
                for (rev_idx, bound) in scope.iter().rev().enumerate() {
                    if !bound.is_empty() && bound == &name {
                        return Ok(Term::Var(rev_idx));
                    }
                }
                Ok(Term::Const(name))
            }
            other => Err(format!("Unexpected token in atomic expression: {other:?}")),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProofCheckSummary {
    pub axioms_loaded: Vec<String>,
    pub theorems_verified: Vec<String>,
}

/// Parses and mechanically verifies an entire `.pf` Mini-Lean formal proof script!
pub fn check_proof_script(script: &str) -> Result<ProofCheckSummary, String> {
    let toks = tokenize(script)?;
    let mut parser = Parser { toks, pos: 0 };
    let mut env = GlobalEnv::new();
    let mut axioms_loaded = Vec::new();
    let mut theorems_verified = Vec::new();

    while parser.peek() != &Tok::Eof {
        match parser.next() {
            Tok::KwAxiom => {
                let name = parser.expect_ident()?;
                parser.expect(&Tok::Colon)?;
                let mut scope = Vec::new();
                let ty = parser.parse_expr(&mut scope)?;
                parser.expect(&Tok::Semi)?;
                env.add_axiom(&name, ty)?;
                axioms_loaded.push(name);
            }
            Tok::KwTheorem => {
                let name = parser.expect_ident()?;
                parser.expect(&Tok::Colon)?;
                let mut scope = Vec::new();
                let expected_ty = parser.parse_expr(&mut scope)?;
                parser.expect(&Tok::ColonEq)?;
                let mut pf_scope = Vec::new();
                let proof = parser.parse_expr(&mut pf_scope)?;
                parser.expect(&Tok::Semi)?;
                env.verify_theorem(&name, expected_ty, proof)?;
                theorems_verified.push(name);
            }
            other => return Err(format!("Expected `axiom` or `theorem`, got {other:?}")),
        }
    }

    Ok(ProofCheckSummary {
        axioms_loaded,
        theorems_verified,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mini_lean_dsl_theorems_and_forged_rejection() {
        let src = r#"
            -- Formal Verification Suite in Mini-Lean ProofForge DSL
            axiom LatentVec : Type 0;
            axiom proj_par  : LatentVec -> LatentVec;
            axiom sspj_op   : LatentVec -> LatentVec;
            axiom ax_decomp : Pi (h : LatentVec), Eq LatentVec (proj_par (sspj_op h)) (proj_par (proj_par h));
            axiom ax_idemp  : Pi (h : LatentVec), Eq LatentVec (proj_par (proj_par h)) (proj_par h);

            theorem eq_sym : Pi (A : Type 0), Pi (x : A), Pi (y : A), Eq A x y -> Eq A y x :=
              fun (A : Type 0) => fun (x : A) => fun (y : A) => fun (p : Eq A x y) =>
                subst A x (fun (w : A) => Eq A w x) (refl A x) y p;

            theorem congr_arg : Pi (A : Type 0), Pi (B : Type 0), Pi (f : A -> B),
                                Pi (x : A), Pi (y : A), Eq A x y -> Eq B (f x) (f y) :=
              fun (A : Type 0) => fun (B : Type 0) => fun (f : A -> B) =>
              fun (x : A) => fun (y : A) => fun (p : Eq A x y) =>
                subst A x (fun (w : A) => Eq B (f x) (f w)) (refl B (f x)) y p;

            theorem eq_trans : Pi (A : Type 0), Pi (x : A), Pi (y : A), Pi (z : A),
                               Eq A x y -> Eq A y z -> Eq A x z :=
              fun (A : Type 0) => fun (x : A) => fun (y : A) => fun (z : A) =>
              fun (p1 : Eq A x y) => fun (p2 : Eq A y z) =>
                subst A y (fun (w : A) => Eq A x w) p1 z p2;

            theorem sspj_zero_distortion : Pi (h : LatentVec), Eq LatentVec (proj_par (sspj_op h)) (proj_par h) :=
              fun (h : LatentVec) =>
                eq_trans LatentVec (proj_par (sspj_op h)) (proj_par (proj_par h)) (proj_par h)
                         (ax_decomp h) (ax_idemp h);
        "#;

        let summary = check_proof_script(src).expect("Valid .pf script must verify!");
        assert_eq!(summary.axioms_loaded.len(), 5);
        assert_eq!(summary.theorems_verified.len(), 4);

        let bad_src = r#"
            theorem unsound_claim : Pi (A : Type 0), Pi (x : A), Pi (y : A), Eq A x y :=
              fun (A : Type 0) => fun (x : A) => fun (y : A) => refl A x;
        "#;
        assert!(check_proof_script(bad_src).is_err());
    }
}
