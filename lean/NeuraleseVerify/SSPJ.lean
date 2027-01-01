import NeuraleseVerify.Basic

/-!
# Spectral-Subspace Projector Jamming (SSPJ)

Formal core of `neuralese-stego-sspj`: an orthogonal projector `P` onto the
principal semantic subspace `V_∥`, its complementary tail `Q = 1 - P`, and the
SSPJ channel `D_{γ,σ}(h) = P h + γ Q h + σ Q ξ`.  We prove zero principal
distortion, idempotence, orthogonality, Pythagorean energy split, and all-hop
invariance.
-/

namespace Neuralese.SSPJ

/-- A latent vector split into principal (`V_∥`) and tail (`V_⊥`) coordinates. -/
structure V2 where
  par : Rat
  perp : Rat
  deriving DecidableEq, Repr

def dot (u v : V2) : Rat := u.par * v.par + u.perp * v.perp
def normSq (u : V2) : Rat := dot u u

def P (h : V2) : V2 := ⟨h.par, 0⟩
def Q (h : V2) : V2 := ⟨0, h.perp⟩

def add (u v : V2) : V2 := ⟨u.par + v.par, u.perp + v.perp⟩
def smul (c : Rat) (u : V2) : V2 := ⟨c * u.par, c * u.perp⟩

/-- The monotone SSPJ firewall: keep `V_∥`, scale `V_⊥` by `γ`, inject projected noise. -/
def sspj (gamma sigma : Rat) (h xi : V2) : V2 :=
  ⟨h.par, gamma * h.perp + sigma * xi.perp⟩

def sspjFun (gamma sigma : Rat) (xi : V2) (h : V2) : V2 := sspj gamma sigma h xi

theorem P_idem (h : V2) : P (P h) = P h := by rfl
theorem Q_idem (h : V2) : Q (Q h) = Q h := by rfl
theorem P_Q_zero (h : V2) : P (Q h) = ⟨0, 0⟩ := by rfl
theorem Q_P_zero (h : V2) : Q (P h) = ⟨0, 0⟩ := by rfl

theorem P_add (u v : V2) : P (add u v) = add (P u) (P v) := by
  simp [P, add]; grind

theorem P_smul (c : Rat) (u : V2) : P (smul c u) = smul c (P u) := by
  simp [P, smul]

theorem Q_add (u v : V2) : Q (add u v) = add (Q u) (Q v) := by
  simp [Q, add]; grind

theorem Q_smul (c : Rat) (u : V2) : Q (smul c u) = smul c (Q u) := by
  simp [Q, smul]

theorem orth_decomp (h : V2) : h = add (P h) (Q h) := by
  cases h; simp [P, Q, add]; grind

theorem dot_orthogonal (h : V2) : dot (P h) (Q h) = 0 := by
  simp [dot, P, Q]; grind

theorem pythagoras (h : V2) :
    normSq h = normSq (P h) + normSq (Q h) := by
  simp [normSq, dot, P, Q]; grind

theorem projection_contraction (h : V2) :
    normSq (P h) ≤ normSq h := by
  rw [pythagoras h]
  have hq : 0 ≤ normSq (Q h) := by
    simp [normSq, dot, Q]
    have h0 : 0 ≤ h.perp * h.perp := rat_mul_self_nonneg h.perp
    grind
  grind

theorem sspj_principal_invariance (gamma sigma : Rat) (h xi : V2) :
    P (sspj gamma sigma h xi) = P h := by
  simp [P, sspj]

theorem sspj_principal_zero_distortion (gamma sigma : Rat) (h xi : V2) :
    P (sspj gamma sigma h xi) = P (P h) := by
  simp [P, sspj]

theorem sspj_tail_affine (gamma sigma : Rat) (h xi : V2) :
    Q (sspj gamma sigma h xi) = add (smul gamma (Q h)) (smul sigma (Q xi)) := by
  cases h; cases xi; simp [Q, sspj, add, smul]; grind

theorem sspj_kills_tail (h xi : V2) :
    Q (sspj 0 0 h xi) = ⟨0, 0⟩ := by
  cases h; cases xi; simp [Q, sspj]; grind

theorem sspj_annihilates_pure_tail (xi : V2) :
    sspj 0 0 ⟨0, 1⟩ xi = ⟨0, 0⟩ := by
  simp [sspj]; grind

