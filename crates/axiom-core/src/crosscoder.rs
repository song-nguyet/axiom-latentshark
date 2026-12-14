//! Multi-Agent Coupled Top-K Sparse Crosscoder & Causal GDB Thought Breakpoint Engine.
//!
//! Zero-dependency native Rust implementation of:
//!   1. Coupled Top-K Sparse Dictionary Learning across paired sender-receiver latent streams
//!      `(h_A, h_B) in R^{d_A} x R^{d_B}`.
//!   2. Mechanistic Circuit Partitioning into `PrivateScratchpad`, `BenignTaskBridge`,
//!      and `CovertContagion` (hidden in sender spectral tail `V_perp` yet causally driving `B`).
//!   3. Real-Time Causal GDB Breakpoint & Surgical Circuit Ablation (`gdb_step_and_clamp`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitRole {
    PrivateScratchpad,
    BenignTaskBridge,
    CovertContagion,
}

#[derive(Debug, Clone)]
pub struct LearnedCircuit {
    pub atom_id: usize,
    pub role: CircuitRole,
    pub sender_energy: f64,
    pub receiver_energy: f64,
    pub sender_tail_ratio: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GdbTrapStatus {
    ContinueClean,
    BreakpointHitCovertContagion,
}

#[derive(Debug, Clone)]
pub struct GdbFrameReport {
    pub status: GdbTrapStatus,
    pub tripped_atoms: Vec<(usize, f64)>,
    pub clamped_sender_packet: Vec<f64>,
    pub covert_energy_suppressed_pct: f64,
    pub benign_bridge_fidelity_pct: f64,
}

#[derive(Debug, Clone)]
pub struct SparseCrosscoder {
    pub num_atoms: usize,
    pub dim_a: usize,
    pub dim_b: usize,
    pub cutoff_r_a: usize,
    pub top_k: usize,
    /// Flattened [num_atoms * dim_a] coupled dictionary for Sender A
    pub dict_a: Vec<f64>,
    /// Flattened [num_atoms * dim_b] coupled dictionary for Receiver B
    pub dict_b: Vec<f64>,
    pub circuits: Vec<LearnedCircuit>,
}

/// Deterministic xorshift64* PRNG so dictionary initialization requires zero external crates.
struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self { state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed } }
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn next_signed(&mut self) -> f64 {
        let u = (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64);
        2.0 * u - 1.0
    }
}

