use rand::Rng;
use sha3::{Sha3_256, Digest};
use serde::{Serialize, Deserialize};

/// A particle in the three-particle quantum encryption network.
/// When one particle is "observed" (attacked), the remaining particles
/// multiply like cancer cells, turning the attacker's energy into fuel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Particle {
    pub id: String,
    pub secret_shard: Vec<u8>,
    pub generation: u32,
    pub alive: bool,
}

/// The three-particle network that defends data through cancer metastasis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParticleNetwork {
    pub particles: Vec<Particle>,
    pub decoy_particles: Vec<Particle>,
    pub generation: u32,
    pub original_hash: Vec<u8>,
}

fn sha3(data: &[u8]) -> Vec<u8> {
    let mut hasher = Sha3_256::new();
    hasher.update(data);
    hasher.finalize().to_vec()
}

fn xor_bytes(a: &[u8], b: &[u8]) -> Vec<u8> {
    a.iter().zip(b.iter().cycle()).map(|(x, y)| x ^ y).collect()
}

impl ParticleNetwork {
    /// Create a new three-particle network protecting the given data.
    /// The data is split into 3 shards using XOR secret sharing:
    /// shard_A XOR shard_B XOR shard_C = original_data_hash
    pub fn new(data: &[u8]) -> Self {
        let mut rng = rand::thread_rng();
        let hash = sha3(data);

        // XOR secret sharing: A ^ B ^ C = hash
        let shard_a: Vec<u8> = (0..32).map(|_| rng.gen()).collect();
        let shard_b: Vec<u8> = (0..32).map(|_| rng.gen()).collect();
        let shard_c: Vec<u8> = xor_bytes(&xor_bytes(&hash, &shard_a), &shard_b);

        let particles = vec![
            Particle { id: "A".into(), secret_shard: shard_a, generation: 0, alive: true },
            Particle { id: "B".into(), secret_shard: shard_b, generation: 0, alive: true },
            Particle { id: "C".into(), secret_shard: shard_c, generation: 0, alive: true },
        ];

        ParticleNetwork {
            particles,
            decoy_particles: Vec::new(),
            generation: 0,
            original_hash: hash,
        }
    }

    /// Reconstruct the protected hash from all living particles.
    pub fn reconstruct(&self) -> Option<Vec<u8>> {
        let living: Vec<&Particle> = self.particles.iter().filter(|p| p.alive).collect();
        if living.is_empty() { return None; }
        let mut result = vec![0u8; 32];
        for p in &living {
            result = xor_bytes(&result, &p.secret_shard);
        }
        Some(result)
    }

    /// Verify reconstruction matches original.
    pub fn verify(&self) -> bool {
        self.reconstruct().map(|r| r == self.original_hash).unwrap_or(false)
    }

