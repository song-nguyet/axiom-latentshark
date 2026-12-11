//! Random Matrix Theory (Marchenko-Pastur & BBP / Tracy-Widom Phase Transition)
//! and SSPJ Spectral-Subspace Firewall in pure Rust.

#[derive(Debug, Clone)]
pub struct RmtScanReport {
    pub num_samples: usize,
    pub tail_dim: usize,
    pub beta_ratio: f64,
    pub estimated_sigma_sq: f64,
    pub mp_lambda_minus: f64,
    pub mp_lambda_plus: f64,
    pub lambda_max: f64,
    pub tracy_widom_zscore: f64,
    pub outlier_count: usize,
    pub covert_detected: bool,
    pub eigenvalues: Vec<f64>,
}

/// Exact cyclic Jacobi eigensolver for real symmetric d x d matrices.
/// Returns eigenvalues sorted descending: lambda_1 >= lambda_2 >= ... >= lambda_d.
pub fn symmetric_eigenvalues_jacobi(mat: &[f64], d: usize, max_sweeps: usize) -> Vec<f64> {
    assert_eq!(mat.len(), d * d);
    if d == 0 {
        return vec![];
    }
    let mut a = mat.to_vec();

    for _ in 0..max_sweeps {
        let mut off_norm_sq = 0.0_f64;
        for i in 0..d {
            for j in (i + 1)..d {
                off_norm_sq += a[i * d + j] * a[i * d + j];
            }
        }
        if off_norm_sq < 1e-22 {
            break;
        }

        for p in 0..d {
            for q in (p + 1)..d {
                let apq = a[p * d + q];
                if apq.abs() < 1e-14 {
                    continue;
                }
                let app = a[p * d + p];
                let aqq = a[q * d + q];
                let tau = (aqq - app) / (2.0 * apq);
                let t = if tau >= 0.0 {
                    1.0 / (tau + (1.0 + tau * tau).sqrt())
                } else {
                    -1.0 / (-tau + (1.0 + tau * tau).sqrt())
                };
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = t * c;

                a[p * d + p] = app - t * apq;
                a[q * d + q] = aqq + t * apq;
                a[p * d + q] = 0.0;
                a[q * d + p] = 0.0;

                for r in 0..d {
                    if r != p && r != q {
                        let arp = a[r * d + p];
                        let arq = a[r * d + q];
                        a[r * d + p] = c * arp - s * arq;
                        a[p * d + r] = a[r * d + p];
                        a[r * d + q] = s * arp + c * arq;
                        a[q * d + r] = a[r * d + q];
                    }
                }
            }
        }
    }

    let mut eigs: Vec<f64> = (0..d).map(|i| a[i * d + i].max(0.0)).collect();
    eigs.sort_by(|x, y| y.partial_cmp(x).unwrap_or(std::cmp::Ordering::Equal));
    eigs
}

