//! Mini-Lean 4 Formal Proof Language Lexer, Parser, De Bruijn Elaborator & `by auto_eq` Tactic Synthesizer.
//!
//! Compiles human-readable dependent-type `.pf` scripts (`axiom`, `theorem`, `Pi`/`forall`, `->`,
//! `fun =>`, `Eq`, `refl`, `subst`, `Prop`, `Type u`, and LCF-style automated proof tactic
//! `by auto_eq`) into core Calculus of Constructions De Bruijn terms and verifies every
//! proof inside the trusted `proofforge` kernel!

use std::collections::VecDeque;

use crate::proofforge::{beta_reduce_top, infer_type, is_def_eq, normalize, shift, GlobalEnv, Term};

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
    KwDef,
    KwTheorem,
    KwPi,
    KwFun,
    KwProp,
    KwType,
    KwEq,
    KwRefl,
    KwSubst,
    KwNat,
    KwZero,
    KwSucc,
    KwNatRec,
    KwBy,
    KwAutoEq,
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
            '(' => {
                toks.push(Tok::LParen);
                i += 1;
                continue;
            }
            ')' => {
                toks.push(Tok::RParen);
                i += 1;
                continue;
            }
            ':' => {
                toks.push(Tok::Colon);
                i += 1;
                continue;
            }
            ',' => {
                toks.push(Tok::Comma);
                i += 1;
                continue;
            }
            ';' => {
                toks.push(Tok::Semi);
                i += 1;
                continue;
            }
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
                "def" => Tok::KwDef,
                "theorem" => Tok::KwTheorem,
                "Pi" | "forall" => Tok::KwPi,
                "fun" => Tok::KwFun,
                "Prop" => Tok::KwProp,
                "Type" => Tok::KwType,
                "Eq" => Tok::KwEq,
                "refl" => Tok::KwRefl,
                "subst" => Tok::KwSubst,
                "Nat" => Tok::KwNat,
                "zero" => Tok::KwZero,
                "succ" => Tok::KwSucc,
                "nat_rec" => Tok::KwNatRec,
                "by" => Tok::KwBy,
                "auto_eq" => Tok::KwAutoEq,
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

// ============================================================================
// LCF-Style Automated Equational Tactic Synthesizer (`by auto_eq`)
// Synthesizes pure De Bruijn Calculus of Constructions proof terms and feeds
// them to the trusted `GlobalEnv::verify_theorem` kernel!
// ============================================================================

fn mk_sym_proof(ty: &Term, x: &Term, y: &Term, p_xy: &Term) -> Term {
    // Motive: fun (w : ty) => Eq ty w x
    let motive = Term::Lam(
        Box::new(ty.clone()),
        Box::new(Term::Eq(
            Box::new(shift(ty, 1, 0)),
            Box::new(Term::Var(0)),
            Box::new(shift(x, 1, 0)),
        )),
    );
    Term::EqSubst {
        ty: Box::new(ty.clone()),
        x: Box::new(x.clone()),
        motive: Box::new(motive),
        base: Box::new(Term::Refl(Box::new(ty.clone()), Box::new(x.clone()))),
        y: Box::new(y.clone()),
        eq_proof: Box::new(p_xy.clone()),
    }
}

fn mk_trans_proof(ty: &Term, x: &Term, y: &Term, z: &Term, p_xy: &Term, p_yz: &Term) -> Term {
    // Motive: fun (w : ty) => Eq ty x w
    let motive = Term::Lam(
        Box::new(ty.clone()),
        Box::new(Term::Eq(
            Box::new(shift(ty, 1, 0)),
            Box::new(shift(x, 1, 0)),
            Box::new(Term::Var(0)),
        )),
    );
    Term::EqSubst {
        ty: Box::new(ty.clone()),
        x: Box::new(y.clone()),
        motive: Box::new(motive),
        base: Box::new(p_xy.clone()),
        y: Box::new(z.clone()),
        eq_proof: Box::new(p_yz.clone()),
    }
}

fn mk_congr_proof(
    dom_ty: &Term,
    cod_ty: &Term,
    f: &Term,
    a1: &Term,
    a2: &Term,
    p_a1_a2: &Term,
) -> Term {
    // Motive: fun (w : dom_ty) => Eq cod_ty (f a1) (f w)
    let f_sh = shift(f, 1, 0);
    let a1_sh = shift(a1, 1, 0);
    let motive = Term::Lam(
        Box::new(dom_ty.clone()),
        Box::new(Term::Eq(
            Box::new(shift(cod_ty, 1, 0)),
            Box::new(Term::App(Box::new(f_sh.clone()), Box::new(a1_sh))),
            Box::new(Term::App(Box::new(f_sh), Box::new(Term::Var(0)))),
        )),
    );
    let f_a1 = Term::App(Box::new(f.clone()), Box::new(a1.clone()));
    Term::EqSubst {
        ty: Box::new(dom_ty.clone()),
        x: Box::new(a1.clone()),
        motive: Box::new(motive),
        base: Box::new(Term::Refl(Box::new(cod_ty.clone()), Box::new(f_a1))),
        y: Box::new(a2.clone()),
        eq_proof: Box::new(p_a1_a2.clone()),
    }
}