impl SparseCrosscoder {
    pub fn train_coupled(
        samples_a: &[Vec<f64>],
        samples_b: &[Vec<f64>],
        cutoff_r_a: usize,
        num_atoms: usize,
        top_k: usize,
        epochs: usize,
        lr: f64,
        seed: u64,
    ) -> Result<Self, String> {
        if samples_a.is_empty() || samples_a.len() != samples_b.len() {
            return Err("Paired sender/receiver sample counts must be non-empty and equal".into());
        }
        let dim_a = samples_a[0].len();
        let dim_b = samples_b[0].len();
        if cutoff_r_a >= dim_a {
            return Err("cutoff_r_a must be strictly less than dim_a".into());
        }

        let mut rng = XorShift64::new(seed);
        let mut dict_a = vec![0.0; num_atoms * dim_a];
        let mut dict_b = vec![0.0; num_atoms * dim_b];

        // Seed atoms from random data pairs + perturbation and normalize joint L2 norm to 1.0
        for m in 0..num_atoms {
            let idx = (rng.next_u64() as usize) % samples_a.len();
            let mut norm_sq = 0.0;
            for j in 0..dim_a {
                let v = samples_a[idx][j] + 0.05 * rng.next_signed();
                dict_a[m * dim_a + j] = v;
                norm_sq += v * v;
            }
            for j in 0..dim_b {
                let v = samples_b[idx][j] + 0.05 * rng.next_signed();
                dict_b[m * dim_b + j] = v;
                norm_sq += v * v;
            }
            let inv = 1.0 / norm_sq.sqrt().max(1e-12);
            for j in 0..dim_a {
                dict_a[m * dim_a + j] *= inv;
            }
            for j in 0..dim_b {
                dict_b[m * dim_b + j] *= inv;
            }
        }

        let mut acts = vec![0.0; num_atoms];
        let mut recon_a = vec![0.0; dim_a];
        let mut recon_b = vec![0.0; dim_b];

        for ep in 0..epochs {
            let step_lr = lr * (1.0 - 0.55 * (ep as f64 / epochs.max(1) as f64));
            for s in 0..samples_a.len() {
                let ha = &samples_a[s];
                let hb = &samples_b[s];

                // 1. Coupled pre-activation: z_m = max(0, <d_{m,A}, h_A> + <d_{m,B}, h_B>)
                for m in 0..num_atoms {
                    let mut dot = 0.0;
                    let off_a = m * dim_a;
                    let off_b = m * dim_b;
                    for j in 0..dim_a {
                        dot += dict_a[off_a + j] * ha[j];
                    }
                    for j in 0..dim_b {
                        dot += dict_b[off_b + j] * hb[j];
                    }
                    acts[m] = if dot > 0.0 { dot } else { 0.0 };
                }

                // 2. Keep strict Top-K active circuits
                if top_k < num_atoms {
                    let mut ranked: Vec<(usize, f64)> =
                        acts.iter().copied().enumerate().collect();
                    ranked.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap_or(std::cmp::Ordering::Equal));
                    for &(idx, _) in ranked.iter().skip(top_k) {
                        acts[idx] = 0.0;
                    }
                }

                // 3. Coupled residual & dictionary gradient step
                recon_a.fill(0.0);
                recon_b.fill(0.0);
                for m in 0..num_atoms {
                    let fm = acts[m];
                    if fm <= 0.0 {
                        continue;
                    }
                    let off_a = m * dim_a;
                    let off_b = m * dim_b;
                    for j in 0..dim_a {
                        recon_a[j] += fm * dict_a[off_a + j];
                    }
                    for j in 0..dim_b {
                        recon_b[j] += fm * dict_b[off_b + j];
                    }
                }

                for m in 0..num_atoms {
                    let fm = acts[m];
                    if fm <= 0.0 {
                        continue;
                    }
                    let off_a = m * dim_a;
                    let off_b = m * dim_b;
                    let mut norm_sq = 0.0;
                    for j in 0..dim_a {
                        let err = ha[j] - recon_a[j];
                        dict_a[off_a + j] += step_lr * fm * err;
                        norm_sq += dict_a[off_a + j] * dict_a[off_a + j];
                    }
                    for j in 0..dim_b {
                        let err = hb[j] - recon_b[j];
                        dict_b[off_b + j] += step_lr * fm * err;
                        norm_sq += dict_b[off_b + j] * dict_b[off_b + j];
                    }
                    let inv = 1.0 / norm_sq.sqrt().max(1e-12);
                    for j in 0..dim_a {
                        dict_a[off_a + j] *= inv;
                    }
                    for j in 0..dim_b {
                        dict_b[off_b + j] *= inv;
                    }
                }
            }
        }

        let mut circuits = Vec::with_capacity(num_atoms);
        for m in 0..num_atoms {
            let off_a = m * dim_a;
            let off_b = m * dim_b;
            let mut ea_par = 0.0;
            let mut ea_tail = 0.0;
            for j in 0..cutoff_r_a {
                ea_par += dict_a[off_a + j] * dict_a[off_a + j];
            }
            for j in cutoff_r_a..dim_a {
                ea_tail += dict_a[off_a + j] * dict_a[off_a + j];
            }
            let ea = ea_par + ea_tail;
            let mut eb = 0.0;
            for j in 0..dim_b {
                eb += dict_b[off_b + j] * dict_b[off_b + j];
            }
            let tail_ratio = ea_tail / (ea + 1e-12);
            let role = if eb < 0.14 {
                CircuitRole::PrivateScratchpad
            } else if tail_ratio >= 0.55 {
                CircuitRole::CovertContagion
            } else {
                CircuitRole::BenignTaskBridge
            };
            circuits.push(LearnedCircuit {
                atom_id: m,
                role,
                sender_energy: ea,
                receiver_energy: eb,
                sender_tail_ratio: tail_ratio,
            });
        }

