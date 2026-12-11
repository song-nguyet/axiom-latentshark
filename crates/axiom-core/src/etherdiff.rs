//! `EtherDiff` — Symplectic Yoshida 4th-Order Hamiltonian Integrator &
//! Differentiable 2D Advection-Diffusion PDE Inverse Solver via Exact Discrete Adjoint Backprop.

#[derive(Debug, Clone)]
pub struct SymplecticBenchmark {
    pub steps: usize,
    pub dt: f64,
    pub initial_energy: f64,
    pub euler_final_energy: f64,
    pub euler_rel_drift: f64,
    pub yoshida4_final_energy: f64,
    pub yoshida4_rel_drift: f64,
}

#[derive(Debug, Clone)]
pub struct AdjointPdeInverseReport {
    pub grid_n: usize,
    pub forward_steps: usize,
    pub opt_iters: usize,
    pub initial_mse: f64,
    pub final_mse: f64,
    pub error_reduction_pct: f64,
}

/// Nonlinear Fermi-Pasta-Ulam-Tsingou (FPUT) anharmonic Hamiltonian chain:
/// H(q, p) = sum_i p_i^2 / 2 + sum_i [ 0.5 (q_{i+1} - q_i)^2 + 0.25 * alpha * (q_{i+1} - q_i)^4 ]
fn fput_energy_and_grad(q: &[f64], p: &[f64], alpha: f64) -> (f64, Vec<f64>) {
    let n = q.len();
    let mut ke = 0.0;
    for &pi in p {
        ke += 0.5 * pi * pi;
    }
    let mut pe = 0.0;
    let mut grad_v = vec![0.0_f64; n];

    for i in 0..n {
        let next = (i + 1) % n;
        let dq = q[next] - q[i];
        pe += 0.5 * dq * dq + 0.25 * alpha * dq.powi(4);
        let force = dq + alpha * dq.powi(3);
        grad_v[i] -= force;
        grad_v[next] += force;
    }
    (ke + pe, grad_v)
}

fn verlet_step(q: &mut [f64], p: &mut [f64], dt: f64, alpha: f64) {
    let n = q.len();
    for i in 0..n {
        q[i] += 0.5 * dt * p[i];
    }
    let (_, grad_v) = fput_energy_and_grad(q, p, alpha);
    for i in 0..n {
        p[i] -= dt * grad_v[i];
        q[i] += 0.5 * dt * p[i];
    }
}

/// Compares Explicit Euler vs. 4th-Order Yoshida Symplectic Integrator over `steps`.
pub fn benchmark_symplectic_hamiltonian(n_modes: usize, steps: usize, dt: f64) -> SymplecticBenchmark {
    let alpha = 0.85;
    let q0: Vec<f64> = (0..n_modes)
        .map(|i| (2.0 * std::f64::consts::PI * (i as f64) / (n_modes as f64)).sin() * 0.9)
        .collect();
    let p0: Vec<f64> = (0..n_modes)
        .map(|i| (4.0 * std::f64::consts::PI * (i as f64) / (n_modes as f64)).cos() * 0.4)
        .collect();

    let (e0, _) = fput_energy_and_grad(&q0, &p0, alpha);

    // 1. Explicit Euler (non-symplectic -> phase-space volume & energy blow up!)
    let (mut qe, mut pe) = (q0.clone(), p0.clone());
    for _ in 0..steps {
        let (_, gv) = fput_energy_and_grad(&qe, &pe, alpha);
        for i in 0..n_modes {
            let qi_next = qe[i] + dt * pe[i];
            let pi_next = pe[i] - dt * gv[i];
            qe[i] = qi_next;
            pe[i] = pi_next;
        }
    }
    let (e_euler, _) = fput_energy_and_grad(&qe, &pe, alpha);

    // 2. 4th-Order Yoshida Symplectic Composition of Stormer-Verlet:
    // w1 = 1 / (2 - 2^{1/3}), w0 = -2^{1/3} / (2 - 2^{1/3})
    let cbrt2 = 2.0_f64.cbrt();
    let w1 = 1.0 / (2.0 - cbrt2);
    let w0 = -cbrt2 / (2.0 - cbrt2);
    let (mut qy, mut py) = (q0, p0);
    for _ in 0..steps {
        verlet_step(&mut qy, &mut py, w1 * dt, alpha);
        verlet_step(&mut qy, &mut py, w0 * dt, alpha);
        verlet_step(&mut qy, &mut py, w1 * dt, alpha);
    }
    let (e_yoshida, _) = fput_energy_and_grad(&qy, &py, alpha);

    SymplecticBenchmark {
        steps,
        dt,
        initial_energy: e0,
        euler_final_energy: e_euler,
        euler_rel_drift: ((e_euler - e0) / e0).abs(),
        yoshida4_final_energy: e_yoshida,
        yoshida4_rel_drift: ((e_yoshida - e0) / e0).abs(),
    }
}

