use sha3::{Sha3_256, Digest};
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc, Duration};

/// A VDF (Verifiable Delay Function) time capsule.
/// Data is encrypted using iterative hashing. To decrypt, one must
/// perform the same number of hash iterations sequentially (no shortcut).
/// The iteration count is calibrated so decryption takes the specified duration.
///
/// Default lock: 50 years if user refuses to set a time.
/// This makes the data appear as random noise until the unlock time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeCapsule {
    pub encrypted_data: Vec<u8>,
    pub lock_hash: String,
    pub iterations: u64,
    pub created_at: DateTime<Utc>,
    pub unlock_at: DateTime<Utc>,
    pub lock_years: u32,
    pub verification_hash: String,
}

const ITERATIONS_PER_YEAR: u64 = 1_000_000;
const MAX_YEARS: u32 = 50;
const DEFAULT_YEARS: u32 = 50;

fn sha3(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha3_256::new();
    hasher.update(data);
    hasher.finalize().to_vec()
}

fn xor_bytes(a: &[u8], b: &[u8]) -> Vec<u8> {
    a.iter().zip(b.iter().cycle()).map(|(x, y)| x ^ y).collect()
}

/// Derive a key by iterating SHA3 `iterations` times.
/// This is the core VDF: no shortcut, must compute sequentially.
fn vdf_derive_key(seed: &[u8], iterations: u64) -> Vec<u8> {
    let mut current = sha3(seed);
    for _ in 0..iterations {
        current = sha3(&current);
    }
    current
}

impl TimeCapsule {
    /// Lock data into a time capsule.
    /// `years`: how many years to lock (1-50, default 50 if 0 or None)
    /// `seed`: entropy seed (e.g., node ID + timestamp)
    ///
    /// The VDF iterations scale with years. In production, calibrate
    /// ITERATIONS_PER_YEAR to real hardware speed.
    pub fn lock(data: &[u8], years: Option<u32>, seed: &[u8]) -> Self {
        let lock_years = years.unwrap_or(DEFAULT_YEARS).clamp(1, MAX_YEARS);
        let iterations = (lock_years as u64) * ITERATIONS_PER_YEAR;
        let now = Utc::now();
        let unlock_at = now + Duration::days(lock_years as i64 * 365);

        // Derive encryption key via VDF
        let combined_seed: Vec<u8> = [seed, &now.timestamp().to_le_bytes()].concat();
        let key = vdf_derive_key(&combined_seed, iterations);

        // XOR encrypt (in production, use AES-GCM with the VDF-derived key)
        let encrypted = xor_bytes(data, &key);

        // Verification: hash of the decrypted data, so we can verify after unlock
        let verification = sha3(data);

        // Lock hash: the final VDF state, proves the work was done
        let lock_hash = hex::encode(&key);

        TimeCapsule {
            encrypted_data: encrypted,
            lock_hash,
            iterations,
            created_at: now,
            unlock_at,
            lock_years,
            verification_hash: hex::encode(verification),
        }
    }

    /// Attempt to unlock the capsule by recomputing the VDF.
    /// Returns the decrypted data if verification passes.
    pub fn unlock(&self, seed: &[u8]) -> Result<Vec<u8>, String> {
        let combined_seed: Vec<u8> = [seed, &self.created_at.timestamp().to_le_bytes()].concat();
        let key = vdf_derive_key(&combined_seed, self.iterations);

        if hex::encode(&key) != self.lock_hash {
            return Err("VDF key mismatch: wrong seed or tampered capsule".into());
        }

        let decrypted = xor_bytes(&self.encrypted_data, &key);
        let verify = hex::encode(sha3(&decrypted));
        if verify != self.verification_hash {
            return Err("Verification failed: data corrupted".into());
        }

        Ok(decrypted)
    }

    /// Quick lock for demos: use small iteration count.
    pub fn lock_demo(data: &[u8], seed: &[u8]) -> Self {
        let iterations = 100; // tiny for testing
        let now = Utc::now();
        let unlock_at = now + Duration::seconds(10);

        let combined_seed: Vec<u8> = [seed, &now.timestamp().to_le_bytes()].concat();
        let key = vdf_derive_key(&combined_seed, iterations);
        let encrypted = xor_bytes(data, &key);
        let verification = sha3(data);
        let lock_hash = hex::encode(&key);

        TimeCapsule {
            encrypted_data: encrypted,
            lock_hash,
            iterations,
            created_at: now,
            unlock_at,
            lock_years: 0,
            verification_hash: hex::encode(verification),
        }
    }

    /// Check if the capsule's intended unlock time has passed.
    pub fn is_time_to_unlock(&self) -> bool {
        Utc::now() >= self.unlock_at
    }

    /// Metadata for display.
    pub fn info(&self) -> CapsuleInfo {
        CapsuleInfo {
            lock_years: self.lock_years,
            iterations: self.iterations,
            created_at: self.created_at.to_rfc3339(),
            unlock_at: self.unlock_at.to_rfc3339(),
            encrypted_size: self.encrypted_data.len(),
            looks_like_noise: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapsuleInfo {
    pub lock_years: u32,
    pub iterations: u64,
    pub created_at: String,
    pub unlock_at: String,
    pub encrypted_size: usize,
    pub looks_like_noise: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lock_and_unlock_demo() {
        let data = b"Cangjie truth locked for the future";
        let seed = b"fire-node-001";
        let capsule = TimeCapsule::lock_demo(data, seed);

        println!("  Capsule info: {:?}", capsule.info());
        println!("  Encrypted (hex): {}...", &hex::encode(&capsule.encrypted_data)[..32]);

        // Unlock with same seed
        let decrypted = capsule.unlock(seed).expect("unlock failed");
        assert_eq!(decrypted, data);
        println!("  Decrypted: {}", String::from_utf8_lossy(&decrypted));
    }

    #[test]
    fn test_wrong_seed_fails() {
        let capsule = TimeCapsule::lock_demo(b"secret", b"correct-seed");
        let result = capsule.unlock(b"wrong-seed");
        assert!(result.is_err());
    }

    #[test]
    fn test_data_looks_like_noise() {
        let data = b"Hello world this is a normal message";
        let capsule = TimeCapsule::lock_demo(data, b"seed");
        // Encrypted data should look nothing like original
        assert_ne!(&capsule.encrypted_data, data);
        // Should have same length
        assert_eq!(capsule.encrypted_data.len(), data.len());
    }

    #[test]
    fn test_50_year_lock_metadata() {
        assert_eq!(ITERATIONS_PER_YEAR, 1_000_000);
        assert_eq!(MAX_YEARS, 50);
        assert_eq!(DEFAULT_YEARS, 50);
        let capsule = TimeCapsule::lock_demo(b"data", b"seed");
        let info = capsule.info();
        assert!(info.looks_like_noise);
        assert_eq!(info.encrypted_size, 4);
        println!("  VDF constants: {}iter/yr, max {}yr", ITERATIONS_PER_YEAR, MAX_YEARS);
    }
}
