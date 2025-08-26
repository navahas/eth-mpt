pub fn encode(nibbles: &[u8], is_leaf: bool) -> Vec<u8> {
    let len = nibbles.len();
    let is_odd = len % 2 == 1;
    
    let flag = match (is_leaf, is_odd) {
        (true, false) => 0x20,   // leaf, even
        (true, true) => 0x30,    // leaf, odd
        (false, false) => 0x00,  // extension, even
        (false, true) => 0x10,   // extension, odd
    };
    
    let mut result = Vec::new();
    
    if is_odd {
        // Odd length: first nibble goes in high nibble of first byte with flag
        result.push(flag | nibbles[0]);
        // Pack remaining nibbles in pairs
        for chunk in nibbles[1..].chunks(2) {
            if chunk.len() == 2 {
                result.push((chunk[0] << 4) | chunk[1]);
            } else {
                result.push(chunk[0] << 4);
            }
        }
    } else {
        // Even length: add flag with 0 nibble in first byte
        result.push(flag);
        // Pack all nibbles in pairs
        for chunk in nibbles.chunks(2) {
            if chunk.len() == 2 {
                result.push((chunk[0] << 4) | chunk[1]);
            } else {
                result.push(chunk[0] << 4);
            }
        }
    }
    
    result
}

pub fn decode(encoded: &[u8]) -> Result<(Vec<u8>, bool), String> {
    if encoded.is_empty() {
        return Err("Empty encoded data".to_string());
    }
    
    let first_byte = encoded[0];
    let flag = first_byte & 0xf0;
    let is_leaf = flag & 0x20 != 0;
    let is_odd = flag & 0x10 != 0;
    
    let mut nibbles = Vec::new();
    
    if is_odd {
        // First nibble is in the low nibble of first byte
        nibbles.push(first_byte & 0x0f);
        // Unpack remaining bytes
        for &byte in &encoded[1..] {
            nibbles.push(byte >> 4);
            nibbles.push(byte & 0x0f);
        }
    } else {
        // Even length, skip the padding nibble
        for &byte in &encoded[1..] {
            nibbles.push(byte >> 4);
            nibbles.push(byte & 0x0f);
        }
    }
    
    Ok((nibbles, is_leaf))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_leaf_even() {
        let nibbles = vec![1, 3, 5, 5];
        let encoded = encode(&nibbles, true);
        assert_eq!(encoded, vec![0x20, 0x13, 0x55]);
    }

    #[test]
    fn test_encode_leaf_odd() {
        let nibbles = vec![7];
        let encoded = encode(&nibbles, true);
        assert_eq!(encoded, vec![0x37]);
    }

    #[test]
    fn test_encode_extension_even() {
        let nibbles = vec![0xd, 3];
        let encoded = encode(&nibbles, false);
        assert_eq!(encoded, vec![0x00, 0xd3]);
    }

    #[test]
    fn test_decode() {
        let encoded = vec![0x20, 0x13, 0x55];
        let (nibbles, is_leaf) = decode(&encoded).unwrap();
        assert_eq!(nibbles, vec![1, 3, 5, 5]);
        assert!(is_leaf);
    }
}