fn collect_subterms(term: &Term, out: &mut Vec<Term>) {
    let norm_t = normalize(term);
    if !out.contains(&norm_t) {
        out.push(norm_t.clone());
    }
    if let Term::App(f, arg) = norm_t {
        collect_subterms(&f, out);
        collect_subterms(&arg, out);
    }
}

fn synthesize_auto_eq(env: &GlobalEnv, ctx: &[Term], goal_ty: &Term, depth: usize) -> Result<Term, String> {
    if depth > 14 {
        return Err("Tactic `auto_eq` exceeded recursion depth".into());
    }
    let norm_goal = normalize(goal_ty);
    match norm_goal {
        Term::Pi(dom, cod) => {
            let mut next_ctx = Vec::with_capacity(ctx.len() + 1);
            next_ctx.push(shift(&dom, 1, 0));
            for c in ctx {
                next_ctx.push(shift(c, 1, 0));
            }
            let body_proof = synthesize_auto_eq(env, &next_ctx, &cod, depth + 1)?;
            Ok(Term::Lam(dom, Box::new(body_proof)))
        }
        Term::Eq(ty_a, lhs, rhs) => solve_eq_goal(env, ctx, &ty_a, &lhs, &rhs, depth),
        other => Err(format!("Tactic `auto_eq` expects Pi or Eq goal, got {other:?}")),
    }
}

