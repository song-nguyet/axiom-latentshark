/*
 * AXIOM-SHARK v0.2.0 — Freestanding WebAssembly SIMD Numerical Kernels (`wasm32`, -nostdlib -O3)
 *
 * Compiled via:
 *   clang --target=wasm32 -O3 -msimd128 -nostdlib \
 *     -Wl,--no-entry -Wl,--export-all -Wl,--initial-memory=1048576 \
 *     -o docs/axiom_kernels.wasm wasm/axiom_kernels.c
 */

typedef unsigned char uint8_t;
typedef unsigned int uint32_t;

static inline double wasm_abs(double x) { return x < 0.0 ? -x : x; }
static inline double wasm_sqrt(double x) { return __builtin_sqrt(x); }

/* 1. Hardware-exact IEEE 802.3 CRC32 for in-browser .npcap binary drag-and-drop validation */
uint32_t wasm_crc32(const uint8_t *buf, uint32_t len) {
    uint32_t crc = 0xFFFFFFFFu;
    for (uint32_t i = 0; i < len; i++) {
        crc ^= (uint32_t)buf[i];
        for (int b = 0; b < 8; b++) {
            uint32_t mask = -(crc & 1u);
            crc = (crc >> 1) ^ (0xEDB88320u & mask);
        }
    }
    return ~crc;
}

/* 2. Native WASM Float64 Cyclic Jacobi Symmetric Eigensolver (sorts descending into out_eigs) */
void wasm_jacobi_eigenvalues(double *a, double *out_eigs, int d, int max_sweeps) {
    for (int sw = 0; sw < max_sweeps; sw++) {
        double off = 0.0;
        for (int i = 0; i < d; i++) {
            for (int j = i + 1; j < d; j++) {
                double v = a[i * d + j];
                off += v * v;
            }
        }
        if (off < 1e-22) break;

        for (int p = 0; p < d; p++) {
            for (int q = p + 1; q < d; q++) {
                double apq = a[p * d + q];
                if (wasm_abs(apq) < 1e-13) continue;
                double app = a[p * d + p];
                double aqq = a[q * d + q];
                double tau = (aqq - app) / (2.0 * apq);
                double t = (tau >= 0.0)
                    ? (1.0 / (tau + wasm_sqrt(1.0 + tau * tau)))
                    : (-1.0 / (-tau + wasm_sqrt(1.0 + tau * tau)));
                double c = 1.0 / wasm_sqrt(1.0 + t * t);
                double s = t * c;

                a[p * d + p] = app - t * apq;
                a[q * d + q] = aqq + t * apq;
                a[p * d + q] = 0.0;
                a[q * d + p] = 0.0;

                for (int r = 0; r < d; r++) {
                    if (r != p && r != q) {
                        double arp = a[r * d + p];
                        double arq = a[r * d + q];
                        double nrp = c * arp - s * arq;
                        double nrq = s * arp + c * arq;
                        a[r * d + p] = nrp;
                        a[p * d + r] = nrp;
                        a[r * d + q] = nrq;
                        a[q * d + r] = nrq;
                    }
                }
            }
        }
    }

    for (int i = 0; i < d; i++) {
        double v = a[i * d + i];
        out_eigs[i] = v > 0.0 ? v : 0.0;
    }
    /* Insertion sort descending */
    for (int i = 1; i < d; i++) {
        double key = out_eigs[i];
        int j = i - 1;
        while (j >= 0 && out_eigs[j] < key) {
            out_eigs[j + 1] = out_eigs[j];
            j--;
        }
        out_eigs[j + 1] = key;
    }
}

/* 3. Native WASM Float64 Nesterov Reverse-Mode Discrete Adjoint 2D PDE Inverse Solver */
static void pde_fwd_step(const double *u, double *out, int n) {
    const double dt = 0.12, nu = 0.34, vx = 0.42, vy = -0.28;
    for (int y = 0; y < n; y++) {
        int yp = (y + 1) % n, ym = (y + n - 1) % n;
        for (int x = 0; x < n; x++) {
            int xp = (x + 1) % n, xm = (x + n - 1) % n;
            double c = u[y * n + x];
            double lap = u[y * n + xp] + u[y * n + xm] + u[yp * n + x] + u[ym * n + x] - 4.0 * c;
            double dx = 0.5 * (u[y * n + xp] - u[y * n + xm]);
            double dy = 0.5 * (u[yp * n + x] - u[ym * n + x]);
            out[y * n + x] = c + dt * (nu * lap - vx * dx - vy * dy);
        }
    }
}

static void pde_adj_step(const double *g, double *out, int n) {
    const double dt = 0.12, nu = 0.34, vx = 0.42, vy = -0.28;
    for (int y = 0; y < n; y++) {
        int yp = (y + 1) % n, ym = (y + n - 1) % n;
        for (int x = 0; x < n; x++) {
            int xp = (x + 1) % n, xm = (x + n - 1) % n;
            double c = g[y * n + x];
            double lap = g[y * n + xp] + g[y * n + xm] + g[yp * n + x] + g[ym * n + x] - 4.0 * c;
            double dx = 0.5 * (g[y * n + xp] - g[y * n + xm]);
            double dy = 0.5 * (g[yp * n + x] - g[ym * n + x]);
            out[y * n + x] = c + dt * (nu * lap + vx * dx + vy * dy);
        }
    }
}

double wasm_adjoint_pde_solve(
    const double *u_obs,
    double *u_est,
    double *vel,
    double *buf_a,
    double *buf_b,
    int n,
    int fwd_steps,
    int opt_iters
) {
    int total = n * n;
    for (int i = 0; i < total; i++) {
        u_est[i] = 0.0;
        vel[i] = 0.0;
    }
    double init_mse = 1e-12;
    double final_mse = 0.0;

    for (int it = 0; it < opt_iters; it++) {
        for (int i = 0; i < total; i++) {
            buf_a[i] = u_est[i] + 0.76 * vel[i];
        }
        double *src = buf_a;
        double *dst = buf_b;
        for (int s = 0; s < fwd_steps; s++) {
            pde_fwd_step(src, dst, n);
            double *tmp = src; src = dst; dst = tmp;
        }
        double mse = 0.0;
        for (int i = 0; i < total; i++) {
            double d = src[i] - u_obs[i];
            mse += d * d;
            dst[i] = 2.0 * d;
        }
        mse /= (double)total;
        if (it == 0) init_mse = mse > 1e-15 ? mse : 1e-15;
        final_mse = mse;

        src = dst;
        dst = (src == buf_a) ? buf_b : buf_a;
        for (int s = 0; s < fwd_steps; s++) {
            pde_adj_step(src, dst, n);
            double *tmp = src; src = dst; dst = tmp;
        }
        for (int i = 0; i < total; i++) {
            double look = u_est[i] + 0.76 * vel[i];
            vel[i] = 0.76 * vel[i] - 0.32 * (src[i] + 1e-5 * look);
            u_est[i] += vel[i];
        }
    }
    return (1.0 - final_mse / init_mse) * 100.0;
}
