//! `ProofForge` — Custom Mini-Lean-style dependent-equality kernel subset.
//!
//! Verifies proof terms using De Bruijn indices, predicative universes `Sort(u)`, dependent
//! products `Pi(A, B)`, lambdas/applications, beta normalization, intentional equality
//! `Eq(A, x, y)`, Leibniz transport, and a `Nat`/`nat_rec` subset.
//!
//! This is not a full Calculus of Inductive Constructions or Lean 4 kernel: it has no general
//! inductive families, universe polymorphism, quotient/recursor library, or mathlib. Every
//! declared axiom remains trusted; SSPJ theorems are conditional on the explicit domain axioms
//! `ax_orth_decomp` and `ax_proj_idemp`.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Term {
    /// De Bruijn variable index (0 = innermost binder)
    Var(usize),
    /// Universe Sort(0) = Prop (impredicative), Sort(u >= 1) = Type_{u-1}
    Sort(usize),
    /// Dependent function space: Pi (x : A), B  (B binds Var(0))
    Pi(Box<Term>, Box<Term>),
    /// Lambda abstraction: fun (x : A) => body  (body binds Var(0))
    Lam(Box<Term>, Box<Term>),
    /// Function application: (f a)
    App(Box<Term>, Box<Term>),
    /// Propositional Equality type: Eq A x y : Sort(0)
    Eq(Box<Term>, Box<Term>, Box<Term>),
    /// Reflexivity proof constructor: Refl A x : Eq A x x
    Refl(Box<Term>, Box<Term>),
    /// Paulin-Mohring J-eliminator:
    /// EqInd(A, x, P, base, y, eq_proof) : P[y, eq_proof]
    /// where P is a motive binding (y : A) and (p : Eq A x y), i.e. Pi (y:A), Pi (p: Eq A x y), Sort(u)
    /// here simplified to Leibniz transport `EqSubst(A, x, P_unary, base_px, y, proof_xy) : P(y)`
    /// where `P_unary : Pi (_ : A), Sort(u)`!
    EqSubst {
        ty: Box<Term>,
        x: Box<Term>,
        motive: Box<Term>,
        base: Box<Term>,
        y: Box<Term>,
        eq_proof: Box<Term>,
    },
    /// Domain constant / axiom reference from verified environment
    Const(String),
    /// Inductive Natural Number Type `Nat : Type 0`
    Nat,
    /// Inductive Base Constructor `zero : Nat`
    Zero,
    /// Inductive Successor Constructor `succ n : Nat`
    Succ(Box<Term>),
    /// Dependent Eliminator / Induction Principle `nat_rec P base step target : P target`
    NatRec {
        motive: Box<Term>,
        base: Box<Term>,
        step: Box<Term>,
        target: Box<Term>,
    },
}

#[derive(Debug, Clone)]
pub struct GlobalEnv {
    pub declarations: Vec<(String, Term)>,
}

impl GlobalEnv {
    pub fn new() -> Self {
        Self { declarations: Vec::new() }
    }

    /// Declares an axiom after checking its type is a valid Sort(u).
    pub fn add_axiom(&mut self, name: &str, ty: Term) -> Result<(), String> {
        let sort = infer_type(self, &[], &ty)?;
        match normalize(&sort) {
            Term::Sort(_) => {
                self.declarations.push((name.to_string(), ty));
                Ok(())
            }
            other => Err(format!("Axiom `{name}` type is not a Sort: {other:?}")),
        }
    }

    /// Verifies a theorem proof against `expected_ty` and registers it in the trusted kernel!
    pub fn verify_theorem(&mut self, name: &str, expected_ty: Term, proof: Term) -> Result<(), String> {
        let ty_sort = infer_type(self, &[], &expected_ty)?;
        if !matches!(normalize(&ty_sort), Term::Sort(_)) {
            return Err(format!("Theorem `{name}` statement is not a valid Sort"));
        }
        let actual_ty = infer_type(self, &[], &proof)?;
        if !is_def_eq(&actual_ty, &expected_ty) {
            return Err(format!(
                "Type mismatch in theorem `{name}`:\n  Expected: {:?}\n  Inferred: {:?}",
                normalize(&expected_ty),
                normalize(&actual_ty)
            ));
        }
        self.declarations.push((name.to_string(), expected_ty));
        Ok(())
    }