fn solve_eq_goal(
    env: &GlobalEnv,
    ctx: &[Term],
    ty_a: &Term,
    lhs: &Term,
    rhs: &Term,
    depth: usize,
) -> Result<Term, String> {
    let nl = normalize(lhs);
    let nr = normalize(rhs);
    if nl == nr {
        return Ok(Term::Refl(Box::new(ty_a.clone()), Box::new(nl)));
    }

    // Collect candidate subterms from lhs and rhs for universal axiom instantiation
    let mut subterms = Vec::new();
    collect_subterms(&nl, &mut subterms);
    collect_subterms(&nr, &mut subterms);
    // Expand subterms by one extra round of global rewrite targets so chained cascades
    // like SSPJ(SSPJ(SSPJ(h))) -> SSPJ(SSPJ(h)) -> SSPJ(h) -> h have all intermediate subterms!
    for _ in 0..3 {
        let snapshot = subterms.clone();
        for (cname, cty) in &env.declarations {
            if let Term::Pi(dom, cod) = normalize(cty) {
                for cand in &snapshot {
                    if let Ok(cand_ty) = infer_type(env, ctx, cand) {
                        if is_def_eq(&cand_ty, &dom) {
                            let inst_cod = normalize(&beta_reduce_top(&cod, cand));
                            if let Term::Eq(_, u, v) = inst_cod {
                                collect_subterms(&u, &mut subterms);
                                collect_subterms(&v, &mut subterms);
                            }
                        }
                    }
                    let _ = cname;
                }
            }
        }
    }

    // Gather all atomic 1-step directed equality edges (u -> v, proof) of type `Eq ty_a u v`
    let mut edges: Vec<(Term, Term, Term)> = Vec::new();

    // 1. Local context equality hypotheses `Var(k) : Eq ty' u v`
    for (k, h_ty) in ctx.iter().enumerate() {
        if let Term::Eq(hty, u, v) = normalize(h_ty) {
            if is_def_eq(&hty, ty_a) {
                let u_t = *u;
                let v_t = *v;
                let p = Term::Var(k);
                let sym_p = mk_sym_proof(ty_a, &u_t, &v_t, &p);
                edges.push((u_t.clone(), v_t.clone(), p));
                edges.push((v_t, u_t, sym_p));
            }
        }
    }

    // 2. Global universally quantified 1-arg equational axioms/theorems `c : Pi (x : D), Eq ty' u v`
    for (cname, cty) in &env.declarations {
        if let Term::Pi(dom, cod) = normalize(cty) {
            for cand in &subterms {
                if let Ok(cand_ty) = infer_type(env, ctx, cand) {
                    if is_def_eq(&cand_ty, &dom) {
                        let inst_cod = normalize(&beta_reduce_top(&cod, cand));
                        if let Term::Eq(eq_ty, u, v) = inst_cod {
                            if is_def_eq(&eq_ty, ty_a) {
                                let u_t = *u;
                                let v_t = *v;
                                let p = Term::App(
                                    Box::new(Term::Const(cname.clone())),
                                    Box::new(cand.clone()),
                                );
                                let sym_p = mk_sym_proof(ty_a, &u_t, &v_t, &p);
                                edges.push((u_t.clone(), v_t.clone(), p));
                                edges.push((v_t, u_t, sym_p));
                            }
                        }
                    }
                }
            }
        }
    }

    // 3. Function Congruence Lifting: if subterm `f(a1)` and `f(a2)` exist and we can prove `a1 = a2`
    if depth <= 10 {
        if let (Term::App(f1, a1), Term::App(f2, a2)) = (&nl, &nr) {
            if f1 == f2 {
                if let Ok(Term::Pi(dom_ty, cod_ty)) = infer_type(env, ctx, f1).map(|t| normalize(&t))
                {
                    // Non-dependent codomain implies shift(&cod_ty, -1, 0) is well-scoped if Var(0) unused
                    let cod_in_ctx = beta_reduce_top(&cod_ty, a1);
                    if is_def_eq(&cod_in_ctx, ty_a) {
                        if let Ok(p_arg) = solve_eq_goal(env, ctx, &dom_ty, a1, a2, depth + 2) {
                            let p_congr = mk_congr_proof(&dom_ty, ty_a, f1, a1, a2, &p_arg);
                            return Ok(p_congr);
                        }
                    }
                }
            }
        }
    }

    // 4. BFS Shortest-Path Equational Chain from `nl` to `nr`
    let mut visited: Vec<(Term, Term)> = vec![(nl.clone(), Term::Refl(Box::new(ty_a.clone()), Box::new(nl.clone())))];
    let mut queue: VecDeque<usize> = VecDeque::new();
    queue.push_back(0);

    while let Some(curr_idx) = queue.pop_front() {
        if visited.len() > 256 {
            break;
        }
        let (curr_term, curr_proof) = visited[curr_idx].clone();
        for (u, v, step_proof) in &edges {
            if &curr_term == u && !visited.iter().any(|(t, _)| t == v) {
                let chained = if curr_term == nl {
                    step_proof.clone()
                } else {
                    mk_trans_proof(ty_a, &nl, &curr_term, v, &curr_proof, step_proof)
                };
                if v == &nr {
                    return Ok(chained);
                }
                let next_id = visited.len();
                visited.push((v.clone(), chained));
                queue.push_back(next_id);
            }
        }
    }

    Err(format!(
        "Tactic `auto_eq` could not prove equality between `{nl:?}` and `{nr:?}`"
    ))
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    defs: Vec<(String, Term)>,
}

