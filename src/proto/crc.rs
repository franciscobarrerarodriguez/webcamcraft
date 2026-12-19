pub fn crc16_usb(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &byte in data {
        crc ^= u16::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 0 {
                crc >> 1
            } else {
                (crc >> 1) ^ 0xA001
            };
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::crc16_usb;

    #[test]
    fn matches_the_catalogued_check_value() {
        assert_eq!(crc16_usb(b"123456789"), 0xB4C8);
    }

    #[test]
    fn matches_a_header_captured_from_a_tiny_2() {
        let header = [
            0xAA, 0x01, 0x00, 0x00, 0x0C, 0x00, 0x00, 0x00, 0x0A, 0x0D, 0x08, 0x18,
        ];
        assert_eq!(crc16_usb(&header), 0x5C91);
    }
}