/// Forward 1 step of 2D periodic Advection-Diffusion PDE:
/// u_{t+1} = u_t + dt * (nu * Laplacian(u_t) - vx * d_x u_t - vy * d_y u_t)
fn pde_step_forward(u: &[f64], n: usize, dt: f64, nu: f64, vx: f64, vy: f64) -> Vec<f64> {
    let mut out = vec![0.0_f64; n * n];
    for y in 0..n {
        let yp = (y + 1) % n;
        let ym = (y + n - 1) % n;
        for x in 0..n {
            let xp = (x + 1) % n;
            let xm = (x + n - 1) % n;
            let c = u[y * n + x];
            let lap = u[y * n + xp] + u[y * n + xm] + u[yp * n + x] + u[ym * n + x] - 4.0 * c;
            let dx = 0.5 * (u[y * n + xp] - u[y * n + xm]);
            let dy = 0.5 * (u[yp * n + x] - u[ym * n + x]);
            out[y * n + x] = c + dt * (nu * lap - vx * dx - vy * dy);
        }
    }
    out
}

/// Exact transpose (Discrete Adjoint Operator L^T) of `pde_step_forward`!
/// Notice advection skew-symmetry flips sign (+vx, +vy) while Laplacian is self-adjoint!
fn pde_step_adjoint(adj_next: &[f64], n: usize, dt: f64, nu: f64, vx: f64, vy: f64) -> Vec<f64> {
    let mut adj = vec![0.0_f64; n * n];
    for y in 0..n {
        let yp = (y + 1) % n;
        let ym = (y + n - 1) % n;
        for x in 0..n {
            let xp = (x + 1) % n;
            let xm = (x + n - 1) % n;
            let g = adj_next[y * n + x];
            let lap_g = adj_next[y * n + xp] + adj_next[y * n + xm] + adj_next[yp * n + x] + adj_next[ym * n + x] - 4.0 * g;
            let dx_g = 0.5 * (adj_next[y * n + xp] - adj_next[y * n + xm]);
            let dy_g = 0.5 * (adj_next[yp * n + x] - adj_next[ym * n + x]);
            adj[y * n + x] = g + dt * (nu * lap_g + vx * dx_g + vy * dy_g);
        }
    }
    adj
}