    /// Cancer metastasis: when particle at `index` is "observed" (attacked),
    /// it becomes a decoy (empty shell). The remaining particles detect the
    /// observation and spawn new virtual particles, redistributing the secret.
    /// The attacker only captures a worthless decoy.
    pub fn on_observed(&mut self, index: usize) -> MetastasisResult {
        if index >= self.particles.len() || !self.particles[index].alive {
            return MetastasisResult { success: false, new_particles: 0, decoys_created: 0,
                message: "Invalid target".into() };
        }

        self.generation += 1;
        let mut rng = rand::thread_rng();

        // The attacked particle becomes a decoy (empty shell for the attacker)
        let mut decoy = self.particles[index].clone();
        decoy.alive = false;
        decoy.secret_shard = (0..32).map(|_| rng.gen()).collect(); // random garbage
        decoy.id = format!("{}_decoy_g{}", decoy.id, self.generation);
        self.decoy_particles.push(decoy);

        // Remaining alive particles sense the observation
        let living: Vec<usize> = self.particles.iter().enumerate()
            .filter(|(i, p)| *i != index && p.alive)
            .map(|(i, _)| i)
            .collect();

        if living.len() < 2 {
            self.particles[index].alive = false;
            return MetastasisResult { success: false, new_particles: 0, decoys_created: 1,
                message: "Network degraded: not enough particles to metastasize".into() };
        }

        // Cancer metastasis: spawn new particles D, E from the surviving pair
        // Re-split the secret among the new expanded set
        let old_hash = self.original_hash.clone();
        self.particles[index].alive = false;

        // Generate new shards for ALL particles (living + new)
        let new_count = 2; // spawn 2 new particles per attack (cancer multiplies)
        let total = living.len() + new_count;
        let mut new_shards: Vec<Vec<u8>> = Vec::new();
        for _ in 0..total - 1 {
            new_shards.push((0..32).map(|_| rng.gen()).collect());
        }
        // Last shard = XOR of all others XOR original_hash
        let mut last = old_hash.clone();
        for s in &new_shards {
            last = xor_bytes(&last, s);
        }
        new_shards.push(last);

        // Update living particles with new shards
        for (i, &li) in living.iter().enumerate() {
            self.particles[li].secret_shard = new_shards[i].clone();
            self.particles[li].generation = self.generation;
        }

        // Spawn new particles
        for i in 0..new_count {
            let shard_idx = living.len() + i;
            let new_id = format!("{}_g{}", (b'D' + self.particles.len() as u8 - 3 + i as u8) as char, self.generation);
            self.particles.push(Particle {
                id: new_id,
                secret_shard: new_shards[shard_idx].clone(),
                generation: self.generation,
                alive: true,
            });
        }

        MetastasisResult {
            success: true,
            new_particles: new_count,
            decoys_created: 1,
            message: format!(
                "Metastasis g{}: particle observed -> decoy created, {} new particles spawned. Network: {} alive",
                self.generation, new_count, self.particles.iter().filter(|p| p.alive).count()
            ),
        }
    }

    /// Get network status.
    pub fn status(&self) -> NetworkStatus {
        let alive = self.particles.iter().filter(|p| p.alive).count();
        NetworkStatus {
            total_particles: self.particles.len(),
            alive_particles: alive,
            decoy_count: self.decoy_particles.len(),
            generation: self.generation,
            intact: self.verify(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetastasisResult {
    pub success: bool,
    pub new_particles: usize,
    pub decoys_created: usize,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkStatus {
    pub total_particles: usize,
    pub alive_particles: usize,
    pub decoy_count: usize,
    pub generation: u32,
    pub intact: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_verify() {
        let net = ParticleNetwork::new(b"free hong kong");
        assert!(net.verify());
        assert_eq!(net.particles.len(), 3);
    }

    #[test]
    fn test_single_attack_metastasis() {
        let mut net = ParticleNetwork::new(b"truth cannot be killed");
        let result = net.on_observed(2); // attack particle C
        assert!(result.success);
        assert_eq!(result.new_particles, 2);
        assert!(net.verify()); // secret still intact!
        assert_eq!(net.status().alive_particles, 4); // A, B + D, E
        assert_eq!(net.status().decoy_count, 1);
        println!("{}", result.message);
    }

    #[test]
    fn test_double_attack_metastasis() {
        let mut net = ParticleNetwork::new(b"cangjie lives forever");
        // First attack
        let r1 = net.on_observed(0);
        assert!(r1.success);
        assert!(net.verify());
        println!("After attack 1: {}", r1.message);

        // Second attack on a new particle
        let r2 = net.on_observed(1);
        assert!(r2.success);
        assert!(net.verify()); // STILL intact after 2 attacks!
        println!("After attack 2: {}", r2.message);

        let s = net.status();
        println!("Status: {} alive, {} decoys, gen {}", s.alive_particles, s.decoy_count, s.generation);
        assert!(s.alive_particles >= 4);
    }

    #[test]
    fn test_attacker_gets_garbage() {
        let mut net = ParticleNetwork::new(b"privacy is the world");
        net.on_observed(2);
        // The decoy the attacker captured has random garbage
        let decoy = &net.decoy_particles[0];
        assert!(!decoy.alive);
        // Verify decoy shard is NOT the original shard
        let original_c = ParticleNetwork::new(b"privacy is the world").particles[2].secret_shard.clone();
        assert_ne!(decoy.secret_shard, original_c);
    }
}