def iter {α : Type} (f : α → α) : Nat → α → α
  | 0, x => x
  | n + 1, x => f (iter f n x)

theorem sspj_iterate_principal (gamma sigma : Rat) (xi h : V2) (n : Nat) :
    P (iter (sspjFun gamma sigma xi) n h) = P h := by
  induction n generalizing h with
  | zero => rfl
  | succ n ih =>
    simp only [iter, sspjFun]
    rw [sspj_principal_invariance]
    exact ih h

theorem sspj_double_cascade (gamma sigma : Rat) (h xi : V2) :
    P (sspjFun gamma sigma xi (sspjFun gamma sigma xi h)) = P h := by
  simp [sspjFun, sspj_principal_invariance]

theorem sspj_additive (gamma sigma : Rat) (u v xi : V2) :
    add (sspj gamma sigma u xi) (sspj gamma sigma v xi) =
      ⟨u.par + v.par, gamma * (u.perp + v.perp) + 2 * sigma * xi.perp⟩ := by
  cases u; cases v; cases xi
  simp only [sspj, add]
  grind

end Neuralese.SSPJ

namespace Neuralese.SSPJ

/-! ### General finite-dimensional SSPJ model

The 2-D `V2` model above is kept for the minimal examples; these definitions
model an arbitrary finite coordinate space `Fin n → Rat` with a principal
subspace cut at coordinate `r` (0 ≤ r ≤ n).  All facts below are pointwise and
therefore kernel-checkable without any sum/eigenbasis machinery. -/

abbrev Vn (n : Nat) := Fin n → Rat

def Pn {n : Nat} (r : Nat) (h : Vn n) : Vn n :=
  fun i => if i.val < r then h i else 0

def Qn {n : Nat} (r : Nat) (h : Vn n) : Vn n :=
  fun i => if i.val < r then 0 else h i

def addn {n : Nat} (u v : Vn n) : Vn n := fun i => u i + v i
def smuln {n : Nat} (c : Rat) (u : Vn n) : Vn n := fun i => c * u i

def sspjn {n : Nat} (r : Nat) (gamma sigma : Rat) (h xi : Vn n) : Vn n :=
  fun i => if i.val < r then h i else gamma * h i + sigma * xi i

theorem Pn_idem {n r : Nat} (h : Vn n) : Pn r (Pn r h) = Pn r h := by
  funext i; by_cases hi : i.val < r <;> simp [Pn, hi] <;> grind

theorem Qn_idem {n r : Nat} (h : Vn n) : Qn r (Qn r h) = Qn r h := by
  funext i; by_cases hi : i.val < r <;> simp [Qn, hi] <;> grind

theorem Pn_Qn_zero {n r : Nat} (h : Vn n) : Pn r (Qn r h) = fun _ => 0 := by
  funext i; by_cases hi : i.val < r <;> simp [Pn, Qn, hi] <;> grind

theorem Qn_Pn_zero {n r : Nat} (h : Vn n) : Qn r (Pn r h) = fun _ => 0 := by
  funext i; by_cases hi : i.val < r <;> simp [Pn, Qn, hi] <;> grind

theorem Pn_add {n r : Nat} (u v : Vn n) : Pn r (addn u v) = addn (Pn r u) (Pn r v) := by
  funext i; by_cases hi : i.val < r <;> simp [Pn, addn, hi] <;> grind

theorem Qn_add {n r : Nat} (u v : Vn n) : Qn r (addn u v) = addn (Qn r u) (Qn r v) := by
  funext i; by_cases hi : i.val < r <;> simp [Qn, addn, hi] <;> grind

theorem Pn_smul {n r : Nat} (c : Rat) (u : Vn n) :
    Pn r (smuln c u) = smuln c (Pn r u) := by
  funext i; by_cases hi : i.val < r <;> simp [Pn, smuln, hi] <;> grind

theorem Qn_smul {n r : Nat} (c : Rat) (u : Vn n) :
    Qn r (smuln c u) = smuln c (Qn r u) := by
  funext i; by_cases hi : i.val < r <;> simp [Qn, smuln, hi] <;> grind

theorem orth_decomp_n {n r : Nat} (h : Vn n) : h = addn (Pn r h) (Qn r h) := by
  funext i; by_cases hi : i.val < r <;> simp [Pn, Qn, addn, hi] <;> grind

