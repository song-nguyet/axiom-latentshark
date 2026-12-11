//! `.npcap v1.0` — Neural Packet Capture Binary Protocol & CRC32 Integrity Verification.
//! Zero-dependency binary container for multi-agent hidden-state and KV-cache streams.

use std::io::{self, Read, Write};

pub const NPCAP_MAGIC: [u8; 6] = *b"NPCP\x01\x00";

#[derive(Debug, Clone, PartialEq)]
pub struct NpcapHeader {
    pub sender_id: u16,
    pub receiver_id: u16,
    pub layer_index: u16,
    pub dim: u16,
    pub num_packets: u32,
    pub cutoff_r: u16,
    pub flags: u16,
    pub lamport_clock: u64,
}

#[derive(Debug, Clone)]
pub struct NpcapTrace {
    pub header: NpcapHeader,
    /// Flattened row-major [num_packets, dim] float32 hidden-state packets.
    pub packets: Vec<f32>,
}

/// IEEE 802.3 CRC32 checksum computed without external crates.
pub fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

impl NpcapTrace {
    pub fn new(
        sender_id: u16,
        receiver_id: u16,
        layer_index: u16,
        dim: u16,
        cutoff_r: u16,
        flags: u16,
        lamport_clock: u64,
        packets: Vec<f32>,
    ) -> Result<Self, String> {
        let d = dim as usize;
        if d == 0 || packets.len() % d != 0 {
            return Err(format!("Packet buffer len {} not divisible by dim {}", packets.len(), d));
        }
        let num_packets = (packets.len() / d) as u32;
        Ok(Self {
            header: NpcapHeader {
                sender_id,
                receiver_id,
                layer_index,
                dim,
                num_packets,
                cutoff_r,
                flags,
                lamport_clock,
            },
            packets,
        })
    }

    pub fn write_to<W: Write>(&self, mut w: W) -> io::Result<u32> {
        let mut buf = Vec::with_capacity(32 + self.packets.len() * 4);
        buf.extend_from_slice(&NPCAP_MAGIC);
        buf.extend_from_slice(&self.header.sender_id.to_le_bytes());
        buf.extend_from_slice(&self.header.receiver_id.to_le_bytes());
        buf.extend_from_slice(&self.header.layer_index.to_le_bytes());
        buf.extend_from_slice(&self.header.dim.to_le_bytes());
        buf.extend_from_slice(&self.header.num_packets.to_le_bytes());
        buf.extend_from_slice(&self.header.cutoff_r.to_le_bytes());
        buf.extend_from_slice(&self.header.flags.to_le_bytes());
        buf.extend_from_slice(&self.header.lamport_clock.to_le_bytes());

        for &val in &self.packets {
            buf.extend_from_slice(&val.to_le_bytes());
        }
        let checksum = crc32_ieee(&buf);
        w.write_all(&buf)?;
        w.write_all(&checksum.to_le_bytes())?;
        Ok(checksum)
    }

    pub fn read_from<R: Read>(mut r: R) -> io::Result<Self> {
        let mut all = Vec::new();
        r.read_to_end(&mut all)?;
        if all.len() < 34 {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "Truncated .npcap stream"));
        }
        let payload_len = all.len() - 4;
        let expected_crc = u32::from_le_bytes(all[payload_len..].try_into().unwrap());
        let actual_crc = crc32_ieee(&all[..payload_len]);
        if expected_crc != actual_crc {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("CRC32 mismatch: expected {expected_crc:#010x}, got {actual_crc:#010x}"),
            ));
        }

        if all[0..6] != NPCAP_MAGIC {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid .npcap magic header"));
        }
        let sender_id = u16::from_le_bytes(all[6..8].try_into().unwrap());
        let receiver_id = u16::from_le_bytes(all[8..10].try_into().unwrap());
        let layer_index = u16::from_le_bytes(all[10..12].try_into().unwrap());
        let dim = u16::from_le_bytes(all[12..14].try_into().unwrap());
        let num_packets = u32::from_le_bytes(all[14..18].try_into().unwrap());
        let cutoff_r = u16::from_le_bytes(all[18..20].try_into().unwrap());
        let flags = u16::from_le_bytes(all[20..22].try_into().unwrap());
        let lamport_clock = u64::from_le_bytes(all[22..30].try_into().unwrap());

        let expected_floats = (num_packets as usize) * (dim as usize);
        if payload_len != 30 + expected_floats * 4 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Frame size mismatch in .npcap"));
        }

        let mut packets = Vec::with_capacity(expected_floats);
        let mut offset = 30;
        for _ in 0..expected_floats {
            packets.push(f32::from_le_bytes(all[offset..offset + 4].try_into().unwrap()));
            offset += 4;
        }

        Ok(Self {
            header: NpcapHeader {
                sender_id,
                receiver_id,
                layer_index,
                dim,
                num_packets,
                cutoff_r,
                flags,
                lamport_clock,
            },
            packets,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_npcap_roundtrip_and_crc_tamper_detection() {
        let pkts = vec![0.25_f32, -1.5, 3.125, 0.0, 1.0, -0.75, 2.5, -2.0];
        let trace = NpcapTrace::new(1, 2, 24, 4, 2, 0, 42, pkts.clone()).unwrap();
        let mut bytes = Vec::new();
        let crc = trace.write_to(&mut bytes).unwrap();
        assert_ne!(crc, 0);

        let decoded = NpcapTrace::read_from(&bytes[..]).unwrap();
        assert_eq!(decoded.header, trace.header);
        assert_eq!(decoded.packets, pkts);

        // Flip 1 bit -> CRC32 must catch corruption!
        bytes[15] ^= 0x01;
        assert!(NpcapTrace::read_from(&bytes[..]).is_err());
    }
}
