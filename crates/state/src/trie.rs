use sha3::{Digest, Keccak256};

/// Compute keccak256 hash.
pub fn keccak256(data: &[u8]) -> [u8; 32] {
    let result = Keccak256::digest(data);
    let mut hash = [0u8; 32];
    hash.copy_from_slice(&result);
    hash
}

/// Empty trie root (keccak256 of RLP-encoded empty string).
pub const EMPTY_ROOT: [u8; 32] = [
    0x56, 0xe8, 0x1f, 0x17, 0x1b, 0xcc, 0x55, 0xa6, 0xff, 0x83, 0x45, 0xe6, 0x92, 0xc0, 0xf8,
    0x6e, 0x5b, 0x48, 0xe0, 0x1b, 0x99, 0x6c, 0xad, 0xc0, 0x01, 0x62, 0x2f, 0xb5, 0xe3, 0x63,
    0xb4, 0x21,
];

/// Simplified Merkle Patricia Trie node.
/// Full MPT implementation will be expanded in later phases;
/// this provides the foundation and hashing primitives.
#[derive(Debug, Clone)]
pub enum TrieNode {
    Empty,
    Leaf {
        key_remainder: Vec<u8>,
        value: Vec<u8>,
    },
    Extension {
        prefix: Vec<u8>,
        child_hash: [u8; 32],
    },
    Branch {
        children: Box<[Option<[u8; 32]>; 16]>,
        value: Option<Vec<u8>>,
    },
}

impl TrieNode {
    /// Compute the hash of this node.
    pub fn hash(&self) -> [u8; 32] {
        match self {
            TrieNode::Empty => EMPTY_ROOT,
            _ => {
                let encoded = self.encode();
                keccak256(&encoded)
            }
        }
    }

    /// Simple encoding for hashing. A production implementation
    /// would use RLP encoding; this is a placeholder for Phase 1.
    fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        match self {
            TrieNode::Empty => buf.push(0),
            TrieNode::Leaf { key_remainder, value } => {
                buf.push(1);
                buf.extend_from_slice(&(key_remainder.len() as u32).to_le_bytes());
                buf.extend_from_slice(key_remainder);
                buf.extend_from_slice(&(value.len() as u32).to_le_bytes());
                buf.extend_from_slice(value);
            }
            TrieNode::Extension { prefix, child_hash } => {
                buf.push(2);
                buf.extend_from_slice(&(prefix.len() as u32).to_le_bytes());
                buf.extend_from_slice(prefix);
                buf.extend_from_slice(child_hash);
            }
            TrieNode::Branch { children, value } => {
                buf.push(3);
                for child in children.iter() {
                    match child {
                        Some(hash) => {
                            buf.push(1);
                            buf.extend_from_slice(hash);
                        }
                        None => buf.push(0),
                    }
                }
                match value {
                    Some(v) => {
                        buf.push(1);
                        buf.extend_from_slice(&(v.len() as u32).to_le_bytes());
                        buf.extend_from_slice(v);
                    }
                    None => buf.push(0),
                }
            }
        }
        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_root() {
        let node = TrieNode::Empty;
        assert_eq!(node.hash(), EMPTY_ROOT);
    }

    #[test]
    fn test_leaf_hash_deterministic() {
        let leaf = TrieNode::Leaf {
            key_remainder: vec![1, 2, 3],
            value: b"hello".to_vec(),
        };
        let h1 = leaf.hash();
        let h2 = leaf.hash();
        assert_eq!(h1, h2);
    }
}
