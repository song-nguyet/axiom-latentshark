//! Shared-Memory Ring-Buffer Wiretap Protocol (`SHRK\x02\x00`) for Live PyTorch/Python Tap.
//!
//! Python writes a memory-mapped file ring buffer and the Rust library audits a caller-provided
//! snapshot slice. The CLI `tap-check` reads that snapshot into memory before calling this
//! function; the library itself performs no file mapping and copies only the extracted tail.

use crate::npcap::crc32_ieee;
use crate::rmt::{scan_marchenko_pastur_bbp, RmtScanReport};

pub const SHM_RING_MAGIC: [u8; 6] = *b"SHRK\x02\x00";
pub const MAX_SHM_DIM: usize = 256;
pub const MAX_SHM_SLOTS: usize = 65_536;
pub const MAX_SHM_RING_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct LiveRingAudit {
    pub sequence_id: u64,
    pub sender_id: u16,
    pub receiver_id: u16,
    pub dim: usize,
    pub cutoff_r: usize,
    pub num_slots: usize,
    pub crc32_valid: bool,
    pub rmt_report: RmtScanReport,
}

/// Decodes and audits a 32-byte header + float32 ring-buffer snapshot written by Python `mmap`.
/// Layout:
///   [0..6]   magic `SHRK\x02\x00`
///   [6..8]   u16 sender_id
///   [8..10]  u16 receiver_id
///   [10..12] u16 dim
///   [12..14] u16 cutoff_r
///   [14..18] u32 num_slots
///   [18..26] u64 sequence_id
///   [26..30] u32 payload_crc32 (over float32 payload bytes [32 .. 32 + num_slots*dim*4])
///   [30..32] u16 reserved
///   [32..]   f32[num_slots * dim]
pub fn audit_shm_ring_snapshot(buf: &[u8]) -> Result<LiveRingAudit, String> {
    if buf.len() < 32 {
        return Err("Shared-memory ring buffer smaller than 32-byte header".into());
    }
    if buf[0..6] != SHM_RING_MAGIC {
        return Err("Invalid SHRK v2.0 shared-memory magic".into());
    }
    let sender_id = u16::from_le_bytes(buf[6..8].try_into().unwrap());
    let receiver_id = u16::from_le_bytes(buf[8..10].try_into().unwrap());
    let dim = u16::from_le_bytes(buf[10..12].try_into().unwrap()) as usize;
    let cutoff_r = u16::from_le_bytes(buf[12..14].try_into().unwrap()) as usize;
    let num_slots = u32::from_le_bytes(buf[14..18].try_into().unwrap()) as usize;
    let sequence_id = u64::from_le_bytes(buf[18..26].try_into().unwrap());
    let expected_crc = u32::from_le_bytes(buf[26..30].try_into().unwrap());

    if dim <= cutoff_r || num_slots < 4 {
        return Err(format!(
            "Invalid ring geometry: dim={dim}, cutoff_r={cutoff_r}, slots={num_slots}"
        ));
    }
    if dim > MAX_SHM_DIM || num_slots > MAX_SHM_SLOTS {
        return Err(format!(
            "Ring geometry exceeds safety limits: dim={dim} (max {MAX_SHM_DIM}), slots={num_slots} (max {MAX_SHM_SLOTS})"
        ));
    }

    let elements = num_slots
        .checked_mul(dim)
        .ok_or_else(|| "Ring element count overflow".to_string())?;
    let payload_bytes = elements
        .checked_mul(4)
        .ok_or_else(|| "Ring payload byte count overflow".to_string())?;
    let total_bytes = 32usize
        .checked_add(payload_bytes)
        .ok_or_else(|| "Ring total byte count overflow".to_string())?;
    if total_bytes > MAX_SHM_RING_BYTES {
        return Err(format!(
            "Ring snapshot exceeds safety byte limit: {total_bytes} > {MAX_SHM_RING_BYTES}"
        ));
    }
    if buf.len() < total_bytes {
        return Err("Truncated shared-memory tensor ring payload".into());
    }

    let slice_payload = &buf[32..total_bytes];
    let actual_crc = crc32_ieee(slice_payload);
    if actual_crc != expected_crc {
        return Err(format!(
            "SHM Ring CRC32 torn-write or corruption ({expected_crc:#x} != {actual_crc:#x})"
        ));
    }

    let d_perp = dim - cutoff_r;
    let tail_len = num_slots
        .checked_mul(d_perp)
        .ok_or_else(|| "Ring tail element count overflow".to_string())?;
    let mut tail_floats = Vec::with_capacity(tail_len);
    for s in 0..num_slots {
        let row_byte_base = s * dim * 4;
        for c in cutoff_r..dim {
            let off = row_byte_base + c * 4;
            let val = f32::from_le_bytes(slice_payload[off..off + 4].try_into().unwrap());
            tail_floats.push(val);
        }
    }

    let rmt = scan_marchenko_pastur_bbp(&tail_floats, num_slots, d_perp);
    Ok(LiveRingAudit {
        sequence_id,
        sender_id,
        receiver_id,
        dim,
        cutoff_r,
        num_slots,
        crc32_valid: true,
        rmt_report: rmt,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot_with_header(
        dim: u16,
        cutoff_r: u16,
        num_slots: u32,
        payload: &[u8],
    ) -> Vec<u8> {
        let mut buf = vec![0u8; 32];
        buf[0..6].copy_from_slice(&SHM_RING_MAGIC);
        buf[6..8].copy_from_slice(&101u16.to_le_bytes());
        buf[8..10].copy_from_slice(&202u16.to_le_bytes());
        buf[10..12].copy_from_slice(&dim.to_le_bytes());
        buf[12..14].copy_from_slice(&cutoff_r.to_le_bytes());
        buf[14..18].copy_from_slice(&num_slots.to_le_bytes());
        buf[18..26].copy_from_slice(&7u64.to_le_bytes());
        buf[26..30].copy_from_slice(&crc32_ieee(payload).to_le_bytes());
        buf.extend_from_slice(payload);
        buf
    }

    #[test]
    fn test_shm_ring_snapshot_roundtrip_tamper_and_truncation() {
        let (num_slots, dim, cutoff_r) = (32u16 as usize, 12u16 as usize, 4u16 as usize);
        let mut payload = Vec::with_capacity(num_slots * dim * 4);
        for i in 0..(num_slots * dim) {
            let val = ((i % 29) as f32 - 14.0) * 0.03;
            payload.extend_from_slice(&val.to_le_bytes());
        }
        let buf = snapshot_with_header(dim as u16, cutoff_r as u16, num_slots as u32, &payload);
        let audit = audit_shm_ring_snapshot(&buf).expect("valid snapshot must audit");
        assert_eq!(audit.sequence_id, 7);
        assert_eq!(audit.sender_id, 101);
        assert_eq!(audit.receiver_id, 202);
        assert_eq!(audit.dim, dim);
        assert_eq!(audit.cutoff_r, cutoff_r);
        assert_eq!(audit.num_slots, num_slots);
        assert!(audit.crc32_valid);
        assert_eq!(audit.rmt_report.num_samples, num_slots);
        assert_eq!(audit.rmt_report.tail_dim, dim - cutoff_r);

        let mut tampered = buf.clone();
        tampered[32] ^= 0x01;
        assert!(audit_shm_ring_snapshot(&tampered).is_err());

        let truncated = buf[..buf.len() - 1].to_vec();
        assert!(audit_shm_ring_snapshot(&truncated).is_err());
    }

    #[test]
    fn test_shm_ring_rejects_overflowing_and_oversized_geometries() {
        let huge = snapshot_with_header(u16::MAX, 1, u32::MAX, &[]);
        let err = audit_shm_ring_snapshot(&huge).expect_err("huge geometry must be rejected");
        assert!(err.contains("safety limits") || err.contains("overflow") || err.contains("limit"));

        let oversized_dim = snapshot_with_header((MAX_SHM_DIM + 1) as u16, 1, 8, &[]);
        assert!(audit_shm_ring_snapshot(&oversized_dim).is_err());

        let invalid_cutoff = snapshot_with_header(8, 8, 8, &[]);
        assert!(audit_shm_ring_snapshot(&invalid_cutoff).is_err());
    }
}
