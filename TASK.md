# Task: Implement a minimal Ethereum Modified Merkle-Patricia Trie (MPT) in Rust that reproduces the sample tree in the image

**Goal**
Write a compact, correct hexary MPT with Ethereum rules (hex-prefix/HP encoding + RLP + Keccak-256). Use it to build the exact toy world-state from the diagram and print a readable dump that mirrors the node layout.

**Constraints**

* Pure Rust. No MPT/trie libraries.
* Allowed crates:

  * `tiny-keccak` (Keccak-256)
  * `rlp` (from Parity) **or** implement a tiny RLP yourself
  * `hex` (utility for hex encoding/decoding)
  * `thiserror` (clean errors) — optional
* Rust 1.74+.

---

## 1) Project layout

```
mpt-rs/
├─ Cargo.toml
├─ src/
│  ├─ lib.rs
│  ├─ keccak.rs           // thin Keccak-256 wrapper
│  ├─ rlp.rs              // minimal RLP (if not using crate)
│  ├─ hp.rs               // hex-prefix compact encoding
│  ├─ nibble.rs           // hex <-> nibbles helpers
│  ├─ node.rs             // Node enum + (de)serialization
│  └─ trie.rs             // HexaryTrie implementation
├─ src/bin/build.rs       // CLI: build/dump/prove/get
└─ tests/
   └─ sample.rs           // assertions that match the diagram
```

**Cargo.toml (suggested)**

```toml
[package]
name = "mpt-rs"
version = "0.1.0"
edition = "2021"

[dependencies]
tiny-keccak = "2"
hex = "0.4"
thiserror = "1"
rlp = "0.5" # or remove if you roll your own

[dev-dependencies]
pretty_assertions = "1"
```

---

## 2) Data model

```rust
/// 0..15 = child pointers; 16 = value slot
pub type BranchSlots = [Option<NodeRef>; 17];

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Branch(BranchSlots),
    Extension { shared_nibbles: Vec<u8>, child: NodeRef },
    Leaf { key_end_nibbles: Vec<u8>, value: Vec<u8> },
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeRef {
    /// Inlined RLP when encoded length < 32 bytes (Ethereum optimization)
    Inline(Vec<u8>),
    /// Keccak256(RLP(node))
    Hash([u8; 32]),
}
```

### Encoding rules

* **HP (hex-prefix) compact encoding** per Yellow Paper:

  * even length: flags `0x20` (leaf) / `0x00` (ext); add a leading 0 nibble.
  * odd length: flags `0x30` (leaf) / `0x10` (ext); no leading 0 nibble.
  * pack two nibbles per byte.
* **RLP** forms:

  * Branch: list of 17 elements (each child is empty string if `None`; value slot is bytes or empty).
  * Extension: `[ hp(ext_nibbles,false), child_ref ]`
  * Leaf: `[ hp(leaf_nibbles,true), value ]`
* **Child refs**: when serializing a node, if `rlp(node).len() < 32` → `NodeRef::Inline(rlp)`, else `NodeRef::Hash(keccak(rlp))`.

---

## 3) Public API

```rust
pub struct HexaryTrie {
    pub root: Option<Node>, // None = empty trie
}

impl HexaryTrie {
    pub fn new() -> Self { ... }

    /// Insert/update by hex string "a77d397" (no 0x). Value is arbitrary bytes.
    pub fn put(&mut self, hex_key: &str, value: &[u8]) -> Result<(), MptError>;

    /// Get by hex key; None if not present.
    pub fn get(&self, hex_key: &str) -> Result<Option<Vec<u8>>, MptError>;

    /// RLP of root node (inline-or-hash per Ethereum) → keccak256.
    pub fn root_hash(&self) -> Result<[u8; 32], MptError>;

    /// Proof = list of RLP-encoded nodes from root to leaf for the given key.
    pub fn prove(&self, hex_key: &str) -> Result<Vec<Vec<u8>>, MptError>;

    /// Human readable structure dump for debugging/acceptance.
    pub fn dump(&self) -> String;
}
```

### Insertion algorithm (standard MPT)

* Walk by nibbles from current node.
* **Extension/Leaf split** when partial match diverges.
* Use **Branch** when:

  * paths diverge at a nibble, or
  * key ends exactly at a node → store value in branch slot `16`.
* In Branch insert, if no remaining nibbles → set slot `16`.
* Convert in-memory nodes to `NodeRef` using the inline-if-short rule during (de)serialization.

---

## 4) Helpers to implement

* `nibble::from_hex("a77d397") -> Vec<u8>` → `[0xa,0x7,0x7,0xd,0x3,0x9,0x7]`
* `hp::encode(nibbles: &[u8], is_leaf: bool) -> Vec<u8>`
* `rlp::{encode_bytes, encode_list}` (if not using crate)
* `keccak::keccak256(data: &[u8]) -> [u8;32]`
* `node::{to_rlp(&Node) -> Vec<u8>, from_rlp(&[u8]) -> Node}` (only needed for proofs)

---

## 5) Build the exact sample trie

Insert these four **hex keys** with **string values** (ASCII bytes) in this exact order:

