use sha3::{Digest, Sha3_256};
use std::collections::HashMap;

const CANGJIE_RADICALS: &str = "日月金木水火土竹戈十大中一弓人心手口尸廿山女田難";
const TRIGRAM_NAMES: [&str; 8] = ["乾", "坤", "震", "巽", "坎", "離", "艮", "兌"];

const HEXAGRAM_64: [&str; 64] = [
    "坤","剝","比","觀","豫","晉","萃","否",
    "謙","艮","蹇","漸","小過","旅","咸","遯",
    "師","蒙","坎","渙","解","未濟","困","訟",
    "升","蠱","井","巽","恆","鼎","大過","姤",
    "復","頤","屯","益","震","噬嗑","隨","無妄",
    "明夷","賁","既濟","家人","豐","離","革","同人",
    "臨","損","節","中孚","歸妹","睽","兌","履",
    "泰","大畜","需","大壯","小畜","大有","夬","乾",
];

fn base32_chars() -> Vec<String> {
    let mut chars: Vec<String> = CANGJIE_RADICALS.chars().map(|c| c.to_string()).collect();
    for t in &TRIGRAM_NAMES {
        chars.push(t.to_string());
    }
    chars
}

fn base32_decode_map() -> HashMap<String, usize> {
    base32_chars().into_iter().enumerate().map(|(i, c)| (c, i)).collect()
}

pub fn bytes_to_base32_cangjie(data: &[u8]) -> String {
    let chars_list = base32_chars();
    let mut bits: Vec<u8> = Vec::new();
    for &b in data {
        for shift in (0..8).rev() {
            bits.push((b >> shift) & 1);
        }
    }
    while bits.len() % 5 != 0 {
        bits.push(0);
    }
    let mut result = String::new();
    for chunk in bits.chunks(5) {
        let idx = (chunk[0] as usize) << 4
            | (chunk[1] as usize) << 3
            | (chunk[2] as usize) << 2
            | (chunk[3] as usize) << 1
            | (chunk[4] as usize);
        result.push_str(&chars_list[idx]);
    }
    result
}

pub fn base32_cangjie_to_bytes(encoded: &str, original_len: usize) -> Vec<u8> {
    let map = base32_decode_map();
    let mut bits: Vec<u8> = Vec::new();
    for ch in encoded.chars() {
        let key = ch.to_string();
        if let Some(&idx) = map.get(&key) {
            for shift in (0..5).rev() {
                bits.push(((idx >> shift) & 1) as u8);
            }
        }
    }
    let mut bytes = Vec::new();
    for chunk in bits.chunks(8) {
        if chunk.len() == 8 && bytes.len() < original_len {
            let b = (chunk[0] << 7) | (chunk[1] << 6) | (chunk[2] << 5) | (chunk[3] << 4)
                  | (chunk[4] << 3) | (chunk[5] << 2) | (chunk[6] << 1) | chunk[7];
            bytes.push(b);
        }
    }
    bytes
}

pub fn bytes_to_base64_hexagram(data: &[u8]) -> String {
    let mut bits: Vec<u8> = Vec::new();
    for &b in data {
        for shift in (0..8).rev() {
            bits.push((b >> shift) & 1);
        }
    }
    while bits.len() % 6 != 0 {
        bits.push(0);
    }
    let mut result = String::new();
    for chunk in bits.chunks(6) {
        let idx = (chunk[0] as usize) << 5
            | (chunk[1] as usize) << 4
            | (chunk[2] as usize) << 3
            | (chunk[3] as usize) << 2
            | (chunk[4] as usize) << 1
            | (chunk[5] as usize);
        result.push_str(HEXAGRAM_64[idx]);
    }
    result
}

pub fn sha3_hash(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha3_256::new();
    hasher.update(data);
    let result = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&result);
    out
}

pub fn sha3_to_cangjie_cid(data: &[u8], prefix_len: usize) -> String {
    let hash = sha3_hash(data);
    bytes_to_base32_cangjie(&hash[..prefix_len.min(32)])
}

pub fn sha3_to_hexagram_cid(data: &[u8], prefix_len: usize) -> String {
    let hash = sha3_hash(data);
    bytes_to_base64_hexagram(&hash[..prefix_len.min(32)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base32_roundtrip() {
        let original = b"pineapple bun";
        let encoded = bytes_to_base32_cangjie(original);
        let decoded = base32_cangjie_to_bytes(&encoded, original.len());
        assert_eq!(&decoded[..], &original[..]);
    }

    #[test]
    fn base32_chars_count() {
        assert_eq!(base32_chars().len(), 32);
    }

    #[test]
    fn hexagram64_count() {
        assert_eq!(HEXAGRAM_64.len(), 64);
    }

    #[test]
    fn sha3_deterministic() {
        let a = sha3_hash("菠蘿包".as_bytes());
        let b = sha3_hash("菠蘿包".as_bytes());
        assert_eq!(a, b);
    }

    #[test]
    fn pineapple_bun_demo() {
        let text = "菠蘿包";
        let hash = sha3_hash(text.as_bytes());
        let cangjie = bytes_to_base32_cangjie(&hash[..20]);
        let hexagram = bytes_to_base64_hexagram(&hash[..18]);
        println!("input: {}", text);
        println!("SHA3:  {}", hex::encode(&hash));
        println!("cangjie CID: {}", cangjie);
        println!("hexagram CID: {}", hexagram);
    }
}