    pub fn lookup(&self, name: &str) -> Option<&Term> {
        self.declarations.iter().rev().find(|(n, _)| n == name).map(|(_, t)| t)
    }
}

/// Shifts free De Bruijn indices >= `cutoff` by `delta`.
pub fn shift(term: &Term, delta: isize, cutoff: usize) -> Term {
    match term {
        Term::Var(i) => {
            if *i >= cutoff {
                Term::Var(((*i as isize) + delta) as usize)
            } else {
                Term::Var(*i)
            }
        }
        Term::Sort(u) => Term::Sort(*u),
        Term::Const(c) => Term::Const(c.clone()),
        Term::Nat => Term::Nat,
        Term::Zero => Term::Zero,
        Term::Succ(n) => Term::Succ(Box::new(shift(n, delta, cutoff))),
        Term::NatRec { motive, base, step, target } => Term::NatRec {
            motive: Box::new(shift(motive, delta, cutoff)),
            base: Box::new(shift(base, delta, cutoff)),
            step: Box::new(shift(step, delta, cutoff)),
            target: Box::new(shift(target, delta, cutoff)),
        },
        Term::Pi(a, b) => Term::Pi(
            Box::new(shift(a, delta, cutoff)),
            Box::new(shift(b, delta, cutoff + 1)),
        ),
        Term::Lam(a, body) => Term::Lam(
            Box::new(shift(a, delta, cutoff)),
            Box::new(shift(body, delta, cutoff + 1)),
        ),
        Term::App(f, arg) => Term::App(
            Box::new(shift(f, delta, cutoff)),
            Box::new(shift(arg, delta, cutoff)),
        ),
        Term::Eq(a, x, y) => Term::Eq(
            Box::new(shift(a, delta, cutoff)),
            Box::new(shift(x, delta, cutoff)),
            Box::new(shift(y, delta, cutoff)),
        ),
        Term::Refl(a, x) => Term::Refl(
            Box::new(shift(a, delta, cutoff)),
            Box::new(shift(x, delta, cutoff)),
        ),
        Term::EqSubst { ty, x, motive, base, y, eq_proof } => Term::EqSubst {
            ty: Box::new(shift(ty, delta, cutoff)),
            x: Box::new(shift(x, delta, cutoff)),
            motive: Box::new(shift(motive, delta, cutoff)),
            base: Box::new(shift(base, delta, cutoff)),
            y: Box::new(shift(y, delta, cutoff)),
            eq_proof: Box::new(shift(eq_proof, delta, cutoff)),
        },
    }
}

/// Capture-avoiding substitution `term[target_idx := replacement]` followed by unshifting when beta-reducing.
pub fn subst(term: &Term, target_idx: usize, rep: &Term) -> Term {
    match term {
        Term::Var(i) => {
            if *i == target_idx {
                rep.clone()
            } else {
                Term::Var(*i)
            }
        }
        Term::Sort(u) => Term::Sort(*u),
        Term::Const(c) => Term::Const(c.clone()),
        Term::Nat => Term::Nat,
        Term::Zero => Term::Zero,
        Term::Succ(n) => Term::Succ(Box::new(subst(n, target_idx, rep))),
        Term::NatRec { motive, base, step, target } => Term::NatRec {
            motive: Box::new(subst(motive, target_idx, rep)),
            base: Box::new(subst(base, target_idx, rep)),
            step: Box::new(subst(step, target_idx, rep)),
            target: Box::new(subst(target, target_idx, rep)),
        },
        Term::Pi(a, b) => Term::Pi(
            Box::new(subst(a, target_idx, rep)),
            Box::new(subst(b, target_idx + 1, &shift(rep, 1, 0))),
        ),
        Term::Lam(a, body) => Term::Lam(
            Box::new(subst(a, target_idx, rep)),
            Box::new(subst(body, target_idx + 1, &shift(rep, 1, 0))),
        ),
        Term::App(f, arg) => Term::App(
            Box::new(subst(f, target_idx, rep)),
            Box::new(subst(arg, target_idx, rep)),
        ),
        Term::Eq(a, x, y) => Term::Eq(
            Box::new(subst(a, target_idx, rep)),
            Box::new(subst(x, target_idx, rep)),
            Box::new(subst(y, target_idx, rep)),
        ),
        Term::Refl(a, x) => Term::Refl(
            Box::new(subst(a, target_idx, rep)),
            Box::new(subst(x, target_idx, rep)),
        ),
        Term::EqSubst { ty, x, motive, base, y, eq_proof } => Term::EqSubst {
            ty: Box::new(subst(ty, target_idx, rep)),
            x: Box::new(subst(x, target_idx, rep)),
            motive: Box::new(subst(motive, target_idx, rep)),
            base: Box::new(subst(base, target_idx, rep)),
            y: Box::new(subst(y, target_idx, rep)),
            eq_proof: Box::new(subst(eq_proof, target_idx, rep)),
        },
    }
}

