# Ethereum Modified Merkle-Patricia Trie (MPT)

A minimal Rust implementation of Ethereum's hexary MPT with HP encoding, RLP serialization, and Keccak-256 hashing.

## Quick Start

```bash
# Build the project
cargo build

# Run tests
cargo test

# Build sample trie and view structure
cargo run -- build

# Get value by hex key
cargo run -- get a77d397

# Generate proof for a key
cargo run -- prove a77d397
```

## Usage Example

```rust
use eth_mpt::HexaryTrie;

let mut trie = HexaryTrie::new();

// Insert key-value pairs (hex keys, byte values)
trie.put("a711355", b"45.0ETH").unwrap();
trie.put("a77d337", b"1.00WEI").unwrap();
trie.put("a7f9365", b"1.1ETH").unwrap();
trie.put("a77d397", b"0.12ETH").unwrap();

// Get values
let value = trie.get("a77d397").unwrap();
println!("Value: {}", String::from_utf8_lossy(&value.unwrap()));

// Compute root hash
let root_hash = trie.root_hash().unwrap();
println!("Root: {}", hex::encode(root_hash));
```

## Commands

- `dump()` - Returns human-readable trie structure showing node types, prefixes, and values
- `prove(key)` - Generates RLP-encoded proof path from root to leaf for verification