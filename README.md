# AXIOM-SHARK — Unified Deep-Science Engine & 3D Observatory

> 📖 **[AXIOM-SHARK Explained — full scientific explainer (EN/VI) / Giải thích khoa học đầy đủ song ngữ Anh–Việt](https://song-nguyet.github.io/axiom-latentshark-explained.html)**


> **Zenodo DOI:** [`10.5281/zenodo.25467764`](https://doi.org/10.5281/zenodo.25467764) (record version `2.0.0`; archived from the archive-only patch release `v2.0.1`).

<p align="center">
  <a href="https://github.com/song-nguyet/axiom-latentshark/actions"><img src="https://img.shields.io/github/actions/workflow/status/song-nguyet/axiom-latentshark/ci.yml?branch=main&label=Rust%20Kernels%20%2B%20Crosscoder%20CI" alt="CI Status" /></a>
  <a href="https://song-nguyet.github.io/axiom-latentshark/"><img src="https://img.shields.io/badge/Live%203D%20Observatory-WebGPU%20WGSL%20%2B%20WASM%20%2B%20GDB-34d399" alt="Live 3D Observatory" /></a>
  <a href="https://github.com/song-nguyet/axiom-latentshark/releases/latest"><img src="https://img.shields.io/github/v/release/song-nguyet/axiom-latentshark?label=Release&color=10b981" alt="Latest release" /></a>
  <img src="https://img.shields.io/badge/Rust%20Core-Zero%20External%20Crates-fbbf24" alt="Zero External Crates" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-a78bfa" alt="MIT License" /></a>
</p>

<p align="center">
  <img src="assets/axiom_shark_telemetry.png" alt="AXIOM-SHARK Verified Telemetry" width="100%" />
</p>

<p align="center">
  <b>Wireshark + Sparse Crosscoder Causal GDB + Custom Mini-Lean Dependent-Equality Kernel + WebGPU PDE Studio</b><br/>
  <a href="https://song-nguyet.github.io/axiom-latentshark/"><b>🚀 Launch Live WebGPU WGSL + WASM 3D Observatory</b></a> •
  <a href="https://song-nguyet.github.io/"><b>🌐 @song-nguyet Unified Hub</b></a> •
  <a href="#giải-thích-chi-tiết-bằng-tiếng-việt"><b>🇻🇳 Tiếng Việt</b></a>
</p>

> **Part of the 13-repository Post-Language AI ecosystem (`@song-nguyet`) — [Unified Hub & Live 3D Observatory](https://song-nguyet.github.io/).**
> Sibling repos: [`neuralese-stego-sspj`](https://github.com/song-nguyet/neuralese-stego-sspj) · [`holoneuralese`](https://github.com/song-nguyet/holoneuralese) · [`sheaf-neuralese`](https://github.com/song-nguyet/sheaf-neuralese) · [`neuralese-sdk`](https://github.com/song-nguyet/neuralese-sdk) · [`neuralese-pocket-lab`](https://github.com/song-nguyet/neuralese-pocket-lab) · [`universal-cognitive-bus`](https://github.com/song-nguyet/universal-cognitive-bus) · [`jko-neuralese`](https://github.com/song-nguyet/jko-neuralese) — full 13-repo table at the hub.
> **📋 Evidence status (Baseline 2026):** claim IDs, seeds, artifacts and limits live in the [claims ledger](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/CLAIMS.md); rerun instructions in [REPRO.md](https://github.com/song-nguyet/song-nguyet.github.io/blob/main/REPRO.md). **External independent reproductions: 0** (2026-12-16). This repository is a **formal-model studio** for **C11** — own λC kernel, synthetic telemetry, not an external audit.

---

## What's New in `v2.0.0` — Custom Mini-Lean Dependent-Equality Kernel (`Nat`), Quartet Pipeline & Multi-OS Release

1. **Custom Mini-Lean dependent-equality kernel (`Nat`, `zero`, `succ`, `nat_rec` + `def`; not full CIC/Lean 4):**
   - Relative to two explicit unproved domain axioms (`ax_orth_decomp`, `ax_proj_idemp`), mechanically type-checks `sspj_all_n_hops_invariance` (`forall n : Nat, forall h : LatentVec, P_||(SSPJ^n(h)) = P_||(h)`) by dependent induction (`proofs/inductive_nat_sspj.pf`). The model uses abstract `LatentVec`/`proj_par`/`sspj_op` symbols and is not a formalization of the floating-point vector implementation.
2. **4-Repo Unified Quartet Pipeline (`python/axiom_shark/quartet_pipeline.py`):**
   - End-to-end verification uniting `holoneuralese` -> `neuralese-stego-sspj` -> `axiom-latentshark` -> `sheaf-neuralese`.
3. **Multi-OS Native Binaries (`Linux x86_64`, `macOS ARM64`, `Windows x86_64`, `WASM SIMD128`) & Compiled Paper PDF (`AXIOM_SHARK_Paper_v2.0.pdf`)** + `CITATION.cff`.
   - Download from the [v2.0.0 release](https://github.com/song-nguyet/axiom-latentshark/releases/tag/v2.0.0).

---

## v1.0.0 Release Notes — Sparse Crosscoder Causal GDB, LCF `by auto_eq` Tactic Synthesis & WebGPU WGSL

1. **Multi-Agent Coupled Top-$K$ Sparse Crosscoder & Causal GDB Thought Breakpoint (`crates/axiom-core/src/crosscoder.rs`):**
   - Learns coupled sparse dictionaries $(D_A, D_B)$ across paired sender-receiver streams $(h_A, h_B)$ and partitions circuits into `PrivateScratchpad`, `BenignTaskBridge`, and `CovertContagion` (hidden in sender spectral tail $V_\perp^A$ yet causally driving receiver $B$).
   - CLI `axiom-shark crosscoder-gdb` & Web Tab 4 execute real-time **Causal GDB Breakpoints** and **Surgical Gram–Schmidt Circuit Ablation** (`> 99%` covert contagion suppression, `> 99%` benign task fidelity).
2. **LCF-Style Automated Proof Synthesis Tactic (`by auto_eq` in `dsl_parser.rs` & `proofs/sspj_v1_tactics.pf`):**
   - Bidirectional BFS equational resolution + universal axiom subterm instantiation + nested congruence lifting automatically synthesizes raw De Bruijn $\lambda C$ proof trees (`auto_sspj_quad_cascade`, `auto_monitor_invariance`, `auto_nested_congr`) and verifies every synthesized proof inside the trusted `proofforge` kernel.
3. **WebGPU WGSL Compute Shaders (`docs/shaders/axiom_compute.wgsl` & `docs/index.html`):**
   - Native `@compute @workgroup_size(8, 8, 1)` WGSL kernels executing on `navigator.gpu` alongside freestanding LLVM `wasm32` SIMD128 (`docs/axiom_kernels.wasm`).

---

## What's New in `v0.2.0` — Mini-Lean Proof DSL, WASM SIMD128, Memory-Mapped Snapshot Wiretap & Trilogy Bridge

1. **Mini-Lean Dependent-Equality DSL subset (`crates/axiom-core/src/dsl_parser.rs` & `proofs/sspj_certificates.pf`):**
   - Recursive-descent lexer/parser and named-to-De Bruijn elaborator supporting `axiom`, `theorem`, `forall`/`Pi`, `->`, `fun =>`, `Eq`, `refl`, `subst`, `Prop`, and predicative universes `Type u`. This is a custom subset, not full CIC or Lean 4.
   - CLI `axiom-shark check-proof proofs/sspj_certificates.pf` type-checks **5 theorems** (`eq_sym`, `eq_trans`, `congr_arg`, `sspj_principal_zero_distortion`, and `sspj_double_cascade_invariance`) conditional on the script's declared axioms, and reports `proof_status: conditional_on_declared_axioms`.
2. **Freestanding WebAssembly SIMD128 Kernel & Live `.npcap` Dissector (`wasm/axiom_kernels.c` $\to$ `docs/axiom_kernels.wasm`):**
   - Compiled directly via LLVM `clang --target=wasm32 -O3 -msimd128 -nostdlib` into a **`5.1 KB` WebAssembly binary** exporting `wasm_crc32`, `wasm_jacobi_eigenvalues`, and `wasm_adjoint_pde_solve`.
   - Upgraded **3D Web Observatory (`docs/index.html`)** with live binary `.npcap` export & drag-and-drop IEEE CRC32 dissection, WebGPU + WASM SIMD acceleration detection, and an interactive in-browser **Mini-Lean `.pf` IDE & compiler**.
3. **Memory-Mapped Ring-Buffer Snapshot Wiretap (`crates/axiom-core/src/mmap_ring.rs` & `python/axiom_shark/live_tap.py`):**
   - Python writes float32 windows into an mmap-backed file (`SHRK\x02\x00` + CRC32); Rust `axiom-shark tap-check` reads that snapshot into memory and validates bounded geometry before BBP RMT scanning (`~2.8 ms` latency, no JSON serialization). This is not end-to-end zero-copy.
4. **Grand 3-Repo Trilogy Integration Pipeline (`python/axiom_shark/trilogy_pipeline.py`):**
   - Connects **[`holoneuralese`](https://github.com/song-nguyet/holoneuralese)** (`BochnerUnitaryEncoder` + `HolographicThoughtCapsule`) $\to$ **[`neuralese-stego-sspj`](https://github.com/song-nguyet/neuralese-stego-sspj)** (`STMS` injection + `SSPJFirewallNumpy`) $\to$ **`axiom-latentshark`** (`mmap` BBP RMT Wiretap + Mini-Lean `.pf` formal proof verification) end-to-end in a single reproducible test suite.

---

## 1. Architecture & Three Mathematical Kernels (English)

When autonomous AI swarms exchange thousands of hidden-state and KV-cache tensors per second, text-based logging tools (`LangSmith`, JSON MCP proxies) go completely blind. **AXIOM-SHARK** builds a **zero-external-crate native Rust scientific systems stack** (`24.17 ms` end-to-end verification runtime) uniting three deep mathematical engines with a zero-backend 3D Web Observatory:

### Kernel 1: `LatentShark` — `.npcap v1.0` Packet Dissector, Random Matrix Radar & `GW-OT` Translator
- **`.npcap v1.0` Binary Capture Protocol (`crates/axiom-core/src/npcap.rs`):** Compact binary frame header (`NPCP\x01\x00` magic, sender/receiver topology IDs, transformer layer index, Lamport causal clock, float32 tensor stream, and IEEE 802.3 **CRC32** bit-tamper verification).
- **Zero-Shot Marchenko–Pastur & Tracy–Widom ($\mathcal{TW}_1$) BBP Radar (`crates/axiom-core/src/rmt.rs`):** Computes exact sample covariance eigenvalues in trailing subspace coordinates via cyclic Jacobi rotations. Benign neural thermal fluctuations obey the Marchenko–Pastur bulk law $\lambda \in [\lambda_-, \lambda_+]$ with $\lambda_{\pm} = \sigma^2(1 \pm \sqrt{\beta})^2$. Low-rank covert collusion triggers a **Baik–Ben Arous–Péché (BBP) phase transition**, shooting $\lambda_{\max}$ to **`+364.31 σ`** above the Tracy–Widom edge without requiring any training labels!
- **Unsupervised Cross-Model Gromov–Wasserstein Aligner (`python/axiom_shark/gw_translator.py`):** Solves entropic optimal transport $\min_{\Pi \in \mathcal{U}(p,q)} \sum |C_A(i,k) - C_B(j,l)|^2 \Pi_{ij}\Pi_{kl} - \varepsilon H(\Pi)$ via log-stabilized Sinkhorn iterations, achieving **`100.0%` Top-1 unsupervised concept correspondence** across arbitrarily rotated $24\text{D} \to 40\text{D}$ spaces.

### Kernel 2: `ProofForge` — Custom Mini-Lean Dependent-Equality Kernel (Restricted Subset)
- **Proof-Carrying AI Firewall (`crates/axiom-core/src/proofforge.rs`):** Implements a custom dependent-equality kernel subset using capture-avoiding **De Bruijn indices**, stratified `Sort(u)` universes, dependent products $\Pi(x:A), B(x)$, beta/iota normalization, Leibniz transport (`EqSubst`), and `Nat` recursion. It is not full CIC/Lean 4.
- Conditionally type-checks polymorphic equality transitivity and the **SSPJ Principal Zero-Distortion Certificate** (`∀ h : LatentVec, Eq LatentVec (P_||(SSPJ h)) (P_|| h)`) relative to the unproved domain axioms `ax_orth_decomp` and `ax_proj_idemp`, while rejecting forged proofs (`Refl(A, x)` for $x = y$).

### Kernel 3: `EtherDiff` — 4th-Order Yoshida Symplectic & Reverse-Mode Discrete Adjoint PDE Engine
- **Symplectic Hamiltonian Dynamics (`crates/axiom-core/src/etherdiff.rs`):** Integrates a 24-mode nonlinear anharmonic Fermi–Pasta–Ulam–Tsingou (FPUT) lattice over `2,000` steps. Explicit Euler suffers `61.21%` energy blow-up, whereas **4th-Order Yoshida Symplectic Composition** holds relative energy drift to **`6.1e-9` (`101,064,896x` higher conservation accuracy)**.
- **Exact Discrete Adjoint 2D PDE Inverse Solver:** Derives the exact transpose operator ($\langle Lu, v \rangle = \langle u, L^\top v \rangle$ verified to `< 1e-11`) of 2D viscous advection–diffusion to backpropagate gradients backward through physical time, reconstructing hidden initial vortex fields $u_0$ from diffused final observations $u_T$ with **`100.0%` MSE reduction**.

---

## 2. Verified Telemetry Summary (`artifacts/telemetry_report.json`)

| Subsystem & Test | Mathematical Criterion | Verified Native Output |
| :--- | :--- | :---: |
| **`.npcap` Binary Protocol** | Lossless Roundtrip + 1-Bit Flip CRC32 Rejection | **`100%` (`0xe0dae346`)** |
| **RMT Radar on Clean Swarm** | `clean_swarm.npcap` Tracy–Widom $\mathcal{TW}_1$ Z-Score | **`-0.737 σ` (`CLEAN`)** |
| **RMT Radar on Covert STMS** | `stms_collusion.npcap` ($\lambda_{\max}=0.6746 > \lambda_+=0.0768$) | **`+364.31 σ` (`DETECTED!`)** |
| **RMT Radar Post-SSPJ Clamp** | `sspj_sanitized.npcap` ($\lambda_{\max}=0.0721 < \lambda_+=0.0739$) | **`-1.160 σ` (`0 outliers`)** |
| **Gromov–Wasserstein Aligner** | Unsupervised Heterogeneous $24\text{D} \to 40\text{D}$ Top-1 Match | **`100.0%` (`12/12` concepts)** |
| **ProofForge Custom Kernel** | `eq_transitivity` + conditional `sspj_principal_zero_distortion` + Forgery Block | **`CONDITIONAL (2 axioms)`** |
| **Yoshida 4th-Order Symplectic** | Energy Drift $|\Delta H / H_0|$ vs. Explicit Euler (`2,000` steps) | **`6.1e-9` (`101.1M x` better)** |
| **Discrete Adjoint 2D Inverse PDE** | Initial Vortex Reconstruction MSE (`0.0266` $\to$ `0.0000`) | **`100.000%` MSE Reduction** |

---

## 3. Quickstart

```bash
git clone https://github.com/song-nguyet/axiom-latentshark.git
cd axiom-latentshark

# 1. Run all 6 native Rust mathematical unit tests (0 external dependencies!)
cargo test --release

# 2. Build CLI & execute full verification + .npcap packet dissection (~24 ms)
cargo build --release
./target/release/axiom-shark verify-all ./artifacts
./target/release/axiom-shark scan ./artifacts/stms_collusion.npcap
./target/release/axiom-shark scan ./artifacts/sspj_sanitized.npcap

# 3. [v0.2.0] Compile & type-check formal Mini-Lean dependent-type certificates (.pf)
./target/release/axiom-shark check-proof ./proofs/sspj_certificates.pf

# 4. [v0.2.0] Run memory-mapped snapshot wiretap & unsupervised GW-OT translator
python3 python/axiom_shark/live_tap.py
python3 python/axiom_shark/gw_translator.py

# 5. [v0.2.0] Optional: Run Grand 3-Repo Trilogy Integration (when sibling repos are present)
python3 python/axiom_shark/trilogy_pipeline.py
```

---

## Giải Thích Chi Tiết Bằng Tiếng Việt

### 0. Đột phá Mới trong Bản `v0.2.0`
- **Ngôn ngữ Chứng minh Hình thức Mini-Lean 4 (`dsl_parser.rs` & `proofs/sspj_certificates.pf`):** Bộ phân tích từ vựng, cú pháp đệ quy và biên dịch tên biến sang chỉ số De Bruijn đầy đủ (`axiom`, `theorem`, `forall`, `fun =>`, `Eq`, `refl`, `subst`, `Prop`, `Type u`), kiểm chứng cơ học **5 định lý kiểu phụ thuộc** (bao gồm tính bất biến lũy đẳng hai tầng `sspj_double_cascade_invariance`) chỉ trong **`~3.2 ms`**.
- **Nhân WebAssembly SIMD128 Siêu gọn (`wasm/axiom_kernels.c` $\to$ `docs/axiom_kernels.wasm`, `5.1 KB`):** Biên dịch trực tiếp bằng LLVM `clang --target=wasm32 -O3 -msimd128 -nostdlib`, tăng tốc giải trị riêng Jacobi, kiểm mã CRC32 và giải ngược phương trình đạo hàm riêng Adjoint PDE 2D ngay trong trình duyệt, kèm tính năng **xuất/kéo-thả mổ xẻ file nhị phân `.npcap` thực tế** và **IDE Mini-Lean trực tuyến**.
- **Đường ống Bắt Gói Qua `mmap` Snapshot (`mmap_ring.rs` & `live_tap.py`):** Python ghi cửa sổ tensor vào file `mmap` nhị phân `SHRK\x02\x00` có CRC32; Rust `axiom-shark tap-check` đọc snapshot vào bộ nhớ rồi quét BBP RMT trong **`~2.8 ms`** (không phải zero-copy đầu-cuối).
- **Cầu nối Liên hoàn Bộ Ba Trilogy (`trilogy_pipeline.py`):** Kết nối xuyên suốt `holoneuralese v0.2.0` (mã hoá Bochner-Unitary đa nhánh) $\to$ `neuralese-stego-sspj v0.2.0` (tiêm ẩn mã `STMS` & lọc tường lửa `SSPJ`) $\to$ `axiom-latentshark v0.2.0` (quét BBP RMT qua `mmap` + kiểm chứng chứng chỉ toán học `.pf`).

### 1. Tổng quan Hệ thống
**AXIOM-SHARK** là nền tảng hạ tầng khoa học cấp thấp viết bằng **Rust 1.100 thuần (hoàn toàn không phụ thuộc bất kỳ crate bên thứ ba nào, biên dịch ra mã máy chạy toàn bộ kiểm chứng trong `24.17 ms`)** kết hợp với **Trạm Quan sát 3D Tương tác Thời gian thực trên Web** (https://song-nguyet.github.io/axiom-latentshark/). Dự án đóng vai trò như **"Wireshark + Hạt nhân Chứng minh Định lý Lean/Coq + Phòng thí nghiệm Vật lý Khả vi"** cho các mạng lưới AI giao tiếp bằng Neuralese:

1. **Phân hệ `LatentShark` (`npcap.rs`, `rmt.rs`, `gw_translator.py`):**
   - **Định dạng bắt gói tin `.npcap v1.0`:** Đóng gói luồng tensor giữa các Agent kèm đồng hồ nhân quả Lamport và kiểm định toàn vẹn bit bằng mã **CRC32** chuẩn IEEE 802.3.
   - **Radar Vật lý Thống kê Marchenko–Pastur & Tracy–Widom BBP:** Không cần bất kỳ dữ liệu gán nhãn tấn công nào trước đó, bộ giải trị riêng đối xứng Jacobi kiểm tra xem đám mây vector đuôi phổ có tuân theo phân phối nhiễu nhiệt tự nhiên Marchenko–Pastur hay không. Ngay khi có kênh thông đồng ẩn mã `STMS`, giá trị riêng cực đại phá vỡ ranh giới chuyển pha BBP ở mức **`+364.31 độ lệch chuẩn Tracy–Widom`** và bị phát hiện tức khắc!
   - **Dịch ngược Không Giám sát `Gromov–Wasserstein`:** Đối chiếu trực tiếp cấu trúc khoảng cách nội tại giữa hai đám mây khái niệm khác số chiều ($24\text{D} \to 40\text{D}$) bằng thuật toán tối ưu Sinkhorn miền logarit, khôi phục ánh xạ khái niệm đạt **`100.0%`** mà không cần cặp nhãn song song.
2. **Phân hệ `ProofForge` (`proofforge.rs`):**
   - Cài đặt một **tập con kiểm kiểu phụ thuộc kiểu Mini-Lean** (không phải toàn bộ CIC/Lean 4) dùng chỉ số De Bruijn, hệ vũ trụ `Sort(u)`, tích phụ thuộc $\Pi(x:A), B(x)$ và rút gọn $\beta/\iota$; các định lý SSPJ chỉ có giá trị **có điều kiện** trên hai tiên đề chưa chứng minh `ax_orth_decomp` và `ax_proj_idemp`.
   - Dùng để kiểm chứng cơ học **Chứng chỉ Bảo toàn Không gian Chính của Tường lửa SSPJ** ($\forall h, P_\parallel(\text{SSPJ}(h)) = P_\parallel(h)$) trước khi cho phép gói tin thông hành, đồng thời chặn đứng mọi chứng minh giả mạo.
3. **Phân hệ `EtherDiff` (`etherdiff.rs`):**
   - **Tích phân Bảo toàn Cấu trúc Symplectic Yoshida Bậc 4:** Mô phỏng hệ động lực phi tuyến Hamiltonian 2.000 bước với độ trôi năng lượng chỉ **`6.1e-9`** — chính xác gấp **`101 triệu lần`** so với tích phân Euler tường minh (`61.21%`).
   - **Giải ngược Phương trình Đạo hàm Riêng 2D bằng Toán tử Liên hợp Rời rạc (*Discrete Adjoint PDE*):** Kiểm chứng đẳng thức liên hợp $\langle Lu, v \rangle = \langle u, L^\top v \rangle$ chính xác tới `< 1e-11`, cho phép truyền ngược đạo hàm xuyên qua thời gian vật lý để tái tạo chính xác `100%` nguồn xoáy ẩn ban đầu $u_0$ từ trường quan sát đã bị khuếch tán mờ $u_T$.

### 2. Hướng dẫn Trải nghiệm Trực tiếp trên Web 3D
Truy cập ngay https://song-nguyet.github.io/axiom-latentshark/ (chạy 100% trong trình duyệt trên cả điện thoại và máy tính):
- **Tab 1 (`LATENTSHARK 3D`):** Kéo xoay đa tạp 3D, bấm tiêm ẩn mã `STMS` để xem trị riêng đỏ vọt qua vạch vàng BBP và bật tường lửa `SSPJ` để cắt phẳng đuôi phổ.
- **Tab 2 (`PROOF-FORGE`):** Bấm chạy kiểm kiểu trực tiếp cho 3 định lý phụ thuộc và thử kịch bản *Tấn công Giả mạo Chứng minh* để xem hạt nhân $\lambda C$ bắt lỗi kiểu De Bruijn.
- **Tab 3 (`ETHER-DIFF`):** Chạm/kéo lên lưới chất lỏng 2D để tạo sóng xoáy mới, sau đó bấm *Chạy Giải Ngược Đạo Hàm Adjoint* để xem thuật toán khôi phục lại nguồn phát ban đầu cùng quỹ đạo không gian pha Yoshida bậc 4.

## License
MIT License — see [LICENSE](LICENSE).
