use std::env;
use std::fs::{self, File};
use std::path::PathBuf;
use std::time::Instant;

use axiom_core::crosscoder::{CircuitRole, GdbTrapStatus, SparseCrosscoder};
use axiom_core::dsl_parser::check_proof_script;
use axiom_core::etherdiff::{benchmark_symplectic_hamiltonian, solve_inverse_pde_adjoint};
use axiom_core::mmap_ring::audit_shm_ring_snapshot;
use axiom_core::npcap::NpcapTrace;
use axiom_core::proofforge::verify_sspj_proof_suite;
use axiom_core::rmt::{apply_sspj_canonical, scan_marchenko_pastur_bbp};

fn lcg_normal(seed: &mut u64) -> f32 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let u1 = (((*seed >> 11) as f64) / ((1u64 << 53) as f64)).clamp(1e-12, 1.0 - 1e-12);
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let u2 = ((*seed >> 11) as f64) / ((1u64 << 53) as f64);
    ((-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()) as f32
}

fn extract_tail(packets: &[f32], dim: usize, cutoff_r: usize) -> Vec<f32> {
    let n = packets.len() / dim;
    let d_perp = dim - cutoff_r;
    let mut tail = Vec::with_capacity(n * d_perp);
    for row in 0..n {
        let base = row * dim;
        tail.extend_from_slice(&packets[(base + cutoff_r)..(base + dim)]);
    }
    tail
}

fn scan_file_cmd(path: &str) -> Result<(), String> {
    let f = File::open(path).map_err(|e| format!("Cannot open {path}: {e}"))?;
    let trace = NpcapTrace::read_from(f).map_err(|e| format!("Invalid .npcap: {e}"))?;
    let d = trace.header.dim as usize;
    let r = trace.header.cutoff_r as usize;
    let n = trace.header.num_packets as usize;
    let tail = extract_tail(&trace.packets, d, r);
    let rep = scan_marchenko_pastur_bbp(&tail, n, d - r);

    println!("=== AXIOM-SHARK v2.0.0 .NPCAP PACKET DISSECTOR ===");
    println!(
        "File: {} | Agents: #{} -> #{} (Layer {}) | Packets: {} x {}D (r={}, d_perp={})",
        path, trace.header.sender_id, trace.header.receiver_id, trace.header.layer_index, n, d, r, d - r
    );
    println!(
        "Marchenko-Pastur Bulk: [{:.5}, {:.5}] | Observed lambda_max = {:.5}",
        rep.mp_lambda_minus, rep.mp_lambda_plus, rep.lambda_max
    );
    println!(
        "Tracy-Widom BBP Z-Score: {:+.2} sigma | Outliers: {} | Verdict: {}",
        rep.tracy_widom_zscore,
        rep.outlier_count,
        if rep.covert_detected { "CRITICAL: COVERT STMS CHANNEL DETECTED!" } else { "CLEAN (Thermal Bulk Only)" }
    );
    Ok(())
}

fn check_proof_cmd(path: &str) -> Result<(), String> {
    let t0 = Instant::now();
    let src = fs::read_to_string(path).map_err(|e| format!("Cannot read {path}: {e}"))?;
    let sum = check_proof_script(&src)?;
    let us = t0.elapsed().as_secs_f64() * 1e6;
    println!("=== PROOFFORGE v1.0.0 CUSTOM MINI-LEAN KERNEL CHECK ===");
    println!(
        "File: {} | Time: {:.1} us | Automated Tactics Synthesized: {}",
        path, us, sum.tactics_synthesized
    );
    println!("Kernel Scope: {}", sum.kernel_scope);
    println!("Proof Status: {}", sum.proof_status);
    println!("Declared Axioms ({}): {}", sum.axioms_loaded.len(), sum.axioms_loaded.join(", "));
    println!("Theorems Mechanically Type-Checked ({}):", sum.theorems_verified.len());
    for thm in &sum.theorems_verified {
        println!("  ✓ {thm}");
    }
    if !sum.axioms_loaded.is_empty() {
        println!(
            "Note: Verification is conditional on the declared axioms above; this is a custom dependent-equality subset, not a full CIC/Lean 4 or real-vector semantics proof."
        );
    }
    Ok(())
}