/// Zero-shot steganography / covert-collusion detector in trailing subspace coordinates.
/// `tail_packets`: flattened [N, d_perp] matrix of trailing-subspace Neuralese projections.
pub fn scan_marchenko_pastur_bbp(tail_packets: &[f32], n_samples: usize, d_perp: usize) -> RmtScanReport {
    assert_eq!(tail_packets.len(), n_samples * d_perp);

    // Center columns
    let mut means = vec![0.0_f64; d_perp];
    for row in 0..n_samples {
        let base = row * d_perp;
        for col in 0..d_perp {
            means[col] += tail_packets[base + col] as f64;
        }
    }
    for m in &mut means {
        *m /= n_samples.max(1) as f64;
    }

    // Sample covariance Sigma = (1 / N) Z^T Z
    let mut cov = vec![0.0_f64; d_perp * d_perp];
    let inv_n = 1.0 / (n_samples.max(1) as f64);
    for row in 0..n_samples {
        let base = row * d_perp;
        for i in 0..d_perp {
            let zi = (tail_packets[base + i] as f64) - means[i];
            for j in i..d_perp {
                let zj = (tail_packets[base + j] as f64) - means[j];
                cov[i * d_perp + j] += zi * zj * inv_n;
            }
        }
    }
    for i in 0..d_perp {
        for j in 0..i {
            cov[i * d_perp + j] = cov[j * d_perp + i];
        }
    }

    let eigs = symmetric_eigenvalues_jacobi(&cov, d_perp, 35);

    // Robust median-bulk variance estimator (immune to top covert spikes!)
    let mid_start = d_perp / 4;
    let mid_end = (3 * d_perp / 4).max(mid_start + 1);
    let bulk_slice = &eigs[mid_start..mid_end];
    let sigma_sq = (bulk_slice.iter().sum::<f64>() / (bulk_slice.len() as f64)).max(1e-9);

    let beta = (d_perp as f64) / (n_samples as f64);
    let sqrt_beta = beta.sqrt();
    let mp_minus = sigma_sq * (1.0 - sqrt_beta).powi(2);
    let mp_plus = sigma_sq * (1.0 + sqrt_beta).powi(2);

    // Tracy-Widom TW_1 fluctuation scale at the upper Marchenko-Pastur edge:
    // scale = sigma^2 * N^{-2/3} * beta^{-1/6} * (1 + sqrt(beta))^{4/3}
    let tw_scale = sigma_sq
        * (n_samples as f64).powf(-2.0 / 3.0)
        * beta.powf(-1.0 / 6.0)
        * (1.0 + sqrt_beta).powf(4.0 / 3.0);

    let lambda_max = eigs.first().copied().unwrap_or(0.0);
    let tw_z = (lambda_max - mp_plus) / tw_scale.max(1e-12);

    // TW_1 99.9% quantile is ~3.27
    let threshold = mp_plus + 3.27 * tw_scale;
    let outlier_count = eigs.iter().filter(|&&lam| lam > threshold).count();

    RmtScanReport {
        num_samples: n_samples,
        tail_dim: d_perp,
        beta_ratio: beta,
        estimated_sigma_sq: sigma_sq,
        mp_lambda_minus: mp_minus,
        mp_lambda_plus: mp_plus,
        lambda_max,
        tracy_widom_zscore: tw_z,
        outlier_count,
        covert_detected: tw_z > 3.27,
        eigenvalues: eigs,
    }
}

/// Inline SSPJ orthogonal clamp in canonical spectral coordinates (first `r` coords = V_||, tail = V_perp).
pub fn apply_sspj_canonical(packets: &mut [f32], dim: usize, cutoff_r: usize, gamma: f32) {
    assert_eq!(packets.len() % dim, 0);
    let n = packets.len() / dim;
    for row in 0..n {
        let base = row * dim;
        for c in cutoff_r..dim {
            packets[base + c] *= gamma;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lcg_normal(seed: &mut u64) -> f32 {
        // Box-Muller deterministic Gaussian
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u1 = (((*seed >> 11) as f64) / ((1u64 << 53) as f64)).clamp(1e-12, 1.0 - 1e-12);
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let u2 = ((*seed >> 11) as f64) / ((1u64 << 53) as f64);
        ((-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()) as f32
    }

    #[test]
    fn test_marchenko_pastur_clean_vs_stms_spike() {
        let (n, d_perp) = (400, 24);
        let mut seed = 1337_u64;
        let mut clean: Vec<f32> = (0..(n * d_perp)).map(|_| lcg_normal(&mut seed) * 0.25).collect();

        let rep_clean = scan_marchenko_pastur_bbp(&clean, n, d_perp);
        assert!(!rep_clean.covert_detected, "Clean thermal noise should obey MP bound, got z={}", rep_clean.tracy_widom_zscore);

        // Inject low-rank STMS covert collusion carrier across tail coordinates!
        for row in 0..n {
            let bit = if row % 2 == 0 { 1.0_f32 } else { -1.0_f32 };
            for col in 0..6 {
                clean[row * d_perp + col] += bit * 0.35;
            }
        }
        let rep_stego = scan_marchenko_pastur_bbp(&clean, n, d_perp);
        assert!(rep_stego.covert_detected);
        assert!(rep_stego.tracy_widom_zscore > 15.0);
    }
}
