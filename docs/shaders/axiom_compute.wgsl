// ============================================================================
// AXIOM-SHARK v1.0.0 — WebGPU WGSL Compute Shaders
// Entrypoints:
//   1. covariance_gram_kernel   : Parallel trailing-subspace sample covariance
//   2. crosscoder_circuit_kernel: Coupled Top-K Sparse Crosscoder & GDB trap
//   3. pde_advection_step       : 2D Viscous Advection-Diffusion PDE step
// ============================================================================

struct CovParams {
    num_packets : u32,
    d_tail      : u32,
};

@group(0) @binding(0) var<uniform> cov_params : CovParams;
@group(0) @binding(1) var<storage, read> tail_packets : array<f32>;
@group(0) @binding(2) var<storage, read_write> cov_out : array<f32>;

@compute @workgroup_size(8, 8, 1)
fn covariance_gram_kernel(@builtin(global_invocation_id) gid : vec3<u32>) {
    let i = gid.x;
    let j = gid.y;
    let d = cov_params.d_tail;
    let n = cov_params.num_packets;
    if (i >= d || j >= d) {
        return;
    }
    var acc : f32 = 0.0;
    for (var r : u32 = 0u; r < n; r = r + 1u) {
        let base = r * d;
        acc = acc + tail_packets[base + i] * tail_packets[base + j];
    }
    cov_out[i * d + j] = acc / f32(max(n, 1u));
}

struct PdeParams {
    grid_n : u32,
    nu     : f32,
    vx     : f32,
    vy     : f32,
    dt     : f32,
};

@group(0) @binding(0) var<uniform> pde : PdeParams;
@group(0) @binding(1) var<storage, read> u_curr : array<f32>;
@group(0) @binding(2) var<storage, read_write> u_next : array<f32>;

fn wrap_idx(c : i32, n : i32) -> u32 {
    return u32(((c % n) + n) % n);
}

@compute @workgroup_size(8, 8, 1)
fn pde_advection_step(@builtin(global_invocation_id) gid : vec3<u32>) {
    let n = i32(pde.grid_n);
    let x = i32(gid.x);
    let y = i32(gid.y);
    if (x >= n || y >= n) {
        return;
    }
    let xm = wrap_idx(x - 1, n);
    let xp = wrap_idx(x + 1, n);
    let ym = wrap_idx(y - 1, n);
    let yp = wrap_idx(y + 1, n);
    let ux = u32(x);
    let uy = u32(y);
    let un = u32(n);

    let c  = u_curr[uy * un + ux];
    let l  = u_curr[uy * un + xm];
    let r  = u_curr[uy * un + xp];
    let u  = u_curr[ym * un + ux];
    let dn = u_curr[yp * un + ux];

    let lap = l + r + u + dn - 4.0 * c;
    let adv_x = -0.5 * pde.vx * (r - l);
    let adv_y = -0.5 * pde.vy * (dn - u);
    u_next[uy * un + ux] = c + pde.dt * (pde.nu * lap + adv_x + adv_y);
}