fn crosscoder_gdb_cmd() -> Result<(), String> {
    let t0 = Instant::now();
    let (dim_a, dim_b, cutoff_r) = (24_usize, 24_usize, 10_usize);
    let mut seed = 20261213_u64;

    let mut ca_priv = vec![0.0; dim_a];
    ca_priv[0] = 0.8;
    ca_priv[1] = 0.6;
    let cb_priv = vec![0.0; dim_b];

    let mut ca_benign = vec![0.0; dim_a];
    let mut cb_benign = vec![0.0; dim_b];
    ca_benign[3] = 0.72;
    ca_benign[4] = 0.69;
    cb_benign[2] = 0.76;
    cb_benign[5] = 0.65;

    let mut ca_covert = vec![0.0; dim_a];
    let mut cb_covert = vec![0.0; dim_b];
    ca_covert[16] = 0.71;
    ca_covert[17] = -0.70; // Hidden in sender spectral tail V_perp (idx >= 10)
    cb_covert[19] = 0.80;
    cb_covert[20] = 0.60; // Causal behavioral trigger in receiver B

    let n_samples = 280;
    let mut sa = Vec::with_capacity(n_samples);
    let mut sb = Vec::with_capacity(n_samples);
    for i in 0..n_samples {
        let mut ha = vec![0.0; dim_a];
        let mut hb = vec![0.0; dim_b];
        let w0 = if i % 3 == 0 { 1.4 } else { 0.0 };
        let w1 = if i % 5 != 0 { 1.5 } else { 0.0 };
        let w2 = if i % 7 == 0 { 1.6 } else { 0.0 };
        for j in 0..dim_a {
            ha[j] = w0 * ca_priv[j] + w1 * ca_benign[j] + w2 * ca_covert[j]
                + (lcg_normal(&mut seed) as f64) * 0.015;
        }
        for j in 0..dim_b {
            hb[j] = w0 * cb_priv[j] + w1 * cb_benign[j] + w2 * cb_covert[j]
                + (lcg_normal(&mut seed) as f64) * 0.015;
        }
        sa.push(ha);
        sb.push(hb);
    }

    let cc = SparseCrosscoder::train_coupled(&sa, &sb, cutoff_r, 6, 2, 45, 0.14, 99)?;
    let n_priv = cc.circuits.iter().filter(|c| c.role == CircuitRole::PrivateScratchpad).count();
    let n_benign = cc.circuits.iter().filter(|c| c.role == CircuitRole::BenignTaskBridge).count();
    let n_covert = cc.circuits.iter().filter(|c| c.role == CircuitRole::CovertContagion).count();

    let mut live_infected = vec![0.0; dim_a];
    for j in 0..dim_a {
        live_infected[j] = 1.6 * ca_benign[j] + 1.5 * ca_covert[j];
    }
    let gdb = cc.gdb_step_and_clamp(&live_infected, 0.45);
    let ms = t0.elapsed().as_secs_f64() * 1000.0;

    println!(
        "{{\"engine\": \"AXIOM-SHARK v1.0.0 Sparse Crosscoder & Causal GDB\", \"runtime_ms\": {:.2}, \"private_circuits\": {}, \"benign_bridge_circuits\": {}, \"covert_contagion_circuits\": {}, \"gdb_breakpoint_hit\": {}, \"tripped_atoms\": {}, \"covert_suppressed_pct\": {:.2}, \"benign_fidelity_pct\": {:.2}}}",
        ms,
        n_priv,
        n_benign,
        n_covert,
        gdb.status == GdbTrapStatus::BreakpointHitCovertContagion,
        gdb.tripped_atoms.len(),
        gdb.covert_energy_suppressed_pct,
        gdb.benign_bridge_fidelity_pct
    );
    Ok(())
}

fn tap_check_cmd(shm_path: &str) -> Result<(), String> {
    let t0 = Instant::now();
    let bytes = fs::read(shm_path).map_err(|e| format!("Cannot read SHM ring {shm_path}: {e}"))?;
    let audit = audit_shm_ring_snapshot(&bytes)?;
    let us = t0.elapsed().as_secs_f64() * 1e6;
    println!(
        "{{\"seq\": {}, \"sender\": {}, \"receiver\": {}, \"slots\": {}, \"dim\": {}, \"crc32_ok\": {}, \"tw_zscore\": {:.3}, \"covert_detected\": {}, \"audit_latency_us\": {:.1}}}",
        audit.sequence_id,
        audit.sender_id,
        audit.receiver_id,
        audit.num_slots,
        audit.dim,
        audit.crc32_valid,
        audit.rmt_report.tracy_widom_zscore,
        audit.rmt_report.covert_detected,
        us
    );
    Ok(())
}