pub fn beta_reduce_top(body: &Term, arg: &Term) -> Term {
    let shifted_arg = shift(arg, 1, 0);
    let subbed = subst(body, 0, &shifted_arg);
    shift(&subbed, -1, 0)
}

/// Full strong beta + iota (EqSubst on Refl) normalization.
pub fn normalize(term: &Term) -> Term {
    match term {
        Term::Var(_) | Term::Sort(_) | Term::Const(_) | Term::Nat | Term::Zero => term.clone(),
        Term::Succ(n) => Term::Succ(Box::new(normalize(n))),
        Term::NatRec { motive, base, step, target } => {
            let nt = normalize(target);
            match nt {
                Term::Zero => normalize(base),
                Term::Succ(pred) => {
                    let rec_val = Term::NatRec {
                        motive: motive.clone(),
                        base: base.clone(),
                        step: step.clone(),
                        target: pred.clone(),
                    };
                    let s_k = Term::App(step.clone(), pred);
                    normalize(&Term::App(Box::new(s_k), Box::new(rec_val)))
                }
                other => Term::NatRec {
                    motive: Box::new(normalize(motive)),
                    base: Box::new(normalize(base)),
                    step: Box::new(normalize(step)),
                    target: Box::new(other),
                },
            }
        }
        Term::Pi(a, b) => Term::Pi(Box::new(normalize(a)), Box::new(normalize(b))),
        Term::Lam(a, body) => Term::Lam(Box::new(normalize(a)), Box::new(normalize(body))),
        Term::App(f, arg) => {
            let nf = normalize(f);
            let narg = normalize(arg);
            if let Term::Lam(_, body) = nf {
                normalize(&beta_reduce_top(&body, &narg))
            } else {
                Term::App(Box::new(nf), Box::new(narg))
            }
        }
        Term::Eq(a, x, y) => Term::Eq(
            Box::new(normalize(a)),
            Box::new(normalize(x)),
            Box::new(normalize(y)),
        ),
        Term::Refl(a, x) => Term::Refl(Box::new(normalize(a)), Box::new(normalize(x))),
        Term::EqSubst { ty, x, motive, base, y, eq_proof } => {
            let np = normalize(eq_proof);
            let nb = normalize(base);
            // Iota-reduction: transporting across `Refl` reduces directly to `base`!
            if matches!(np, Term::Refl(_, _)) {
                nb
            } else {
                Term::EqSubst {
                    ty: Box::new(normalize(ty)),
                    x: Box::new(normalize(x)),
                    motive: Box::new(normalize(motive)),
                    base: Box::new(nb),
                    y: Box::new(normalize(y)),
                    eq_proof: Box::new(np),
                }
            }
        }
    }
}

pub fn is_def_eq(t1: &Term, t2: &Term) -> bool {
    normalize(t1) == normalize(t2)
}