impl Parser {
    fn lookup_def(&self, name: &str) -> Option<&Term> {
        self.defs.iter().rev().find(|(n, _)| n == name).map(|(_, t)| t)
    }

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
            Tok::Ident(_) | Tok::LParen | Tok::KwProp | Tok::KwType | Tok::KwNat | Tok::KwZero
        )
    }

    fn parse_app(&mut self, scope: &mut Vec<String>) -> Result<Term, String> {
        match self.peek() {
            Tok::KwSucc => {
                self.next();
                let n = self.parse_atom(scope)?;
                Ok(Term::Succ(Box::new(n)))
            }
            Tok::KwNatRec => {
                self.next();
                let motive = self.parse_atom(scope)?;
                let base = self.parse_atom(scope)?;
                let step = self.parse_atom(scope)?;
                let target = self.parse_atom(scope)?;
                Ok(Term::NatRec {
                    motive: Box::new(motive),
                    base: Box::new(base),
                    step: Box::new(step),
                    target: Box::new(target),
                })
            }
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
            Tok::KwNat => Ok(Term::Nat),
            Tok::KwZero => Ok(Term::Zero),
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
                for (rev_idx, bound) in scope.iter().rev().enumerate() {
                    if !bound.is_empty() && bound == &name {
                        return Ok(Term::Var(rev_idx));
                    }
                }
                if let Some(closed_body) = self.lookup_def(&name) {
                    return Ok(closed_body.clone());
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
    pub tactics_synthesized: usize,
    pub kernel_scope: &'static str,
    pub proof_status: &'static str,
}

/// Parses, synthesizes `by auto_eq` tactics, and mechanically verifies an entire `.pf` script!
pub fn check_proof_script(script: &str) -> Result<ProofCheckSummary, String> {
    let toks = tokenize(script)?;
    let mut parser = Parser {
        toks,
        pos: 0,
        defs: Vec::new(),
    };
    let mut env = GlobalEnv::new();
    let mut axioms_loaded = Vec::new();
    let mut theorems_verified = Vec::new();
    let mut tactics_synthesized = 0usize;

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
            Tok::KwDef => {
                let name = parser.expect_ident()?;
                parser.expect(&Tok::Colon)?;
                let mut scope = Vec::new();
                let expected_ty = parser.parse_expr(&mut scope)?;
                parser.expect(&Tok::ColonEq)?;
                let mut body_scope = Vec::new();
                let body = parser.parse_expr(&mut body_scope)?;
                parser.expect(&Tok::Semi)?;
                // Verify closed definition body inside trusted kernel before allowing unfolding!
                env.verify_theorem(&name, expected_ty, body.clone())?;
                parser.defs.push((name, body));
            }
            Tok::KwTheorem => {
                let name = parser.expect_ident()?;
                parser.expect(&Tok::Colon)?;
                let mut scope = Vec::new();
                let expected_ty = parser.parse_expr(&mut scope)?;
                parser.expect(&Tok::ColonEq)?;
                let proof = if parser.peek() == &Tok::KwBy {
                    parser.next();
                    parser.expect(&Tok::KwAutoEq)?;
                    tactics_synthesized += 1;
                    synthesize_auto_eq(&env, &[], &expected_ty, 0)?
                } else {
                    let mut pf_scope = Vec::new();
                    parser.parse_expr(&mut pf_scope)?
                };
                parser.expect(&Tok::Semi)?;
                // LCF Guarantee: Every proof (manual or tactic-synthesized) MUST pass the trusted kernel!
                env.verify_theorem(&name, expected_ty, proof)?;
                theorems_verified.push(name);
            }
            other => return Err(format!("Expected `axiom` or `theorem`, got {other:?}")),
        }
    }

    let proof_status = if axioms_loaded.is_empty() {
        "closed_relative_to_kernel"
    } else {
        "conditional_on_declared_axioms"
    };
    Ok(ProofCheckSummary {
        axioms_loaded,
        theorems_verified,
        tactics_synthesized,
        kernel_scope: "custom_mini_lean_dependent_equality_subset_not_full_cic",
        proof_status,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mini_lean_dsl_theorems_and_forged_rejection() {
        let src = r#"
            axiom LatentVec : Type 0;
            axiom proj_par  : LatentVec -> LatentVec;
            axiom sspj_op   : LatentVec -> LatentVec;
            axiom ax_decomp : Pi (h : LatentVec), Eq LatentVec (proj_par (sspj_op h)) (proj_par (proj_par h));
            axiom ax_idemp  : Pi (h : LatentVec), Eq LatentVec (proj_par (proj_par h)) (proj_par h);

            theorem eq_sym : Pi (A : Type 0), Pi (x : A), Pi (y : A), Eq A x y -> Eq A y x :=
              by auto_eq;

            theorem congr_arg : Pi (A : Type 0), Pi (B : Type 0), Pi (f : A -> B),
                                Pi (x : A), Pi (y : A), Eq A x y -> Eq B (f x) (f y) :=
              by auto_eq;

            theorem eq_trans : Pi (A : Type 0), Pi (x : A), Pi (y : A), Pi (z : A),
                               Eq A x y -> Eq A y z -> Eq A x z :=
              by auto_eq;

            theorem sspj_zero_distortion : Pi (h : LatentVec), Eq LatentVec (proj_par (sspj_op h)) (proj_par h) :=
              by auto_eq;

            theorem sspj_quad_cascade :
              forall (h : LatentVec), Eq LatentVec (proj_par (sspj_op (sspj_op (sspj_op (sspj_op h))))) (proj_par h) :=
              by auto_eq;
        "#;

        let summary = check_proof_script(src).expect("Tactic-synthesized .pf script must verify!");
        assert_eq!(summary.axioms_loaded.len(), 5);
        assert_eq!(summary.theorems_verified.len(), 5);
        assert_eq!(summary.tactics_synthesized, 5);
        assert_eq!(
            summary.kernel_scope,
            "custom_mini_lean_dependent_equality_subset_not_full_cic"
        );
        assert_eq!(summary.proof_status, "conditional_on_declared_axioms");

        let bad_tactic = r#"
            theorem false_claim : forall (A : Type 0), forall (x : A), forall (y : A), Eq A x y :=
              by auto_eq;
        "#;
        assert!(check_proof_script(bad_tactic).is_err());
    }
}
