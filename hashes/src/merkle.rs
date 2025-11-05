use crate::hash::Hash;

#[derive(Debug, Clone)]
pub struct MerkleTree {
    pub root: Hash,
    pub leaves: Vec<Hash>,
}

impl MerkleTree {
    pub fn new(leaves: Vec<Hash>) -> Self {
        if leaves.is_empty() {
            return Self {
                root: Hash::new(&[]),
                leaves,
            };
        }

        let mut tree = leaves.clone();
        let mut level = leaves.clone();

        while level.len() > 1 {
            let mut next_level = Vec::new();

            for chunk in level.chunks(2) {
                let left = &chunk[0];
                let right = if chunk.len() > 1 { &chunk[1] } else { left };
                let combined = [left.to_bytes(), right.to_bytes()].concat();
                next_level.push(Hash::new(&combined));
            }

            tree.extend(next_level.clone());
            level = next_level;
        }

        Self {
            root: level[0].clone(),
            leaves,
        }
    }

    pub fn get_proof(&self, index: usize) -> Option<Vec<Hash>> {
        if index >= self.leaves.len() {
            return None;
        }

        let mut proof = Vec::new();
        let mut current_index = index;
        let mut level_size = self.leaves.len();

        while level_size > 1 {
            let sibling_index = if current_index % 2 == 0 {
                current_index + 1
            } else {
                current_index - 1
            };

            if sibling_index < level_size {
                proof.push(self.leaves[sibling_index].clone());
            } else {
                // Duplicate the last element if odd number
                proof.push(self.leaves[current_index].clone());
            }

            current_index /= 2;
            level_size = (level_size + 1) / 2;
        }

        Some(proof)
    }

    pub fn verify_proof(root: &Hash, leaf: &Hash, proof: &[Hash], index: usize) -> bool {
        let mut current = leaf.clone();
        let mut current_index = index;

        for sibling in proof {
            let combined = if current_index % 2 == 0 {
                [current.to_bytes(), sibling.to_bytes()].concat()
            } else {
                [sibling.to_bytes(), current.to_bytes()].concat()
            };
            current = Hash::new(&combined);
            current_index /= 2;
        }

        &current == root
    }
}