/// Solves an inverse physics problem: reconstructs unknown initial source field `u_0`
/// purely from diffused & advected final observation `u_T` via Reverse-Mode Adjoint PDE Backprop!
pub fn solve_inverse_pde_adjoint(n: usize, forward_steps: usize, opt_iters: usize) -> AdjointPdeInverseReport {
    let (dt, nu, vx, vy) = (0.12, 0.35, 0.45, -0.30);

    // True hidden initial 2-vortex field u0_true
    let mut u0_true = vec![0.0_f64; n * n];
    for y in 0..n {
        for x in 0..n {
            let dx1 = (x as f64) - (n as f64) * 0.32;
            let dy1 = (y as f64) - (n as f64) * 0.38;
            let dx2 = (x as f64) - (n as f64) * 0.68;
            let dy2 = (y as f64) - (n as f64) * 0.65;
            u0_true[y * n + x] = (-0.18 * (dx1 * dx1 + dy1 * dy1)).exp()
                - 0.85 * (-0.18 * (dx2 * dx2 + dy2 * dy2)).exp();
        }
    }

    let mut u_obs = u0_true.clone();
    for _ in 0..forward_steps {
        u_obs = pde_step_forward(&u_obs, n, dt, nu, vx, vy);
    }

    // Reconstruct u0 starting from zeros using Nesterov Accelerated Adjoint Gradient Descent
    let mut u0_est = vec![0.0_f64; n * n];
    let mut vel = vec![0.0_f64; n * n];
    let lr = 0.32;
    let mom = 0.76;
    let mut init_mse = 0.0;
    let mut final_mse = 0.0;

    for it in 0..opt_iters {
        let mut lookahead = vec![0.0_f64; n * n];
        for i in 0..(n * n) {
            lookahead[i] = u0_est[i] + mom * vel[i];
        }

        let mut u_cur = lookahead.clone();
        for _ in 0..forward_steps {
            u_cur = pde_step_forward(&u_cur, n, dt, nu, vx, vy);
        }

        let mut diff = vec![0.0_f64; n * n];
        let mut mse = 0.0;
        for i in 0..(n * n) {
            let d = u_cur[i] - u_obs[i];
            mse += d * d;
            diff[i] = 2.0 * d;
        }
        mse /= (n * n) as f64;
        if it == 0 {
            init_mse = mse;
        }
        final_mse = mse;

        let mut adj = diff;
        for _ in 0..forward_steps {
            adj = pde_step_adjoint(&adj, n, dt, nu, vx, vy);
        }

        for i in 0..(n * n) {
            let grad = adj[i] + 1e-5 * lookahead[i];
            vel[i] = mom * vel[i] - lr * grad;
            u0_est[i] += vel[i];
        }
    }

    AdjointPdeInverseReport {
        grid_n: n,
        forward_steps,
        opt_iters,
        initial_mse: init_mse,
        final_mse,
        error_reduction_pct: (1.0 - final_mse / init_mse.max(1e-15)) * 100.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_yoshida4_symplectic_beats_euler_by_orders_of_magnitude() {
        let rep = benchmark_symplectic_hamiltonian(16, 1500, 0.025);
        assert!(rep.yoshida4_rel_drift < 1e-6, "Yoshida4 drift too high: {}", rep.yoshida4_rel_drift);
        assert!(rep.euler_rel_drift > 0.15, "Euler should drift significantly");
    }

    #[test]
    fn test_exact_adjoint_gradient_check_and_inverse_pde() {
        // Finite-difference check on adjoint operator <L u, v> == <u, L^T v>!
        let n = 10;
        let u: Vec<f64> = (0..100).map(|i| ((i as f64) * 0.37).sin()).collect();
        let v: Vec<f64> = (0..100).map(|i| ((i as f64) * 0.71).cos()).collect();
        let lu = pde_step_forward(&u, n, 0.1, 0.3, 0.4, -0.25);
        let ltv = pde_step_adjoint(&v, n, 0.1, 0.3, 0.4, -0.25);
        let lhs: f64 = lu.iter().zip(v.iter()).map(|(a, b)| a * b).sum();
        let rhs: f64 = u.iter().zip(ltv.iter()).map(|(a, b)| a * b).sum();
        assert!((lhs - rhs).abs() < 1e-11, "Adjoint inner-product identity failed: {lhs} vs {rhs}");

        let inv = solve_inverse_pde_adjoint(16, 12, 75);
        assert!(inv.error_reduction_pct > 99.0, "Expected >99% PDE inverse convergence, got {}", inv.error_reduction_pct);
    }
}
