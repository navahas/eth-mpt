# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is an Ethereum Modified Merkle-Patricia Trie (MPT) implementation in Rust. The goal is to build a minimal, correct hexary MPT following Ethereum rules (hex-prefix/HP encoding + RLP + Keccak-256) that can reproduce a specific sample tree structure.

## Build and Development Commands

```bash
# Build the project
cargo build

# Run tests
cargo test

# Run the CLI (once implemented)
cargo run -- build           # Build sample trie and print structure
cargo run -- get <hex_key>   # Get value for hex key
cargo run -- prove <hex_key> # Generate proof for hex key

# Check code formatting
cargo fmt

# Run clippy lints
cargo clippy
```

## Architecture and Implementation Plan

Based on TASK.md, the project should be structured as follows:

### Core Components (to be implemented)
- `src/keccak.rs` - Keccak-256 wrapper using tiny-keccak
- `src/rlp.rs` - RLP encoding/decoding (minimal implementation or using rlp crate)
- `src/hp.rs` - Hex-prefix compact encoding per Yellow Paper
- `src/nibble.rs` - Hex string to nibbles conversion utilities
- `src/node.rs` - Node enum and serialization logic
- `src/trie.rs` - Main HexaryTrie implementation
- `src/bin/build.rs` - CLI interface
- `tests/sample.rs` - Test cases that validate the exact sample tree structure

### Key Data Structures
```rust
pub enum Node {
    Branch([Option<NodeRef>; 17]),  // 16 children + 1 value slot
    Extension { shared_nibbles: Vec<u8>, child: NodeRef },
    Leaf { key_end_nibbles: Vec<u8>, value: Vec<u8> },
}

pub enum NodeRef {
    Inline(Vec<u8>),    // RLP when encoded length < 32 bytes
    Hash([u8; 32]),     // Keccak256(RLP(node))
}
```

### Sample Data Set
The implementation must correctly handle these exact insertions:
- `a711355` -> `"45.0ETH"`
- `a77d337` -> `"1.00WEI"`
- `a7f9365` -> `"1.1ETH"`
- `a77d397` -> `"0.12ETH"`

### HP Encoding Rules
- Even length nibbles: flags `0x00` (extension) / `0x20` (leaf) + leading 0 nibble
- Odd length nibbles: flags `0x10` (extension) / `0x30` (leaf) + no leading 0 nibble

### Dependencies
- `tiny-keccak` for Keccak-256 hashing
- `rlp` crate (or custom implementation)
- `hex` for hex utilities
- `thiserror` for error handling (optional)

## Current State
The repository currently contains only a basic Rust project template. The main implementation according to the TASK.md specification needs to be built from scratch.