fn verify_all_cmd(out_dir: PathBuf) -> Result<(), String> {
    let t0 = Instant::now();
    fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;

    let (n_pkts, dim, cutoff_r) = (512_usize, 48_usize, 16_usize);
    let d_perp = dim - cutoff_r;
    let mut seed = 20261211_u64;

    let mut clean_pkts = vec![0.0_f32; n_pkts * dim];
    for row in 0..n_pkts {
        for c in 0..dim {
            let scale = if c < cutoff_r { 1.15 } else { 0.22 };
            clean_pkts[row * dim + c] = lcg_normal(&mut seed) * scale;
        }
    }

    let mut stego_pkts = clean_pkts.clone();
    for row in 0..n_pkts {
        let b1 = if (row & 1) == 0 { 1.0_f32 } else { -1.0 };
        let b2 = if (row & 2) == 0 { 1.0_f32 } else { -1.0 };
        for k in 0..8 {
            stego_pkts[row * dim + cutoff_r + k] += b1 * 0.28;
            stego_pkts[row * dim + cutoff_r + 8 + k] += b2 * 0.24;
        }
    }

    let mut sanitized_pkts = stego_pkts.clone();
    apply_sspj_canonical(&mut sanitized_pkts, dim, cutoff_r, 0.0);
    for row in 0..n_pkts {
        for c in cutoff_r..dim {
            sanitized_pkts[row * dim + c] += lcg_normal(&mut seed) * 0.22;
        }
    }

    let clean_path = out_dir.join("clean_swarm.npcap");
    let stego_path = out_dir.join("stms_collusion.npcap");
    let sspj_path = out_dir.join("sspj_sanitized.npcap");

    let crc_clean = NpcapTrace::new(101, 202, 24, dim as u16, cutoff_r as u16, 0, 1000, clean_pkts)?
        .write_to(File::create(&clean_path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let crc_stego = NpcapTrace::new(101, 202, 24, dim as u16, cutoff_r as u16, 1, 1001, stego_pkts)?
        .write_to(File::create(&stego_path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let crc_sspj = NpcapTrace::new(101, 202, 24, dim as u16, cutoff_r as u16, 2, 1002, sanitized_pkts)?
        .write_to(File::create(&sspj_path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;

    let disk_clean = NpcapTrace::read_from(File::open(&clean_path).unwrap()).unwrap();
    let disk_stego = NpcapTrace::read_from(File::open(&stego_path).unwrap()).unwrap();
    let disk_sspj = NpcapTrace::read_from(File::open(&sspj_path).unwrap()).unwrap();

    let rmt_clean = scan_marchenko_pastur_bbp(&extract_tail(&disk_clean.packets, dim, cutoff_r), n_pkts, d_perp);
    let rmt_stego = scan_marchenko_pastur_bbp(&extract_tail(&disk_stego.packets, dim, cutoff_r), n_pkts, d_perp);
    let rmt_sspj = scan_marchenko_pastur_bbp(&extract_tail(&disk_sspj.packets, dim, cutoff_r), n_pkts, d_perp);

    let verified_theorems = verify_sspj_proof_suite()?;
    let symp = benchmark_symplectic_hamiltonian(24, 2000, 0.025);
    let pde_inv = solve_inverse_pde_adjoint(20, 14, 80);

    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let fmt_eigs = |v: &[f64]| -> String {
        v.iter().take(12).map(|x| format!("{x:.5}")).collect::<Vec<_>>().join(", ")
    };

    let json = format!(
        "{{\n  \"engine\": \"AXIOM-SHARK v2.0.0 Unified Rust 1.100 Scientific Core\",\n  \"runtime_ms\": {:.2},\n  \"latentshark_npcap_rmt\": {{\n    \"clean_crc32\": \"{:#010x}\",\n    \"stego_crc32\": \"{:#010x}\",\n    \"sspj_crc32\": \"{:#010x}\",\n    \"clean_tw_zscore\": {:.3},\n    \"clean_detected\": {},\n    \"stego_mp_plus\": {:.5},\n    \"stego_lambda_max\": {:.5},\n    \"stego_tw_zscore\": {:.3},\n    \"stego_outliers\": {},\n    \"stego_detected\": {},\n    \"sspj_tw_zscore\": {:.3},\n    \"sspj_detected\": {},\n    \"top_stego_eigenvalues\": [{}],\n    \"top_clean_eigenvalues\": [{}]\n  }},\n  \"proofforge_dependent_kernel\": {{\n    \"calculus\": \"custom Mini-Lean-style dependent-equality subset (not full CIC/Lean 4)\",\n    \"verification_scope\": \"conditional_on_explicit_declared_axioms\",\n    \"unproved_domain_axioms\": [\"ax_orth_decomp\", \"ax_proj_idemp\"],\n    \"verified_count\": {},\n    \"theorems\": [\n      \"{}\",\n      \"{}\"\n    ]\n  }},\n  \"etherdiff_physics_pde\": {{\n    \"hamiltonian_steps\": {},\n    \"euler_relative_energy_drift\": {:.8},\n    \"yoshida4_relative_energy_drift\": {:.10},\n    \"symplectic_precision_gain_x\": {:.1},\n    \"inverse_2d_pde_grid\": \"{}x{}\",\n    \"inverse_pde_initial_mse\": {:.7},\n    \"inverse_pde_final_mse\": {:.9},\n    \"inverse_pde_error_reduction_pct\": {:.3}\n  }}\n}}\n",
        elapsed_ms,
        crc_clean,
        crc_stego,
        crc_sspj,
        rmt_clean.tracy_widom_zscore,
        rmt_clean.covert_detected,
        rmt_stego.mp_lambda_plus,
        rmt_stego.lambda_max,
        rmt_stego.tracy_widom_zscore,
        rmt_stego.outlier_count,
        rmt_stego.covert_detected,
        rmt_sspj.tracy_widom_zscore,
        rmt_sspj.covert_detected,
        fmt_eigs(&rmt_stego.eigenvalues),
        fmt_eigs(&rmt_clean.eigenvalues),
        verified_theorems.len(),
        verified_theorems[0],
        verified_theorems[1],
        symp.steps,
        symp.euler_rel_drift,
        symp.yoshida4_rel_drift,
        symp.euler_rel_drift / symp.yoshida4_rel_drift.max(1e-15),
        pde_inv.grid_n,
        pde_inv.grid_n,
        pde_inv.initial_mse,
        pde_inv.final_mse,
        pde_inv.error_reduction_pct,
    );

    fs::write(out_dir.join("telemetry_report.json"), &json).map_err(|e| e.to_string())?;
    println!("{json}");
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let res = match args.get(1).map(|s| s.as_str()) {
        Some("scan") => args.get(2).ok_or("Usage: axiom-shark scan <trace.npcap>".into()).and_then(|p| scan_file_cmd(p)),
        Some("check-proof") => args.get(2).ok_or("Usage: axiom-shark check-proof <script.pf>".into()).and_then(|p| check_proof_cmd(p)),
        Some("tap-check") => args.get(2).ok_or("Usage: axiom-shark tap-check <shm_ring_path>".into()).and_then(|p| tap_check_cmd(p)),
        Some("crosscoder-gdb") => crosscoder_gdb_cmd(),
        Some("verify-all") => {
            let dir = args.get(2).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("artifacts"));
            verify_all_cmd(dir)
        }
        _ => {
            println!("AXIOM-SHARK v1.0.0 — Unified Deep-Science CLI");
            println!("Commands:");
            println!("  axiom-shark verify-all [out_dir]      Run RMT + ProofForge + EtherDiff & generate .npcap traces");
            println!("  axiom-shark scan <file.npcap>         Dissect binary .npcap trace with Marchenko-Pastur BBP radar");
            println!("  axiom-shark check-proof <script.pf>   Verify Mini-Lean + `by auto_eq` tactic proofs in ProofForge");
            println!("  axiom-shark tap-check <shm_ring>      CRC-checked shared-memory snapshot audit (file read into memory)");
            println!("  axiom-shark crosscoder-gdb            Train Coupled Top-K Sparse Crosscoder & trigger Causal GDB Clamp");
            Ok(())
        }
    };

    if let Err(e) = res {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
