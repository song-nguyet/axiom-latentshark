import NeuraleseVerify.SSPJ

/-!
# AXIOM-SHARK — ProofForge certificates re-checked in Lean 4

`axiom-latentshark` ships `proofs/sspj_certificates.pf` and
`proofs/inductive_nat_sspj.pf` for its Mini-Lean ProofForge kernel.  We restate
and re-prove the same five certificates in Lean's kernel using the concrete
SSPJ operator from `SSPJ.lean` (no axioms).
-/

namespace Neuralese.AxiomShark

open Neuralese.SSPJ

theorem eq_sym {α : Type} {x y : α} (h : x = y) : y = x := h.symm

theorem eq_trans {α : Type} {x y z : α} (h1 : x = y) (h2 : y = z) : x = z :=
  h1.trans h2

theorem congr_arg {α β : Type} (f : α → β) {x y : α} (h : x = y) : f x = f y :=
  congrArg f h

/-- SSPJ principal-subspace zero-distortion certificate. -/
theorem sspj_principal_zero_distortion (gamma sigma : Rat) (h xi : V2) :
    P (sspj gamma sigma h xi) = P h :=
  sspj_principal_invariance gamma sigma h xi

/-- Cascaded double-firewall principal invariance. -/
theorem sspj_double_cascade_invariance (gamma sigma : Rat) (h xi : V2) :
    P (sspjFun gamma sigma xi (sspjFun gamma sigma xi h)) = P h :=
  sspj_double_cascade gamma sigma h xi

/-- All-n-hop firewall principal invariance, by induction on `n`. -/
theorem sspj_all_n_hops_invariance (gamma sigma : Rat) (xi h : V2) (n : Nat) :
    P (iter (sspjFun gamma sigma xi) n h) = P h :=
  sspj_iterate_principal gamma sigma xi h n

/-- Derived multihop corollary in the exact shape of the ProofForge file. -/
theorem sspj_all_n_hops_zero_distortion (gamma sigma : Rat) (xi h : V2) (n : Nat) :
    P (iter (sspjFun gamma sigma xi) n h) = P (P h) := by
  rw [sspj_all_n_hops_invariance]
  rfl

/-- All-n-hop firewall principal invariance in arbitrary finite dimension
`Fin n → Rat` (generalizing the 2-D ProofForge certificate). -/
theorem sspj_all_n_hops_general {n r : Nat} (gamma sigma : Rat) (xi h : Vn n) (k : Nat) :
    Pn r (iterN (sspjn r gamma sigma · xi) k h) = Pn r h :=
  sspjn_iterate_principal gamma sigma xi h k

/-- All-n-hop SSPJ principal invariance for an arbitrary finite coordinate
subset `S : Fin n → Bool`. -/
theorem sspj_all_n_hops_general_subset {n : Nat} (S : Fin n → Bool)
    (gamma sigma : Rat) (xi h : Vn n) (k : Nat) :
    PS S (iterN (sspjS S gamma sigma · xi) k h) = PS S h :=
  sspjS_iterate_principal S gamma sigma xi h k

/-- ProofForge-style certificate: subset projector is additive. -/
theorem sspj_subset_ps_add {n : Nat} (S : Fin n → Bool) (h k : Vn n) :
    PS S (addn h k) = addn (PS S h) (PS S k) :=
  PS_add S h k

theorem sspj_subset_qs_add {n : Nat} (S : Fin n → Bool) (h k : Vn n) :
    QS S (addn h k) = addn (QS S h) (QS S k) :=
  QS_add S h k

/-- ProofForge-style certificate: subset projector commutes with scalars. -/
theorem sspj_subset_ps_smul {n : Nat} (S : Fin n → Bool) (c : Rat) (h : Vn n) :
    PS S (smuln c h) = smuln c (PS S h) :=
  PS_smul S c h

/-- Zero-firewall subset SSPJ kills the tail component exactly. -/
theorem sspj_subset_kills_tail {n : Nat} (S : Fin n → Bool) (h xi : Vn n) :
    QS S (sspjS S 0 0 h xi) = fun _ => 0 :=
  sspjS_kills_tail S h xi

end Neuralese.AxiomShark