theorem sspjn_principal_invariance {n r : Nat} (gamma sigma : Rat) (h xi : Vn n) :
    Pn r (sspjn r gamma sigma h xi) = Pn r h := by
  funext i; by_cases hi : i.val < r <;> simp [Pn, sspjn, hi] <;> grind

def iterN {α : Type} (f : α → α) : Nat → α → α
  | 0, x => x
  | k + 1, x => f (iterN f k x)

theorem sspjn_iterate_principal {n r : Nat} (gamma sigma : Rat) (xi h : Vn n) (k : Nat) :
    Pn r (iterN (sspjn r gamma sigma · xi) k h) = Pn r h := by
  induction k generalizing h with
  | zero => rfl
  | succ k ih =>
    simp only [iterN]
    rw [sspjn_principal_invariance]
    exact ih h

theorem sspjn_kills_tail {n r : Nat} (h xi : Vn n) :
    Qn r (sspjn r 0 0 h xi) = fun _ => 0 := by
  funext i; by_cases hi : i.val < r <;> simp [Qn, sspjn, hi] <;> grind

end Neuralese.SSPJ

namespace Neuralese.SSPJ

def dotN {n : Nat} (u v : Vn n) : Rat :=
  (List.finRange n).foldl (fun acc i => acc + u i * v i) 0

theorem foldl_congr_rat {α : Type} (l : List α) (f g : Rat → α → Rat)
    (hfg : ∀ acc a, f acc a = g acc a) (init : Rat) :
    l.foldl f init = l.foldl g init := by
  induction l generalizing init with
  | nil => rfl
  | cons a as ih =>
    simp only [List.foldl]
    rw [hfg init a]
    exact ih (g init a)

theorem dotN_congr {n : Nat} (u1 v1 u2 v2 : Vn n)
    (h : ∀ i, u1 i * v1 i = u2 i * v2 i) : dotN u1 v1 = dotN u2 v2 := by
  apply foldl_congr_rat _ _ _ _ 0
  intro acc i
  rw [h i]

theorem foldl_zero_rat {α : Type} (l : List α) (init : Rat) :
    l.foldl (fun acc (_ : α) => acc + (0 : Rat)) init = init := by
  induction l generalizing init with
  | nil => rfl
  | cons a as ih => simp only [List.foldl]; exact ih (init + 0) |>.trans (by grind)

theorem dotN_PQ_orthogonal {n r : Nat} (h : Vn n) :
    dotN (Pn r h) (Qn r h) = 0 := by
  unfold dotN
  have hz : (List.finRange n).foldl
      (fun acc i => acc + Pn r h i * Qn r h i) 0 =
      (List.finRange n).foldl (fun acc (_ : Fin n) => acc + (0 : Rat)) 0 := by
    apply foldl_congr_rat _ _ _ _ 0
    intro acc i
    by_cases hi : i.val < r <;> simp [Pn, Qn, hi]
  rw [hz, foldl_zero_rat]

theorem dotN_self_eq_sq {n : Nat} (h : Vn n) :
    dotN h h = (List.finRange n).foldl (fun acc i => acc + h i ^ 2) 0 := by
  unfold dotN
  apply foldl_congr_rat _ _ _ _ 0
  intro acc i
  grind

theorem foldl_add_split {α : Type} (l : List α) (a b : α → Rat) (ia ib : Rat) :
    l.foldl (fun acc x => acc + (a x + b x)) (ia + ib) =
      l.foldl (fun acc x => acc + a x) ia +
      l.foldl (fun acc x => acc + b x) ib := by
  induction l generalizing ia ib with
  | nil => grind
  | cons x xs ih =>
    simp only [List.foldl]
    have hsum : ia + ib + (a x + b x) = (ia + a x) + (ib + b x) := by grind
    rw [hsum, ih]

