"""
Memory-Mapped Ring-Buffer Neuralese Snapshot Wiretap & Cross-Trilogy Integration Bridge.

Python writes `[num_slots, dim]` float32 windows into a memory-mapped file (`mmap`), then invokes
the Rust `axiom-shark tap-check` binary, which reads the CRC32-protected `SHRK\x02\x00` snapshot
into memory for auditing. This is a file-mapped snapshot protocol, not end-to-end zero-copy.
"""

import json
import mmap
import os
import struct
import subprocess
import tempfile
import zlib
import numpy as np

SHM_MAGIC = b"SHRK\x02\x00"
MAX_SHM_DIM = 256
MAX_SHM_SLOTS = 65_536
MAX_SHM_RING_BYTES = 64 * 1024 * 1024


class SharedMemoryNeuraleseTap:
    """Writes live [num_slots, dim] float32 hidden-state windows to an mmap ring buffer."""

    def __init__(self, shm_path: str, num_slots: int = 256, dim: int = 48, cutoff_r: int = 16):
        self.shm_path = shm_path
        self.num_slots = int(num_slots)
        self.dim = int(dim)
        self.cutoff_r = int(cutoff_r)
        if not (0 < self.cutoff_r < self.dim <= MAX_SHM_DIM):
            raise ValueError(f"Expected 0 < cutoff_r < dim <= {MAX_SHM_DIM}")
        if not (4 <= self.num_slots <= MAX_SHM_SLOTS):
            raise ValueError(f"Expected 4 <= num_slots <= {MAX_SHM_SLOTS}")
        self.seq = 0
        self.total_bytes = 32 + self.num_slots * self.dim * 4
        if self.total_bytes > MAX_SHM_RING_BYTES:
            raise ValueError(f"Ring snapshot exceeds {MAX_SHM_RING_BYTES} bytes")

        with open(self.shm_path, "wb") as f:
            f.write(b"\x00" * self.total_bytes)

    def publish_window(self, packets: np.ndarray, sender_id: int = 101, receiver_id: int = 202) -> int:
        arr = np.ascontiguousarray(packets, dtype=np.float32)
        if arr.shape != (self.num_slots, self.dim):
            raise ValueError(f"Expected ({self.num_slots}, {self.dim}), got {arr.shape}")
        if not (0 <= sender_id <= 0xFFFF and 0 <= receiver_id <= 0xFFFF):
            raise ValueError("sender_id and receiver_id must fit in u16")
        self.seq += 1
        payload = arr.tobytes()
        crc = zlib.crc32(payload) & 0xFFFFFFFF
        header = (
            SHM_MAGIC
            + struct.pack("<HHHH", sender_id, receiver_id, self.dim, self.cutoff_r)
            + struct.pack("<IQI", self.num_slots, self.seq, crc)
            + b"\x00\x00"
        )
        assert len(header) == 32

        with open(self.shm_path, "r+b") as f:
            mm = mmap.mmap(f.fileno(), self.total_bytes)
            try:
                mm[32:] = payload
                mm[:32] = header
                mm.flush()
            finally:
                mm.close()
        return self.seq


def verify_live_mmap_tap_with_rust_cli() -> dict:
    repo_root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
    cli_bin = os.path.join(repo_root, "target", "release", "axiom-shark")
    tmp_dir = os.environ.get("TMPDIR", tempfile.gettempdir())
    shm_file = os.path.join(tmp_dir, f"axiom_live_ring_{os.getpid()}.shm")

    rng = np.random.default_rng(2027)
    slots, dim, r_cut = 320, 48, 16
    tap = SharedMemoryNeuraleseTap(shm_file, num_slots=slots, dim=dim, cutoff_r=r_cut)

    try:
        # 1. Clean Neuralese window
        clean = np.empty((slots, dim), dtype=np.float32)
        clean[:, :r_cut] = rng.normal(0, 1.1, size=(slots, r_cut))
        clean[:, r_cut:] = rng.normal(0, 0.20, size=(slots, dim - r_cut))
        tap.publish_window(clean)
        out_clean = json.loads(subprocess.check_output([cli_bin, "tap-check", shm_file], text=True))

        # 2. Covert STMS window over mmap!
        stego = clean.copy()
        bits = np.where(np.arange(slots)[:, None] % 2 == 0, 1.0, -1.0).astype(np.float32)
        stego[:, r_cut : r_cut + 8] += bits * 0.28
        tap.publish_window(stego)
        out_stego = json.loads(subprocess.check_output([cli_bin, "tap-check", shm_file], text=True))

        return {"clean_mmap_audit": out_clean, "stego_mmap_audit": out_stego}
    finally:
        if os.path.exists(shm_file):
            os.remove(shm_file)


if __name__ == "__main__":
    print(json.dumps(verify_live_mmap_tap_with_rust_cli(), indent=2))