/// Trusted Type Inference Kernel.
/// `ctx`: local context where `ctx[0]` is innermost De Bruijn `Var(0)` (already shifted into current scope).
pub fn infer_type(env: &GlobalEnv, ctx: &[Term], term: &Term) -> Result<Term, String> {
    match term {
        Term::Var(i) => ctx
            .get(*i)
            .cloned()
            .ok_or_else(|| format!("Unbound De Bruijn variable #{i}")),

        Term::Sort(u) => Ok(Term::Sort(u + 1)),

        Term::Const(name) => env
            .lookup(name)
            .cloned()
            .ok_or_else(|| format!("Unknown constant `{name}`")),

        Term::Pi(dom, cod) => {
            let s1 = normalize(&infer_type(env, ctx, dom)?);
            let u1 = match s1 {
                Term::Sort(u) => u,
                _ => return Err(format!("Pi domain must be a Sort, got {s1:?}")),
            };
            let mut next_ctx = Vec::with_capacity(ctx.len() + 1);
            next_ctx.push(shift(dom, 1, 0));
            for c in ctx {
                next_ctx.push(shift(c, 1, 0));
            }
            let s2 = normalize(&infer_type(env, &next_ctx, cod)?);
            let u2 = match s2 {
                Term::Sort(u) => u,
                _ => return Err(format!("Pi codomain must be a Sort, got {s2:?}")),
            };
            // Impredicative Prop: if codomain is in Prop (Sort(0)), whole Pi is in Prop!
            let out_u = if u2 == 0 { 0 } else { u1.max(u2) };
            Ok(Term::Sort(out_u))
        }

        Term::Lam(dom, body) => {
            let s1 = normalize(&infer_type(env, ctx, dom)?);
            if !matches!(s1, Term::Sort(_)) {
                return Err(format!("Lambda parameter annotation is not a Sort: {s1:?}"));
            }
            let mut next_ctx = Vec::with_capacity(ctx.len() + 1);
            next_ctx.push(shift(dom, 1, 0));
            for c in ctx {
                next_ctx.push(shift(c, 1, 0));
            }
            let body_ty = infer_type(env, &next_ctx, body)?;
            Ok(Term::Pi(dom.clone(), Box::new(body_ty)))
        }

        Term::App(f, arg) => {
            let f_ty = normalize(&infer_type(env, ctx, f)?);
            match f_ty {
                Term::Pi(dom, cod) => {
                    let arg_ty = infer_type(env, ctx, arg)?;
                    if !is_def_eq(&arg_ty, &dom) {
                        return Err(format!(
                            "Application argument type mismatch: expected {:?}, got {:?}",
                            normalize(&dom),
                            normalize(&arg_ty)
                        ));
                    }
                    Ok(beta_reduce_top(&cod, arg))
                }
                other => Err(format!("Cannot apply non-function of type {other:?}")),
            }
        }

        Term::Eq(ty, x, y) => {
            let s = normalize(&infer_type(env, ctx, ty)?);
            if !matches!(s, Term::Sort(_)) {
                return Err("Eq type argument must be a Sort".into());
            }
            let tx = infer_type(env, ctx, x)?;
            let ty_y = infer_type(env, ctx, y)?;
            if !is_def_eq(&tx, ty) || !is_def_eq(&ty_y, ty) {
                return Err("Eq endpoints do not match carrier type".into());
            }
            Ok(Term::Sort(0))
        }

        Term::Refl(ty, x) => {
            let s = normalize(&infer_type(env, ctx, ty)?);
            if !matches!(s, Term::Sort(_)) {
                return Err("Refl carrier type must be a Sort".into());
            }
            let tx = infer_type(env, ctx, x)?;
            if !is_def_eq(&tx, ty) {
                return Err("Refl term does not match carrier type".into());
            }
            Ok(Term::Eq(ty.clone(), x.clone(), x.clone()))
        }

        Term::EqSubst { ty, x, motive, base, y, eq_proof } => {
            let tx = infer_type(env, ctx, x)?;
            let ty_y = infer_type(env, ctx, y)?;
            if !is_def_eq(&tx, ty) || !is_def_eq(&ty_y, ty) {
                return Err("EqSubst endpoints mismatch carrier type".into());
            }
            let motive_ty = normalize(&infer_type(env, ctx, motive)?);
            match motive_ty {
                Term::Pi(m_dom, m_cod) => {
                    if !is_def_eq(&m_dom, ty) || !matches!(normalize(&m_cod), Term::Sort(_)) {
                        return Err("EqSubst motive must have type Pi (_ : A), Sort(u)".into());
                    }
                }
                _ => return Err("EqSubst motive must be a unary predicate".into()),
            }
            let expected_base_ty = Term::App(motive.clone(), x.clone());
            let actual_base_ty = infer_type(env, ctx, base)?;
            if !is_def_eq(&actual_base_ty, &expected_base_ty) {
                return Err("EqSubst base proof does not prove P(x)".into());
            }
            let expected_eq = Term::Eq(ty.clone(), x.clone(), y.clone());
            let actual_eq = infer_type(env, ctx, eq_proof)?;
            if !is_def_eq(&actual_eq, &expected_eq) {
                return Err("EqSubst equality proof does not prove Eq A x y".into());
            }
            Ok(normalize(&Term::App(motive.clone(), y.clone())))
        }

        Term::Nat => Ok(Term::Sort(1)),

        Term::Zero => Ok(Term::Nat),

        Term::Succ(n) => {
            let tn = infer_type(env, ctx, n)?;
            if !is_def_eq(&tn, &Term::Nat) {
                return Err(format!("succ expects Nat, got {:?}", normalize(&tn)));
            }
            Ok(Term::Nat)
        }

        Term::NatRec { motive, base, step, target } => {
            let m_ty = normalize(&infer_type(env, ctx, motive)?);
            match m_ty {
                Term::Pi(m_dom, m_cod) => {
                    if !is_def_eq(&m_dom, &Term::Nat) || !matches!(normalize(&m_cod), Term::Sort(_)) {
                        return Err("nat_rec motive must have type Pi (_ : Nat), Sort(u)".into());
                    }
                }
                _ => return Err("nat_rec motive must be a dependent family over Nat".into()),
            }
            let exp_base = Term::App(motive.clone(), Box::new(Term::Zero));
            let act_base = infer_type(env, ctx, base)?;
            if !is_def_eq(&act_base, &exp_base) {
                return Err(format!(
                    "nat_rec base mismatch: expected {:?}, got {:?}",
                    normalize(&exp_base),
                    normalize(&act_base)
                ));
            }
            // Expected step type: Pi (k : Nat), P k -> P (succ k)
            let m1 = shift(motive, 1, 0);
            let m2 = shift(motive, 2, 0);
            let p_k = Term::App(Box::new(m1), Box::new(Term::Var(0)));
            let p_succ_k = Term::App(
                Box::new(m2),
                Box::new(Term::Succ(Box::new(Term::Var(1)))),
            );
            let exp_step = Term::Pi(
                Box::new(Term::Nat),
                Box::new(Term::Pi(Box::new(p_k), Box::new(p_succ_k))),
            );
            let act_step = infer_type(env, ctx, step)?;
            if !is_def_eq(&act_step, &exp_step) {
                return Err(format!(
                    "nat_rec step mismatch:\n  expected: {:?}\n  got:      {:?}",
                    normalize(&exp_step),
                    normalize(&act_step)
                ));
            }
            let act_target = infer_type(env, ctx, target)?;
            if !is_def_eq(&act_target, &Term::Nat) {
                return Err("nat_rec target must have type Nat".into());
            }
            Ok(normalize(&Term::App(motive.clone(), target.clone())))
        }
    }
}