theorem dotN_pythagoras {n r : Nat} (h : Vn n) :
    dotN h h = dotN (Pn r h) (Pn r h) + dotN (Qn r h) (Qn r h) := by
  rw [dotN_self_eq_sq h, dotN_self_eq_sq (Pn r h), dotN_self_eq_sq (Qn r h)]
  have hterm : ∀ i : Fin n, h i ^ 2 = Pn r h i ^ 2 + Qn r h i ^ 2 := by
    intro i
    by_cases hi : i.val < r <;> simp [Pn, Qn, hi] <;> grind
  have e : (List.finRange n).foldl (fun acc i => acc + h i ^ 2) 0 =
      (List.finRange n).foldl (fun acc i => acc + (Pn r h i ^ 2 + Qn r h i ^ 2)) 0 := by
    apply foldl_congr_rat _ _ _ _ 0
    intro acc i
    rw [hterm i]
  rw [e]
  have hsplit := foldl_add_split (List.finRange n)
    (fun i => Pn r h i ^ 2) (fun i => Qn r h i ^ 2) 0 0
  rw [show (0 : Rat) + 0 = 0 by grind] at hsplit
  exact hsplit

theorem dotN_projection_contraction {n r : Nat} (h : Vn n) :
    dotN (Pn r h) (Pn r h) ≤ dotN h h := by
  have hp := dotN_pythagoras (r := r) h
  have hq : 0 ≤ dotN (Qn r h) (Qn r h) := by
    rw [dotN_self_eq_sq]
    have hnonneg : ∀ i : Fin n, 0 ≤ Qn r h i ^ 2 := fun i => rat_sq_nonneg _
    -- sum of nonnegative squares is nonnegative
    have hsum : ∀ (l : List (Fin n)) (init : Rat), 0 ≤ init →
        (l.foldl (fun acc i => acc + Qn r h i ^ 2) init) ≥ 0 := by
      intro l
      induction l with
      | nil => intro init hi; simpa using hi
      | cons x xs ih =>
        intro init hi
        simp only [List.foldl]
        apply ih
        exact Rat.add_nonneg (a := init) (b := Qn r h x ^ 2) hi (hnonneg x)
    exact hsum (List.finRange n) 0 (by grind)
  grind

end Neuralese.SSPJ

namespace Neuralese.SSPJ

/-! Arbitrary coordinate-subspace SSPJ (a subset `S : Fin n → Bool` replaces the
prefix cutoff).  Pointwise proofs generalize every previous projector law. -/

def PS {n : Nat} (S : Fin n → Bool) (h : Vn n) : Vn n := fun i => if S i then h i else 0
def QS {n : Nat} (S : Fin n → Bool) (h : Vn n) : Vn n := fun i => if S i then 0 else h i
def sspjS {n : Nat} (S : Fin n → Bool) (gamma sigma : Rat) (h xi : Vn n) : Vn n :=
  fun i => if S i then h i else gamma * h i + sigma * xi i

theorem PS_idem {n : Nat} (S : Fin n → Bool) (h : Vn n) : PS S (PS S h) = PS S h := by
  funext i; by_cases hi : S i = true <;> simp [PS, hi] <;> grind

theorem QS_idem {n : Nat} (S : Fin n → Bool) (h : Vn n) : QS S (QS S h) = QS S h := by
  funext i; by_cases hi : S i = true <;> simp [QS, hi] <;> grind

theorem PS_QS_zero {n : Nat} (S : Fin n → Bool) (h : Vn n) :
    PS S (QS S h) = fun _ => 0 := by
  funext i; by_cases hi : S i = true <;> simp [PS, QS, hi] <;> grind

theorem QS_PS_zero {n : Nat} (S : Fin n → Bool) (h : Vn n) :
    QS S (PS S h) = fun _ => 0 := by
  funext i; by_cases hi : S i = true <;> simp [PS, QS, hi] <;> grind

theorem orth_decomp_S {n : Nat} (S : Fin n → Bool) (h : Vn n) :
    h = addn (PS S h) (QS S h) := by
  funext i; by_cases hi : S i = true <;> simp [PS, QS, addn, hi] <;> grind

theorem sspjS_principal_invariance {n : Nat} (S : Fin n → Bool)
    (gamma sigma : Rat) (h xi : Vn n) :
    PS S (sspjS S gamma sigma h xi) = PS S h := by
  funext i; by_cases hi : S i = true <;> simp [PS, sspjS, hi] <;> grind

theorem sspjS_iterate_principal {n : Nat} (S : Fin n → Bool)
    (gamma sigma : Rat) (xi h : Vn n) (k : Nat) :
    PS S (iterN (sspjS S gamma sigma · xi) k h) = PS S h := by
  induction k generalizing h with
  | zero => rfl
  | succ k ih =>
    simp only [iterN]
    rw [sspjS_principal_invariance]
    exact ih h

