# AXIOM-SHARK (`axiom-latentshark`)

> **Unified Deep-Science Monorepo:**
> 1. **LatentShark** — `.npcap v1.0` Binary Neural Packet Protocol, Marchenko–Pastur / Tracy–Widom BBP Random Matrix Radar, Unsupervised Gromov–Wasserstein Cross-Model Translator & SSPJ Inline Firewall
> 2. **ProofForge** — Trusted Dependent-Type Kernel ($\lambda C$ Calculus of Inductive Constructions with De Bruijn $\beta/\iota$-normalization) for Proof-Carrying AI Safety Certificates
> 3. **EtherDiff** — 4th-Order Yoshida Symplectic Hamiltonian Integrator & Reverse-Mode Discrete Adjoint 2D PDE Inverse Solver
> 4. **3D Zero-Backend Web Observatory** — Live Interactive 3D Manifold, Jacobi RMT Spectrum, Dependent-Type IDE & Adjoint PDE Studio (`apps/web-observatory/index.html`)

---

## Repository Structure

```text
axiom-latentshark/
├── Cargo.toml                         # Zero-dependency native Rust 1.100 workspace
├── crates/
│   ├── axiom-core/                    # Core Rust kernels: npcap.rs, rmt.rs, proofforge.rs, etherdiff.rs
│   └── axiom-cli/                     # Native CLI binary `axiom-shark` (`verify-all`, `scan`)
├── python/
│   └── axiom_shark/
│       └── gw_translator.py           # Sinkhorn Entropic Gromov-Wasserstein Cross-LLM Aligner
├── apps/
│   └── web-observatory/
│       └── index.html                 # Standalone 60-FPS 3D Scientific Studio (GitHub Pages ready)
└── artifacts/                         # Generated .npcap binary captures & telemetry_report.json
```

---

## Quickstart

### 1. Build & Verify All Rust Mathematical Kernels
```bash
cargo test --release
cargo build --release
./target/release/axiom-shark verify-all ./artifacts
./target/release/axiom-shark scan ./artifacts/stms_collusion.npcap
```

### 2. Verify Unsupervised Cross-Model Gromov–Wasserstein Neuralese Alignment
```bash
python3 python/axiom_shark/gw_translator.py
```

### 3. Launch 3D Zero-Backend Web Observatory
Open `apps/web-observatory/index.html` directly in any modern browser or deploy `apps/web-observatory/` to GitHub Pages.
