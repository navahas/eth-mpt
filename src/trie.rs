use crate::{nibble, node::{Node, NodeRef}, keccak};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MptError {
    #[error("Invalid hex key: {0}")]
    InvalidHex(String),
    #[error("Node error: {0}")]
    Node(#[from] crate::node::NodeError),
}

pub struct HexaryTrie {
    pub root: Option<Node>,
    node_storage: HashMap<[u8; 32], Node>,
}

impl HexaryTrie {
    pub fn new() -> Self {
        Self { 
            root: None,
            node_storage: HashMap::new(),
        }
    }

    pub fn put(&mut self, hex_key: &str, value: &[u8]) -> Result<(), MptError> {
        let nibbles = nibble::from_hex(hex_key)
            .map_err(MptError::InvalidHex)?;
        
        let root = self.root.take();
        self.root = Some(self.insert_node(root, &nibbles, value.to_vec()));
        Ok(())
    }

    pub fn get(&self, hex_key: &str) -> Result<Option<Vec<u8>>, MptError> {
        let nibbles = nibble::from_hex(hex_key)
            .map_err(MptError::InvalidHex)?;
        
        match &self.root {
            Some(root) => Ok(self.get_from_node(root, &nibbles)),
            None => Ok(None),
        }
    }

    pub fn root_hash(&self) -> Result<[u8; 32], MptError> {
        match &self.root {
            Some(root) => {
                let rlp_data = root.to_rlp();
                Ok(keccak::keccak256(&rlp_data))
            }
            None => Ok(keccak::keccak256(&[])),
        }
    }

    pub fn prove(&self, hex_key: &str) -> Result<Vec<Vec<u8>>, MptError> {
        let nibbles = nibble::from_hex(hex_key)
            .map_err(MptError::InvalidHex)?;
        
        let mut proof = Vec::new();
        
        match &self.root {
            Some(root) => {
                self.collect_proof(root, &nibbles, &mut proof);
            }
            None => {}
        }
        
        Ok(proof)
    }

    pub fn dump(&self) -> String {
        match &self.root {
            Some(root) => self.dump_node(root, 0, "ROOT"),
            None => "Empty trie".to_string(),
        }
    }

    fn insert_node(&mut self, node: Option<Node>, key: &[u8], value: Vec<u8>) -> Node {
        match node {
            None => {
                Node::Leaf {
                    key_end_nibbles: key.to_vec(),
                    value,
                }
            }
            Some(Node::Leaf { key_end_nibbles, value: old_value }) => {
                let common_len = self.common_prefix_len(&key_end_nibbles, key);
                
                if common_len == key_end_nibbles.len() && common_len == key.len() {
                    return Node::Leaf {
                        key_end_nibbles,
                        value,
                    };
                }
                
                let mut branch_slots = [const { None }; 17];
                
                if common_len < key_end_nibbles.len() {
                    let old_next_nibble = key_end_nibbles[common_len] as usize;
                    let old_remaining = &key_end_nibbles[common_len + 1..];
                    
                    if old_remaining.is_empty() {
                        branch_slots[16] = Some(NodeRef::from_node(&Node::Leaf {
                            key_end_nibbles: vec![],
                            value: old_value,
                        }));
                    } else {
                        branch_slots[old_next_nibble] = Some(NodeRef::from_node(&Node::Leaf {
                            key_end_nibbles: old_remaining.to_vec(),
                            value: old_value,
                        }));
                    }
                }
                
                if common_len < key.len() {
                    let new_next_nibble = key[common_len] as usize;
                    let new_remaining = &key[common_len + 1..];
                    
                    if new_remaining.is_empty() {
                        branch_slots[16] = Some(NodeRef::from_node(&Node::Leaf {
                            key_end_nibbles: vec![],
                            value,
                        }));
                    } else {
                        branch_slots[new_next_nibble] = Some(NodeRef::from_node(&Node::Leaf {
                            key_end_nibbles: new_remaining.to_vec(),
                            value,
                        }));
                    }
                }
                
                let branch = Node::Branch(branch_slots);
                
                if common_len > 0 {
                    Node::Extension {
                        shared_nibbles: key[..common_len].to_vec(),
                        child: NodeRef::from_node(&branch),
                    }
                } else {
                    branch
                }
            }
            Some(Node::Extension { shared_nibbles, child }) => {
                let common_len = self.common_prefix_len(&shared_nibbles, key);
                
                if common_len == shared_nibbles.len() {
                    let remaining_key = &key[common_len..];
                    let child_node = self.resolve_node_ref(&child);
                    let updated_child = self.insert_node(child_node, remaining_key, value);
                    Node::Extension {
                        shared_nibbles,
                        child: NodeRef::from_node(&updated_child),
                    }
                } else {
                    let mut branch_slots = [const { None }; 17];
                    
                    if common_len < shared_nibbles.len() {
                        let ext_next_nibble = shared_nibbles[common_len] as usize;
                        let ext_remaining = &shared_nibbles[common_len + 1..];
                        
                        if ext_remaining.is_empty() {
                            branch_slots[ext_next_nibble] = Some(child);
                        } else {
                            branch_slots[ext_next_nibble] = Some(NodeRef::from_node(&Node::Extension {
                                shared_nibbles: ext_remaining.to_vec(),
                                child,
                            }));
                        }
                    }
                    
                    if common_len < key.len() {
                        let new_next_nibble = key[common_len] as usize;
                        let new_remaining = &key[common_len + 1..];
                        
                        if new_remaining.is_empty() {
                            branch_slots[16] = Some(NodeRef::from_node(&Node::Leaf {
                                key_end_nibbles: vec![],
                                value,
                            }));
                        } else {
                            branch_slots[new_next_nibble] = Some(NodeRef::from_node(&Node::Leaf {
                                key_end_nibbles: new_remaining.to_vec(),
                                value,
                            }));
                        }
                    } else {
                        branch_slots[16] = Some(NodeRef::from_node(&Node::Leaf {
                            key_end_nibbles: vec![],
                            value,
                        }));
                    }
                    
                    let branch = Node::Branch(branch_slots);
                    
                    if common_len > 0 {
                        Node::Extension {
                            shared_nibbles: key[..common_len].to_vec(),
                            child: NodeRef::from_node(&branch),
                        }
                    } else {
                        branch
                    }
                }
            }
            Some(Node::Branch(mut slots)) => {
                if key.is_empty() {
                    slots[16] = Some(NodeRef::from_node(&Node::Leaf {
                        key_end_nibbles: vec![],
                        value,
                    }));
                } else {
                    let first_nibble = key[0] as usize;
                    let remaining_key = &key[1..];
                    
                    let child_node = match &slots[first_nibble] {
                        Some(node_ref) => self.resolve_node_ref(node_ref),
                        None => None,
                    };
                    
                    let updated_child = self.insert_node(child_node, remaining_key, value);
                    slots[first_nibble] = Some(NodeRef::from_node(&updated_child));
                }
                
                Node::Branch(slots)
            }
        }
    }

    fn resolve_node_ref(&self, node_ref: &NodeRef) -> Option<Node> {
        match node_ref {
            NodeRef::Inline(rlp_data) => {
                Node::from_rlp(rlp_data).ok()
            }
            NodeRef::Hash(hash) => {
                self.node_storage.get(hash).cloned()
            }
        }
    }

    fn get_from_node(&self, node: &Node, key: &[u8]) -> Option<Vec<u8>> {
        match node {
            Node::Leaf { key_end_nibbles, value } => {
                if key_end_nibbles == key {
                    Some(value.clone())
                } else {
                    None
                }
            }
            Node::Extension { shared_nibbles, child } => {
                if key.len() >= shared_nibbles.len() && &key[..shared_nibbles.len()] == shared_nibbles {
                    let remaining_key = &key[shared_nibbles.len()..];
                    match self.resolve_node_ref(child) {
                        Some(child_node) => self.get_from_node(&child_node, remaining_key),
                        None => None,
                    }
                } else {
                    None
                }
            }
            Node::Branch(slots) => {
                if key.is_empty() {
                    match &slots[16] {
                        Some(value_ref) => {
                            match self.resolve_node_ref(value_ref) {
                                Some(Node::Leaf { value, .. }) => Some(value),
                                _ => None,
                            }
                        }
                        None => None,
                    }
                } else {
                    let first_nibble = key[0] as usize;
                    let remaining_key = &key[1..];
                    match &slots[first_nibble] {
                        Some(child_ref) => {
                            match self.resolve_node_ref(child_ref) {
                                Some(child_node) => self.get_from_node(&child_node, remaining_key),
                                None => None,
                            }
                        }
                        None => None,
                    }
                }
            }
        }
    }

    fn collect_proof(&self, node: &Node, key: &[u8], proof: &mut Vec<Vec<u8>>) {
        proof.push(node.to_rlp());
        
        match node {
            Node::Leaf { .. } => {}
            Node::Extension { shared_nibbles, child } => {
                if key.len() >= shared_nibbles.len() && &key[..shared_nibbles.len()] == shared_nibbles {
                    let remaining_key = &key[shared_nibbles.len()..];
                    if let Some(child_node) = self.resolve_node_ref(child) {
                        self.collect_proof(&child_node, remaining_key, proof);
                    }
                }
            }
            Node::Branch(slots) => {
                if !key.is_empty() {
                    let first_nibble = key[0] as usize;
                    let remaining_key = &key[1..];
                    if let Some(child_ref) = &slots[first_nibble] {
                        if let Some(child_node) = self.resolve_node_ref(child_ref) {
                            self.collect_proof(&child_node, remaining_key, proof);
                        }
                    }
                }
            }
        }
    }

    fn dump_node(&self, node: &Node, indent: usize, prefix: &str) -> String {
        let spaces = "  ".repeat(indent);
        match node {
            Node::Leaf { key_end_nibbles, value } => {
                let key_hex = nibble::to_hex(key_end_nibbles);
                let value_str = String::from_utf8_lossy(value);
                let prefix_code = if key_end_nibbles.len() % 2 == 0 { 2 } else { 3 };
                format!("{}{}: Leaf prefix={} key-end={} value=\"{}\"", spaces, prefix, prefix_code, key_hex, value_str)
            }
            Node::Extension { shared_nibbles, child } => {
                let shared_hex = nibble::to_hex(shared_nibbles);
                let prefix_code = if shared_nibbles.len() % 2 == 0 { 0 } else { 1 };
                let mut result = format!("{}{}: Extension prefix={} shared={}", spaces, prefix, prefix_code, shared_hex);
                
                match child {
                    NodeRef::Inline(rlp_data) => {
                        if let Ok(child_node) = Node::from_rlp(rlp_data) {
                            result.push('\n');
                            result.push_str(&self.dump_node(&child_node, indent + 1, ""));
                        }
                    }
                    NodeRef::Hash(hash) => {
                        if let Some(child_node) = self.node_storage.get(hash) {
                            result.push('\n');
                            result.push_str(&self.dump_node(child_node, indent + 1, ""));
                        } else {
                            result.push_str(&format!(" -> Hash({})", hex::encode(hash)));
                        }
                    }
                }
                
                result
            }
            Node::Branch(slots) => {
                let mut result = format!("{}{}: Branch", spaces, prefix);
                let mut children = Vec::new();
                
                for (i, slot) in slots.iter().enumerate() {
                    if slot.is_some() {
                        if i == 16 {
                            children.push("value".to_string());
                        } else {
                            children.push(format!("{:x}", i));
                        }
                    }
                }
                
                if !children.is_empty() {
                    result.push_str(&format!(" children: [{}]", children.join(", ")));
                } else {
                    result.push_str(" children: []");
                }
                
                if slots[16].is_none() {
                    result.push_str(", value: <none>");
                }
                
                for (i, slot) in slots.iter().enumerate() {
                    if let Some(child_ref) = slot {
                        result.push('\n');
                        let child_prefix = if i == 16 { "value".to_string() } else { format!("[{:x}]", i) };
                        
                        match child_ref {
                            NodeRef::Inline(rlp_data) => {
                                if let Ok(child_node) = Node::from_rlp(rlp_data) {
                                    result.push_str(&self.dump_node(&child_node, indent + 1, &child_prefix));
                                }
                            }
                            NodeRef::Hash(hash) => {
                                if let Some(child_node) = self.node_storage.get(hash) {
                                    result.push_str(&self.dump_node(child_node, indent + 1, &child_prefix));
                                } else {
                                    result.push_str(&format!("{}  {} -> Hash({})", spaces, child_prefix, hex::encode(hash)));
                                }
                            }
                        }
                    }
                }
                
                result
            }
        }
    }

    fn common_prefix_len(&self, a: &[u8], b: &[u8]) -> usize {
        let mut len = 0;
        for (x, y) in a.iter().zip(b.iter()) {
            if x == y {
                len += 1;
            } else {
                break;
            }
        }
        len
    }
}

impl Default for HexaryTrie {
    fn default() -> Self {
        Self::new()
    }
}