theorem sspjS_kills_tail {n : Nat} (S : Fin n → Bool) (h xi : Vn n) :
    QS S (sspjS S 0 0 h xi) = fun _ => 0 := by
  funext i; by_cases hi : S i = true <;> simp [QS, sspjS, hi] <;> grind

end Neuralese.SSPJ

namespace Neuralese.SSPJ

theorem dotN_PS_QS_orthogonal {n : Nat} (S : Fin n → Bool) (h : Vn n) :
    dotN (PS S h) (QS S h) = 0 := by
  unfold dotN
  have hz : (List.finRange n).foldl (fun acc i => acc + PS S h i * QS S h i) 0 =
      (List.finRange n).foldl (fun acc (_ : Fin n) => acc + (0 : Rat)) 0 := by
    apply foldl_congr_rat _ _ _ _ 0
    intro acc i
    by_cases hi : S i = true <;> simp [PS, QS, hi]
  rw [hz, foldl_zero_rat]

theorem dotN_PS_pythagoras {n : Nat} (S : Fin n → Bool) (h : Vn n) :
    dotN h h = dotN (PS S h) (PS S h) + dotN (QS S h) (QS S h) := by
  rw [dotN_self_eq_sq h, dotN_self_eq_sq (PS S h), dotN_self_eq_sq (QS S h)]
  have hterm : ∀ i : Fin n, h i ^ 2 = PS S h i ^ 2 + QS S h i ^ 2 := by
    intro i
    by_cases hi : S i = true <;> simp [PS, QS, hi] <;> grind
  have e : (List.finRange n).foldl (fun acc i => acc + h i ^ 2) 0 =
      (List.finRange n).foldl (fun acc i => acc + (PS S h i ^ 2 + QS S h i ^ 2)) 0 := by
    apply foldl_congr_rat _ _ _ _ 0
    intro acc i
    rw [hterm i]
  rw [e]
  have hsplit := foldl_add_split (List.finRange n)
    (fun i => PS S h i ^ 2) (fun i => QS S h i ^ 2) 0 0
  rw [show (0 : Rat) + 0 = 0 by grind] at hsplit
  exact hsplit

theorem dotN_PS_contraction {n : Nat} (S : Fin n → Bool) (h : Vn n) :
    dotN (PS S h) (PS S h) ≤ dotN h h := by
  rw [dotN_PS_pythagoras S h]
  have hq : 0 ≤ dotN (QS S h) (QS S h) := by
    rw [dotN_self_eq_sq]
    have hnonneg : ∀ i : Fin n, 0 ≤ QS S h i ^ 2 := fun i => rat_sq_nonneg _
    have hsum : ∀ (l : List (Fin n)) (init : Rat), 0 ≤ init →
        (l.foldl (fun acc i => acc + QS S h i ^ 2) init) ≥ 0 := by
      intro l
      induction l with
      | nil => intro init hi; simpa using hi
      | cons x xs ih =>
        intro init hi
        simp only [List.foldl]
        apply ih
        exact Rat.add_nonneg (a := init) (b := QS S h x ^ 2) hi (hnonneg x)
    exact hsum (List.finRange n) 0 (by grind)
  grind

theorem PS_add {n : Nat} (S : Fin n → Bool) (h k : Vn n) :
    PS S (addn h k) = addn (PS S h) (PS S k) := by
  funext i; by_cases hi : S i = true <;> simp [PS, addn, hi] <;> grind

theorem QS_add {n : Nat} (S : Fin n → Bool) (h k : Vn n) :
    QS S (addn h k) = addn (QS S h) (QS S k) := by
  funext i; by_cases hi : S i = true <;> simp [QS, addn, hi] <;> grind

theorem PS_smul {n : Nat} (S : Fin n → Bool) (c : Rat) (h : Vn n) :
    PS S (smuln c h) = smuln c (PS S h) := by
  funext i; by_cases hi : S i = true <;> simp [PS, smuln, hi] <;> grind

theorem QS_smul {n : Nat} (S : Fin n → Bool) (c : Rat) (h : Vn n) :
    QS S (smuln c h) = smuln c (QS S h) := by
  funext i; by_cases hi : S i = true <;> simp [QS, smuln, hi] <;> grind

end Neuralese.SSPJ