/// Builds and mechanically checks the Proof-Carrying SSPJ Security & Transitivity Suite!
pub fn verify_sspj_proof_suite() -> Result<Vec<String>, String> {
    use Term::*;
    let mut env = GlobalEnv::new();
    let mut verified = Vec::new();

    // 1. Prove Polymorphic Transitivity of Propositional Equality in pure Lambda-C!
    // Statement: Pi (A : Type_0), Pi (x : A), Pi (y : A), Pi (z : A),
    //            Pi (p1 : Eq A x y), Pi (p2 : Eq A y z), Eq A x z
    // De Bruijn bindings inside 6 lambdas:
    //   p2=Var(0), p1=Var(1), z=Var(2), y=Var(3), x=Var(4), A=Var(5)
    let eq_trans_ty = Pi(
        Box::new(Sort(1)), // A : Type_0
        Box::new(Pi(
            Box::new(Var(0)), // x : A
            Box::new(Pi(
                Box::new(Var(1)), // y : A
                Box::new(Pi(
                    Box::new(Var(2)), // z : A
                    Box::new(Pi(
                        Box::new(Eq(Box::new(Var(3)), Box::new(Var(2)), Box::new(Var(1)))), // p1 : Eq A x y
                        Box::new(Pi(
                            Box::new(Eq(Box::new(Var(4)), Box::new(Var(2)), Box::new(Var(1)))), // p2 : Eq A y z
                            Box::new(Eq(Box::new(Var(5)), Box::new(Var(4)), Box::new(Var(2)))), // Goal: Eq A x z
                        )),
                    )),
                )),
            )),
        )),
    );

    // Proof via EqSubst: transport `p1 : Eq A x y` along `p2 : Eq A y z` using motive `fun (w : A) => Eq A x w`!
    // Inside motive `Lam(A, ...)`, w=Var(0), p2=Var(1), p1=Var(2), z=Var(3), y=Var(4), x=Var(5), A=Var(6)
    let motive = Lam(
        Box::new(Var(5)),
        Box::new(Eq(Box::new(Var(6)), Box::new(Var(5)), Box::new(Var(0)))),
    );
    let body = EqSubst {
        ty: Box::new(Var(5)),
        x: Box::new(Var(3)),        // from y
        motive: Box::new(motive),
        base: Box::new(Var(1)),     // p1 : Eq A x y = Motive(y)
        y: Box::new(Var(2)),        // to z
        eq_proof: Box::new(Var(0)), // p2 : Eq A y z
    };

    let eq_trans_proof = Lam(
        Box::new(Sort(1)),
        Box::new(Lam(
            Box::new(Var(0)),
            Box::new(Lam(
                Box::new(Var(1)),
                Box::new(Lam(
                    Box::new(Var(2)),
                    Box::new(Lam(
                        Box::new(Eq(Box::new(Var(3)), Box::new(Var(2)), Box::new(Var(1)))),
                        Box::new(Lam(
                            Box::new(Eq(Box::new(Var(4)), Box::new(Var(2)), Box::new(Var(1)))),
                            Box::new(body),
                        )),
                    )),
                )),
            )),
        )),
    );

    env.verify_theorem("eq_transitivity", eq_trans_ty, eq_trans_proof)?;
    verified.push("eq_transitivity : forall (A : Type) (x y z : A), x = y -> y = z -> x = z".into());

    // 2. Formalize & Type-Check SSPJ Principal-Subspace Zero-Distortion Theorem!
    // Domain: LatentVec : Type_0, proj_par : LatentVec -> LatentVec, sspj_op : LatentVec -> LatentVec,
    // Axiom 1 (Idempotence): forall h, proj_par (proj_par h) = proj_par h
    // Axiom 2 (Orthogonal Decomposition): forall h, proj_par (sspj_op h) = proj_par (proj_par h)
    // Theorem (SSPJ Principal Invariance): forall h : LatentVec, proj_par (sspj_op h) = proj_par h
    env.add_axiom("LatentVec", Sort(1))?;
    let lv = Const("LatentVec".into());
    let unary_lv = Pi(Box::new(lv.clone()), Box::new(lv.clone()));
    env.add_axiom("proj_par", unary_lv.clone())?;
    env.add_axiom("sspj_op", unary_lv)?;

    let ax_decomp = Pi(
        Box::new(lv.clone()),
        Box::new(Eq(
            Box::new(lv.clone()),
            Box::new(App(Box::new(Const("proj_par".into())), Box::new(App(Box::new(Const("sspj_op".into())), Box::new(Var(0)))))),
            Box::new(App(Box::new(Const("proj_par".into())), Box::new(App(Box::new(Const("proj_par".into())), Box::new(Var(0)))))),
        )),
    );
    env.add_axiom("ax_orth_decomp", ax_decomp)?;

    let ax_idemp = Pi(
        Box::new(lv.clone()),
        Box::new(Eq(
            Box::new(lv.clone()),
            Box::new(App(Box::new(Const("proj_par".into())), Box::new(App(Box::new(Const("proj_par".into())), Box::new(Var(0)))))),
            Box::new(App(Box::new(Const("proj_par".into())), Box::new(Var(0)))),
        )),
    );
    env.add_axiom("ax_proj_idemp", ax_idemp)?;

    // Theorem statement: Pi (h : LatentVec), Eq LatentVec (proj_par (sspj_op h)) (proj_par h)
    let sspj_thm_ty = Pi(
        Box::new(lv.clone()),
        Box::new(Eq(
            Box::new(lv.clone()),
            Box::new(App(Box::new(Const("proj_par".into())), Box::new(App(Box::new(Const("sspj_op".into())), Box::new(Var(0)))))),
            Box::new(App(Box::new(Const("proj_par".into())), Box::new(Var(0)))),
        )),
    );

    // Proof: fun (h : LatentVec) => eq_transitivity LatentVec (proj_par (sspj_op h)) (proj_par (proj_par h)) (proj_par h) (ax_orth_decomp h) (ax_proj_idemp h)
    let t_x = App(Box::new(Const("proj_par".into())), Box::new(App(Box::new(Const("sspj_op".into())), Box::new(Var(0)))));
    let t_y = App(Box::new(Const("proj_par".into())), Box::new(App(Box::new(Const("proj_par".into())), Box::new(Var(0)))));
    let t_z = App(Box::new(Const("proj_par".into())), Box::new(Var(0)));
    let p1 = App(Box::new(Const("ax_orth_decomp".into())), Box::new(Var(0)));
    let p2 = App(Box::new(Const("ax_proj_idemp".into())), Box::new(Var(0)));

    let app_chain = App(
        Box::new(App(
            Box::new(App(
                Box::new(App(
                    Box::new(App(
                        Box::new(App(Box::new(Const("eq_transitivity".into())), Box::new(lv.clone()))),
                        Box::new(t_x),
                    )),
                    Box::new(t_y),
                )),
                Box::new(t_z),
            )),
            Box::new(p1),
        )),
        Box::new(p2),
    );
    let sspj_proof = Lam(Box::new(lv), Box::new(app_chain));

    env.verify_theorem("sspj_principal_zero_distortion", sspj_thm_ty, sspj_proof)?;
    verified.push("sspj_principal_zero_distortion : forall (h : LatentVec), P_||(SSPJ(h)) = P_||(h)".into());

    Ok(verified)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dependent_kernel_and_reject_forged_proof() {
        let thms = verify_sspj_proof_suite().expect("Valid proofs must type-check");
        assert_eq!(thms.len(), 2);

        // Attempt to forge a false theorem: forall (A : Type) (x y : A), x = y using Refl A x!
        // The trusted kernel MUST reject this forged proof!
        let mut env = GlobalEnv::new();
        let false_stmt = Term::Pi(
            Box::new(Term::Sort(1)),
            Box::new(Term::Pi(
                Box::new(Term::Var(0)),
                Box::new(Term::Pi(
                    Box::new(Term::Var(1)),
                    Box::new(Term::Eq(Box::new(Term::Var(2)), Box::new(Term::Var(1)), Box::new(Term::Var(0)))),
                )),
            )),
        );
        let forged_proof = Term::Lam(
            Box::new(Term::Sort(1)),
            Box::new(Term::Lam(
                Box::new(Term::Var(0)),
                Box::new(Term::Lam(
                    Box::new(Term::Var(1)),
                    Box::new(Term::Refl(Box::new(Term::Var(2)), Box::new(Term::Var(1)))),
                )),
            )),
        );
        assert!(env.verify_theorem("forged_eq", false_stmt, forged_proof).is_err());
    }
}
