use std::collections::HashMap;
use serde::Deserialize;
use fire_codec::bytes_to_base32_cangjie;

const WORDS_JSON: &str = include_str!("../words.json");
const PARTICLES_JSON: &str = include_str!("../particles.json");

pub const TRIGRAMS: [&str; 8] = ["乾","坤","震","巽","坎","離","艮","兌"];
pub const TRI_SYMBOLS: [&str; 8] = ["☰","☷","☳","☴","☵","☲","☶","☱"];

pub const LIFE_MAP: [&str; 8] = ["事業","屋企","變動","出行","揾工","創作","等待","拍拖"];
pub const EMOTION_MAP: [&str; 8] = ["焦躁","無感","驚","期待","難過","嬲","虛無","開心"];

#[derive(Debug, Clone)]
pub struct Trigram {
    pub index: usize,
    pub name: &'static str,
    pub symbol: &'static str,
}

#[derive(Debug, Clone)]
pub struct MeihuaResult {
    pub upper: Trigram,
    pub lower: Trigram,
    pub moving: u8,
    pub life: &'static str,
    pub emotion: &'static str,
    pub word: String,
    pub particle: String,
    pub display_id: String,
    pub backend_id: String,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct ParticleEntry {
    symbol: String,
    energy: String,
    particles: Vec<String>,
}

pub fn meihua(taps: u32, hour: u32, ms: u64) -> (Trigram, Trigram, u8) {
    let a = taps as u64;
    let b = hour as u64;
    let c = ms;
    let ui = ((a + b) % 8) as usize;
    let li = ((a + b + c) % 8) as usize;
    let mv = ((a + b + c) % 6 + 1) as u8;
    (
        Trigram { index: ui, name: TRIGRAMS[ui], symbol: TRI_SYMBOLS[ui] },
        Trigram { index: li, name: TRIGRAMS[li], symbol: TRI_SYMBOLS[li] },
        mv,
    )
}

pub fn generate_id(taps: u32, hour: u32, minute: u32, total_ms: u64) -> MeihuaResult {
    let (upper, lower, moving) = meihua(taps, hour, total_ms);

    let life = LIFE_MAP[upper.index];
    let emotion = EMOTION_MAP[lower.index];

    let words: HashMap<String, HashMap<String, Vec<String>>> =
        serde_json::from_str(WORDS_JSON).expect("words.json parse error");
    let particles: HashMap<String, ParticleEntry> =
        serde_json::from_str(PARTICLES_JSON).expect("particles.json parse error");

    let seed = (total_ms.wrapping_mul(taps as u64)).wrapping_add(minute as u64);

    let word = words
        .get(life)
        .and_then(|m| m.get(emotion))
        .map(|pool| pool[(seed as usize) % pool.len()].clone())
        .unwrap_or_else(|| format!("{}{}", life, emotion));

    let ptri_name = if moving > 3 { upper.name } else { lower.name };
    let particle = particles
        .get(ptri_name)
        .map(|e| {
            let idx = ((seed as usize) + (taps as usize)) % e.particles.len();
            e.particles[idx].clone()
        })
        .unwrap_or_else(|| "咩".to_string());

    let raw = (total_ms as u32) ^ (taps.wrapping_mul(31)) ^ (hour.wrapping_mul(257)) ^ (minute.wrapping_mul(65537));
    let suffix_bytes: Vec<u8> = (0..4).map(|i| ((raw >> (i * 8)) & 0xFF) as u8).collect();
    let base32_suffix = bytes_to_base32_cangjie(&suffix_bytes);

    let display_id = format!("{}{}", word, particle);
    let backend_id = format!("{}·{}·{}", word, particle, base32_suffix);

    MeihuaResult {
        upper,
        lower,
        moving,
        life,
        emotion,
        word,
        particle,
        display_id,
        backend_id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meihua_basic() {
        let (upper, lower, moving) = meihua(5, 14, 2345);
        assert!(moving >= 1 && moving <= 6);
        assert!(upper.index < 8);
        assert!(lower.index < 8);
    }

    #[test]
    fn test_meihua_deterministic() {
        let r1 = meihua(3, 10, 1500);
        let r2 = meihua(3, 10, 1500);
        assert_eq!(r1.0.index, r2.0.index);
        assert_eq!(r1.1.index, r2.1.index);
        assert_eq!(r1.2, r2.2);
    }

    #[test]
    fn test_generate_id() {
        let result = generate_id(5, 14, 30, 2345);
        assert!(!result.display_id.is_empty());
        assert!(!result.backend_id.is_empty());
        assert!(!result.word.is_empty());
        assert!(!result.particle.is_empty());
        println!("  Display: {}", result.display_id);
        println!("  Backend: {}", result.backend_id);
        println!("  {} {} upper", result.upper.symbol, result.upper.name);
        println!("  {} {} lower", result.lower.symbol, result.lower.name);
        println!("  Life: {}  Emotion: {}", result.life, result.emotion);
    }

    #[test]
    fn test_all_trigram_combos() {
        for taps in 3..=7 {
            for hour in 0..24 {
                let result = generate_id(taps, hour, 0, 1000);
                assert!(!result.display_id.is_empty());
            }
        }
    }
}