```
a711355  -> "45.0ETH"
a77d337  -> "1.00WEI"
a7f9365  -> "1.1ETH"
a77d397  -> "0.12ETH"
```

Your trie must have this high-level shape (matching the diagram):

1. **ROOT = Extension**

   * prefix flag `0` (extension, even)
   * shared: `a7`
   * next → Branch
2. **Branch** children:

   * index `1` → **Leaf** (prefix `2`, even) with `key-end=1355`, value `"45.0ETH"`
   * index `f` → **Leaf** (prefix `2`, even) with `key-end=9365`, value `"1.1ETH"`
   * index `7` → **Extension** (prefix `0`, even) with `shared=d3` → Branch
3. **Branch under d3**:

   * holds two **Leaf** nodes that each have `prefix=3, key-end=7`, with values `"1.00WEI"` and `"0.12ETH"` respectively
   * (the divergence that leads to these two leaves happens before this branch per MPT splitting—your algorithm should naturally produce this layout)

---

## 6) CLI

Create `src/bin/build.rs`:

* `cargo run -- build`

  * Builds the sample trie, prints:

    * root hash (hex)
    * `dump()` pretty structure that clearly lists:

      * node types,
      * prefix code (0/1/2/3),
      * shared nibble runs and key-ends,
      * branch child indices populated,
      * leaf values.
* `cargo run -- get a77d397`

  * Prints the value if present.
* `cargo run -- prove a77d397`

  * Hex-encodes each RLP node in the proof, top to bottom.

---

## 7) Tests (must pass)

Create `tests/sample.rs`:

```rust
use mpt_rs::{HexaryTrie};

#[test]
fn basic_crud_and_shape() {
    let mut t = HexaryTrie::new();
    t.put("a711355", b"45.0ETH").unwrap();
    t.put("a77d337", b"1.00WEI").unwrap();
    t.put("a7f9365", b"1.1ETH").unwrap();
    t.put("a77d397", b"0.12ETH").unwrap();

    // CRUD
    assert_eq!(t.get("a711355").unwrap().as_deref(), Some(&b"45.0ETH"[..]));
    assert_eq!(t.get("a77d337").unwrap().as_deref(), Some(&b"1.00WEI"[..]));
    assert_eq!(t.get("a7f9365").unwrap().as_deref(), Some(&b"1.1ETH"[..]));
    assert_eq!(t.get("a77d397").unwrap().as_deref(), Some(&b"0.12ETH"[..]));

    // Root hash non-zero & 32 bytes
    let rh = t.root_hash().unwrap();
    assert!(rh.iter().any(|b| *b != 0));

    // Dump must contain these recognizable fragments:
    let d = t.dump();
    assert!(d.contains("ROOT: Extension prefix=0 shared=a7"));
    assert!(d.contains("Branch children: [1, 7, f]"));
    assert!(d.contains(r#"Leaf prefix=2 key-end=1355 value="45.0ETH""#));
    assert!(d.contains(r#"Leaf prefix=2 key-end=9365 value="1.1ETH""#));
    assert!(d.contains("Extension prefix=0 shared=d3"));
    assert!(d.matches(r#"Leaf prefix=3 key-end=7 value="1.00WEI""#).count() == 1);
    assert!(d.matches(r#"Leaf prefix=3 key-end=7 value="0.12ETH""#).count() == 1);
}

#[test]
fn proof_roundtrip_changes_root_on_mutation() {
    let mut t = HexaryTrie::new();
    t.put("a77d397", b"0.12ETH").unwrap();
    let root1 = t.root_hash().unwrap();
    let proof = t.prove("a77d397").unwrap();
    assert!(!proof.is_empty());
    t.put("a77d397", b"0.13ETH").unwrap();
    let root2 = t.root_hash().unwrap();
    assert_ne!(root1, root2);
}
```

---

## 8) Pretty dump format (example)

`dump()` should yield lines like:

```
ROOT: Extension prefix=0 shared=a7
  Branch children: [1, 7, f], value: <none>
    [1] → Leaf prefix=2 key-end=1355 value="45.0ETH"
    [f] → Leaf prefix=2 key-end=9365 value="1.1ETH"
    [7] → Extension prefix=0 shared=d3
          Branch children: [3, 9], value: <none>
            [3] → Leaf prefix=3 key-end=7 value="1.00WEI"
            [9] → Leaf prefix=3 key-end=7 value="0.12ETH"
```

(Exact spacing doesn’t matter; the test strings above must appear.)

---

## 9) Acceptance

* `cargo test` passes.
* `cargo run -- build` prints the dump that matches the diagram’s structure and a 32-byte root hash.
* `cargo run -- prove a77d397` outputs a list of hex-encoded RLP nodes that recompute to the same root when hashed pairwise.

---

**Notes**

* Be meticulous with HP prefix flags:
  `0` (ext/even), `1` (ext/odd), `2` (leaf/even), `3` (leaf/odd).
* The “inline if RLP < 32 bytes” rule is crucial for realistic Ethereum tries.
* Keep the API and behavior deterministic; no `unsafe`, no global state.
