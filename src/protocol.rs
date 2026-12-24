pub const PACKET: usize = 512;
pub const CHUNK: usize = 505;

/// General command frame used by LCD-395 `sendGeneralCommand`.
/// The packet is 46 bytes and is sent on the second bulk OUT endpoint, 0x04:
/// `AA 2E`, the payload padded with zeros to 42 bytes, then the 16-bit sum
/// of the first 44 bytes, little-endian.
pub fn frame(payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 46];
    out[0] = 0xAA;
    out[1] = 0x2E;
    let count = payload.len().min(42);
    out[2..2 + count].copy_from_slice(&payload[..count]);
    let sum = out[..44]
        .iter()
        .fold(0u16, |sum, byte| sum.wrapping_add(*byte as u16));
    out[44..46].copy_from_slice(&sum.to_le_bytes());
    out
}

pub fn settings_command(angle: u16, brightness: u8) -> Vec<u8> {
    frame(&[0x04, (angle / 90) as u8, brightness, 0x00])
}

pub fn display_enable_command() -> Vec<u8> {
    frame(&[0x05, 0x01])
}

fn checksum(data: &[u8]) -> u16 {
    data.iter().fold(0u16, |sum, b| sum.wrapping_add(*b as u16))
}

/// File transfer packets used by sendImageData. Each packet is 512 bytes.
pub fn image_packets(file: &[u8]) -> Vec<[u8; PACKET]> {
    let chunks = file.len().div_ceil(CHUNK).max(1);
    let mut packets = Vec::with_capacity(chunks + 2);

    let mut start = [0u8; PACKET];
    start[..6].copy_from_slice(b"Start\x01");
    start[6..10].copy_from_slice(&(file.len() as u32).to_le_bytes());
    start[10..12].copy_from_slice(&checksum(file).to_le_bytes());
    start[12..14].copy_from_slice(&(chunks as u16).to_le_bytes());
    packets.push(start);

    for index in 0..chunks {
        let mut packet = [0u8; PACKET];
        packet[..5].copy_from_slice(b"trans");
        packet[5..7].copy_from_slice(&((index + 1) as u16).to_le_bytes());
        let begin = index * CHUNK;
        let end = (begin + CHUNK).min(file.len());
        if begin < file.len() {
            packet[7..7 + (end - begin)].copy_from_slice(&file[begin..end]);
        }
        packets.push(packet);
    }

    // The original transfer sends one extra empty data packet when the file
    // length is an exact multiple of the chunk size.
    if !file.is_empty() && file.len() % CHUNK == 0 {
        let mut packet = [0u8; PACKET];
        packet[..5].copy_from_slice(b"trans");
        packet[5..7].copy_from_slice(&((chunks + 1) as u16).to_le_bytes());
        packets.push(packet);
    }

    let mut finish = [0u8; PACKET];
    finish[..10].copy_from_slice(b"DCLdfinish");
    packets.push(finish);
    packets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_has_header_and_checksum() {
        let packet = settings_command(90, 80);
        assert_eq!(packet.len(), 46);
        assert_eq!(&packet[..2], &[0xAA, 0x2E]);
        assert_eq!(&packet[2..6], &[0x04, 1, 80, 0]);
        assert!(packet[6..44].iter().all(|byte| *byte == 0));
        let sum = packet[..44]
            .iter()
            .fold(0u16, |sum, byte| sum.wrapping_add(*byte as u16));
        assert_eq!(&packet[44..46], &sum.to_le_bytes());

        let enable = display_enable_command();
        assert_eq!(enable.len(), 46);
        assert_eq!(&enable[..4], &[0xAA, 0x2E, 0x05, 0x01]);
    }

    #[test]
    fn image_transfer_layout() {
        let data = vec![7u8; 600];
        let packets = image_packets(&data);
        assert_eq!(packets.len(), 4);
        assert_eq!(&packets[0][..6], b"Start\x01");
        assert_eq!(&packets[0][6..10], &600u32.to_le_bytes());
        assert_eq!(&packets[0][12..14], &2u16.to_le_bytes());
        assert_eq!(&packets[1][..5], b"trans");
        assert_eq!(&packets[1][5..7], &1u16.to_le_bytes());
        assert_eq!(&packets[2][5..7], &2u16.to_le_bytes());
        assert_eq!(&packets[3][..10], b"DCLdfinish");
    }
}