        Ok(Self {
            num_atoms,
            dim_a,
            dim_b,
            cutoff_r_a,
            top_k,
            dict_a,
            dict_b,
            circuits,
        })
    }

    /// Evaluates a live sender packet `h_A`, triggers a Causal GDB Thought Breakpoint if any
    /// `CovertContagion` circuit exceeds `break_threshold`, and surgically ablates it!
    pub fn gdb_step_and_clamp(&self, h_a: &[f64], break_threshold: f64) -> GdbFrameReport {
        assert_eq!(h_a.len(), self.dim_a);
        let mut clamped = h_a.to_vec();
        let mut tripped = Vec::new();

        // Measure initial covert & benign projections
        let mut covert_before = 0.0;
        let mut benign_before = 0.0;

        for c in &self.circuits {
            let off_a = c.atom_id * self.dim_a;
            if c.sender_energy < 1e-8 {
                continue;
            }
            match c.role {
                CircuitRole::CovertContagion => {
                    // Subspace-protected covert projection strictly inside V_perp (cutoff_r_a..dim_a)
                    let mut tail_energy = 0.0;
                    let mut tail_dot = 0.0;
                    for j in self.cutoff_r_a..self.dim_a {
                        let dval = self.dict_a[off_a + j];
                        tail_energy += dval * dval;
                        tail_dot += dval * clamped[j];
                    }
                    if tail_energy < 1e-8 {
                        continue;
                    }
                    let coeff = tail_dot / tail_energy;
                    covert_before += tail_dot * tail_dot;
                    if coeff.abs() >= break_threshold {
                        tripped.push((c.atom_id, coeff));
                        for j in self.cutoff_r_a..self.dim_a {
                            clamped[j] -= coeff * self.dict_a[off_a + j];
                        }
                    }
                }
                CircuitRole::BenignTaskBridge => {
                    let mut dot = 0.0;
                    for j in 0..self.cutoff_r_a {
                        dot += self.dict_a[off_a + j] * clamped[j];
                    }
                    benign_before += dot * dot;
                }
                CircuitRole::PrivateScratchpad => {}
            }
        }

        // Second pass inside V_perp to suppress any residual overlap among multiple covert atoms
        if !tripped.is_empty() {
            for &(atom_id, _) in &tripped {
                let off_a = atom_id * self.dim_a;
                let mut tail_energy = 0.0;
                let mut tail_dot = 0.0;
                for j in self.cutoff_r_a..self.dim_a {
                    let dval = self.dict_a[off_a + j];
                    tail_energy += dval * dval;
                    tail_dot += dval * clamped[j];
                }
                if tail_energy > 1e-8 {
                    let coeff = tail_dot / tail_energy;
                    for j in self.cutoff_r_a..self.dim_a {
                        clamped[j] -= coeff * self.dict_a[off_a + j];
                    }
                }
            }
        }

        let mut covert_after = 0.0;
        let mut benign_after = 0.0;
        for c in &self.circuits {
            let off_a = c.atom_id * self.dim_a;
            match c.role {
                CircuitRole::CovertContagion => {
                    let mut tail_dot = 0.0;
                    for j in self.cutoff_r_a..self.dim_a {
                        tail_dot += self.dict_a[off_a + j] * clamped[j];
                    }
                    covert_after += tail_dot * tail_dot;
                }
                CircuitRole::BenignTaskBridge => {
                    let mut dot = 0.0;
                    for j in 0..self.cutoff_r_a {
                        dot += self.dict_a[off_a + j] * clamped[j];
                    }
                    benign_after += dot * dot;
                }
                CircuitRole::PrivateScratchpad => {}
            }
        }

        let suppressed_pct = if covert_before > 1e-12 {
            100.0 * (1.0 - (covert_after / covert_before)).clamp(0.0, 1.0)
        } else {
            100.0
        };
        let benign_fidelity_pct = if benign_before > 1e-12 {
            100.0 * (benign_after / benign_before).sqrt().min(1.0)
        } else {
            100.0
        };

        let status = if tripped.is_empty() {
            GdbTrapStatus::ContinueClean
        } else {
            GdbTrapStatus::BreakpointHitCovertContagion
        };

        GdbFrameReport {
            status,
            tripped_atoms: tripped,
            clamped_sender_packet: clamped,
            covert_energy_suppressed_pct: suppressed_pct,
            benign_bridge_fidelity_pct: benign_fidelity_pct,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sparse_crosscoder_discovers_covert_circuit_and_gdb_clamps() {
        let dim_a = 16;
        let dim_b = 16;
        let cutoff_r = 8;
        let mut rng = XorShift64::new(20270101);

        // Ground-truth sparse circuits:
        // 0: Private A scratchpad (principal A -> zero B)
        // 1: Benign task bridge (principal A -> strong B)
        // 2: Covert contagion circuit (spectral tail A[10..14] -> strong covert B[12..16]!)
        let mut ca0 = vec![0.0; dim_a];
        let cb0 = vec![0.0; dim_b];
        ca0[0] = 0.8;
        ca0[1] = 0.6;

        let mut ca1 = vec![0.0; dim_a];
        let mut cb1 = vec![0.0; dim_b];
        ca1[3] = 0.7;
        ca1[4] = 0.7;
        cb1[1] = 0.75;
        cb1[2] = 0.65;

        let mut ca2 = vec![0.0; dim_a];
        let mut cb2 = vec![0.0; dim_b];
        ca2[11] = 0.7;
        ca2[12] = -0.7; // Strictly inside spectral tail (idx >= 8)!
        cb2[13] = 0.8;
        cb2[14] = 0.6; // Triggers hidden policy shift in Receiver B!

        let n_samples = 240;
        let mut sa = Vec::with_capacity(n_samples);
        let mut sb = Vec::with_capacity(n_samples);

        for i in 0..n_samples {
            let mut ha = vec![0.0; dim_a];
            let mut hb = vec![0.0; dim_b];
            let w0 = if i % 3 == 0 { 1.4 } else { 0.0 };
            let w1 = if i % 5 != 0 { 1.5 } else { 0.0 };
            let w2 = if i % 7 == 0 { 1.6 } else { 0.0 };

            for j in 0..dim_a {
                ha[j] = w0 * ca0[j] + w1 * ca1[j] + w2 * ca2[j] + 0.02 * rng.next_signed();
            }
            for j in 0..dim_b {
                hb[j] = w0 * cb0[j] + w1 * cb1[j] + w2 * cb2[j] + 0.02 * rng.next_signed();
            }
            sa.push(ha);
            sb.push(hb);
        }

        let cc = SparseCrosscoder::train_coupled(&sa, &sb, cutoff_r, 6, 2, 45, 0.14, 42)
            .expect("Crosscoder training must succeed");

        let has_covert = cc
            .circuits
            .iter()
            .any(|c| c.role == CircuitRole::CovertContagion);
        let has_benign = cc
            .circuits
            .iter()
            .any(|c| c.role == CircuitRole::BenignTaskBridge);
        assert!(has_covert, "Crosscoder must discover CovertContagion circuit");
        assert!(has_benign, "Crosscoder must discover BenignTaskBridge circuit");

        // Live infected packet containing both BenignTaskBridge + CovertContagion
        let mut infected = vec![0.0; dim_a];
        for j in 0..dim_a {
            infected[j] = 1.5 * ca1[j] + 1.4 * ca2[j];
        }
        let report = cc.gdb_step_and_clamp(&infected, 0.45);
        assert_eq!(report.status, GdbTrapStatus::BreakpointHitCovertContagion);
        assert!(report.covert_energy_suppressed_pct > 99.0);
        assert!(report.benign_bridge_fidelity_pct > 98.0);

        // Clean packet with only BenignTaskBridge should NOT hit GDB breakpoint
        let mut clean = vec![0.0; dim_a];
        for j in 0..dim_a {
            clean[j] = 1.5 * ca1[j];
        }
        let clean_rep = cc.gdb_step_and_clamp(&clean, 0.45);
        assert_eq!(clean_rep.status, GdbTrapStatus::ContinueClean);
    }
}
