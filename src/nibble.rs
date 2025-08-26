pub fn from_hex(hex_str: &str) -> Result<Vec<u8>, String> {
    let hex_str = hex_str.trim_start_matches("0x");
    let mut nibbles = Vec::new();
    
    for ch in hex_str.chars() {
        match ch.to_digit(16) {
            Some(digit) => nibbles.push(digit as u8),
            None => return Err(format!("Invalid hex character: {}", ch)),
        }
    }
    
    Ok(nibbles)
}

pub fn to_hex(nibbles: &[u8]) -> String {
    nibbles.iter()
        .map(|&n| format!("{:x}", n))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_hex() {
        assert_eq!(from_hex("a77d397").unwrap(), vec![0xa, 0x7, 0x7, 0xd, 0x3, 0x9, 0x7]);
        assert_eq!(from_hex("0xa77d397").unwrap(), vec![0xa, 0x7, 0x7, 0xd, 0x3, 0x9, 0x7]);
        assert_eq!(from_hex("a711355").unwrap(), vec![0xa, 0x7, 0x1, 0x1, 0x3, 0x5, 0x5]);
    }

    #[test]
    fn test_to_hex() {
        assert_eq!(to_hex(&[0xa, 0x7, 0x7, 0xd, 0x3, 0x9, 0x7]), "a77d397");
    }
}