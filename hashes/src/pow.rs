use crate::hash::Hash;

const HEAVYHASH_MEMORY_SIZE: usize = 1024 * 1024; // 1MB
const HEAVYHASH_ITERATIONS: usize = 1024;

pub struct HeavyHash {
    memory: Vec<u8>,
}

impl HeavyHash {
    pub fn new() -> Self {
        Self {
            memory: vec![0; HEAVYHASH_MEMORY_SIZE],
        }
    }

    pub fn hash(&mut self, input: &[u8]) -> Hash {
        // Initialize memory with input
        let mut hasher = blake3::Hasher::new();
        hasher.update(input);
        let seed = hasher.finalize();

        // Fill memory with pseudo-random data
        for i in 0..HEAVYHASH_MEMORY_SIZE / 32 {
            let mut chunk = [0u8; 32];
            let offset = i * 32;
            if offset + 32 <= self.memory.len() {
                let mut temp_hasher = blake3::Hasher::new();
                temp_hasher.update(seed.as_bytes());
                temp_hasher.update(&(i as u32).to_le_bytes());
                let hash = temp_hasher.finalize();
                chunk.copy_from_slice(hash.as_bytes());
                self.memory[offset..offset + 32].copy_from_slice(&chunk);
            }
        }

        // Perform heavy computation iterations
        let mut accumulator = seed;
        for _ in 0..HEAVYHASH_ITERATIONS {
            let mut temp_hasher = blake3::Hasher::new();
            temp_hasher.update(accumulator.as_bytes());

            // Access memory in a pseudo-random pattern
            let index = (accumulator.as_bytes()[0] as usize * 256
                + accumulator.as_bytes()[1] as usize)
                % (HEAVYHASH_MEMORY_SIZE / 32);
            let mem_offset = index * 32;
            if mem_offset + 32 <= self.memory.len() {
                temp_hasher.update(&self.memory[mem_offset..mem_offset + 32]);
            }

            accumulator = temp_hasher.finalize();
        }

        let final_bytes: [u8; 32] = accumulator.into();
        Hash::from_bytes(&final_bytes)
    }
}

impl Default for HeavyHash {
    fn default() -> Self {
        Self::new()
    }
}

pub fn heavy_hash(input: &[u8]) -> Hash {
    let mut hasher = HeavyHash::new();
    hasher.hash(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heavy_hash_consistency() {
        let input = b"test input";
        let hash1 = heavy_hash(input);
        let hash2 = heavy_hash(input);
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_heavy_hash_different_inputs() {
        let input1 = b"input1";
        let input2 = b"input2";
        let hash1 = heavy_hash(input1);
        let hash2 = heavy_hash(input2);
        assert_ne!(hash1, hash2);
    }
}
