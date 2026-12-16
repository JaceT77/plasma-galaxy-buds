//! Samsung Galaxy Buds SPP framing (Buds+ and newer).
//!
//! ```text
//! SOM(0xFD) | header u16 LE | id u8 | payload.. | crc16 LE | EOM(0xDD)
//! header: bits 0..9 = size (id + payload + crc), bit 12/13 = type/fragment flags
//! crc:    CRC-16/XMODEM over id + payload
//! ```
//! Ported from GalaxyBudsClient (SppMessage.cs, Crc16.cs).

pub const SOM: u8 = 0xFD;
pub const EOM: u8 = 0xDD;

/// Message ids we use (see SppMessageEnums.cs upstream).
pub mod id {
    pub const STATUS_UPDATED: u8 = 96;
    pub const EXTENDED_STATUS_UPDATED: u8 = 97;
    pub const NOISE_CONTROLS_UPDATE: u8 = 119;
    pub const NOISE_CONTROLS: u8 = 120;
    pub const SET_AMBIENT_MODE: u8 = 128;
    pub const AMBIENT_VOLUME: u8 = 132;
    pub const EQUALIZER: u8 = 134;
    pub const MANAGER_INFO: u8 = 136;
    pub const SET_NOISE_REDUCTION: u8 = 152;
    pub const FIND_MY_EARBUDS_START: u8 = 160;
    pub const FIND_MY_EARBUDS_STOP: u8 = 161;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub id: u8,
    pub payload: Vec<u8>,
}

pub fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { (crc << 1) ^ 0x1021 } else { crc << 1 };
        }
    }
    crc
}

impl Message {
    pub fn new(id: u8, payload: impl Into<Vec<u8>>) -> Self {
        Self { id, payload: payload.into() }
    }

    pub fn encode(&self) -> Vec<u8> {
        let size = (1 + self.payload.len() + 2) as u16;
        let mut body = Vec::with_capacity(1 + self.payload.len());
        body.push(self.id);
        body.extend_from_slice(&self.payload);
        let crc = crc16(&body);

        let mut out = Vec::with_capacity(size as usize + 4);
        out.push(SOM);
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc.to_le_bytes());
        out.push(EOM);
        out
    }
}

/// Splits a byte stream into messages. Frames are delimited by their length,
/// never by searching for EOM, because 0xDD may appear inside payloads.
#[derive(Default)]
pub struct Decoder {
    buf: Vec<u8>,
}

impl Decoder {
    pub fn push(&mut self, data: &[u8]) -> Vec<Message> {
        self.buf.extend_from_slice(data);
        let mut out = Vec::new();
        loop {
            match self.buf.iter().position(|&b| b == SOM) {
                Some(0) => {}
                Some(i) => {
                    self.buf.drain(..i);
                }
                None => {
                    self.buf.clear();
                    break;
                }
            }
            if self.buf.len() < 3 {
                break;
            }
            let size = (u16::from_le_bytes([self.buf[1], self.buf[2]]) & 0x3FF) as usize;
            if size < 3 {
                self.buf.drain(..1);
                continue;
            }
            let total = 3 + size + 1;
            if self.buf.len() < total {
                break;
            }
            let body = &self.buf[3..3 + size - 2];
            let crc = u16::from_le_bytes([self.buf[1 + size], self.buf[2 + size]]);
            if self.buf[total - 1] != EOM || crc16(body) != crc {
                log::debug!("dropping corrupt frame (size {size})");
                self.buf.drain(..1);
                continue;
            }
            out.push(Message::new(body[0], &body[1..]));
            self.buf.drain(..total);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_upstream_sample() {
        // From the comment in upstream Crc16.cs: id + payload, followed by crc bytes 0x0F 0xF3
        let data = [0x61, 0x02, 0x00, 0x4B, 0x5F, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x00, 0x02, 0x00, 0x13];
        assert_eq!(crc16(&data).to_le_bytes(), [0x0F, 0xF3]);
    }

    #[test]
    fn roundtrip_with_noise_and_split_reads() {
        let a = Message::new(id::NOISE_CONTROLS, [0xDD, 1]);
        let b = Message::new(id::STATUS_UPDATED, [1, 2, 3, 4, 5, 6, 7, 8]);
        let mut stream = vec![0x00, 0x13];
        stream.extend(a.encode());
        stream.extend(b.encode());
        let mut d = Decoder::default();
        let mut got = d.push(&stream[..7]);
        got.extend(d.push(&stream[7..]));
        assert_eq!(got, vec![a, b]);
    }

    #[test]
    fn skips_corrupt_frame() {
        let mut bad = Message::new(5, [1, 2]).encode();
        bad[4] ^= 0xFF;
        let good = Message::new(6, [3]);
        bad.extend(good.encode());
        assert_eq!(Decoder::default().push(&bad), vec![good]);
    }
}
